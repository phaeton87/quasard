"""Read-only progress reports for confirmed household tasks. No polling or dispatch."""

from __future__ import annotations

import json
import re
import time
from datetime import datetime, timedelta
from itertools import groupby
from zoneinfo import ZoneInfo

from .intents import _number, _plural
from .taskboard import description, spoken_due, spoken_room, stamp


# Full utterances only. In particular, no substring matches inside dictation,
# guest plans, playback commands, negations or compound requests.
_QUESTIONS = {
    "list": re.compile(
        r"что (?:у тебя |у нас )?(?:сейчас )?в работе|"
        r"(?:какие|покажи|перечисли) (?:сейчас |есть |у нас )?(?:активные |общие )?(?:поручения|задания)"
        r"(?: (?:в работе|активны|выполняются))?|"
        r"(?:какой |покажи )?статус (?:общих |активных )?(?:поручений|заданий)|"
        r"что (?:у нас )?с (?:заданиями|поручениями)|"
        r"как продвигаются (?:поручения|задания)|что осталось из (?:поручений|заданий)"
    ),
    "guests": re.compile(r"что осталось (?:к приходу гостей|до прихода гостей|к гостям)"),
    "day": re.compile(r"(?:(?:какие|покажи|перечисли) )?(?:у нас )?(?:поручения|задания) (?:на )?(сегодня|завтра)"),
    "attention": re.compile(r"что (?:сейчас |из поручений )?требует внимания|какие (?:поручения|задания) требуют внимания"),
    "why": re.compile(
        r"почему (?:поручение|задание) (?:остановилось|ждет|не выполняется|не началось|на паузе|зависло)|"
        r"почему (?:остановилось|не выполняется|не началось|зависло) (?:поручение|задание)"
    ),
    "count": re.compile(r"сколько (?:еще )?(?:шагов осталось|осталось шагов)(?: в (?:поручении|задании))?"),
    "vacuum": re.compile(r"что (?:сейчас делает|делает сейчас|делает) (?:робот[- ])?пылесос(?: сейчас)?"),
}
_ERROR = {"failed", "unknown"}
_DONE = {"done", "cancelled"}
_ROBOT = {"vacuum", "vacuum_dock"}


def _query(text):
    phrase = " ".join(text.lower().replace("ё", "е").split()).rstrip(" .?!")
    phrase = re.sub(r"^(?:скажи|подскажи|пожалуйста),? ", "", phrase)
    phrase = re.sub(r"^покажи мне ", "покажи ", phrase)
    phrase = re.sub(r",? пожалуйста$", "", phrase)
    for query, pattern in _QUESTIONS.items():
        if match := pattern.fullmatch(phrase):
            return match[1] if query == "day" else query
    return None


def _tasks(store, home):
    # store.plans() also includes legacy, account-owned records. Select the
    # station's committed rows explicitly. Drafts and device responses stay out.
    rows = store.db.execute(
        """SELECT p.id AS pid, p.label, p.due, p.status AS state,
                  s.kind, s.params, s.status, m.detail, m.changed,
                  CASE s.result
                      WHEN 'Пылесос сообщил об ошибке. Проверь приложение Roborock.' THEN 'пылесос сообщил об ошибке'
                      WHEN 'Пылесос так и не начал уборку.' THEN 'начало уборки не подтверждено'
                      WHEN 'Уборка слишком долго стоит на паузе.' THEN 'затянулась пауза в уборке'
                  END AS failure
             FROM plans p JOIN plan_steps s ON s.plan_id=p.id
             LEFT JOIN task_marks m ON m.plan=p.id AND m.step=s.id
            WHERE p.device=? AND p.source='workspace'
              AND p.status IN ('planned','running','paused','failed')
            ORDER BY p.due,p.id,s.ord,s.id""",
        (home,),
    )
    for _, group in groupby(rows, key=lambda row: row["pid"]):
        steps = list(group)
        pending = [s for s in steps if s["status"] not in _DONE]
        if pending:
            yield steps, pending


def _name(step, spoken=False):
    kind = step["kind"]
    if spoken:
        # No long quoted reminders or titles in an unsolicited spoken summary.
        short = {"remind": "Напоминание", "notify": "Сообщение", "cinema": "Просмотр на телевизоре"}
        if kind in short:
            return short[kind]
    params = json.loads(step["params"])
    if kind == "vacuum":
        return spoken_room(params)
    if kind == "tv":
        return "Включить телевизор" if params.get("on") else "Выключить телевизор"
    return " ".join(description(dict(step)).split())


def _state(step):
    state, kind, mark = step["status"], step["kind"], step["detail"]
    # A restart can leave an old 'started' mark on an unknown step. Never
    # treat it as a current reading, or quote arbitrary diagnostic strings.
    if state == "unknown":
        if kind == "cinema":
            return "окончание просмотра не подтверждено"
        if mark == "Нет связи. Проверь, чем закончилась уборка":
            return "связь с пылесосом потеряна, результат неизвестен"
        if mark == "Нет подтверждения отправки. Проверь состояние робота перед повтором.":
            return "отправка команды пылесосу не подтверждена"
        return "результат неизвестен"
    if state == "failed":
        if mark == "Робот занят или недоступен. Запуск отложен":
            return "робот занят или недоступен"
        return step["failure"] or "ошибка выполнения"
    if state == "waiting":
        if kind == "vacuum":
            if mark == "Отправлено. Жду начала уборки":
                return "команда отправлена, жду подтверждения начала уборки"
            if mark == "Робот начал уборку":
                return "пылесос начал уборку, жду завершения"
        if kind == "cinema":
            if mark == "Воспроизведение на паузе":
                return "при последней проверке просмотр был на паузе"
            return "жду подтверждения окончания просмотра"
        return "жду подтверждения от устройства"
    if state == "done":
        if kind in ("tv", "lotok", "vacuum_dock"):
            return "команда принята"
        return {"remind": "напоминание создано", "notify": "передано на озвучку"}.get(kind, "готово")
    return {"running": "запускается", "pending": "в очереди", "cancelled": "пропущено"}.get(state, "нет данных")


