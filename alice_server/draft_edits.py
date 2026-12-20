"""Single-turn, side-effect-free edits of a taskboard preview, before confirmation."""

import re
import time
from copy import deepcopy
from datetime import datetime
from zoneinfo import ZoneInfo

from fastapi import HTTPException

from .assistant_time import MONTHS, normal
from .vacuum import ROOM_ALIASES


_ROOMS = {
    **ROOM_ALIASES,
    "коридора": "коридор",
    "коридору": "коридор",
    "коридором": "коридор",
    "кабинета": "кабинет",
    "кабинету": "кабинет",
    "кабинетом": "кабинет",
    "кухни": "кухня",
    "кухней": "кухня",
    "спальни": "спальня",
    "спальней": "спальня",
}
_ORDINALS = {
    form: n
    for n, variants in enumerate(
        (
            "первый первое первую",
            "второй второе вторую",
            "третий третье третью",
            "четвертый четвертое четвертую",
            "пятый пятое пятую",
            "шестой шестое шестую",
            "седьмой седьмое седьмую",
            "восьмой восьмое восьмую",
            "девятый девятое девятую",
            "десятый десятое десятую",
            "одиннадцатый одиннадцатое одиннадцатую",
            "двенадцатый двенадцатое двенадцатую",
        ),
        1,
    )
    for form in variants.split()
}
_REMINDERS = {"remind", "notify"}
_LISTS = {"shopping", "todo"}
_DRAFT = r"(?:задания|поручения|плана|черновика)"
_WEEKDAY = r"(?:понедельник|вторник|сред[ау]|четверг|пятниц[ау]|суббот[ау]|воскресенье)"
_DATE = rf"(?:сегодня|завтра|послезавтра|{_WEEKDAY}|\d{{1,2}} (?:{'|'.join(MONTHS)})(?: 20\d\d)?|\d{{1,2}}[./]\d{{1,2}}(?:[./]20\d\d)?)"
_EDIT = re.compile(
    rf"\b(?:замени|поменяй|переставь местами|вместо|оставь только|пропусти|исключи|из {_DRAFT}|"
    r"(?:убери|удали) (?:шаг|\S+ шаг|напоминание)|добавь (?:еще|в покупки|в список покупок|в дела|уборку|мытье|мойку)|"
    rf"(?:начни|перенеси|сдвинь) (?:задание|поручение|черновик|начало|срок|на|в|к|через|после|сейчас|{_DATE}|20\d\d-\d\d-\d\d)|"
    r"(?:назначь|измени) (?:начало|срок))\b"
)
_UNSAFE = re.compile(
    r"\b(?:да|давай|подтвер[дж]\w*|соглас\w*|одобри|одобряю|выполни|выполняй|запусти|запускай|приступай|отмени|"
    r"не|нет|если|или|либо|кроме|никогда|затем|потом|далее|когда|после этого|кажд\w*|ежедневно)\b"
)
_SHOP_ACTION = re.compile(
    r"\b(?:включи|выключи|отключи|почисти|очисти|помой|вымой|постирай|убери|уберись|пропылесось|поставь|"
    r"скажи|напомни|сообщи|останови|отправь|верни|заведи|купи|добавь|начни|перенеси|сдвинь|удали|"
    r"разблокируй|уничтожь|включить|выключить|остановить|удалить|запустить|"
    r"замени|поменяй|пропусти|оставь|исключи|открой|закрой|сделай|запиши|покажи|прочитай)\b"
)


def _reject(message):
    raise HTTPException(422, message)


def _room(text):
    return _ROOMS.get(re.sub(r"^(?:в|на) ", "", text))


def _position(steps, text):
    ref = re.sub(r"^(?:шаг|пункт)(?: номер)? | (?:шаг|пункт|действие)$", "", text)
    if match := re.fullmatch(r"(\d{1,2})(?:-?(?:й|е|ой|ый))?", ref):
        n = int(match[1])
    elif ref in ("последний", "последнее", "последнюю"):
        n = len(steps)
    else:
        n = _ORDINALS.get(ref)
    if n is not None:
        if 1 <= n <= len(steps):
            return n - 1
        _reject(f"В черновике нет шага с номером {n}")
    room = _room(text)
    kind = {"напоминание": "remind", "объявление": "notify", "лоток": "lotok"}.get(text)
    hits = [i for i, s in enumerate(steps) if s["kind"] == kind or (room and s["kind"] == "vacuum" and s["params"].get("room") == room)]
    if len(hits) != 1:
        _reject("Укажи номер шага. Подходит несколько действий." if hits else "Не нашла такой шаг в черновике. Назови номер.")
    return hits[0]


def _unused_room(steps, text):
    room = _room(text)
    if not room:
        _reject("Назови одну комнату, например «кухню»")
    if any(s["kind"] == "vacuum" and s["params"].get("room") in (room, "все") for s in steps):
        _reject("Эта комната уже есть в уборке")
    return room


