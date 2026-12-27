"""Station shortcuts for a single local tv profile. Never forward a transcript."""
import json
import re
import time
from pathlib import Path
import httpx

from .native import core

SOCKET = "/run/torrmon-tv/emby.sock"

HELP = (
    "TorrMon ищет, скачивает и включает серии и озвучки. Спроси: «Что у меня сегодня вышло и уже можно смотреть?», "
    "«Какие сериалы я начал и не досмотрел?», «Какие озвучки есть у этой серии?», «Включи эту серию в TVShows», "
    "«Скачай три серии вперёд», «Скачай третью серию второго сезона Клиники в озвучке Лостфильм и сообщи, когда "
    "будет готова», «Что я смотрел вчера?», «Какие сериалы я жду?», «Почему эта серия ещё не скачалась?», "
    "«Сколько осталось ждать LostFilm?». «Что у меня зависло?» или «Найди другую раздачу»."
)


def _title(value):
    title = (value or "").strip(" «»")
    return {"клиники": "Клиника"}.get(title, title)


def _number(words):
    from .emby_commands import single_number
    return single_number(words)


_VERSION_COMMANDS = {
    "stuck": r"что (?:у меня )?(?:зависло|застряло)(?: в загрузках)?",
    "download-reason": r"почему не скачивается (?:сериал |фильм )?(.{1,90})",
    "retry-downloads": r"повтори (?:все )?(?:неудачные|зависшие) загрузки",
    "replacement": r"(?:найди|поищи) другую раздачу",
    "downloaded-today": r"что (?:нового )?скачалось сегодня",
    "watched-size": r"сколько места занимают просмотренные фильмы",
    "weekend": r"(?:покажи,? )?что можно досмотреть за выходные",
    "studio-date": r"когда появится следующая серия",
    "download-next-same": r"(?:скачай|загрузи) следующую серию в той же озвучке",
    "hide-resume": r"убери (?:этот сериал|этот фильм|это) из продолжения просмотра",
    "next-unseen": r"(?:включи|поставь) (?:мне )?следующую (?:непросмотренную|не просмотренную) серию",
    "refill-three": r"(?:скачай|загрузи|докачай) (?:мне )?(?:три|3) серии вперед",
    "finishable": r"какие сериалы (?:уже )?можно досмотреть (?:полностью|до конца)",
    "wait-audio": r"сколько (?:еще )?осталось ждать (?:озвучку )?([а-яa-z0-9 .-]{1,45})",
    "why-pending": r"почему эта серия (?:еще )?не скачалась",
    "season-size": r"сколько места (?:займет|занимает) (?:весь|этот) сезон",
    "ad-free": r"(?:покажи|найди) (?:только )?(?:версии|раздачи|озвучки) без рекламы",
    "audio-back": r"(?:верни|включи) (?:мне )?(?:предыдущую|прошлую) озвучку",
    "yesterday": r"что я (?:смотрел[а]? вчера|вчера смотрел[а]?)",
    "stop-auto": r"(?:больше не скачивай|не скачивай больше) этот сериал автоматически",
}


_commands = core.Commands(list(_VERSION_COMMANDS.items())) if core else None


