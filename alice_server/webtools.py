# CPython signatures, imports and data for rust/media/src/webtools.rs.
"""Данные из интернета для ответов: погода, курс валют, новости, поиск в интернете.

Вызывается перед запросом к LLM: если вопрос требует свежих данных, возвращаем
короткую справку по-русски, которую модель использует в ответе.
"""
from __future__ import annotations
import asyncio
import json  # noqa: F401 - exported to Rust
import logging
import re
import time  # noqa: F401 - exported to Rust
from datetime import datetime  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo
from html import unescape  # noqa: F401 - exported to Rust
from urllib.parse import parse_qs, urlparse  # noqa: F401 - exported to Rust
from xml.etree import ElementTree as ET  # noqa: F401 - exported to Rust
import httpx
from .intents import _number, _plural, _day_words  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make__search_plan_callback(_env):

    def callback(mark):
        return _rust.run('webtools._search_plan_callback', globals(), locals(), _env)
    return callback

def _make__wiki_search_callback_2(_env):

    def callback_2(p):
        return _rust.run('webtools._wiki_search_callback_2', globals(), locals(), _env)
    return callback_2
log = logging.getLogger('webtools')
TZ = ZoneInfo('Europe/Moscow')
DEFAULT_CITY = 'Москва'
_WEATHER_RE = re.compile('\\b(погод\\w*|температур\\w*|дожд\\w*|снег\\w*|ветер|жарко|холодно|градус\\w*|зонт\\w*)\\b', re.I)
_CURRENCY_RE = re.compile('\\b(курс\\w*|доллар\\w*|евро|юан\\w*|валют\\w*)\\b', re.I)
_NEWS_RE = re.compile('\\b(новост\\w*|что нового|что случилось|что происходит в мире|свежие события)\\b', re.I)
_WEATHER_CODE = {0: 'ясно', 1: 'в основном ясно', 2: 'переменная облачность', 3: 'пасмурно', 45: 'туман', 48: 'изморозь', 51: 'слабая морось', 53: 'морось', 55: 'сильная морось', 61: 'небольшой дождь', 63: 'дождь', 65: 'сильный дождь', 66: 'ледяной дождь', 67: 'ледяной дождь', 71: 'небольшой снег', 73: 'снег', 75: 'сильный снег', 77: 'снежная крупа', 80: 'ливень', 81: 'ливень', 82: 'сильный ливень', 85: 'снегопад', 86: 'сильный снегопад', 95: 'гроза', 96: 'гроза с градом', 99: 'сильная гроза с градом'}
_CANON_CITIES = (('\\bмоскв', 'Москва'), ('\\b(?:питер|петербург|спб)', 'Санкт-Петербург'), ('\\bекатеринбург', 'Екатеринбург'), ('\\bновосибирск', 'Новосибирск'), ('\\bказан', 'Казань'), ('\\bнижн\\w*\\s+новгород', 'Нижний Новгород'))
_HOME_MARKER = re.compile('знам[яеени]+ октябр|подольск|у нас|дома')
_PREP = {'Москва': 'в Москве', 'Санкт-Петербург': 'в Санкт-Петербурге', 'Казань': 'в Казани', 'Екатеринбург': 'в Екатеринбурге', 'Новосибирск': 'в Новосибирске'}

def _in_city(name: str) -> str:
    return _rust.run('webtools._in_city', globals(), locals())
_FORECAST_WEEKDAYS = ('понедельник', 'вторник', 'сред[ау]', 'четверг', 'пятниц[ау]', 'суббот[ау]', 'воскресенье')
_FORECAST_WHEN = re.compile('\\b(?:(?:в|во|на)\\s+)?(?:' + '|'.join(_FORECAST_WEEKDAYS) + '|выходны[ех]|неделю)\\b')

def _location_text(text):
    return _rust.run('webtools._location_text', globals(), locals())

