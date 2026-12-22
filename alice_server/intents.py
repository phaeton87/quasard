"""Локальные команды, которые выполняем без LLM (быстро и надёжно)."""
from __future__ import annotations

import re
from datetime import date, datetime, timedelta
from zoneinfo import ZoneInfo
from dataclasses import dataclass, field

from .protocol import client_action
from .phrases import strip_wake_word
from .spoken_time import length_timer, media_move

_NUMS = {
    "ноль": 0, "один": 1, "одна": 1, "два": 2, "две": 2, "три": 3, "четыре": 4, "пять": 5,
    "шесть": 6, "семь": 7, "восемь": 8, "девять": 9, "десять": 10, "максимум": 10, "минимум": 1,
}


@dataclass
class IntentResult:
    text: str = ""  # что сказать (пусто — молча)
    directives: list[dict] = field(default_factory=list)
    reset_dialog: bool = False
    end_dialog: bool = False
    kind: str = ""  # "" — обычный ответ; "queue" — read-only вопрос об очереди; "music" — встроенная муз. команда


def _norm(text: str) -> str:
    return " ".join(re.sub(r"[^\w\s]", " ", text.lower().replace("ё", "е")).split())


# Only an entire request can end speech. A song, task or quote may contain the same words.
# Vosk sometimes splits «нахуй» or transcribes «не пизди» with a final «е».
_END_DIALOG = re.compile(
    r"(?:(?:ну|эй|пожалуйста|алиса) )*"
    r"(?:(?:(?:да|но|ты|уже) ){0,2}заткнись(?: заткнись){0,2}(?: уже| ты| алиса)?|"
    r"завали ебало|ебало завали|не пизд[ие]|(?:иди|пошла) на ?хуй|"
    r"замолчи|выключись|стоп|stop)(?: пожалуйста)?"
)


def is_end_dialog(text: str) -> bool:
    return _END_DIALOG.fullmatch(_norm(strip_wake_word(text))) is not None


def _volume(text: str, t: str) -> IntentResult | None:
    """Меняем уровень только по полной команде, без поиска первого числа в тексте."""
    if not re.search(r"\bгромкост[ьи]\b", t):
        return None
    if re.search(r"\bне\b", t):
        return IntentResult("Хорошо, громкость не меняю.")
    request = re.fullmatch(
        r"(?P<verb>сделай |поставь |установи |выставь |задай |измени |поменяй |можно )?"
        r"(?:уровень громкости|громкость)(?: на колонке)? (?:на |до )?"
        r"(?P<value>\w+)(?P<percent> процент(?:а|ов)?)?", t)
    # Короткий вопрос о текущем уровне ничего не меняет.
    if request and not request["verb"] and text.rstrip().endswith("?"):
        request = None
    if request and not re.search(r"[-−]\s*\d", text):
        value = request["value"]
        digits = int(value) if re.fullmatch(r"[0-9]{1,3}", value) else None
        if request["percent"] or "%" in text:
            # Сохраняем точное соответствие уровня и процентов. Без округления.
            if digits is None:
                level = next((i for i in range(10) if _number(i * 10) == value), None)
                if value == "сто":
                    level = 10
            else:
                level = digits // 10 if digits % 10 == 0 else None
        else:
            level = digits if digits is not None else _NUMS.get(value)
            if value == "полную":
                level = 10
        if level is not None and 0 <= level <= 10:
            return IntentResult(directives=[client_action("sound_set_level",
                                                          {"new_level": level, "new_percent_level": level * 10})])
    return IntentResult("Громкость не меняю. Можно задать уровень от нуля до десяти, например «громкость на пять».")


_WEEKDAYS_FULL = ("понедельник", "вторник", "среда", "четверг", "пятница", "суббота", "воскресенье")
_MONTHS_GEN = ("января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря")
# Праздники с фиксированной датой: вариант запроса → (родительный падеж, месяц, день).
_HOLIDAYS = {
    "8 марта": ("восьмого марта", 3, 8), "восьмого марта": ("восьмого марта", 3, 8),
    "международного женского дня": ("восьмого марта", 3, 8),
    "23 февраля": ("двадцать третьего февраля", 2, 23), "двадцать третьего февраля": ("двадцать третьего февраля", 2, 23),
    "дня защитника отечества": ("двадцать третьего февраля", 2, 23),
    "1 мая": ("первого мая", 5, 1), "первого мая": ("первого мая", 5, 1),
    "праздника весны и труда": ("первого мая", 5, 1),
    "9 мая": ("девятого мая", 5, 9), "девятого мая": ("девятого мая", 5, 9),
    "дня победы": ("девятого мая", 5, 9),
    "1 сентября": ("первого сентября", 9, 1), "первого сентября": ("первого сентября", 9, 1),
    "дня знаний": ("первого сентября", 9, 1),
    "31 декабря": ("тридцать первого декабря", 12, 31), "тридцать первого декабря": ("тридцать первого декабря", 12, 31),
    "14 февраля": ("четырнадцатого февраля", 2, 14), "четырнадцатого февраля": ("четырнадцатого февраля", 2, 14),
    "дня всех влюбленных": ("четырнадцатого февраля", 2, 14),
    "12 апреля": ("двенадцатого апреля", 4, 12), "двенадцатого апреля": ("двенадцатого апреля", 4, 12),
    "дня космонавтики": ("двенадцатого апреля", 4, 12),
    "12 июня": ("двенадцатого июня", 6, 12), "двенадцатого июня": ("двенадцатого июня", 6, 12),
    "дня россии": ("двенадцатого июня", 6, 12),
    "4 ноября": ("четвертого ноября", 11, 4), "четвертого ноября": ("четвертого ноября", 11, 4),
    "дня народного единства": ("четвертого ноября", 11, 4),
    "1 января": ("первого января", 1, 1), "первого января": ("первого января", 1, 1),
    "рождества": ("Рождества", 1, 7),
}