def _cinema(text):
    if _commands:
        if match := _commands.lookup(text):
            return match
    else:
        for intent, pattern in _VERSION_COMMANDS.items():
            if m := re.fullmatch(pattern, text):
                return intent, m[1] if m.groups() else ""
    if re.fullmatch(r"какие (?:еще )?озвучки (?:есть|доступны) (?:у|для) этой серии", text):
        return "episode-audio", ""
    if m := re.fullmatch(r"(?:включи|поставь) эту серию (?:в (?:озвучке )?|с озвучкой )([а-яa-z0-9 .-]{1,45})", text):
        return "play-audio", m[1]
    if m := re.fullmatch(r"какие серии (?:уже )?(?:есть|доступны) (?:в (?:озвучке )?|с озвучкой )([а-яa-z0-9 .-]{1,45})", text):
        return "episodes-in", m[1]
    if re.fullmatch(r"(?:скачай|загрузи) (?:мне )?(?:недостающие|пропущенные) серии этого сезона", text):
        return "repair-season", ""
    if m := re.fullmatch(r"если до завтра не будет (?:озвучки )?([а-яa-z0-9 .-]{1,45}?),? (?:то )?(?:скачай|загрузи) (?:в озвучке )?([а-яa-z0-9 .-]{1,45})", text):
        return "fallback-audio", json.dumps(list(m.groups()), ensure_ascii=False)
    if re.fullmatch(r"какие сериалы я (?:сейчас )?жду", text):
        return "waiting", ""
    if re.fullmatch(r"что (?:нового )?появилось (?:с|после) (?:моего )?последнего просмотра", text):
        return "since-view", ""
    if re.fullmatch(r"почему (?:была )?выбрана (?:именно )?эта раздача", text):
        return "why-release", ""
    if re.fullmatch(r"(?:включи|поставь) следующую серию (?:с той же озвучкой|в той же озвучке)", text):
        return "next-same", ""
    if re.fullmatch(r"(?:больше не предлагай|не предлагай больше) эту озвучку для этого сериала", text):
        return "ignore-audio", ""
    if re.fullmatch(r"что (?:у меня )?(?:сегодня вышло|вышло сегодня)(?: из моих сериалов)?,? и (?:уже )?можно (?:уже )?(?:смотреть|посмотреть)", text):
        return "ready-today", ""
    if re.fullmatch(r"какие сериалы я (?:начал[аи]?|смотрел[аи]?),? (?:и|но) (?:еще )?не досмотрел[аи]?", text):
        return "unfinished", ""
    if m := re.fullmatch(r"(?:почему нет|где) следующ(?:ей серии|ая серия)(?: (?:сериала )?(.{1,100}))?", text):
        return "missing", _title(m[1])
    if m := re.fullmatch(r"(?:найди|поищи) (?:этот сериал|сериал (.{1,100})) в другой озвучке", text):
        return "other-audio", _title(m[1])
    if m := re.fullmatch(r"какие (?:еще )?озвучки (?:есть|доступны)(?: (?:у|для) (?:сериала )?(.{1,100}))?", text):
        return "other-audio", _title(m[1])
    if m := re.fullmatch(r"напомни (?:мне )?(вечером|сегодня вечером|завтра|на выходных) посмотреть последнюю серию(?: (?:сериала )?(.{1,100}))?", text):
        when = {"завтра": "tomorrow", "на выходных": "weekend"}.get(m[1], "evening")
        return "later-series", when + ":" + _title(m[2])
    if m := re.fullmatch(r"что (?:я могу|можно) посмотреть за (полчаса|пол часа|час|[а-я0-9 ]{1,30} минут(?:у|ы)?)", text):
        words = m[1]
        minutes = 30 if words in {"полчаса", "пол часа"} else 60 if words == "час" else _number(words.rsplit(" ", 1)[0])
        if minutes and 1 <= minutes <= 360:
            return "fits", str(minutes)
    if m := re.fullmatch(r"(?:скачай|загрузи) (?:мне )?([а-я0-9 ]{1,30}?) серию ([а-я0-9 ]{1,30}?) сезона(?: (?!в озвучке )(?:сериала )?(.{1,80}?))?(?: в озвучке ([а-яa-z0-9 .-]{1,32}))?,? и (?:сообщи|скажи|уведоми),? когда (?:она )?(?:будет готова|можно (?:будет )?смотреть)", text):
        episode, season = _number(m[1]), _number(m[2])
        if season is None or episode is None:
            return "clarify", "Уточните один номер сезона и одну серию. Подписку не создала."
        if season and episode:
            audio = (m[4] or "").strip()
            audio = {"лостфильм": "LostFilm", "лостфилм": "LostFilm", "ти ви шоус": "TVShows",
                     "тивишоус": "TVShows", "резка": "HDRezka", "кубик в кубе": "Кубик в Кубе",
                     "ред хед саунд": "Red Head Sound"}.get(audio, audio)
            term = json.dumps([season, episode, _title(m[3]), audio], ensure_ascii=False)
            if len(term) <= 150:
                return "episode-wait", term