def _city_candidates(text: str) -> list[str]:
    """Города-кандидаты: сначала известные, потом слово после «в»/«во»/«на» в любых падежах."""
    return _rust.run('webtools._city_candidates', globals(), locals())

def spoken_place(text: str) -> str:
    """Город фразы для прогрессии диалога: каноническое имя или слово после «в/во»."""
    return _rust.run('webtools.spoken_place', globals(), locals())
_GEO_URL = 'https://geocoding-api.open-meteo.com/v1/search'
_GEO_TIMEOUT = 6.0
_GEO_RETRY_BASE = 0.4
_GEO_ERR_TTL = 60
_GEO_ERR: dict[str, float] = {}
_GEO_CACHE: dict[str, tuple[float, dict | None]] = {}
_GEO_TTL = 24 * 3600
_GEO_MISS_TTL = 10 * 60
_GEO_MAX = 512
_GEO_STOPWORDS = frozenset(('сейчас', 'сегодня', 'завтра', 'послезавтра', 'будет', 'была', 'было', 'дома', 'тут', 'там', 'уже', 'ещё', 'еще', 'какая', 'как', 'нет', 'есть', 'выходные', 'прогноз', 'утром', 'вечером', 'днём', 'ночью', 'хорошая', 'хорошо', 'отличная', 'отлично', 'замечательная', 'плохая', 'скверная', 'серая', 'ясная', 'наступает', 'портится', 'выпадает'))

def _bare_city_words(low: str) -> list[str]:
    """Названный город без предлога: «погода Тула». Границы слова и стоп-слова,
    чтобы «погода хорошая» или «что сказано про погоду» не уехали в геокодинг."""
    return _rust.run('webtools._bare_city_words', globals(), locals())

def _remember_geo(name: str, place: dict | None) -> None:
    return _rust.run('webtools._remember_geo', globals(), locals())

def _remember_geo_error(key: str) -> None:
    """Сбой геокодера не долбит API каждый запрос: короткая пауза на то же имя."""
    return _rust.run('webtools._remember_geo_error', globals(), locals())

async def _resolve_city(c: httpx.AsyncClient, name: str, strict: bool=False) -> tuple[str, dict | None]:
    """Город из геокодера: «ok» с местом, «missing» (это не город), «error» (сеть молчит).
    strict отсеивает деревни и аэродромы — для голых названий после «погода»."""
    return await _rust_wait(_rust.run('webtools._resolve_city', globals(), locals()))

def forecast_indices(text, today):
    return _rust.run('webtools.forecast_indices', globals(), locals())

def _spoken_number(value, feminine=False):
    return _rust.run('webtools._spoken_number', globals(), locals())

def _temperature(value):
    return _rust.run('webtools._temperature', globals(), locals())

def _percentage(value):
    return _rust.run('webtools._percentage', globals(), locals())

def _forecast_date(date):
    return _rust.run('webtools._forecast_date', globals(), locals())

def _clock_time(local):
    return _rust.run('webtools._clock_time', globals(), locals())
_HOME_LAT, _HOME_LON = (55.47574, 37.53836)

async def current_brief() -> str | None:
    """Короткая строка текущей погоды дома для карточки дня; None, если источник молчит."""
    return await _rust_wait(_rust.run('webtools.current_brief', globals(), locals()))

async def _weather(text: str) -> str | None:
    return await _rust_wait(_rust.run('webtools._weather', globals(), locals()))
_CACHE: dict[str, tuple[float, str]] = {}

async def _cached_fetch(key: str, ttl: float, url: str, params: dict | None=None, **kw) -> str | None:
    """Кэш сырых ответов: курсы и лента меняются редко, долбить их каждый вопрос незачем."""
    return await _rust_wait(_rust.run('webtools._cached_fetch', globals(), locals()))
_CRYPTO_RE = re.compile('\\b(?:биткоин\\w*|биткойн\\w*|bitcoin\\w*|btc|эфир\\w*|ethereum|крипт\\w*)\\b', re.I)

