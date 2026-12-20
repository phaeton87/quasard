"""Shared household drafts. Only the existing PlanEngine may send a device command."""

import hashlib
import json
import re
import secrets
import time
from datetime import datetime
from zoneinfo import ZoneInfo

from fastapi import HTTPException

from .assistant_time import normal, when
from .chat import bounded, conflict, number, rows
from .vacuum import ROOM_ALIASES, ROOM_LABELS


def schema(db):
    db.executescript("""
    CREATE TABLE IF NOT EXISTS task_drafts(
        id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, home TEXT NOT NULL,
        nonce TEXT UNIQUE, rev INTEGER DEFAULT 1, payload TEXT NOT NULL, expires REAL NOT NULL, plan INTEGER);
    CREATE TABLE IF NOT EXISTS task_templates(
        id INTEGER PRIMARY KEY AUTOINCREMENT, home TEXT NOT NULL, name TEXT NOT NULL, payload TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS task_marks(
        step INTEGER PRIMARY KEY, plan INTEGER NOT NULL, detail TEXT, changed REAL, binding TEXT);
    """)


def due_at(text, tz):
    from .assistant_plans import _rewrite_after_hour
    from .assistant_time import WEEKDAYS

    if not text or text == "сейчас":
        return 0
    if re.fullmatch(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d", text):
        try:
            ts = datetime.fromisoformat(text).replace(tzinfo=ZoneInfo(tz)).timestamp()
            if ts > time.time():
                return ts
        except ValueError:
            pass
        raise HTTPException(422, "Укажи дату в будущем")
    text = normal(text)
    # Explicit clock times and «утра» override the colloquial evening default
    # in _rewrite_after_hour. Keep its established «после восьми» = 20:00.
    text = re.sub(r"\bпосле (?=\d|[а-я]+ (?:часов? )?(?:утра|ночи)\b)", "в ", text)
    text = _rewrite_after_hour(re.sub(r"\bк ", "в ", text))
    text = re.sub(r"\b(?:в|после) двенадцати\b", "в 12", text)
    text = re.sub(r"\bв одиннадцати\b", "в 11", text)
    text = re.sub(r"\b(?:в|после) часа?\b", "в 1", text)
    dates = re.findall(r"\b(?:сегодня|завтра|послезавтра|" + "|".join(WEEKDAYS) + r")\b", text)
    due, recurrence, rest = when(text, tz=tz)
    if (
        not due
        or recurrence
        or due <= time.time()
        or rest not in ("", "час", "часа", "часов")
        or len(dates) > 1
        or re.search(r"\b(?:1[3-9]|2[0-3])(?::\d\d)? (?:часов )?утра\b", text)
    ):
        raise HTTPException(422, "Уточни начало, например «завтра в 17:30»")
    return due


_CLEAN_VERB = r"(?:убери(?:сь)?|прибери|помой|вымой|пропылесось|пропылесоси)"
_CLEAN_INFINITIVE = r"(?:убрать|помыть|вымыть|пропылесосить)"
_DRAFT_VERB = (
    rf"(?:{_CLEAN_VERB}|включи|выключи|поставь|почисти|очисти|напомни|добавь|запиши|купи|"
    r"верни|отправь|скажи|сообщи|объяви|останови|запусти)\b"
)
_DRAFT_ACTION = rf"(?:{_DRAFT_VERB}|{_CLEAN_INFINITIVE}|напомнить|добавить|купить|после (?:серии|фильма|просмотра))\b"
_CLEAN_END = r"\b(?:после уборки|по окончании уборки|(?:когда|как) (?:(?:он|пылесос|ты) )?закончи(?:шь|т)|когда уборка закончится)\b"
_MOVIE_END = r"\b(?:после (?:серии|фильма|просмотра)|когда (?:она |он )?(?:закончится|досмотрю))\b"


def _preview_reminder(body):
    from .assistant_time import interval_from

    # The generic device parser looks for commands anywhere in a phrase.
    # Reminder text is data, even when it contains «убрать лоток».
    if not body or len(body) > 500 or re.search(rf"\b{_DRAFT_VERB}", body):
        raise HTTPException(422, "Укажи один текст напоминания до 500 символов без других команд")
    delay, rest = interval_from(body)
    if delay:
        body = normal(rest)
    if not body or body.startswith("через "):
        raise HTTPException(422, "Уточни текст и задержку напоминания")
    return {"kind": "remind", "params": {"text": body, "delay": delay or 0}}


def _preview_cinema(content, reminder):
    before, _, after = re.split(f"({_MOVIE_END})", content, maxsplit=1)
    before = re.sub(r"\b(?:а|и)$", "", before.strip(" ,.—-")).strip(" ,.—-")
    after = after.strip(" ,.—-")
    if after not in ("выключи телевизор", "выключи тв", "") or not (after or reminder):
        raise HTTPException(422, "Уточни, что сделать после просмотра")
    title = ""
    if before:
        m = re.fullmatch(r"включи (?:(?:следующую )?(?:непросмотренную )?серию(?: сериала)?|сериал)(?: (.+))?", before)
        if not m or (m[1] and ("," in m[1] or re.search(rf"\b{_DRAFT_ACTION}", m[1]))):
            raise HTTPException(422, "Уточни сериал или текущий просмотр")
        title = m[1] or ""
    return {"kind": "cinema", "params": {"title": title, "start": bool(before), "off": bool(after)}}


def _preview_parts(content):
    # A comma or «и» may join rooms, items or whole commands. Keep a dictated
    # task such as «добавь в дела купить корм и убрать лоток» in the list.
    for segment in re.split(r"\b(?:и |а )?(?:затем|потом|далее|после этого)\b", content):
        segment = segment.strip(" ,.—-")
        while True:
            boundary = re.search(rf"(?:[,.] *(?:и |а )?| (?:и|а) )(?={_DRAFT_ACTION})", segment)
            if not boundary or re.match(r"(?:добавь|добавить|запиши|купи(?:ть)?|скажи|сообщи|объяви)\b", segment):
                yield segment
                break
            yield segment[: boundary.start()]
            segment = segment[boundary.end() :]


def _preview_actions(content):
    from .assistant_plans import parse_clause
    from .draft_edits import _add_items

    steps = []
    mode = None
    for part in _preview_parts(content):
        part = re.sub(r"^(?:(?:и|а|сначала|сперва|пожалуйста) )+", "", part.strip(" ,.—-"))
        if not part:
            raise HTTPException(422, "Назови следующий шаг")
        if m := re.fullmatch(r"(?:(?:добавь|добавить|запиши) в (покупки|дела|список покупок|список дел)|купи(?:ть)?):? (.+)", part):
            if m[1] in ("дела", "список дел"):
                if re.search(rf"\b(?:{_DRAFT_VERB}|разблокируй|открой|уничтожь|удали|закрой)\b", m[2]):
                    raise HTTPException(422, "Уточни список дел без дополнительных команд")
                for title in re.split(r", *(?:и )?| и ", m[2]):
                    steps.append({"kind": "todo", "params": {"text": bounded(title)}})
            else:
                _add_items(steps, "покупки", m[2])
            mode = None
            continue
        # parse_clause also handles free-form speech and can match a substring.
        # Only allow whole device commands in a reviewable, executable draft.
        if re.fullmatch(
            r"(?:(?:убери|убрать|почисти|очисти) лоток|запусти (?:чистку|очистку) лотка|лоток|пылесос на базу|"
            r"(?:отправь|верни|поставь) (?:робота? )?пылесос (?:на )?(?:базу|зарядку|домой)|"
            r"(?:включи|выключи|останови) телевизор|(?:останови|выключи) музыку|поставь (?:музыку )?на паузу)",
            part,
        ):
            step = parse_clause(part.replace("убрать лоток", "убери лоток"))
            if step and step["kind"] in ("lotok", "tv", "music_pause", "vacuum_dock"):
                steps.append(step)
                mode = None
                continue
        if m := re.fullmatch(r"(?:скажи|сообщи|объяви) (.+)", part):
            if re.search(rf"\b{_DRAFT_VERB}", m[1]):
                raise HTTPException(422, "Уточни текст объявления")
            steps.append({"kind": "notify", "params": {"text": m[1]}})
            mode = None
            continue
        if m := re.fullmatch(r"отправь (?:робота )?пылесос (?:(мыть|пылесосить) )?(.+)", part):
            mode = "mop" if m[1] == "мыть" else "vacuum"
            part = m[2]
        elif m := re.fullmatch(rf"({_CLEAN_VERB}|{_CLEAN_INFINITIVE}) (?:(?:сначала|сперва) )?(.+)", part):
            mode = "mop" if m[1] in ("помой", "вымой", "помыть", "вымыть") else "vacuum"
            part = m[2]
        for room in re.split(r", *(?:и )?| и ", part):
            room = re.sub(r"^(?:в|на) ", "", room.strip())
            if not mode or room not in ROOM_ALIASES:
                raise HTTPException(422, "Уточни шаг «" + part[:90] + "»")
            steps.append({"kind": "vacuum", "params": {"room": ROOM_ALIASES[room], "mode": mode}})
    return steps


def preview(text, tz):
    t = normal(text.replace(";", ","))
    if re.search(
        r"\b(?:не|нет|отмена|отмени|отбой|кроме|либо|или|если|никогда|каждый|каждую|ежедневно|"
        r"вместо|передумал[аи]?|нельзя|точнее|лучше|возможно|параллельно|одновременно)\b",
        t,
    ):
        raise HTTPException(422, "Выпиши только нужные действия, без отрицаний и условий")
    action = re.search(rf"\b{_DRAFT_ACTION}", t)
    if not action:
        raise HTTPException(422, "Назови действие, например «Убери кухню, потом спальню»")
    head, content = t[: action.start()], t[action.start() :]
    guests = bool(re.search(r"\bгост(?:и|ей|ям)\b", head))
    head = re.sub(r"\b(?:нужно|надо|сначала|сперва|пожалуйста|придут гости|гости придут)\b", " ", head)
    head = re.sub(r"^на (?=завтра\b|послезавтра\b|сегодня\b)", "", normal(head))
    due = deadline = 0
    timing = "start"
    if re.search(r"\bк ", head):
        deadline = due_at(head, tz)
        timing = "deadline"
    elif head:
        timing = "after" if "после " in head else "start"
        due = due_at(head, tz)

    reminder = re.search(r"\bнапомни(?:ть)?(?: мне)?\b", content)
    final = None
    if reminder:
        final = _preview_reminder(content[reminder.end() :].strip(" ,.—-"))
        content = content[: reminder.start()].strip(" ,.—-")
        content = re.sub(r"\b(?:и |а )?(?:затем|потом|далее|после этого|и|а)$", "", content).strip(" ,.—-")

    movie = bool(re.search(_MOVIE_END, content))
    if movie:
        steps = [_preview_cinema(content, final)]
    else:
        finished = re.search(_CLEAN_END, content)
        if finished:
            before = re.sub(r"\b(?:и|а)$", "", content[: finished.start()].strip(" ,.—-")).strip(" ,.—-")
            after = content[finished.end() :].strip(" ,.—-")
            steps = _preview_actions(before)
            if not any(s["kind"] == "vacuum" for s in steps):
                raise HTTPException(422, "Сначала укажи комнаты для уборки")
            if after:
                following = _preview_actions(after)
                if any(s["kind"] in ("shopping", "todo") for s in following):
                    raise HTTPException(422, "Покупки и дела добавляются сразу при подтверждении")
                steps.extend(following)
            elif not final:
                raise HTTPException(422, "Уточни действие после уборки")
        else:
            steps = _preview_actions(content) if content else []
    if final:
        steps.append(final)
    if not steps or len(steps) > 12:
        raise HTTPException(422, "В поручении должно быть от 1 до 12 шагов")
    label = "К приходу гостей" if guests else "Вечер кино" if movie else "Поручение"
    return {"label": label, "due": due, "deadline": deadline, "timing": timing, "steps": steps}


def spoken_room(params):
    room = ROOM_LABELS.get(params.get("room") or "все", "").partition(" ")[2]
    if not room:
        return "Уборка"
    return ("Помыть " if params.get("mode") == "mop" else "Пропылесосить ") + room


def spoken_step(step):
    from .assistant_time import say_duration

    params = step["params"]
    if step["kind"] == "vacuum":
        return spoken_room(params)
    if step["kind"] == "remind" and params.get("delay"):
        return "Напомнить через " + say_duration(params["delay"], accusative=True) + " " + params["text"]
    return description(step).replace(" · ", " ")


def spoken_due(ts, tz):
    from .assistant_time import say_due

    zone = ZoneInfo(tz)
    days = (datetime.fromtimestamp(ts, zone).date() - datetime.fromtimestamp(time.time(), zone).date()).days
    day, _, clock = say_due(ts, tz).partition(", ")
    if 0 <= days <= 2:
        day = ("сегодня", "завтра", "послезавтра")[days]
    clock = clock.replace("в ноль часов ноль минут", "в полночь").removesuffix(" ноль минут")
    return day + " " + clock


def description(s):
    from .assistant_plans import PlanEngine

    p = s["params"] if isinstance(s["params"], dict) else json.loads(s["params"])
    kind = s["kind"]
    if kind == "cinema":
        return (
            ("Запустить следующую серию " if p["start"] else "Дождаться конца просмотра ")
            + (p["title"] or "на текущем ТВ")
            + (" · выключить ТВ после подтверждения" if p["off"] else "")
        )
    if kind == "vacuum":
        return ("Помыть" if p["mode"] == "mop" else "Пропылесосить") + " · " + (p.get("room") or "весь дом")
    if kind == "remind":
        delay = p.get("delay") or 0
        return "Напомнить" + (f" через {delay:g} с" if delay else "") + " · " + p.get("text", "")
    if kind in ("shopping", "todo", "notify"):
        return {"shopping": "В покупки", "todo": "В дела", "notify": "Сказать"}[kind] + " · " + p["text"]
    return PlanEngine.describe_step(dict(s, status="pending"))


def version(plan, steps):
    return hashlib.sha256(json.dumps([plan, steps], sort_keys=True).encode()).hexdigest()[:24]


def action(label, op, step=0, field="", confirm=False):
    return dict(label=label, action=op, step=step, field=field, confirm=confirm)


def changed(steps, data):
    pos = number(data.get("step"))
    if pos >= len(steps):
        conflict()
    if data["action"] == "only":
        if steps[pos]["kind"] in ("remind", "notify"):
            conflict()
        steps[:] = [steps[pos]]
    elif data["action"] == "drop":
        steps.pop(pos)
        if not steps:
            raise HTTPException(422, "В плане должен остаться хотя бы один шаг")
    else:
        room = ROOM_ALIASES.get(normal(bounded(data.get("value"))))
        if not room or steps[pos]["kind"] != "vacuum":
            raise HTTPException(422, "Назови комнату")
        steps[pos]["params"]["room"] = room


def stamp(ts, tz):
    return datetime.fromtimestamp(ts, ZoneInfo(tz)).strftime("%d.%m.%Y %H:%M") if ts else "сейчас"


class Board:
    def __init__(self, assistant):
        self.a = assistant
        self.store = assistant.store
        self.db = self.store.db
        self.tz = assistant.tz

    def draft(self, owner, home, payload, previous=None, *, undo=False):
        if previous is not None and not undo:
            prior = json.loads(previous["payload"])
            history = prior.pop("_history", [])
            prior.pop("difference", None)
            payload = dict(payload, _history=history[-4:] + [prior])
        if payload["deadline"] and payload["due"] and payload["due"] >= payload["deadline"]:
            raise HTTPException(422, "Начало должно быть раньше срока")
        with self.db:
            nonce = secrets.token_urlsafe(20)
            values = (nonce, json.dumps(payload, ensure_ascii=False), time.time() + 1800)
            if previous is not None:
                tid = previous["id"]
                saved = self.db.execute(
                    """UPDATE task_drafts SET nonce=?,payload=?,expires=?,rev=rev+1
                       WHERE id=? AND owner=? AND home=? AND nonce=? AND expires>? AND plan IS NULL""",
                    (*values, tid, owner, home, previous["nonce"], time.time()),
                )
                if not saved.rowcount:
                    conflict()
            else:
                tid = self.db.execute(
                    "INSERT INTO task_drafts(owner,home,nonce,payload,expires) VALUES (?,?,?,?,?)", (owner, home, *values)
                ).lastrowid
        return self.view_draft(self.db.execute("SELECT * FROM task_drafts WHERE id=?", (tid,)).fetchone())

    def current_draft(self, owner, draft_id):
        home, _ = self.store.household(owner)
        row = self.db.execute(
            "SELECT * FROM task_drafts WHERE id=? AND owner=? AND home=? AND expires>? AND plan IS NULL",
            (draft_id, owner, home, time.time()),
        ).fetchone()
        if not row:
            raise HTTPException(409, "Черновик больше недоступен. Проверь список поручений.")
        return self.view_draft(row)

    def view_draft(self, row):
        p = json.loads(row["payload"])
        actions = []
        lines = []
        for i, s in enumerate(p["steps"]):
            name = description(s)
            lines.append(f"{i + 1}. {name}")
            if s["kind"] == "vacuum":
                actions.append(action(f"Заменить · {s['params']['room']}", "replace", i, "Новая комната"))
            if len(p["steps"]) > 1:
                actions.append(action(f"Убрать шаг {i + 1}", "drop", i))
        caption = ("Не раньше " if p["timing"] == "after" else "Начало · ") + stamp(p["due"], self.tz)
        if p["deadline"]:
            caption = "К " + stamp(p["deadline"], self.tz) + " · длительность неизвестна. " + ("Когда начать?" if not p["due"] else caption)
        if p.get("difference"):
            caption += " · " + p["difference"]
        if any(s["kind"] == "cinema" for s in p["steps"]):
            caption += " · Emby может не отличить остановку от конца. Тогда потребуется подтверждение."
        actions.insert(0, action("Изменить фразой", "revise", field="Например, замени коридор на спальню"))
        if p.get("_history"):
            actions.insert(1, action("Отменить последнюю правку", "undo"))
        actions.append(action("Назначить начало", "schedule", field="Когда начать, например завтра в 18:30"))
        if p["due"] or not p["deadline"]:
            actions.insert(0, action("Подтвердить и передать дому", "confirm", confirm=True))
        actions.append(action("Удалить черновик", "discard", confirm=True))
        return dict(
            kind="draft",
            id=row["id"],
            rev=row["nonce"],
            label=p["label"],
            status="Черновик · 30 минут",
            summary=caption + " · " + self.tz,
            lines=lines,
            actions=actions,
        )

    def commit(self, row, home):
        p = json.loads(row["payload"])
        now = time.time()
        if p["deadline"] and (not p["due"] or now >= p["deadline"]):
            raise HTTPException(422, "Назначь начало до срока")
        if p["due"] and p["due"] < now - 60:
            raise HTTPException(422, "Время начала уже прошло")
        with self.db:
            pid = self.db.execute(
                """INSERT INTO plans(device,label,due,created,updated,source)
                    VALUES(?,?,?,?,?,'workspace')""",
                (home, p["label"], p["due"] or now, now, now),
            ).lastrowid
            previous = None
            for idx, s in enumerate(p["steps"]):
                deps = [previous] if previous else []
                if s["kind"] in ("shopping", "todo"):
                    deps = []
                sid = self.db.execute(
                    """INSERT INTO plan_steps(plan_id,ord,kind,params,wait_after,deps)
                        VALUES(?,?,?,?,?,?)""",
                    (pid, idx, s["kind"], json.dumps(s["params"]), int(s["kind"] == "vacuum"), json.dumps(deps)),
                ).lastrowid
                if s["kind"] in ("shopping", "todo"):
                    self.db.execute(
                        "INSERT INTO items(device,kind,title,created) VALUES(?,?,?,?)", (home, s["kind"], s["params"]["text"], now)
                    )
                    self.db.execute("UPDATE plan_steps SET status='done',finished=?,result='Добавлено' WHERE id=?", (now, sid))
                else:
                    previous = sid
            committed = self.db.execute(
                """UPDATE task_drafts SET plan=?,payload='{}'
                   WHERE id=? AND owner=? AND home=? AND nonce=? AND plan IS NULL AND expires>?""",
                (pid, row["id"], row["owner"], home, row["nonce"], time.time()),
            )
            if not committed.rowcount:
                # Another writer consumed or replaced the revision after our read.
                # Roll back the new plan, its steps and immediate list changes together.
                conflict()
        return pid

    def card(self, p):
        steps = self.store.steps(p["id"])
        status = {
            "planned": "В очереди",
            "running": "В работе",
            "paused": "На паузе",
            "failed": "Требует внимания",
            "done": "Готово",
            "cancelled": "Отменено",
        }
        state = {
            "pending": "ожидает",
            "waiting": "проверяю",
            "running": "отправляю",
            "done": "готово",
            "cancelled": "пропущено",
            "unknown": "нужно проверить",
            "failed": "ошибка",
        }
        actions, lines = [], []
        active = p["status"] not in ("done", "cancelled")
        marks = {r["step"]: r for r in rows(self.db, "SELECT * FROM task_marks WHERE plan=?", p["id"])}
        for index, s in enumerate(steps, 1):
            sid = s["id"]
            mark = marks.get(sid) or {}
            message = state.get(s["status"], s["status"])
            if s["status"] == "done" and s["kind"] in ("lotok", "tv", "vacuum_dock"):
                message = "команда принята"
            if s["status"] in ("failed", "unknown", "waiting") and mark.get("detail"):
                message += " · " + mark["detail"] + " · " + stamp(mark["changed"], self.tz)
            elif s["status"] in ("failed", "unknown"):
                message += " · проверь устройство перед повтором"
            lines.append(f"{index}. {description(s)} — {message}")
            if active and s["status"] == "pending":
                if s["kind"] == "vacuum":
                    actions.append(action(f"Заменить комнату · шаг {index}", "room", sid, "Новая комната", True))
                actions.append(action(f"Пропустить шаг {index}", "skip", sid, confirm=True))
            if active and s["status"] in ("failed", "unknown"):
                if s["kind"] in ("vacuum", "cinema"):
                    actions.append(action(f"Проверить шаг {index}", "inspect", sid))
                actions.append(action(f"Подтвердить завершение шага {index}", "resolve", sid, confirm=True))
                if s["kind"] == "cinema" and json.loads(s["params"]).get("off"):
                    if mark.get("binding"):
                        actions.append(action("Серия закончилась, выключить ТВ сейчас", "power", sid, confirm=True))
                else:
                    actions.append(action(f"Повторить шаг {index}", "retry", sid, confirm=True))
        if p["source"] != "workspace":
            actions = []
            active = False
        if active:
            if p["status"] == "planned":
                actions.append(action("Перенести начало", "move", field="Новые дата и время", confirm=True))
            if p["status"] in ("planned", "running", "paused"):
                actions.append(
                    action(
                        "Возобновить" if p["status"] == "paused" else "Пауза следующих шагов",
                        "unpause" if p["status"] == "paused" else "pause",
                    )
                )
            actions.append(action("Отменить оставшиеся шаги", "cancel", confirm=True))
        if p["source"] == "workspace":
            actions.append(action("Сохранить как шаблон", "template", field="Название общего шаблона", confirm=True))
        return dict(
            kind="plan",
            id=p["id"],
            rev=version(p, steps),
            label=p["label"],
            status=status[p["status"]],
            summary=stamp(p["due"], self.tz) + " · " + self.tz,
            lines=lines,
            actions=actions,
        )

    async def api(self, owner, data):
        home, shared = self.store.household(owner)
        op = data.get("action", "list")
        ident = number(data.get("id", 0))
        now = time.time()
        with self.db:
            self.db.execute("DELETE FROM task_drafts WHERE expires<?", (now,))
        if op == "preview":
            return {"ok": True, "card": self.draft(owner, home, preview(bounded(data.get("text"), 1000), self.tz))}
        if op == "list":
            cards = [
                self.view_draft(r)
                for r in rows(
                    self.db,
                    """SELECT * FROM task_drafts
                     WHERE owner=? AND home=? AND plan IS NULL ORDER BY id DESC""",
                    owner,
                    home,
                )
            ]
            plans = self.store.plans(owner, ("planned", "running", "failed", "paused", "done", "cancelled"))
            cards += [self.card(p) for p in reversed(plans) if p["status"] not in ("done", "cancelled")]
            cards += [self.card(p) for p in reversed(plans) if p["source"] == "workspace" and p["status"] in ("done", "cancelled")][:10]
            templates = rows(self.db, "SELECT id,name FROM task_templates WHERE home=? ORDER BY id DESC", home)
            return {"ok": True, "cards": cards, "templates": templates}
        if op in ("use", "delete_template"):
            template = self.db.execute("SELECT * FROM task_templates WHERE id=? AND home=?", (ident, home)).fetchone()
            if not template:
                raise HTTPException(404, "Шаблон не найден")
            if op == "delete_template":
                with self.db:
                    self.db.execute("DELETE FROM task_templates WHERE id=? AND home=?", (ident, home))
                return {"ok": True}
            steps = json.loads(template["payload"])
            if data.get("skip_shopping") is True:
                steps = [s for s in steps if s["kind"] != "shopping"]
            if not steps:
                raise HTTPException(422, "В шаблоне не осталось действий")
            return {
                "ok": True,
                "card": self.draft(owner, home, dict(label=template["name"], steps=steps, due=0, deadline=0, timing="start")),
            }
        if data.get("kind") == "draft":
            row = self.db.execute("SELECT * FROM task_drafts WHERE id=? AND owner=? AND home=?", (ident, owner, home)).fetchone()
            if not row or data.get("rev") != row["nonce"]:
                conflict()
            if row["plan"]:
                if op == "confirm":
                    return {"ok": True, "plan": row["plan"]}
                conflict()
            payload = json.loads(row["payload"])
            if op == "confirm":
                if not shared:
                    raise HTTPException(409, "Нет однозначной привязки к станции")
                return {"ok": True, "plan": self.commit(row, home)}
            if op == "discard":
                with self.db:
                    removed = self.db.execute(
                        "DELETE FROM task_drafts WHERE id=? AND owner=? AND home=? AND nonce=? AND plan IS NULL",
                        (ident, owner, home, row["nonce"]),
                    )
                    if not removed.rowcount:
                        conflict()
                return {"ok": True}
            if op == "undo":
                history = payload.get("_history")
                if not history:
                    raise HTTPException(422, "Нет предыдущей правки")
                payload = dict(history[-1], _history=history[:-1], difference="Последняя правка отменена")
                return {"ok": True, "card": self.draft(owner, home, payload, row, undo=True)}
            if op == "revise":
                from .draft_edits import revise

                payload = revise(payload, bounded(data.get("value"), 500), self.tz)
                if not payload:
                    raise HTTPException(422, "Уточни правку, например «замени коридор на спальню»")
            elif op == "schedule":
                start = due_at(bounded(data.get("value")), self.tz) or now
                payload["difference"] = "Начало изменено с " + stamp(payload["due"], self.tz) if payload["due"] else "Начало назначено"
                payload["due"] = start
                payload["timing"] = "start"
            elif op in ("drop", "replace", "only"):
                old = [description(s) for s in payload["steps"]]
                changed(payload["steps"], data)
                if (
                    any(s["kind"] in ("vacuum", "cinema") for s in json.loads(row["payload"])["steps"])
                    and not any(s["kind"] in ("vacuum", "cinema") for s in payload["steps"])
                    and any(s["kind"] in ("remind", "notify") for s in payload["steps"])
                ):
                    raise HTTPException(422, "Сначала удали зависимое напоминание")
                new = [description(s) for s in payload["steps"]]
                payload["difference"] = "Было · " + " / ".join(old) + ". Теперь · " + " / ".join(new)
            else:
                raise HTTPException(422, "Неизвестное действие")
            return {"ok": True, "card": self.draft(owner, home, payload, row)}
        p = self.store.plan(ident, owner)
        if not p or not shared:
            raise HTTPException(404, "Поручение недоступно")
        steps = self.store.steps(ident)
        card = self.card(p)
        sid = number(data.get("step", 0))
        if data.get("rev") != card["rev"] or not any(a["step"] == sid and a["action"] == op for a in card["actions"]):
            conflict()
        step = next((s for s in steps if s["id"] == sid), None)
        if op == "template":
            clean = [dict(kind=s["kind"], params=json.loads(s["params"])) for s in steps if s["status"] != "cancelled"]
            if not clean:
                conflict()
            with self.db:
                self.db.execute(
                    "INSERT INTO task_templates(home,name,payload) VALUES(?,?,?)", (home, bounded(data.get("value")), json.dumps(clean))
                )
        elif op == "move":
            self.store.update_plan(ident, owner, due=due_at(bounded(data.get("value")), self.tz) or now)
        elif op in ("pause", "unpause"):
            self.store.update_plan(ident, owner, status="paused" if op == "pause" else "planned" if p["due"] > now else "running")
        elif op == "room":
            values = [{"kind": step["kind"], "params": json.loads(step["params"])}]
            changed(values, dict(data, step=0))
            self.store.update_step(sid, params=values[0]["params"])
        elif op in ("cancel", "skip"):
            if op == "cancel":
                cancel(self.store, p)
            else:
                skip(self.store, p, step)
        elif op == "inspect":
            if step["kind"] == "vacuum":
                result = "Сейчас · " + await self.a.plans._vacuum_state()
            else:
                try:
                    session = await self.a.svc.emby.session()
                    result = "Идёт просмотр" if session.get("NowPlayingItem") else "Нет воспроизведения"
                except Exception:
                    result = "Нет связи с телевизором"
            if self.store.step(sid)["status"] == step["status"]:
                mark(self.store, step, result + ". Подтверди результат вручную")
        elif op == "power":
            # Only after explicit confirmation. Do not race a second press or switch off a new session.
            old = self.db.execute("SELECT binding FROM task_marks WHERE step=?", (sid,)).fetchone()
            if not old or not old[0]:
                raise HTTPException(409, "Привязка к сеансу потеряна. Проверь телевизор отдельно.")
            binding = json.loads(old[0])
            try:
                session = await self.a.svc.emby.session()
            except Exception:
                raise HTTPException(409, "Не удалось проверить сеанс телевизора")
            # Never queue an off command behind an in-flight play. The next
            # owner of the Emby command lock could already be starting a film.
            lock = getattr(self.a.svc.emby, "_command_lock", None)
            if (
                (lock is not None and lock.locked())
                or self.store.household(owner) != (home, True)
                or session.get("NowPlayingItem")
                or binding[:3] != session_key(session)[:3]
                or version(self.store.plan(ident, owner), self.store.steps(ident)) != card["rev"]
            ):
                conflict()
            with self.db:
                self.db.execute("UPDATE task_marks SET binding=NULL WHERE step=?", (sid,))
            self.store.update_step(sid, status="running", started=now, attempts=step["attempts"] + 1)
            from .emby_commands import Command

            try:
                result = await self.a.svc.emby.execute(Command("off"), home)
                if not result.startswith("Выключаю"):
                    raise ValueError()
            except Exception:
                self.store.update_step(sid, status="unknown")
                raise HTTPException(409, "Проверь питание телевизора")
            self.resolve(p, step, False)
        elif op in ("resolve", "retry"):
            self.resolve(p, step, op == "retry")
        return {"ok": True}

    def resolve(self, plan, step, retry):
        with self.db:
            self.db.execute(
                "UPDATE plan_steps SET status=?,finished=?,result=? WHERE id=?",
                ("pending" if retry else "done", None if retry else time.time(), None if retry else "Подтверждено вручную", step["id"]),
            )
            self.db.execute("DELETE FROM task_marks WHERE step=?", (step["id"],))
            self.db.execute(
                """UPDATE plans SET status='running',updated=? WHERE id=? AND status='failed'
                        AND NOT EXISTS (SELECT 1 FROM plan_steps WHERE plan_id=? AND status IN ('failed','unknown'))""",
                (time.time(), plan["id"], plan["id"]),
            )


def deliver(store, step, device, now):
    """Claim and enqueue the dependent reminder atomically, even across a reboot."""
    params = json.loads(step["params"])
    text = params["text"]
    with store.db:
        claimed = store.db.execute(
            """UPDATE plan_steps SET status='done',started=?,finished=?,attempts=attempts+1
                 WHERE id=? AND status='pending' AND plan_id IN
                 (SELECT id FROM plans WHERE status='running' AND device=?)""",
            (now, now, step["id"], device),
        )
        if not claimed.rowcount:
            return
        if step["kind"] == "remind":
            store.db.execute(
                """INSERT INTO jobs(device,kind,label,due,created) VALUES(?,'reminder',?,?,?)""",
                (device, text[:500], now + float(params.get("delay", 0)), now),
            )
        else:
            store.db.execute(
                "INSERT INTO outbox(token,device,text,created,next_try) VALUES(?,?,?,?,?)",
                (secrets.token_urlsafe(24), device, text, now, now),
            )


def mark(store, step, detail, binding=None):
    with store.db:
        store.db.execute(
            """INSERT INTO task_marks VALUES(?,?,?,?,?) ON CONFLICT(step) DO UPDATE SET
                   detail=excluded.detail,changed=excluded.changed,binding=coalesce(excluded.binding,binding)""",
            (step["id"], step["plan_id"], detail, time.time(), json.dumps(binding) if binding else None),
        )


def cancel(store, plan):
    with store.db:
        store.db.execute("UPDATE plan_steps SET status='cancelled' WHERE plan_id=? AND status='pending'", (plan["id"],))
        store.db.execute("UPDATE plans SET status='cancelled',updated=? WHERE id=?", (time.time(), plan["id"]))


def skip(store, plan, step):
    if step["status"] != "pending":
        conflict()
    with store.db:
        store.db.execute("UPDATE plan_steps SET status='cancelled' WHERE id=?", (step["id"],))
        # Reminders that require a successful predecessor can depend on the last remaining room.
        # Never promote a dependent action to an unconditional action.
        for child in store.steps(plan["id"]):
            if child["status"] == "pending" and step["id"] in json.loads(child["deps"]):
                deps = list(dict.fromkeys([d for d in json.loads(child["deps"]) if d != step["id"]] + json.loads(step["deps"])))
                state = "cancelled" if not deps and child["kind"] in ("remind", "notify") else "pending"
                store.db.execute("UPDATE plan_steps SET deps=?,status=? WHERE id=?", (json.dumps(deps), state, child["id"]))
        if all(s["status"] == "cancelled" for s in store.steps(plan["id"])):
            store.db.execute("UPDATE plans SET status='cancelled',updated=? WHERE id=?", (time.time(), plan["id"]))


def session_key(session):
    item = session.get("NowPlayingItem") or {}
    return [
        session.get("Id"),
        session.get("UserId"),
        session.get("InternalDeviceId"),
        item.get("SeriesId"),
        item.get("Id"),
        (session.get("PlayState") or {}).get("PlaySessionId"),
    ]


async def cinema(engine, plan, step, now, polling=False):
    """Emby /Sessions alone cannot prove a natural end. Request manual confirmation on disappearance."""
    s, emby = engine.store, engine.svc.emby
    params = json.loads(step["params"])
    sid = step["id"]
    if polling:
        meta = engine._poll.get(sid)
        if not meta or now - meta["last"] < engine.POLL_INTERVAL:
            return
        meta["last"] = now
    ended = None
    try:
        if params["start"] and not polling:
            from .emby_commands import Command

            title, series_id = params["title"], ""
            if not title:
                current = (await emby.session()).get("NowPlayingItem") or {}
                title, series_id = current.get("SeriesName"), current.get("SeriesId")
                if not title or not series_id or engine._route_cancelled(plan):
                    raise ValueError()
            speech = await emby.execute(Command("play", title, "Series", item_id=series_id), plan["device"])
            if not speech.startswith(("Включаю:", "Продолжаю:", "Включаю сначала:")):
                raise ValueError()
        session = await emby.session()
        key = session_key(session)
        if polling and key != meta["key"]:
            # Only an observed transition to an empty player on this same TV and
            # profile may offer manual power-off. A reboot or timeout cannot.
            if not session.get("NowPlayingItem") and key[:3] == meta["key"][:3]:
                ended = meta["key"]
            raise ValueError()
        if params["start"] and not polling:
            selected = series_id or (getattr(emby, "last_series", None) or {}).get("Id")
            if not key[3] or selected != key[3]:
                raise ValueError()
        if not all(key[:3]) or not key[4]:
            raise ValueError()
        if not polling:
            engine._poll[sid] = {"last": now, "key": key}
            s.update_step(sid, status="waiting", result="Ожидаю окончания просмотра")
            mark(s, step, "Сеанс Emby привязан")
        elif session.get("PlayState", {}).get("IsPaused"):
            mark(s, step, "Воспроизведение на паузе")
    except Exception:
        engine._poll.pop(sid, None)
        s.update_step(sid, status="unknown", finished=now, result="Проверь завершение просмотра")
        mark(s, step, "Проверь на телевизоре, закончилась ли нужная серия", ended)


async def voice(assistant, device, text, dialog):
    """Resolve references to shared tasks only. A preview can never control a device."""
    from .assistant_plans import date_only_due

    t = normal(text).strip(" ,.?!").replace("ё", "е")
    from . import task_dialogue, task_status

    if report := task_status.report(assistant, device, text, spoken=True):
        return report
    source = task_dialogue.requested(text)
    op = task_dialogue.operation(text)
    if source is None and not op and not re.search(
        r"гост|пропусти|как в прошлый раз|следующие шаги|задани|поручени|^продолжи$|^а что с ним$|"
        r"вместо этого|оставь только|черновик|^(?:да|нет|подтверждаю|запускай|отмена)$",
        t,
    ):
        return None
    store = assistant.store
    board = Board(assistant)
    ctx = store.context(device, ttl=90)
    if not ctx and op and source is None and dialog:
        # The conversation outlives its approval window. Never reinterpret
        # an expired edit as a change to a live plan or the shopping list.
        recent = store.context(device)
        if recent.get("dialog") == dialog and recent.get("work_draft"):
            return "Время голосовой правки истекло. Создай новое поручение."
    if ctx.get("pending"):
        return None
    focus = ctx.get("work_id") if dialog and ctx.get("dialog") == dialog else None
    draft = ctx.get("work_draft") if dialog and ctx.get("dialog") == dialog else None

    if op == "unsafe":
        if draft:
            store.set_context(device, dialog=dialog, work_draft=draft)
            return "Ничего не меняю. Сначала скажи «покажи черновик»."
        return "Ничего не меняю. Проверь шаги в панели."

    def offer(card):
        store.set_context(device, dialog=dialog, work_draft=card["id"], nonce=card["rev"])
        row = store.db.execute("SELECT payload FROM task_drafts WHERE owner=? AND id=?", (device, card["id"])).fetchone()
        payload = json.loads(row[0])
        lines = [spoken_step(step) for step in payload["steps"]]
        answer = "Черновик. " + ". ".join(lines) + "."
        if deadline := payload["deadline"]:
            answer += " Крайний срок — " + spoken_due(deadline, board.tz) + ". Длительность неизвестна."
            if not payload["due"]:
                return answer + " Когда начать? Например, скажи «начни завтра в шесть вечера»."
        if start := payload["due"]:
            answer += " Начало " + spoken_due(start, board.tz) + (" или позже." if payload["timing"] == "after" else ".")
        else:
            answer += " Начало сразу после подтверждения."
        return answer + " Для запуска скажи «подтверди поручение»."

    try:
        if re.fullmatch(r"(?:собери|сделай|подготовь) как в прошлый раз(?:,? (?:только )?без покупок)?", t):
            template = store.db.execute("SELECT id FROM task_templates WHERE home=? ORDER BY id DESC LIMIT 1", (device,)).fetchone()
            if not template:
                return "Пока нет сохранённых общих шаблонов."
            out = await board.api(device, dict(action="use", id=template[0], skip_shopping="без покупок" in t))
            return offer(out["card"])
        if source is not None:
            if draft:
                store.set_context(device)
            if not source:
                return "Назови шаги, например «составь поручение, завтра в шесть вечера убери кухню»."
            return offer((await board.api(device, dict(action="preview", text=source)))["card"])
        if draft:
            rev = ctx.get("nonce")
            if op in ("confirm", "discard"):
                if not rev:
                    return "Сначала скажи «покажи черновик» и проверь шаги."
                try:
                    result = await board.api(device, dict(kind="draft", id=draft, rev=rev, action=op))
                except HTTPException as error:
                    if error.status_code == 409:
                        store.set_context(device, dialog=dialog, work_draft=draft)
                    raise
                if op == "discard":
                    store.set_context(device)
                    return "Черновик удалён."
                store.set_context(device, dialog=dialog, work_id=result["plan"])
                return "Поручение передано дому."
            if op:
                if op != "review" and not rev:
                    return "Сначала скажи «покажи черновик»."
                try:
                    return offer(await task_dialogue.change(board, device, draft, rev, op, text))
                except HTTPException as exc:
                    # A rejected change must not leave the old instructions armed.
                    store.set_context(device, dialog=dialog, work_draft=draft)
                    return str(exc.detail) + " Скажи «покажи черновик», чтобы сверить шаги."
            if t in ("да", "подтверждаю", "запускай"):
                if not rev:
                    return "Сначала скажи «покажи черновик»."
                return "Для запуска скажи «подтверди поручение»."
            if t in ("нет", "отмена"):
                store.set_context(device)
                return "Ничего не запускаю."
        if op in ("confirm", "discard", "review") or (op == "undo" and "правк" in t):
            return "Актуального голосового черновика нет. Проверь шаги в панели."
        if t == "а что с ним" and not focus:
            return None
        relevant = [
            p
            for p in store.plans(device, ("running", "planned", "failed", "paused"))
            if p["source"] == "workspace" and p["device"] == device
        ]
        resume = t in ("продолжи", "продолжи поручение", "продолжи задание")
        if resume:
            relevant = [p for p in relevant if p["status"] == "paused"]
            if not relevant:
                return None
            if t == "продолжи" and (ctx.get("job_id") or store.setting(device, "last_domain") in ("tv", "music", "conversation")):
                return "Продолжить поручение или вернуться к разговору или воспроизведению? Назови, что продолжить."
        guests = t in ("что осталось к приходу гостей", "что осталось до прихода гостей", "что осталось к гостям")
        if guests:
            relevant = [p for p in relevant if p["label"] == "К приходу гостей"]
        elif focus and not resume:
            relevant = [p for p in relevant if p["id"] == focus]
        action = {
            "отмени следующие шаги": "cancel",
            "поставь задание на паузу": "pause",
            "поставь поручение на паузу": "pause",
            "приостанови следующие шаги": "pause",
        }.get(t)
        omit = re.fullmatch(r"(?:(.+) пропусти|пропусти (.+))", t)
        room = ROOM_ALIASES.get(omit[1] or omit[2]) if omit else None
        move = re.fullmatch(r"вместо этого (?:в |на )?(.+)", t) if focus else None
        if not (guests or (focus and t == "а что с ним") or action or room or move or resume):
            return None
        if not relevant:
            return "Подходящего поручения нет." if guests or action else None
        if len(relevant) != 1:
            return "Подходят несколько поручений. Выбери нужное в панели."
        plan = relevant[0]
        card = board.card(plan)
        req = dict(id=plan["id"], rev=card["rev"], kind="plan")
        store.set_context(device, dialog=dialog, work_id=plan["id"])
        if guests or t == "а что с ним":
            left = [line for line, step in zip(card["lines"], store.steps(plan["id"])) if step["status"] not in ("done", "cancelled")]
            return card["status"] + ". " + (". ".join(left) or "Больше шагов нет.")
        if move:
            due = date_only_due(move[1], plan["due"], board.tz)
            if not due:
                return "Уточни дату начала поручения."
            req["value"] = datetime.fromtimestamp(due, ZoneInfo(board.tz)).strftime("%Y-%m-%d %H:%M")
            action = "move"
        if room:
            candidates = [
                s
                for s in store.steps(plan["id"])
                if s["status"] == "pending" and s["kind"] == "vacuum" and json.loads(s["params"])["room"] == room
            ]
            if len(candidates) != 1:
                return "Однозначного будущего шага для этой комнаты нет."
            req["step"] = candidates[0]["id"]
            action = "skip"
        if resume:
            action = "unpause"
        await board.api(device, dict(req, action=action))
        return {
            "move": "Перенесла начало поручения.",
            "skip": "Пропущу эту комнату.",
            "pause": "Следующие шаги на паузе.",
            "cancel": "Оставшиеся шаги отменены. Начатое действие продолжается.",
            "unpause": "Продолжаю поручение.",
        }[action]
    except HTTPException as exc:
        return str(exc.detail)