def _add_room(steps, title):
    mode = None
    if match := re.fullmatch(r"(уборку|мытье|мойку) (.+)", title):
        mode = "vacuum" if match[1] == "уборку" else "mop"
        title = match[2]
    room = _unused_room(steps, title)
    indices = [i for i, s in enumerate(steps) if s["kind"] == "vacuum"]
    if mode is None:
        modes = {steps[i]["params"]["mode"] for i in indices}
        if len(modes) != 1:
            _reject("Уточни режим, например «добавь уборку кухни» или «добавь мытьё кухни»")
        mode = modes.pop()
    # Extend the cleaning sequence before its dependent reminder or return to dock.
    pos = indices[-1] + 1 if indices else len(steps)
    steps.insert(pos, {"kind": "vacuum", "params": {"room": room, "mode": mode}})


def _add_items(steps, target, titles):
    """Append only validated list data to the caller's working copy."""
    from .shopping import _parts

    kind = "todo" if target == "дела" else "shopping"
    parts = _parts(titles)
    if not parts or _UNSAFE.search(titles) or _SHOP_ACTION.search(titles) or not re.fullmatch(r"[\w ,%.'’-]+", titles):
        _reject("В списке укажи только названия. Другую команду скажи отдельно.")
    seen = {normal(s["params"]["text"]) for s in steps if s["kind"] == kind}
    for title in parts:
        if not 1 <= len(title) <= 160 or not re.search(r"\w", title) or re.search(r"^(?:и\b)|\bи$", title):
            _reject("Назови каждую позицию списка отдельно, до 160 символов")
        if title in seen:
            _reject("Такая позиция уже есть в черновике")
    steps.extend({"kind": kind, "params": {"text": title}} for title in parts)


def _remove(steps, pos, only):
    selected = steps[pos]
    if only:
        if selected["kind"] in _REMINDERS:
            _reject("Нельзя оставить напоминание без условия")
        steps[:] = [selected]
        return
    if len(steps) == 1:
        _reject("В черновике должен остаться хотя бы один шаг")
    # Shopping and todo entries are committed immediately. They cannot stand in
    # for the event that releases a reminder, even if they precede it in the UI.
    kind = selected["kind"]
    if kind not in _LISTS | _REMINDERS:
        for i in range(pos + 1, len(steps)):
            if steps[i]["kind"] in _REMINDERS and not any(s is not selected and s["kind"] == kind for s in steps[:i]):
                _reject("Сначала убери зависимое напоминание или замени шаг")
    steps.pop(pos)


def _edit_steps(steps, text):
    # One explicit replacement. Never drop the old room first: it may be
    # the only cleaning step gating a reminder, and its mode must survive.
    if m := re.fullmatch(
        rf"(?:(.+?) (?:убери|удали)|(?:убери|удали) (.+?)) из {_DRAFT},? (?:а )?вместо (?:него|нее) (.+)",
        text,
    ):
        text = f"замени {m[1] or m[2]} на {m[3]}"
    if m := re.fullmatch(r"(?:поменяй|переставь) местами (.+?) и (.+)", text):
        a, b = sorted((_position(steps, m[1]), _position(steps, m[2])))
        if any(s["kind"] in _REMINDERS for s in steps[a : b + 1]):
            _reject("Нельзя менять порядок через условие напоминания")
        steps[a], steps[b] = steps[b], steps[a]
    elif m := re.fullmatch(r"оставь только (.+)", text):
        _remove(steps, _position(steps, m[1]), True)
    elif m := re.fullmatch(
        rf"(?:(?:исключи|пропусти) (.+?)|(.+?) пропусти|(.+?) (?:убери|удали) из {_DRAFT}|"
        rf"(?:убери|удали) (?:из {_DRAFT} )?(.+?))(?: из {_DRAFT})?",
        text,
    ):
        ref = next(value for value in m.groups() if value)
        _remove(steps, _position(steps, ref), False)
    elif m := re.fullmatch(r"добавь (?:еще )?в (покупки|список покупок|дела):? (.+)", text):
        _add_items(steps, m[1], m[2])
    elif m := re.fullmatch(r"добавь (?:еще )?(.+)", text):
        _add_room(steps, m[1])
    elif m := re.fullmatch(r"(?:(.+?) (помой|вымой|пропылесось)|(помой|вымой|пропылесось) (.+?)) вместо (уборки|мытья|мойки)", text):
        step = steps[_position(steps, m[1] or m[4])]
        expected = "vacuum" if m[5] == "уборки" else "mop"
        if step["kind"] != "vacuum" or step["params"]["mode"] != expected:
            _reject("В этом шаге указан другой режим уборки")
        step["params"]["mode"] = "vacuum" if (m[2] or m[3]) == "пропылесось" else "mop"
    elif m := re.fullmatch(r"(?:замени|поменяй) (.+?) на (.+)|вместо (\S+),? (.+)", text):
        step = steps[_position(steps, (m[1] or m[3]).rstrip(","))]
        if step["kind"] != "vacuum":
            _reject("На комнату можно заменить только шаг уборки")
        step["params"]["room"] = _unused_room(steps, m[2] or m[4])
    else:
        _reject("Уточни одну правку, например «замени коридор на спальню»")