async def _currency(text: str) -> str | None:
    return await _rust_wait(_rust.run('webtools._currency', globals(), locals()))

async def _news(text: str, *, search=False) -> str | None:
    return await _rust_wait(_rust.run('webtools._news', globals(), locals()))
_HOROSCOPE_RE = re.compile('\\bгороскоп\\w*|\\bастропрогноз\\w*|\\bчто зв[её]зды\\b', re.I)

def horoscope_future(text: str) -> bool:
    """«Гороскоп на завтра»: бесплатный API отдаёт только сегодняшний прогноз."""
    return _rust.run('webtools.horoscope_future', globals(), locals())
_HOROSCOPE_FUTURE_NOTE = ' ВАЖНО: пользователь просит гороскоп на завтра, а источник даёт только гороскоп на сегодня — честно скажи, что на завтра гороскоп пока недоступен, и предложи гороскоп на сегодня.'
_ZODIAC = (('овн', 'Овен', 'aries'), ('тельц', 'Телец', 'taurus'), ('близнец', 'Близнецы', 'gemini'), ('\\bрак\\w*', 'Рак', 'cancer'), ('льв', 'Лев', 'leo'), ('\\bдев\\w*', 'Дева', 'virgo'), ('\\bвес\\w*', 'Весы', 'libra'), ('скорпион', 'Скорпион', 'scorpio'), ('стрелец', 'Стрелец', 'sagittarius'), ('козерог', 'Козерог', 'capricorn'), ('водоле', 'Водолей', 'aquarius'), ('\\bрыб\\w*', 'Рыбы', 'pisces'))

def zodiac_sign(text: str) -> tuple[str, str] | None:
    """(русское имя, английское имя для API) знака зодиака, названного во фразе."""
    return _rust.run('webtools.zodiac_sign', globals(), locals())

async def horoscope_context(sign: tuple[str, str]) -> str | None:
    """Гороскоп знака на сегодня из бесплатного API; None при неудаче."""
    return await _rust_wait(_rust.run('webtools.horoscope_context', globals(), locals()))

async def _news_search(query: str) -> str | None:
    return await _rust_wait(_rust.run('webtools._news_search', globals(), locals()))
_COLLOQUIAL_SEARCH_RE = re.compile('\\b(?:за|по)?гугл(?:и|ить|ишь|ите|ани)\\b', re.I)
_SEARCH_VERB_RE = re.compile('\\b(?:ищи|найди|узнай|поищи(?:те)?|поискать|найти|узнать|проверь(?= (?:информацию|новости|дату выхода)))\\b', re.I)
_NET_RE = re.compile('\\b(?:(?:в|по|из)\\s+(?:интернет[аеу]?|инет[аеу]?|сети|гугл[еау]?|google|яндекс[еау]?)|онлайн)\\b', re.I)
_LOOK_RE = re.compile('\\b(?:посмотри|глянь|проверь|проверь-ка|пробей|посмотреть|проверить|посмотришь|глянешь|поищешь|найдешь|найдёшь|поиск|покажи|расскажи|выясни|прочитай)\\b', re.I)
_FRESH = re.compile('^(?:когда (?:выйдет|выходит|состоится|начнется|начнётся)|какие последние новости|(?:сколько (?:сейчас |сегодня )?стоит|какая (?:сейчас |сегодня )?цена) .+ (?:сегодня|сейчас)|(?:сколько (?:сейчас|сегодня) стоит|какая (?:сейчас|сегодня) цена)|(?:кто|что) (?:сейчас|сегодня) (?:лидирует|возглавляет|победил|выиграл|происходит))\\b', re.I)
_LEAD = re.compile('^(?:(?:алиса|эй|слушай|ну|а|ты|давай|будь добра|пожалуйста|можешь|сможешь|можно|могла бы ты|не могла бы ты|мне|нам|расскажи мне|я хочу чтобы ты|я хочу)[\\s,.:!—-]+)+', re.I)
_FORBID_WEB = re.compile('\\b(?:без (?:интернета|сети)|не (?:надо |нужно |стоит |хочу )?(?:ищи|искать|поиск\\w*|гугл\\w*|загугл\\w*|погугл\\w*|смотри|проверяй|отправляй)|парол\\w*|токен доступа|api[- ]?ключ\\w*)\\b', re.I)
_LOCAL_LEAD = re.compile('^(?:запиши|запомни|добавь|записать|создай|поставь|поставить|напомни|включи|выключи|запусти(?! поиск)|назови заметку|он сказал|она сказала|переведи фразу|что значит|как сказать)\\b', re.I)
_TRIM = ' \t\n,.!?;:—-'
_UA = {'User-Agent': 'Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0'}
_WIKI_UA = {'User-Agent': 'kolonka-home-assistant/1.0 (personal use)'}
_NO_TOPIC = 'Пользователь просит поискать в интернете, но не назвал тему. Спроси, что именно искать.'