_PARTICLE_WORD = (r"(?:скачай|загрузи|докачай|включи|поставь|покажи|найди|выключи|убери|отправь|"
                  r"проверь|поменяй|верни|напомни|спроси|расскажи|подскажи|скажи|"
                  r"что|как|какие|какой|какая|какое|кто|где|когда|почему|сколько|чего)")


def _particles(text):
    """Частицы «-ка»/«же» и «пожалуйста» не часть запроса TorrMon.

    «же» снимается только после глагола или вопросительного слова, чтобы не
    ломать смысловые «той же озвучкой», «так же».
    """
    text = re.sub(r"\b([а-яё]{2,})-ка\b", r"\1", text)
    text = re.sub(r"\s*[,;]?\s*пожалуйста\b[,;]?\s*", " ", text)
    text = re.sub(r"\b(" + _PARTICLE_WORD + r")\s+же\b\s*", r"\1 ", text)
    return " ".join(text.split())


def parse(text):
    text = " ".join(text.casefold().replace("ё", "е").strip(" !?.").split())
    text = _particles(text)
    named = False
    if m := re.match(r"^(?:torrmon|торр?мон\w*)\s*[,:!\-]?\s*", text):
        text = text[m.end():].strip()
        named = True
    if named and re.fullmatch(r"что (?:нового|новенького)(?: (?:есть|появилось|вышло))?", text):
        return "since-view", ""
    if intent := _cinema(text):
        return intent
    if re.fullmatch(r"(?:включи|поставь) следующую серию,? и выключи (?:телевизор|тв) после (?:нее|серии|просмотра)", text):
        return "next-after", ""
    if m := re.fullmatch(r"(?:скачай|загрузи) (?:мне )?фильм(?: (.{1,105}?))?,? и (?:сообщи|скажи|уведоми),? когда (?:его )?можно (?:будет )?смотреть", text):
        return "movie-wait", (m[1] or "").strip(" «»")
    if m := re.fullmatch(r"(?:скачай|загрузи) (?:мне )?последний сезон (?:сериала )?(.{1,110})", text):
        return "latest", _title(m[1])
    if re.fullmatch(r"(?:найди|поищи) этот фильм в (?:хорошем|лучшем) качестве", text):
        return "better", ""
    if re.fullmatch(r"что (?:(?:нового|новенького) )?(?:(?:сегодня )?вышло(?: сегодня)?) (?:из|в) моих сериал(?:ов|ах)", text):
        return "today", ""
    if re.fullmatch(r"(?:покажи|включи) то,? что (?:только что|недавно) скачалось", text):
        return "last", ""
    if m := re.fullmatch(r"поменяй озвучку на (?:дорожку )?(?:номер )?([а-яa-z0-9 .-]{1,45})", text):
        number = _number(m[1].removesuffix(" дорожку"))
        if number is None:
            return "clarify", "Уточните один номер дорожки."
        return "audio", str(number) if number else m[1]
    if re.fullmatch(r"выключи (?:телевизор|тв) после (?:этой серии|этого фильма|просмотра)", text):
        return "after", ""
    return None


class Answer(str):
    ticket = ""
    mode = ""


