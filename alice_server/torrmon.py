"""Station shortcuts for a single local tv profile. Never forward a transcript."""
import re
import time
from pathlib import Path
import httpx

SOCKET = "/run/torrmon-tv/emby.sock"


def parse(text):
    text = " ".join(text.casefold().replace("ё", "е").strip(" !?.").split())
    if re.fullmatch(r"(?:включи|поставь) следующую серию,? и выключи (?:телевизор|тв) после (?:нее|серии|просмотра)", text):
        return "next-after", ""
    if m := re.fullmatch(r"(?:скачай|загрузи) (?:мне )?фильм(?: (.{1,105}?))?,? и (?:сообщи|скажи|уведоми),? когда (?:его )?можно (?:будет )?смотреть", text):
        return "movie-wait", (m[1] or "").strip(" «»")
    if m := re.fullmatch(r"(?:скачай|загрузи) (?:мне )?последний сезон (?:сериала )?(.{1,110})", text):
        title = m[1].strip(" «»")
        return "latest", {"клиники": "Клиника"}.get(title, title)
    if re.fullmatch(r"(?:найди|поищи) этот фильм в (?:хорошем|лучшем) качестве", text):
        return "better", ""
    if re.fullmatch(r"что (?:сегодня вышло|вышло сегодня) (?:из|в) моих сериал(?:ов|ах)", text):
        return "today", ""
    if re.fullmatch(r"(?:покажи|включи) то,? что (?:только что|недавно) скачалось", text):
        return "last", ""
    if m := re.fullmatch(r"поменяй озвучку на ([а-яa-z0-9 .-]{2,45})", text):
        return "audio", m[1]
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