def _schedule(p, action, subject, phrase, tz):
    from .taskboard import due_at

    if _SHOP_ACTION.search(phrase):
        _reject("Укажи только время без других команд")
    phrase = phrase.removeprefix("на ")
    if re.fullmatch(r"\d{1,2}(?::\d{2})?", phrase):
        phrase = "в " + phrase
    if re.match(rf"^(?:{_WEEKDAY})\b", phrase):
        phrase = "в " + phrase
    if match := re.match(r"^(20\d\d)-(\d\d)-(\d\d)\b", phrase):
        phrase = f"{match[3]}.{match[2]}.{match[1]}" + phrase[match.end() :]
    if len(re.findall(rf"\b{_DATE}\b", phrase)) > 1:
        _reject("Назови только одну дату")
    phrase = re.sub(rf"^({_DATE}) (\d{{1,2}}:\d\d)$", r"\1 в \2", phrase)
    date_only = re.fullmatch(rf"(?:в )?{_DATE}", phrase)
    deadline = subject == "срок" or bool(re.search(r"\bк ", phrase))
    if deadline and (action == "начни" or subject == "начало" or "после " in phrase):
        _reject("Отдельно назови начало и срок")
    if date_only and not p["due"] and p["deadline"] and action != "начни" and subject != "начало":
        deadline = True
    key = "deadline" if deadline else "due"
    if date_only:
        if not p[key]:
            _reject("Уточни время, например «завтра в 18:00»")
        clock = datetime.fromtimestamp(p[key], ZoneInfo(tz)).strftime("%H:%M")
        phrase += " в " + clock
    if not phrase or (deadline and phrase == "сейчас"):
        _reject("Нужны дата и время")
    due = due_at(phrase, tz) or time.time()
    p[key] = due
    if p["deadline"] and p["due"] >= p["deadline"]:
        _reject("Начало должно быть раньше срока")
    if deadline and not p["due"]:
        p["timing"] = "deadline"
    elif not deadline and not date_only:
        p["timing"] = "after" if "после " in phrase else "start"


def _timing(p, tz):
    from .taskboard import stamp

    caption = (
        "Начало не задано"
        if p["deadline"] and not p["due"]
        else (("Не раньше " if p["timing"] == "after" else "Начало ") + stamp(p["due"], tz))
    )
    return caption + (" · срок " + stamp(p["deadline"], tz) if p["deadline"] else "")


def _edit_text(text):
    t = normal(text)
    t = re.sub(r"^(?:пожалуйста[, ]+|в (?:черновике|поручении|задании|плане)[, ]+)+", "", t)
    t = re.sub(r",? пожалуйста$", "", t)
    if re.match(r"^(?:пропусти|поменяй|замени|добавь еще) (?:трек|песню|серию|рекламу|громкость|канал|фильм|язык|голос)\b", t):
        return None
    if _EDIT.match(t) or (t.startswith("добавь ") and _room(t.removeprefix("добавь "))):
        return t
    # Room-first requests and combined commands must reach the same validator.
    if _EDIT.search(t) and (
        re.search(r"\b(?:убери|удали|помой|вымой|пропылесось|пропусти)\b", t) or _UNSAFE.match(t) or _SHOP_ACTION.match(t)
    ):
        return t
    return None


def is_edit(text):
    """Recognize a proposed edit, including ambiguous ones that need a 422."""
    return _edit_text(text) is not None


def revise(payload, text, tz):
    """Return a detached preview, None for unrelated speech, or 422 for unsafe edits."""
    from .taskboard import description

    t = _edit_text(text)
    if t is None:
        return None
    if len(t) > 1000 or _UNSAFE.search(t) or re.search(r"[;?!]\s*\S", text):
        _reject("Скажи одну правку без подтверждения, условий и других команд")
    result = deepcopy(payload)
    if m := re.fullmatch(r"(начни|перенеси|сдвинь|назначь|измени)(?: (задание|поручение|черновик|начало|срок))? (.+)", t):
        _schedule(result, m[1], m[2], m[3], tz)
        old, new = _timing(payload, tz), _timing(result, tz)
    else:
        _edit_steps(result["steps"], t)
        if len(result["steps"]) > 12:
            _reject("В поручении может быть не больше 12 шагов")
        old, new = (" / ".join(map(description, p["steps"])) for p in (payload, result))
    if old == new:
        _reject("В черновике уже так")
    result["difference"] = f"Было · {old}. Теперь · {new}"
    return result