async def request(intent, term="", socket_path=SOCKET):
    transport = httpx.AsyncHTTPTransport(uds=socket_path)
    try:
        async with httpx.AsyncClient(transport=transport, timeout=56) as client:
            payload = {"intent": intent, "term": term}
            if intent in _VERSION_COMMANDS or intent in ("other-audio", "episode-audio", "voice-reply"):
                payload = {"intent": "voice35", "term": json.dumps([intent, term], ensure_ascii=False)}
            response = await client.post("http://localhost/TV/Voice", json=payload)
            response.raise_for_status()
            result = response.json()["message"]
            if result == "Неизвестная команда" and intent in ("other-audio", "episode-audio"):
                response = await client.post("http://localhost/TV/Voice", json={"intent": intent, "term": term})
                response.raise_for_status()
                result = response.json()["message"]
            if isinstance(result, dict):
                answer = Answer(result["message"])
                answer.ticket, answer.mode = result["ticket"], result["mode"]
                return answer
            return result
    except (httpx.HTTPError, KeyError, ValueError):
        return "Нет ответа от TorrMon. Проверьте подключение в настройках."


_subjects = {}
_offers = {}


def _reply(offer, text):
    _, _, token, mode = offer
    clean = " ".join(text.casefold().replace("ё", "е").strip(" !.").split())
    clean = _particles(clean)
    if re.fullmatch(r"нет|отмена|отмени|не надо|не скачивай|не включай", clean):
        return "clarify", "Хорошо, ничего не меняю."
    if mode == "confirm" and re.fullmatch(r"да|подтверждаю|да подтверждаю|да, подтверждаю|подтверди", clean):
        return "voice-reply", json.dumps([token, "confirm", 0])
    if mode == "choose":
        match = re.fullmatch(r"(?:(скачай|загрузи|включи|выбери) )?(?:(?:номер|вариант) )?"
                             r"([а-я0-9 ]{1,30}?)(?: из (?:них|названных))?(?: версию| озвучку| вариант)?", clean)
        if match:
            number = -1 if match[2] in {"последнюю", "последний"} else _number(match[2])
            if number is None:
                return "clarify", "Уточните один номер версии. Повторите запрос списка."
            if number:
                action = {"скачай": "download", "загрузи": "download", "включи": "play"}.get(match[1], "choose")
                return "voice-reply", json.dumps([token, action, number])


async def dialogue(device, text, dialog=None):
    now = time.monotonic()
    key = str(device)
    for cache in (_subjects, _offers):
        for k in list(cache):
            if cache[k][0] <= now:
                del cache[k]
    offer = _offers.pop(key, None)
    intent = parse(text)
    if not intent and offer and offer[1] == dialog:
        intent = _reply(offer, text)
    if not intent and key in _subjects:
        term = _subjects[key][1]
        clean = " ".join(text.lower().replace("ё", "е").strip(" !?.").split())
        if re.fullmatch(r"(?:а )?сколько (?:там |в нем |в этом сезоне )?серий", clean):
            intent = "count", term
        elif re.fullmatch(r"(?:включи|поставь) (?:мне )?первую(?: серию)?", clean):
            intent = "first", term
    if not intent:
        _subjects.pop(key, None)
        return None
    if intent[0] not in ("first", "count"):
        _subjects.pop(key, None)
    if intent[0] == "clarify":
        return intent[1]
    answer = await request(*intent)
    if isinstance(answer, Answer) and answer.ticket and answer.mode in ("choose", "confirm"):
        _offers[key] = time.monotonic() + 90, dialog, answer.ticket, answer.mode
    if intent[0] == "latest" and answer.startswith(("Добавлен сериал", "Этот сезон уже добавлен", "Уже добавлено")):
        _subjects[key] = time.monotonic() + 300, intent[1]
    return answer


async def shared(action, account):
    if (action in ("pause", "resume", "stop", "next", "prev")
            and account == Path("/opt/kolonka/home/emby-account.json") and Path(SOCKET).is_socket()):
        result = await request(action)
        if not result.startswith(("Нет ответа от TorrMon", "Сейчас на Samsung нет видео")):
            return result