# Праздники, о которых умеем отвечать: (месяц, день) → название.
_HOLIDAY_NAMES = {
    (1, 1): "Новый год", (1, 7): "Рождество Христово", (2, 14): "День всех влюблённых",
    (2, 23): "День защитника Отечества", (3, 8): "Международный женский день",
    (4, 12): "День космонавтики", (5, 1): "Праздник Весны и Труда", (5, 9): "День Победы",
    (6, 12): "День России", (9, 1): "День знаний", (11, 4): "День народного единства",
}
_HOLIDAY_BY_NAME = {name.lower().replace("ё", "е"): md for md, name in _HOLIDAY_NAMES.items()}
_HOLIDAY_BY_NAME.update({
    "рождество": (1, 7), "8 марта": (3, 8), "23 февраля": (2, 23), "1 мая": (5, 1), "9 мая": (5, 9),
    "1 сентября": (9, 1), "12 апреля": (4, 12), "12 июня": (6, 12), "4 ноября": (11, 4),
    "14 февраля": (2, 14), "1 января": (1, 1),
})


def _day_gen(day):
    """«восьмое» → «восьмого», «третье» → «третьего»."""
    w = _day_words(day)
    if w.endswith("ое"):
        return w[:-2] + "ого"
    if w.endswith("ее"):
        return w[:-2] + "его"
    if w.endswith("ье"):
        return w[:-1] + "его"
    return w


def _date_spelled(d):
    """«среда, двадцать третье декабря две тысячи двадцать шестого года»."""
    return f"{_WEEKDAYS_FULL[d.weekday()]}, {_day_words(d.day)} {_MONTHS_GEN[d.month - 1]} {_year_words(d.year)} года."
_MONTHS_NOM = ("январь", "февраль", "март", "апрель", "май", "июнь", "июль", "август", "сентябрь", "октябрь", "ноябрь", "декабрь")
_MONTHS_PREP = ("январе", "феврале", "марте", "апреле", "мае", "июне", "июле", "августе", "сентябре", "октябре", "ноябре", "декабре")


def _span_spoken(seconds):
    """«9 дней 9 часов» / «4 часа 15 минут» / «ноль минут»."""
    seconds = max(0, int(seconds))
    days, rem = divmod(seconds, 86400)
    hours, rem = divmod(rem, 3600)
    minutes = rem // 60
    parts = []
    if days:
        parts.append(f"{_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}")
    if hours:
        parts.append(f"{_count_words(hours)} {_plural(hours, 'час', 'часа', 'часов')}")
    if minutes or not parts:
        parts.append(f"{_count_words(minutes)} {_plural(minutes, 'минута', 'минуты', 'минут')}")
    return " ".join(parts)


_ORD_NOM_UNITS = ("", "первый", "второй", "третий", "четвёртый", "пятый", "шестой", "седьмой", "восьмой", "девятый")
_ORD_NOM_TEENS = ("", "десятый", "одиннадцатый", "двенадцатый", "тринадцатый", "четырнадцатый", "пятнадцатый",
                  "шестнадцатый", "семнадцатый", "восемнадцатый", "девятнадцатый")
_ORD_NOM_TENS = ("", "", "двадцатый", "тридцатый", "сороковой", "пятидесятый", "шестидесятый", "семидесятый",
                 "восьмидесятый", "девяностый")


def _ordinal_nom(n):
    """1 → «первый», 26 → «двадцать шестой» (для «какой сейчас год?»)."""
    if n < 10:
        return _ORD_NOM_UNITS[n]
    if n < 20:
        return _ORD_NOM_TEENS[n - 9]
    tens, units = divmod(n, 10)
    if not units:
        return _ORD_NOM_TENS[tens]
    return _number(tens * 10) + " " + _ORD_NOM_UNITS[units]


def _year_nom(year):
    """2026 → «две тысячи двадцать шестой» (именительный падеж для ответа голосом)."""
    if year == 2000:
        return "двухтысячный"
    if 2001 <= year <= 2099:
        return "две тысячи " + _ordinal_nom(year - 2000)
    return _year_words(year)


def _month_shift(year, month, delta):
    total = year * 12 + (month - 1) + delta
    return total // 12, total % 12 + 1


def _add_months(d, months):
    from calendar import monthrange
    year, month = _month_shift(d.year, d.month, months)
    return date(year, month, min(d.day, monthrange(year, month)[1]))


def _days_in_month(year, month):
    from calendar import monthrange
    return monthrange(year, month)[1]


# «Который час в Москве?» — предложный падеж → (как назвать, таймзона).
_CITY_TZ = {
    "москве": ("в Москве", "Europe/Moscow"), "питере": ("в Питере", "Europe/Moscow"),
    "петербурге": ("в Петербурге", "Europe/Moscow"), "санкт петербурге": ("в Санкт-Петербурге", "Europe/Moscow"),
    "калининграде": ("в Калининграде", "Europe/Kaliningrad"), "екатеринбурге": ("в Екатеринбурге", "Asia/Yekaterinburg"),
    "новосибирске": ("в Новосибирске", "Asia/Novosibirsk"), "красноярске": ("в Красноярске", "Asia/Krasnoyarsk"),
    "иркутске": ("в Иркутске", "Asia/Irkutsk"), "владивостоке": ("во Владивостоке", "Asia/Vladivostok"),
    "хабаровске": ("в Хабаровске", "Asia/Vladivostok"), "казани": ("в Казани", "Europe/Moscow"),
    "самаре": ("в Самаре", "Europe/Samara"), "сочи": ("в Сочи", "Europe/Moscow"), "уфе": ("в Уфе", "Asia/Yekaterinburg"),
    "омске": ("в Омске", "Asia/Omsk"), "тюмени": ("в Тюмени", "Asia/Yekaterinburg"), "перми": ("в Перми", "Asia/Yekaterinburg"),
    "челябинске": ("в Челябинске", "Asia/Yekaterinburg"), "ростове": ("в Ростове", "Europe/Moscow"),
    "краснодаре": ("в Краснодаре", "Europe/Moscow"), "нижнем новгороде": ("в Нижнем Новгороде", "Europe/Moscow"),
    "лондоне": ("в Лондоне", "Europe/London"), "берлине": ("в Берлине", "Europe/Berlin"),
    "париже": ("в Париже", "Europe/Paris"), "нью йорке": ("в Нью-Йорке", "America/New_York"),
    "дубае": ("в Дубае", "Asia/Dubai"), "тбилиси": ("в Тбилиси", "Asia/Tbilisi"), "ереване": ("в Ереване", "Asia/Yerevan"),
    "алматы": ("в Алматы", "Asia/Almaty"), "минске": ("в Минске", "Europe/Minsk"), "киеве": ("в Киеве", "Europe/Kyiv"),
    "стамбуле": ("в Стамбуле", "Europe/Istanbul"), "токио": ("в Токио", "Asia/Tokyo"),
    "пекине": ("в Пекине", "Asia/Shanghai"), "дели": ("в Дели", "Asia/Kolkata"),
}


