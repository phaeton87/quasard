"""Time slots for colloquial timers and media controls. Consume every word of an interval."""
from __future__ import annotations

import re
from dataclasses import dataclass

from .phrases import normal

_SMALL = r"(?:один|одна|одну|два|две|три|четыре|пять|шесть|семь|восемь|девять)"
_COUNT = (rf"(?:[1-9]\d{{0,4}}|{_SMALL}|десять|одиннадцать|двенадцать|тринадцать|четырнадцать|"
          rf"пятнадцать|шестнадцать|семнадцать|восемнадцать|девятнадцать|"
          rf"(?:двадцать|тридцать|сорок|пятьдесят|шестьдесят|семьдесят|восемьдесят|девяносто)(?: {_SMALL})?)")
_UNITS = (r"час(?:а|ов)?", r"минут[ыуа]?|мин", r"секунд[ыуа]?|сек")
_PART = re.compile(rf"({_COUNT}|пару|пара)( с половиной)? ?(" + "|".join(_UNITS) + r")\b")
_SIMPLE = {"полминуты": 30, "пол минуты": 30, "полчаса": 1800, "пол часа": 1800, "четверть часа": 900,
           "полторы минуты": 90, "полтора часа": 5400, "час с четвертью": 4500,
           "минуту с половиной": 90, "час с половиной": 5400}
_UNSAFE = re.compile(r'[«»"“””…]|\.{2,}|[-−–+]\s*\d|\d\s*[-−–:.,/]\s*\d')
_LEAD = re.compile(r"^(?:(?:а|ну|теперь|слушай|давай|пожалуйста|можешь|будь добра) )+")


