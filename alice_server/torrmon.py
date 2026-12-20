"""Station shortcuts for a single local tv profile. Never forward a transcript."""
import json
import re
import time
from pathlib import Path
import httpx

SOCKET = "/run/torrmon-tv/emby.sock"


def _title(value):
    title = (value or "").strip(" «»")
    return {"клиники": "Клиника"}.get(title, title)


def _number(words):
    from .emby_commands import spoken_numbers
    if re.fullmatch(r"[0-9]{1,3}", words):
        return int(words)
    # A spoken number may have hundreds and tens before its last word.
    # Two ordinals or two units can be a correction. Never add them together.
    parts = words.split()
    values = [spoken_numbers(word) for word in parts]
    if not all(v.isdecimal() for v in values):
        return 0
    hundreds = "сто двести триста четыреста пятьсот шестьсот семьсот восемьсот девятьсот".split()
    tens = "двадцать тридцать сорок пятьдесят шестьдесят семьдесят восемьдесят девяносто".split()
    for word, following in zip(parts, values[1:]):
        limit = 100 if word in hundreds else 10 if word in tens else 0
        if not 0 < int(following) < limit:
            return None
    return sum(map(int, values))


def _cinema(text):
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


def parse(text):
    text = " ".join(text.casefold().replace("ё", "е").strip(" !?.").split())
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
    if re.fullmatch(r"что (?:сегодня вышло|вышло сегодня) (?:из|в) моих сериал(?:ов|ах)", text):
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


async def request(intent, term="", socket_path=SOCKET):
    transport = httpx.AsyncHTTPTransport(uds=socket_path)
    try:
        async with httpx.AsyncClient(transport=transport, timeout=56) as client:
            response = await client.post("http://localhost/TV/Voice", json={"intent": intent, "term": term})
            response.raise_for_status()
            return response.json()["message"]
    except (httpx.HTTPError, KeyError, ValueError):
        return "Нет ответа от TorrMon. Проверьте подключение в настройках."


_subjects = {}


async def dialogue(device, text):
    now = time.monotonic()
    key = str(device)
    for k in list(_subjects):
        if _subjects[k][0] <= now:
            del _subjects[k]
    intent = parse(text)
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
    if intent[0] == "latest" and answer.startswith(("Добавлен сериал", "Этот сезон уже добавлен", "Уже добавлено")):
        _subjects[key] = time.monotonic() + 300, intent[1]
    return answer


async def shared(action, account):
    if (action in ("pause", "resume", "stop", "next", "prev")
            and account == Path("/opt/kolonka/home/emby-account.json") and Path(SOCKET).is_socket()):
        result = await request(action)
        if not result.startswith(("Нет ответа от TorrMon", "Сейчас на Samsung нет видео")):
            return result