def match(text: str, timezone: str = "Europe/Moscow") -> IntentResult | None:
    t = _norm(strip_wake_word(strip_wake_word(text)))
    t = re.sub(r"^(алиса|слушай алиса)\s+", "", t)
    words = t.split()
    if not words:
        return None

    if is_end_dialog(t):
        return IntentResult(end_dialog=True)

    if re.fullmatch(r"(?:включи|выключи|приглуши|погаси)(?: основной|главный|верхний)? (?:свет|лампу|светильник|люстру)(?: пожалуйста)?", t):
        return IntentResult("Светильник пока не подключён к голосовому управлению.")

    clock_query = re.sub(r"^(?:(?:пожалуйста|скажи|подскажи) )+| пожалуйста$", "", t)
    date_query = " ".join(re.sub(r"\b(?:сегодня|сейчас)\b", " ", clock_query).split())
    via_days = re.fullmatch(r"(?:а |ну )?через сколько (?:дней|дня|день|суток) (?:до )?(.+)", clock_query)
    if via_days:
        tail = {"новый год": "нового года", "лето": "лета", "весну": "весны",
                "осень": "осени", "зиму": "зимы"}.get(via_days[1].strip(), via_days[1].strip())
        clock_query = "сколько дней осталось до " + tail
    if re.fullmatch(r"(?:(?:какая|какое|какой) (?:дата|число)|какой день(?: недели)?|дат[ау]|сегодняшн(?:яя|юю) дат[ау]|число)"
                    r"(?: и (?:день недели|день))?"
                    r"|(?:день недели|день) (?:какой|какой сейчас|сейчас какой)", date_query):
        now = datetime.now(ZoneInfo(timezone))
        weekdays = ("понедельник", "вторник", "среда", "четверг", "пятница", "суббота", "воскресенье")
        months = ("января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря")
        return IntentResult(f"Сегодня {weekdays[now.weekday()]}, {_day_words(now.day)} {months[now.month - 1]} {_year_words(now.year)} года.")
    if re.fullmatch(r"(?:а |ну )?сколько (?:дней |дня |день |суток |времени )?(?:осталось |еще )?до (?:нового года|нового 20\d\d года)", clock_query):
        now = datetime.now(ZoneInfo(timezone))
        days = (date(now.year + 1, 1, 1) - now.date()).days
        return IntentResult(f"До Нового года осталось {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    if re.fullmatch(r"(?:а |ну )?(?:когда|какого числа) (?:будет |наступит |отмечают |празднуют )?новый год", clock_query):
        now = datetime.now(ZoneInfo(timezone))
        return IntentResult(f"Новый год — {_day_words(1)} января {_year_words(now.year + 1)} года.")
    rel = re.fullmatch(
        r"(?:(?:какая|какое|какой) (?:дата|число|день(?: недели)?)|(?:назови|скажи) (?:дату|число|день недели))"
        r"(?: (?:будет|был[оа]?|наступит|наступает|наступил[оа]?))? (завтра|послезавтра|вчера|позавчера)", clock_query)
    if rel:
        now = datetime.now(ZoneInfo(timezone))
        delta = {"завтра": 1, "послезавтра": 2, "вчера": -1, "позавчера": -2}[rel[1]]
        day = (now + timedelta(days=delta)).date()
        lead = {"завтра": "Завтра", "послезавтра": "Послезавтра", "вчера": "Вчера —", "позавчера": "Позавчера —"}[rel[1]]
        return IntentResult(f"{lead} {_date_spelled(day)}")
    if re.fullmatch(r"(?:(?:какая|какое|какой) (?:дата|число|день(?: недели)?)|(?:назови|скажи) (?:дату|число|день недели))(?: будет)? через неделю", clock_query):
        now = datetime.now(ZoneInfo(timezone))
        return IntentResult("Через неделю — " + _date_spelled((now + timedelta(days=7)).date()))
    if re.fullmatch(r"(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до конца года", clock_query):
        now = datetime.now(ZoneInfo(timezone))
        days = (date(now.year, 12, 31) - now.date()).days
        return IntentResult(f"До конца года осталось {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    season = re.fullmatch(r"(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до (весны|лета|осени|зимы)", clock_query)
    if season:
        now = datetime.now(ZoneInfo(timezone))
        month = {"весны": 3, "лета": 6, "осени": 9, "зимы": 12}[season[1]]
        target = date(now.year, month, 1)
        if target <= now.date():
            target = date(now.year + 1, month, 1)
        days = (target - now.date()).days
        return IntentResult(f"До {season[1]} осталось {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    holiday = re.fullmatch(r"(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до (.+)", clock_query)
    if holiday and holiday[1] in _HOLIDAYS:
        label, month, day = _HOLIDAYS[holiday[1]]
        now = datetime.now(ZoneInfo(timezone))
        target = date(now.year, month, day)
        if target < now.date():
            target = date(now.year + 1, month, day)
        days = (target - now.date()).days
        if not days:
            return IntentResult(f"Сегодня {_day_words(day)} {_MONTHS_GEN[month - 1]}.")
        return IntentResult(f"До {label} осталось {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    weekday_q = re.fullmatch(
        r"(?:в )?(?:какой|какой именно) день недели(?: (был[оа]?|будет|выпадает|приходится|наступает|наступит|отмечается))?"
        r"(?: (?:на|у))? (.+)", clock_query)
    if weekday_q:
        now = datetime.now(ZoneInfo(timezone))
        tense, tail = weekday_q[1] or "", weekday_q[2].strip()
        when = None
        if tail in ("новый год", "нового года"):
            when = date(now.year + 1, 1, 1)
        else:
            dm = re.fullmatch(r"(\d{1,2}) (января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря)"
                              r"(?: (\d{4})(?: года)?)?", tail)
            if dm:
                month = _MONTHS_GEN.index(dm[2]) + 1
                year = int(dm[3]) if dm[3] else now.year
                try:
                    when = date(year, month, int(dm[1]))
                except ValueError:
                    when = None
                if when is not None and not dm[3]:
                    if tense.startswith("был"):
                        if when > now.date():
                            try:
                                when = date(year - 1, month, when.day)
                            except ValueError:
                                when = None
                    elif when < now.date():
                        try:
                            when = date(year + 1, month, when.day)
                        except ValueError:
                            when = None
        if when is not None:
            titled = _day_words(when.day)
            return IntentResult(f"{titled[0].upper()}{titled[1:]} {_MONTHS_GEN[when.month - 1]} {_year_words(when.year)} года — "
                                f"{_WEEKDAYS_FULL[when.weekday()]}.")
    wd_rel = re.fullmatch(r"(?:а |ну )?(?:какой|какой именно) (завтра|послезавтра|вчера|позавчера) день недели"
                          r"(?: (?:будет|был[оа]?))?", clock_query)
    if wd_rel:
        now = datetime.now(ZoneInfo(timezone))
        delta = {"завтра": 1, "послезавтра": 2, "вчера": -1, "позавчера": -2}[wd_rel[1]]
        day = (now + timedelta(days=delta)).date()
        lead = {"завтра": "Завтра", "послезавтра": "Послезавтра", "вчера": "Вчера", "позавчера": "Позавчера"}[wd_rel[1]]
        return IntentResult(f"{lead} {_WEEKDAYS_FULL[day.weekday()]}.")
    dim_this = re.fullmatch(r"(?:а |ну )?сколько (?:дней|дня|суток) (?:в|во) (этом|следующем|прошлом) месяце", clock_query)
    if dim_this:
        now = datetime.now(ZoneInfo(timezone))
        year, month = _month_shift(now.year, now.month, {"этом": 0, "следующем": 1, "прошлом": -1}[dim_this[1]])
        days = _days_in_month(year, month)
        return IntentResult(f"В {_MONTHS_PREP[month - 1]} {year} года — {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    dim_named = re.fullmatch(r"(?:а |ну )?сколько (?:дней|дня|суток) (?:в|во) ([а-я]+)(?: (\d{4})(?: года)?)?", clock_query)
    if dim_named and dim_named[1] in _MONTHS_PREP:
        now = datetime.now(ZoneInfo(timezone))
        month = _MONTHS_PREP.index(dim_named[1]) + 1
        year = int(dim_named[2]) if dim_named[2] else now.year
        if not dim_named[2] and month < now.month:
            year += 1
        days = _days_in_month(year, month)
        return IntentResult(f"В {_MONTHS_PREP[month - 1]} {year} года — {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    if re.fullmatch(r"(?:а |ну )?(?:(?:какой|какой сейчас|сейчас какой) (?:сейчас )?месяц(?: (?:идет|сейчас|на дворе))?"
                    r"|месяц (?:какой|какой сейчас|сейчас какой)(?: (?:идет|сейчас|на дворе))?)", clock_query):
        now = datetime.now(ZoneInfo(timezone))
        return IntentResult(f"Сейчас {_MONTHS_NOM[now.month - 1]}.")
    year_now = re.fullmatch(r"(?:а |ну )?(?:(?:какой|какой сейчас|сейчас какой) (?:сейчас )?год(?: сейчас| идет)?"
                            r"|год (?:какой|какой сейчас|сейчас какой)(?: сейчас| идет)?)", clock_query)
    if year_now:
        now = datetime.now(ZoneInfo(timezone))
        return IntentResult(f"Сейчас {_year_nom(now.year)} год.")
    season_now = re.fullmatch(r"(?:а |ну )?(?:какое|какой) (?:сейчас )?(?:время года|сезон)(?: сейчас)?", clock_query)
    if season_now:
        now = datetime.now(ZoneInfo(timezone))
        season = ("зима" if now.month in (12, 1, 2) else "весна" if now.month in (3, 4, 5)
                  else "лето" if now.month in (6, 7, 8) else "осень")
        return IntentResult(f"Сейчас {season}.")
    year_days = re.fullmatch(r"(?:а |ну )?сколько (?:дней|дня|суток) (?:в|во) (?:(\d{4}) |(этом|следующем|прошлом) )?году", clock_query)
    if year_days:
        from calendar import isleap
        now = datetime.now(ZoneInfo(timezone))
        year = int(year_days[1]) if year_days[1] else now.year + {"этом": 0, "следующем": 1, "прошлом": -1}.get(year_days[2], 0)
        days = 366 if isleap(year) else 365
        return IntentResult(f"В {year} году — {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    week_days = re.fullmatch(r"(?:а |ну )?сколько (?:недель|недели|неделя) (?:в|во) (?:(\d{4}) |(этом|следующем|прошлом) )?году", clock_query)
    if week_days:
        now = datetime.now(ZoneInfo(timezone))
        year = int(week_days[1]) if week_days[1] else now.year + {"этом": 0, "следующем": 1, "прошлом": -1}.get(week_days[2], 0)
        weeks = date(year, 12, 28).isocalendar()[1]
        spoken = _count_words(weeks)
        if spoken.endswith("два"):
            spoken = spoken[:-3] + "две"
        return IntentResult(f"В {year} году — {spoken} {_plural(weeks, 'неделя', 'недели', 'недель')}.")
    leap_q = re.fullmatch(r"(?:а |ну )?(?:високосный ли|високосен ли|високосный) (\d{4})(?: год)?|(?:а |ну )?(\d{4})(?: год)? високосный", clock_query)
    if leap_q:
        from calendar import isleap
        year = int(leap_q[1] or leap_q[2])
        days = 366 if isleap(year) else 365
        if isleap(year):
            return IntentResult(f"Да, {year} год високосный — в нём {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
        return IntentResult(f"Нет, {year} год не високосный — в нём {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    season_start = re.fullmatch(r"(?:а |ну )?когда (?:начинается|наступает|начнется|начнётся) (весна|лето|осень|зима)", clock_query)
    if season_start:
        start = {"весна": (3, "Весна"), "лето": (6, "Лето"), "осень": (9, "Осень"), "зима": (12, "Зима")}[season_start[1]]
        return IntentResult(f"{start[1]} начинается {_day_gen(1)} {_MONTHS_GEN[start[0] - 1]}.")
    if re.fullmatch(r"(?:(?:какая|какое|какой) (?:дата|число|день(?: недели)?)|(?:назови|скажи) (?:дату|число|день недели))(?: будет)? через месяц", clock_query):
        now = datetime.now(ZoneInfo(timezone))
        return IntentResult("Через месяц — " + _date_spelled(_add_months(now.date(), 1)))
    today_wd = re.fullmatch(r"(?:а |ну )?сегодня (понедельник|вторник|среда|четверг|пятница|суббота|воскресенье)", clock_query)
    if today_wd:
        now = datetime.now(ZoneInfo(timezone))
        actual = _WEEKDAYS_FULL[now.weekday()]
        if actual == today_wd[1]:
            return IntentResult(f"Да, сегодня {actual}.")
        return IntentResult(f"Нет, сегодня {actual}.")
    today_dm = re.fullmatch(
        r"(?:а |ну )?сегодня (\d{1,2}) (января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря)"
        r"(?: (\d{4})(?: года)?)?", clock_query)
    if today_dm:
        now = datetime.now(ZoneInfo(timezone))
        month = _MONTHS_GEN.index(today_dm[2]) + 1
        day = int(today_dm[1])
        year = int(today_dm[3]) if today_dm[3] else None
        actual = f"{_day_words(now.day)} {_MONTHS_GEN[now.month - 1]}"
        if now.day == day and now.month == month and (year is None or now.year == year):
            return IntentResult(f"Да, сегодня {actual}.")
        return IntentResult(f"Нет, сегодня {actual}.")
    hol_today = re.fullmatch(
        r"(?:а |ну )?(?:какой|какие) (сегодня|сейчас|завтра|послезавтра|вчера) (?:праздник|праздники)(?: (?:отмечают|празднуют))?|"
        r"(?:а |ну )?(?:какой )?праздник (?:(?:отмечают|празднуют) |(?:был[оа]?|будет) )?(сегодня|сейчас|завтра|послезавтра|вчера)|"
        r"(?:а |ну )?(сегодня|сейчас|завтра|послезавтра|вчера) (?:(?:есть|был[оа]?|будет) )?(?:какой-нибудь |какой )?праздник(?: (?:есть|отмечается))?",
        clock_query)
    if hol_today:
        now = datetime.now(ZoneInfo(timezone))
        when = hol_today[1] or hol_today[2] or hol_today[3]
        delta = {"сегодня": 0, "сейчас": 0, "завтра": 1, "послезавтра": 2, "вчера": -1}[when]
        d = (now + timedelta(days=delta)).date()
        lead = {"сегодня": "Сегодня", "сейчас": "Сегодня", "завтра": "Завтра", "послезавтра": "Послезавтра", "вчера": "Вчера"}[when]
        name = _HOLIDAY_NAMES.get((d.month, d.day))
        if name:
            if when == "вчера":
                return IntentResult(f"Вчера {_day_gen(d.day)} {_MONTHS_GEN[d.month - 1]} — {name}.")
            return IntentResult(f"{lead} {_day_words(d.day)} {_MONTHS_GEN[d.month - 1]} — {name}.")
        if when == "вчера":
            return IntentResult("Вчера праздника не было.")
        return IntentResult(f"{lead} праздника нет.")
    hol_date = re.fullmatch(r"(?:а |ну )?(?:какой|что за) праздник(?: (?:отмечают|празднуют))? (.+)", clock_query)
    if hol_date:
        md = _HOLIDAY_BY_NAME.get(hol_date[1].strip())
        if md:
            month, day = md
            spelled = f"{_day_gen(day)} {_MONTHS_GEN[month - 1]}"
            return IntentResult(f"{spelled[0].upper()}{spelled[1:]} — {_HOLIDAY_NAMES[md]}.")
    hol_when = re.fullmatch(r"(?:а |ну )?когда (?:будет |наступает |наступит |отмечают |празднуют )?(.+)", clock_query)
    if hol_when:
        md = _HOLIDAY_BY_NAME.get(hol_when[1].strip())
        if md and md != (1, 1):
            return IntentResult(f"{_HOLIDAY_NAMES[md]} — {_day_gen(md[1])} {_MONTHS_GEN[md[0] - 1]}.")
    if re.fullmatch(r"(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до конца месяца", clock_query):
        now = datetime.now(ZoneInfo(timezone))
        last = date(now.year, now.month, _days_in_month(now.year, now.month))
        days = (last - now.date()).days
        if not days:
            return IntentResult("Сегодня последний день месяца.")
        return IntentResult(f"До конца месяца осталось {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    if re.fullmatch(r"(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до конца недели", clock_query):
        now = datetime.now(ZoneInfo(timezone))
        days = 6 - now.weekday()
        if not days:
            return IntentResult("Сегодня воскресенье — последний день недели.")
        return IntentResult(f"До конца недели осталось {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    since_q = re.fullmatch(
        r"(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:прошло|прошл[оа]) (?:с|со) "
        r"(?:нового года|начала года|(\d{1,2}) (января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря)"
        r"(?: (\d{4})(?: года)?)?)", clock_query)
    if since_q:
        now = datetime.now(ZoneInfo(timezone))
        if since_q[1]:
            month = _MONTHS_GEN.index(since_q[2]) + 1
            day = int(since_q[1])
            year = int(since_q[3]) if since_q[3] else now.year
            try:
                start = date(year, month, day)
                if not since_q[3] and start > now.date():
                    start = date(year - 1, month, day)
            except ValueError:
                return None
            if start > now.date():
                return None
            days = (now.date() - start).days
            if start == date(now.year, 1, 1):
                return IntentResult(f"С начала года прошло {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
            return IntentResult(f"С {_day_gen(day)} {_MONTHS_GEN[month - 1]} прошло {_count_words(days)} "
                                f"{_plural(days, 'день', 'дня', 'дней')}.")
        days = (now.date() - date(now.year, 1, 1)).days
        return IntentResult(f"С начала года прошло {_count_words(days)} {_plural(days, 'день', 'дня', 'дней')}.")
    span_q = re.fullmatch(
        r"(?:а |ну )?сколько (?:часов|час|часа|минут|минуты|минута)? ?(?:осталось |еще )?(?:до )?"
        r"(нового года|конца года|полуночи)", clock_query)
    if span_q:
        now = datetime.now(ZoneInfo(timezone))
        kind = span_q[1]
        if kind == "полуночи":
            target = (now + timedelta(days=1)).replace(hour=0, minute=0, second=0, microsecond=0)
            lead = "До полуночи"
        else:
            target = now.replace(year=now.year + 1, month=1, day=1, hour=0, minute=0, second=0, microsecond=0)
            lead = "До Нового года" if kind == "нового года" else "До конца года"
        seconds = (target - now).total_seconds()
        return IntentResult(f"{lead} осталось {_span_spoken(seconds)}.")
    city_time = re.fullmatch(
        r"(?:а |ну )?(?:который (?:сейчас )?час|сколько (?:сейчас )?(?:времени|время)|какое (?:сейчас )?время) (?:в|во) (.+)",
        clock_query)
    if city_time:
        found = _CITY_TZ.get(city_time[1].strip())
        if found:
            city, zone = found
            try:
                now = datetime.now(ZoneInfo(zone))
            except Exception:
                now = None
            if now is not None:
                where = city[0].upper() + city[1:]
                return IntentResult(f"{where} сейчас {_number(now.hour)} {_plural(now.hour, 'час', 'часа', 'часов')} "
                                    f"{_number(now.minute, feminine=True)} {_plural(now.minute, 'минута', 'минуты', 'минут')}.")
    if re.fullmatch(r"(?:сейчас )?(?:который (?:сейчас )?час|сколько (?:сейчас )?(?:времени|время)(?: сейчас)?|какое (?:сейчас )?время|текущее время|время(?: сейчас)?"
                    r"|время (?:сколько|который (?:сейчас )?час|сейчас сколько))", clock_query):
        now = datetime.now(ZoneInfo(timezone))
        return IntentResult(f"Сейчас {_number(now.hour)} {_plural(now.hour, 'час', 'часа', 'часов')} "
                            f"{_number(now.minute, feminine=True)} {_plural(now.minute, 'минута', 'минуты', 'минут')}.")

    if re.fullmatch(r"(хватит|молчи|отмена|тихо|помолчи)( пожалуйста)?", t):
        return IntentResult()

    polite = " ".join(re.sub(r"\bпожалуйста\b", " ", t).split())
    volume = " ".join(re.sub(r"\b(?:чуть|немного|чуточку|слегка)\b", " ", polite).split())
    if not text.rstrip().endswith("?"):
        correction = re.fullmatch(r"не (?:по)?(громче|тише) а (?:по)?(тише|громче)", volume)
        if correction and correction[1] != correction[2]:
            volume = correction[2]
    _what = r"( музыку| музыка| звук| громкость| песню| трек)?"
    if re.fullmatch(r"(музыку|звук|громкость),? (?:потише|тише)(?:,? пожалуйста)?", volume):
        return IntentResult(directives=[client_action("sound_quiter")])
    if re.fullmatch(r"(музыку|звук),? (?:погромче|громче)(?:,? пожалуйста)?", volume):
        return IntentResult(directives=[client_action("sound_louder")])
    if re.fullmatch(r"приглуши(?: музыку| звук| громкость| телевизор| колонку)?(?:,? пожалуйста)?", volume):
        return IntentResult(directives=[client_action("sound_quiter")])
    if re.fullmatch(r"(убавь|прибавь)(?: звук| громкость| музыку)?(?: на колонке)?(?:,? пожалуйста)?", volume):
        return IntentResult(directives=[client_action("sound_quiter" if volume.startswith("убавь") else "sound_louder")])
    if re.fullmatch(rf"(сделай|сделать|поставь|можно)?{_what} ?(погромче|громче|прибавь|увеличь громкость|еще громче)"
                    rf"{_what}", volume):
        return IntentResult(directives=[client_action("sound_louder")])
    if re.fullmatch(rf"(сделай|сделать|поставь|можно)?{_what} ?(потише|тише|убавь|уменьши громкость|еще тише)"
                    rf"{_what}", volume):
        return IntentResult(directives=[client_action("sound_quiter")])  # именно quiter — так у Яндекса
    if result := _volume(text, polite):
        return result

    if re.search(r"\b(включи|запусти)\b.*\b(блютуз|bluetooth)\b", t):
        return IntentResult("Включаю блютуз.", [client_action("start_bluetooth")])
    if re.search(r"\b(выключи|отключи)\b.*\b(блютуз|bluetooth)\b", t):
        return IntentResult("Выключаю блютуз.", [client_action("stop_bluetooth")])

    if re.fullmatch(r"(давай )?(начнем сначала|новый (диалог|разговор)|забудь (все|наш разговор)|сбрось (диалог|контекст))", t):
        return IntentResult("Хорошо, начнём заново.", reset_dialog=True)
    return None


def route(text: str, timezone: str = "Europe/Moscow") -> IntentResult | None:
    """Единый диспетчер встроенных маршрутов для ОБОИХ каналов.

    Голос (uniproxy) ходит через match()/match_music() напрямую — они остаются
    совместимыми обёртками. Панель/чат (/assistant/ask) и любой будущий потребитель
    вызывают route(): сначала общий match(), затем match_music(); результат один,
    фразы «что дальше в очереди ЗГПД?» одинаково распознаются во всех каналах.

    «queue» возвращается не пустым текстом (панель не уходит в LLM и не озвучивает
    служебный маркер), а kind="queue" — вызывающий слой сам строит ответ об очереди
    (голос уже умеет в uniproxy._queue_preview).
    """
    r = match(text, timezone)
    if r is not None:
        return r
    m = match_music(text)
    if m is None:
        return None
    action, query = m
    if action == "queue":
        return IntentResult(text="Вопрос об очереди обрабатывается голосовым слоем.", kind="queue")
    if action in ("wave", "search", "next", "prev", "pause", "resume", "what", "like", "dislike", "enqueue", "seek", "position", "remaining"):
        reply = "Музыкальная команда колонке: " + action + ((" «" + query + "»") if query else "")
        return IntentResult(text=reply + ". Её запускает колонка голосом — панель плеером не управляет.", kind="music")
    return None


def _plural(n: int, one: str, few: str, many: str) -> str:
    return many if 11 <= n % 100 <= 14 else one if n % 10 == 1 else few if 2 <= n % 10 <= 4 else many


def _number(n: int, feminine: bool = False) -> str:
    units = ["ноль", "одна" if feminine else "один", "две" if feminine else "два", "три", "четыре", "пять", "шесть", "семь", "восемь", "девять",
             "десять", "одиннадцать", "двенадцать", "тринадцать", "четырнадцать", "пятнадцать", "шестнадцать", "семнадцать", "восемнадцать", "девятнадцать"]
    if n < 20:
        return units[n]
    return ["", "", "двадцать", "тридцать", "сорок", "пятьдесят", "шестьдесят", "семьдесят", "восемьдесят", "девяносто"][n // 10] + (" " + units[n % 10] if n % 10 else "")


def _count_words(n: int) -> str:
    """Количественное числительное до 999: «десять дней», «триста шестьдесят пять дней»."""
    if n < 100:
        return _number(n)
    hundreds = ("", "сто", "двести", "триста", "четыреста", "пятьсот", "шестьсот", "семьсот", "восемьсот", "девятьсот")
    rest = n % 100
    return hundreds[n // 100] + (" " + _number(rest) if rest else "")


def _day_words(day: int) -> str:
    first = ("", "первое", "второе", "третье", "четвёртое", "пятое", "шестое", "седьмое", "восьмое", "девятое",
             "десятое", "одиннадцатое", "двенадцатое", "тринадцатое", "четырнадцатое", "пятнадцатое",
             "шестнадцатое", "семнадцатое", "восемнадцатое", "девятнадцатое")
    if day < 20:
        return first[day]
    if day in (20, 30):
        return "двадцатое" if day == 20 else "тридцатое"
    return _number(day // 10 * 10) + " " + first[day % 10]


def _year_words(year: int) -> str:
    # Родительный падеж: «две тысячи двадцать шестого года». Никаких цифр в TTS.
    thousands = ("", "тысяча", "две тысячи", "три тысячи", "четыре тысячи", "пять тысяч",
                 "шесть тысяч", "семь тысяч", "восемь тысяч", "девять тысяч")
    hundreds = ("", "сто", "двести", "триста", "четыреста", "пятьсот", "шестьсот", "семьсот", "восемьсот", "девятьсот")
    first = ("", "первого", "второго", "третьего", "четвёртого", "пятого", "шестого", "седьмого", "восьмого", "девятого",
             "десятого", "одиннадцатого", "двенадцатого", "тринадцатого", "четырнадцатого", "пятнадцатого",
             "шестнадцатого", "семнадцатого", "восемнадцатого", "девятнадцатого")
    tens = {20: "двадцатого", 30: "тридцатого", 40: "сорокового", 50: "пятидесятого", 60: "шестидесятого",
            70: "семидесятого", 80: "восьмидесятого", 90: "девяностого"}
    k, h, rest = year // 1000, year % 1000 // 100, year % 100
    if rest:
        ending = first[rest] if rest < 20 else tens[rest] if rest % 10 == 0 else _number(rest // 10 * 10) + " " + first[rest % 10]
        return " ".join(x for x in (thousands[k], hundreds[h], ending) if x)
    if h:
        ending = ("", "сотого", "двухсотого", "трёхсотого", "четырёхсотого", "пятисотого",
                  "шестисотого", "семисотого", "восьмисотого", "девятисотого")[h]
        return " ".join(x for x in (thousands[k], ending) if x)
    return ("", "тысячного", "двухтысячного", "трёхтысячного", "четырёхтысячного", "пятитысячного",
            "шеститысячного", "семитысячного", "восьмитысячного", "девятитысячного")[k]


# ------------------------------------------------------------------ музыка

_PLAY = r"(включи|включай|поставь|запусти|сыграй|играй|давай послушаем|хочу послушать)"
_WAVE = r"(музыку|музычку|что нибудь|что-нибудь|мою волну|волну|мою музыку|любимое|радио)"


def resume_after_return(text: str) -> bool:
    back = r"я (?:вернул(?:ся|ась)|снова здесь)"
    resume = r"(?:давай )?(?:дальше|продолжай|продолжим)(?: давай)?"
    return not text.rstrip().endswith("?") and bool(re.fullmatch(
        rf"(?:ну )?(?:{resume} {back}|{back} {resume})(?: пожалуйста)?", _norm(text)))


def volume_request(text: str) -> bool:
    return bool(re.match(r"поставь (?:пожалуйста )?(?:громкость|уровень громкости|(?:по)?громче|(?:по)?тише)\b",
                         _norm(text)))


def named_song(text: str) -> bool:
    return bool(re.fullmatch(_PLAY + r" (?:пожалуйста )?(?:песню|трек|композицию) .+", _norm(text)))


def match_music(text: str) -> tuple[str, str] | None:
    """Музыкальная команда -> (действие, запрос).

    Действия: wave, search, next, prev, pause, resume, what, like, dislike."""
    t = _norm(strip_wake_word(strip_wake_word(text)))
    if not t:
        return None
    if length_timer(text):
        return None
    if move := media_move(text):
        if move.target == "music":
            return "seek", str(move.seconds)
        return None
    if re.fullmatch(r"(?:скажи )?(?:сколько (?:еще |времени )?(?:осталось )?до конца (?:этой песни|этого трека|песни|трека)|"
                    r"через сколько закончится (?:песня|трек)|сколько еще (?:будет )?играть (?:песне|треку))", t):
        return "remaining", ""
    if re.fullmatch(r"(?:скажи )?(?:на какой (?:мы )?(?:минуте|секунде) (?:песни|трека)|"
                    r"сколько (?:уже )?(?:играет|прошло с начала) (?:эта песня|этот трек|песни|трека))", t):
        return "position", ""
    # «мне нравится», «эта песня мне не нравится»… — короткая фраза-оценка, а не вопрос («что тебе нравится?»)
    words = t.split()
    is_rating = len(words) <= 6 and words[0] not in ("что", "кто", "почему", "как", "какая", "какой", "какие") \
        and "тебе" not in words and not text.strip().endswith("?")
    if re.fullmatch(r"(поставь )?дизлайк|дизлайкни|убери (эту песню|этот трек)|не надо такое", t) or \
            (is_rating and re.search(r"\bне (нравится|понравилось|нравятся)\b", t) and not (re.search(r"\b(фильм\w*|сериал\w*|телевизор\w*|кино)\b", t) and not re.search(r"\b(песн\w*|трек\w*|саундтрек\w*|музык\w*)\b", t))):
        return "dislike", ""
    if re.fullmatch(r"(поставь )?лайк|лайкни|добавь в (любимые|избранное|понравившиеся|мне нравится)|"
                    r"(классная|крутая|отличная) (песня|музыка|песенка)", t) or \
            (is_rating and re.search(r"\b(нравится|понравилось|нравятся)\b", t) and not (re.search(r"\b(фильм\w*|сериал\w*|телевизор\w*|кино)\b", t) and not re.search(r"\b(песн\w*|трек\w*|саундтрек\w*|музык\w*)\b", t))):
        return "like", ""
    if re.fullmatch(r"(дальше|следующий( трек)?|следующую( песню)?|следующая( песня)?|переключи( трек| песню)?|"
                    r"другую( песню)?|пропусти(?: эту)?(?: песню| трек)?|включи следующ\w+( трек| песню)?|некст)( пожалуйста)?", t):
        return "next", ""
    # «включи музыку дальше», «музыку дальше» — следующий трек, а не поиск по слову «дальше»
    if re.fullmatch(_PLAY + r" (?:пожалуйста )?(?:музыку|музычку|музыка|волну|мою волну|трек|песню)?"
                    r"(?: пожалуйста)? дальше(?: пожалуйста)?", t):
        return "next", ""
    if re.fullmatch(r"(музыку|музычку|музыка|волну|мою волну)( пожалуйста)? дальше(?: пожалуйста)?", t):
        return "next", ""
    if re.fullmatch(r"(назад|предыдущ\w+( трек| песн\w+)?|верни( предыдущ\w+)?( трек| песню)?|включи предыдущ\w+( трек| песню)?)"
                    r"( пожалуйста)?", t):
        return "prev", ""
    if re.fullmatch(r"стоп (?:выключи|останови) (?:музыку|песню|трек)(?: пожалуйста)?", t):
        return "pause", ""
    if re.fullmatch(r"(?:стоп|хватит)(?: музыку| играть| песню| трек)?|пауза|на паузу|поставь на паузу(?: музыку| песню| трек)?|останови( музыку)?|выключи музыку( пожалуйста)?", t):
        return "pause", ""
    if re.fullmatch(r"(продолжи|продолжить|продолжим|продолжай|играй дальше|сними с паузы|возобнови|возобновить)( музыку)?( пожалуйста)?", t):
        return "resume", ""
    if re.fullmatch(r"(что|кто)(?: у меня)?(?: сейчас| это)?(?:(?: за (?:песня|трек))(?: играет| поет| звучит)?|(?: играет| поет| звучит))(?: сейчас)?(?: на колонке)?|"
                    r"(?:что|кто) за (?:песня|трек)(?: сейчас)?(?: играет| поет| звучит)?(?: на колонке)?|"
                    r"(?:какой|какая) (?:трек|песня)(?: сейчас)?(?: играет| поет| звучит)?(?: на колонке)?|"
                    r"как называется (эта )?(песня|трек)|"
                    r"(какая|сколько) (уже )?минут\w*(?: уже)?(?: играет| проиграл| пошло)?|(?:на|в) какой минуте", t):
        return "what", ""
    # «Что дальше в очереди ЗГПД?», «Какие три песни дальше?», «А после этой что?» —
    # read-only вопрос об очереди; одиночное «дальше» остаётся переключением трека.
    if re.fullmatch(r"что(?: сейчас| вообще| будет)?(?: дальше| ещё| еще)(?: в очереди)?(?: в згпд| згпд)?|"
                    r"что(?: сейчас| вообще)?(?: будет)? в очереди(?: что)?(?: сейчас)?(?: в згпд| згпд)?|"
                    r"что (?:после|за) (?:этой|этого|текущей|нее|ней)(?: песни| трека| композиции)?(?: будет| играет)?|"
                    r"(?:а |ну )?после (?:этой|этого|текущей|нее|ней|этих)(?: песни| трека| композиции)? что(?: дальше| будет)?|"
                    r"какие(?: \w+){0,2} (?:песн\w*|трек\w*|композици\w*|следующ\w*|дальше)(?: \w+)?(?: дальше| будут| ещё)?", t):
        return "queue", ""
    if re.fullmatch(r"(?:музыку|музычку) (?:какую нибудь|какую то|любую) "
                    r"(?:поставь|включи|запусти)(?: пожалуйста)?", t):
        return "wave", ""
    m = re.fullmatch(_PLAY + r"( пожалуйста)?( " + _WAVE + r")?( пожалуйста)?", t)
    if m:
        return "wave", ""
    # без глагола — частый ответ в продолжении диалога: «Музыку», «Мою волну давай»
    if re.fullmatch(r"(давай |ну )?(музыку|музычку|мою волну|волну|музыка)( давай| включи| пожалуйста)?", t):
        return "wave", ""
    # «поставь песню X следующим», «добавь X в очередь» — вставка в текущую очередь
    m = re.fullmatch(r"(?:поставь|добавь|запиши|положи)\s+(.+?)\s+"
                     r"(?:в очередь|очередью|следующим треком|следующей песней|следующим|следующей|"
                     r"после текущ\w+)(?: в згпд)?( пожалуйста)?", t)
    if m:
        return "enqueue", re.sub(r"(?:^|\s)пожалуйста(?:\s|$)", " ", m.group(1)).strip()
    m = re.fullmatch(r"(?:добавь|положи|запиши) в очередь\s+(.+?)(?: пожалуйста)?$", t)
    if m:
        return "enqueue", re.sub(r"\s+пожалуйста$", "", m.group(1)).strip()
    if volume_request(t):
        return None
    m = re.fullmatch(_PLAY + r"( пожалуйста)?( песню| песни| трек| композицию| альбом| группу| исполнителя| плейлист)? (.+)", t)
    if m:
        query = re.sub(r"\s+пожалуйста$", "", m.group(4)).strip()
        if not m.group(3):
            _adv = re.match(r"(погромче|потише)\s+(.+)", query)
            if _adv:
                query = _adv[2].strip()
            elif query in ("погромче", "потише"):
                return None
        _guard_q = query
        if not m.group(3):
            _mods = {"новый", "новая", "новое", "старый", "старая", "старое", "мой", "моя", "мое", "мои",
                     "мне", "весь", "вся", "все", "этот", "эта", "это", "тот", "та", "те",
                     "самый", "самая", "самое", "самые", "мою", "моего", "моей", "меня",
                     "твой", "твоя", "твое", "свой", "своя", "свое"}
            _toks = _guard_q.split()
            _strip_n = 0
            while _toks and _toks[0].lower() in _mods and _strip_n < 2:
                _toks.pop(0)
                _strip_n += 1
            _guard_q = " ".join(_toks)
        if not m.group(3) and re.fullmatch(r"(помодоро|пылесос\w*|робот\w*|сценари\w*|напоминани\w*|уборк\w*|лоток|фильм\w*|сериал\w*|субтитр\w*)\b.*", _guard_q):
            return None
        if query.startswith("на паузу") and "таймер" in query:
            return None
        if query and (m.group(3) or not re.fullmatch(r"(свет|блютуз|bluetooth|телевизор|будильник|таймер|все таймеры)\b.*", _guard_q)):
            return "search", query
    return None