def _remaining(n, spoken):
    value = _number(n) if spoken and n < 100 else str(n)
    return f"{_plural(n, 'Остался', 'Осталось', 'Осталось')} {value} {_plural(n, 'шаг', 'шага', 'шагов')}."


def _summary(steps, pending, query, tz, spoken):
    plan = steps[0]
    problem = next((s for s in pending if s["status"] in _ERROR), None)
    focus = problem or next((s for s in pending if s["status"] in ("running", "waiting")), pending[0])
    if query == "vacuum":
        focus = next(s for s in pending if _active_robot(s))
    paused = plan["state"] == "paused"
    status = {"paused": "Следующие шаги на паузе", "running": "В работе", "planned": "В очереди", "failed": "Требует внимания"}
    headline = status[plan["state"]]
    if problem and not paused:
        headline = "Требует внимания"
    remaining = _remaining(len(pending), spoken)
    if spoken:
        if query == "count":
            return remaining
        if plan["state"] == "planned" and plan["due"] and focus["status"] == "pending" and not problem:
            start = spoken_due(plan["due"], tz)
            return f"{_name(focus, True)}. Начало запланировано на {start}. {remaining}"
        detail = f"{_name(focus, True)} — {_state(focus)}."
        if focus["status"] in _ERROR:
            return f"{headline}. {detail} Проверь этот шаг в разделе «Поручения» перед повтором."
        if paused:
            return f"{headline}. {detail} {remaining}"
        return f"{detail} {remaining}"

    lines = [f"№{plan['pid']} · {plan['label']} — {headline.lower()}. {remaining}", f"Начало по плану · {stamp(plan['due'], tz)} ({tz})"]
    for i, step in enumerate(steps, 1):
        updated = ""
        if step["changed"] and step["status"] in ("waiting", "unknown", "failed"):
            updated = " · последняя отметка " + stamp(step["changed"], tz)
        lines.append(f"{i}. {_name(step)} — {_state(step)}{updated}")
        if step["status"] in _ERROR:
            how = f"В «Поручениях» выбери «Проверить шаг {i}»" if step["kind"] in ("vacuum", "cinema") else "Проверь устройство"
            lines.append(f"{how}. Подтверди завершение только после проверки результата.")
    if paused:
        lines.append("Чтобы запустить следующие шаги, выбери «Возобновить» в карточке поручения.")
    return "\n".join(lines)


def _active_robot(step):
    return step["kind"] in _ROBOT and step["status"] in ("running", "waiting", "failed", "unknown")


def report(assistant, device, text, *, spoken=False) -> str | None:
    """Answer from the scheduler's stored evidence, or defer to the ordinary router."""
    query = _query(text)
    # The existing voice handler also establishes focus for a follow-up
    # such as «коридор пропусти». Leave it in control of that conversation.
    if query is None or (spoken and query == "guests"):
        return None
    store = assistant.store
    home, shared = store.household(device)
    if not shared or not home or home == "unknown" or home.startswith("acc:"):
        return None if query == "vacuum" else "Не могу однозначно определить колонку для общих поручений."

    target = None
    if query in ("сегодня", "завтра"):
        zone = ZoneInfo(assistant.tz)
        target = datetime.fromtimestamp(time.time(), zone).date() + timedelta(days=int(query == "завтра"))
    selected = []
    for steps, pending in _tasks(store, home):
        plan = steps[0]
        if target and datetime.fromtimestamp(plan["due"], zone).date() != target:
            continue
        if query == "guests" and plan["label"] != "К приходу гостей":
            continue
        if query == "attention" and plan["state"] != "failed" and not any(s["status"] in _ERROR for s in pending):
            continue
        if query == "vacuum":
            # A future room or a reminder after a completed room is not a
            # report about what the robot is doing right now.
            if not any(_active_robot(s) for s in pending):
                continue
        selected.append((steps, pending))
    if not selected:
        if query == "vacuum":
            return None
        if query == "guests":
            return "Активных общих поручений к приходу гостей нет."
        if query == "attention":
            return "Среди активных поручений нет шагов, требующих проверки."
        if target:
            return f"Активных общих поручений на {query} нет."
        return "Активных общих поручений нет."
    if len(selected) > 1 and query in ("count", "why", "vacuum"):
        return "Подходят несколько поручений. Выбери нужное в разделе «Поручения»."
    if spoken and len(selected) > 1:
        n = len(selected)
        if n >= 100:
            return "Поручений много. Открой раздел «Поручения» для подробностей."
        count = _number(n)
        if n % 10 == 1 and n % 100 != 11:
            count = count.removesuffix("один") + "одно"
        summary = f"{count.capitalize()} {_plural(n, 'поручение', 'поручения', 'поручений')}."
        if n == 2 and query != "attention":
            return summary + " " + " ".join(f"{_name(pending[0], True)} — {_state(pending[0])}." for _, pending in selected)
        return summary + " Подробности в разделе «Поручения»."
    return "\n\n".join(_summary(steps, pending, query, assistant.tz, spoken) for steps, pending in selected)