def _search_plan(text: str) -> tuple[bool, str]:
    """Remove only the request and its channel, retaining the topic on either side."""
    return _rust.run('webtools._search_plan', globals(), locals())

def explicit_search(text: str) -> bool:
    return _rust.run('webtools.explicit_search', globals(), locals())

def prefer_search(assistant, device, text: str) -> bool:
    """An explicit web channel takes priority over guessing a media title."""
    return _rust.run('webtools.prefer_search', globals(), locals())

def topic_reply(text: str) -> bool:
    """Only an otherwise unhandled topic may complete the one-shot voice prompt."""
    return _rust.run('webtools.topic_reply', globals(), locals())

def _strip_tags(s: str) -> str:
    return _rust.run('webtools._strip_tags', globals(), locals())

def _real_url(href: str) -> str:
    return _rust.run('webtools._real_url', globals(), locals())

def _parse_results(page: str, limit: int=5) -> list[tuple[str, str, str]]:
    """(заголовок, домен, сниппет) из HTML-выдачи DuckDuckGo."""
    return _rust.run('webtools._parse_results', globals(), locals())

async def _ddg_search(query: str, limit: int=5) -> list[tuple[str, str, str]] | None:
    """Выдача DuckDuckGo; при блокировке (202/403) или сбое — None, без повторов."""
    return await _rust_wait(_rust.run('webtools._ddg_search', globals(), locals()))

async def _mwmbl_search(query: str, limit: int=5) -> list[tuple[str, str, str]] | None:
    """mwmbl.org — бесплатный независимый поисковый индекс; с этого IP отвечает (DDG блокируется)."""
    return await _rust_wait(_rust.run('webtools._mwmbl_search', globals(), locals()))

async def _wiki_search(query: str, limit: int=3) -> list[dict]:
    """Википедия: заголовки и вводные статьи — крайний запасной источник."""
    return await _rust_wait(_rust.run('webtools._wiki_search', globals(), locals()))
_SEARCH_BUDGET = 3.8

async def _web_search(query: str, limit: int=5) -> str | None:
    """Справка для модели: mwmbl-поиск, DuckDuckGo, лента новостей и Википедия тянутся параллельно."""
    return await _rust_wait(_rust.run('webtools._web_search', globals(), locals()))

def is_weather_query(text):
    return _rust.run('webtools.is_weather_query', globals(), locals())

async def context_for(text: str) -> str | None:
    """Короткая справка из интернета под вопрос, либо None."""
    return await _rust_wait(_rust.run('webtools.context_for', globals(), locals()))
if __name__ == '__main__':
    import asyncio
    import sys
    sys.stdout.reconfigure(encoding='utf-8')
    for q in ('Какая погода в Москве?', 'Какой курс доллара?', 'Что нового в мире?', 'Погугли курс биткоина'):
        print(q, '->', asyncio.run(context_for(q)))