def seconds(value: str) -> int | None:
    from .emby_commands import spoken_numbers
    if value in _SIMPLE:
        return _SIMPLE[value]
    if value in ("час", "минуту", "секунду"):
        value = "1 " + value
    total, previous = 0, 86400
    while part := _PART.match(value):
        amount, half, unit = part.groups()
        multiplier = 3600 if unit.startswith("час") else 60 if unit.startswith("мин") else 1
        if multiplier >= previous or (half and multiplier == 1):
            return None
        number = "2" if amount in ("пару", "пара") else spoken_numbers(amount)
        if not number.isdigit():
            return None
        total += int(number) * multiplier + (multiplier // 2 if half else 0)
        if part.end() == len(value):
            return total if 0 < total <= 86400 else None
        if half or value[part.end()] != " ":
            return None
        value = value[part.end()+1:].removeprefix("и ")
        previous = multiplier
    return None


_ADJECTIVE = {"одно": 1, "двух": 2, "трех": 3, "четырех": 4, "пяти": 5, "шести": 6,
              "семи": 7, "восьми": 8, "девяти": 9, "десяти": 10, "пятнадцати": 15,
              "двадцати": 20, "тридцати": 30, "сорока": 40, "сорокапяти": 45}
_SET = r"(?:(?:включи|поставь|поставить|запусти|заведи|установи)(?: мне)? )?"
_TIMER_LENGTH = re.compile(_SET + r"([1-9]\d{0,2}|[а-я]+) ?(минутный|секундный|часовой) таймер(?: для (.+))?")
_TIMER_LIKE = re.compile(_SET + r"(?:[0-9]+ ){0,3}[а-я]*(?:минутный|секундный|часовой) таймер\b")


def length_timer(text: str) -> bool:
    """An incomplete or cancelled timer must never turn into a title search."""
    if re.search(r'[«»"“”]', text):
        return False
    return bool(_TIMER_LIKE.match(_LEAD.sub("", normal(text))))


_SIGNAL = r"(?:маякни(?: мне)?|подай сигнал|дай (?:мне )?знать|пикни|сообщи мне)"


def timer_request(text: str) -> str | None:
    if len(text) > 160 or _UNSAFE.search(text):
        return None
    t = _LEAD.sub("", normal(text)).removesuffix(" пожалуйста")
    if re.fullmatch(r"сколько (?:еще |времени )?(?:осталось )?до (?:звонка|сигнала|конца) таймера|"
                    r"через сколько (?:прозвенит|сработает|закончится) таймер", t):
        return "сколько осталось на таймере"
    if "?" in text and not normal(text).startswith("можешь "):
        return None
    label = None
    t = re.sub(r"\bчасовой таймер\b", "одночасовой таймер", t)
    first, repair, revised = t.partition(" нет ")
    if adjective := _TIMER_LENGTH.fullmatch(first):
        number, unit, label = adjective.groups()
        count = int(number) if number.isdigit() else _ADJECTIVE.get(number)
        if not count:
            return None
        multiplier = {"минутный": 60, "секундный": 1, "часовой": 3600}[unit]
        delay = count * multiplier
        if repair:
            value = revised.removeprefix("лучше ").removeprefix("на ")
            if re.fullmatch(_COUNT, value):
                value += {60: " минут", 1: " секунд", 3600: " часов"}[multiplier]
            delay = seconds(value)
    elif signal := (re.fullmatch(_SIGNAL + r" через (.+)", t) or re.fullmatch(r"через (.+) " + _SIGNAL, t)):
        delay = seconds(signal[1])
    elif named := re.fullmatch(r"(?:засеки|отсчитай)(?: мне)? (.+)", t):
        before, sep, after = named[1].partition(" для ")
        if sep:
            delay, label = seconds(before.removeprefix("на ")), after
        elif before.startswith("для "):
            words = before.split()[1:]
            for length in range(1, min(4, len(words))):
                label = " ".join(words[:length])
                delay = seconds(" ".join(words[length:]).removeprefix("на "))
                if delay:
                    break
            else:
                return None
        else:
            return None
    else:
        return None
    if not delay or delay > 86400:
        return None
    if label:
        from .timer_controls import valid_label
        if (not valid_label(label) or any(re.fullmatch(_COUNT, word) for word in label.split())
                or re.search(r"\b(?:не|нет|отбой|через|пару|полторы?|если|завтра|сегодня|минут\w*|час\w*|секунд\w*)\b", label)):
            return None
    return f"поставь таймер{(' ' + label) if label else ''} на {delay} секунд"


@dataclass(frozen=True)
class Move:
    target: str
    seconds: int  # zero means restart


_MEDIA = {"трек": "music", "трека": "music", "песню": "music", "песни": "music", "музыку": "music",
          "фильм": "video", "фильма": "video", "видео": "video", "сериал": "video", "сериала": "video",
          "серию": "video", "серии": "video"}
_ITEM = re.compile(r"\b(?:(?:эту|этот|этой|этого|текущую|текущий) )?(" + "|".join(_MEDIA) + r")\b")
_DIRECTION = {"отмотай": -1, "верни": -1, "откати": -1,
              "промотай": 1, "пропусти": 1, "пролистай": 1}


def media_move(text: str) -> Move | None:
    if len(text) > 140 or "?" in text or _UNSAFE.search(text):
        return None
    t = _LEAD.sub("", normal(text)).removesuffix(" пожалуйста")
    screen = re.fullmatch(r"(.+) (?:на телевизоре|на тв|в эмби|в emby)", t)
    if screen:
        t = screen[1]
    item = _ITEM.search(t)
    target = _MEDIA[item[1]] if item else ""
    if screen:
        if target == "music":
            return None
        target = "video"
    if item:
        t = " ".join((t[:item.start()] + t[item.end():]).split())
    if target == "music" and re.fullmatch(r"(?:(?:включи|сыграй|поставь|начни|верни|давай) )?"
                                         r"(?:сначала|с начала|с самого начала|в начало)", t):
        return Move(target, 0)
    if repeat := re.fullmatch(r"(?:повтори|покажи еще раз|проиграй еще раз|повтори еще раз) "
                              r"последн(?:ие|их|юю|ий) (.+)", t):
        amount, sign = repeat[1], -1
    else:
        command = re.fullmatch(r"(перемотай|мотни|отмотай|верни|откати|промотай|пропусти|пролистай)"
                               r"(?: (вперед|назад))?(?: на)? (.+?)(?: (вперед|назад))?", t)
        if not command:
            return None
        verb, first, amount, last = command.groups()
        implied = _DIRECTION.get(verb)
        sign = {"вперед": 1, "назад": -1}.get(first or last, implied)
        if not sign or (first and last) or (implied and implied != sign):
            return None
    if duration := seconds(amount):
        return Move(target, sign * duration)
    return None
