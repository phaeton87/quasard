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
from .vacuum import ROOM_ALIASES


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
    due, recurrence, _ = when(text, tz=tz)
    if not due or recurrence or due <= time.time():
        raise HTTPException(422, "Уточни начало, например «завтра в 17:30»")
    return due


def preview(text, tz):
    from .assistant_plans import parse_clause, _rewrite_after_hour

    t = normal(text).replace("ё", "е")
    if re.search(r"\b(?:не|отмена|кроме|либо|или|если|никогда|каждый|каждую|ежедневно)\b", t):
        raise HTTPException(422, "Выпиши только нужные действия, без отрицаний и условий")
    t = re.sub(r"\b(?:нужно|надо)\s+", "", t)
    guests = bool(re.search(r"\bгост(?:и|ей|ям)\b", t))
    movie = bool(re.search(r"после (?:серии|фильма|просмотра)|когда (?:она |он )?(?:закончится|досмотрю)", t))
    steps = []
    label = "К приходу гостей" if guests else "Вечер кино" if movie else "Поручение"
    t = re.sub(r"\b(?:убрать|убери в)\b", "убери", t)
    t = re.sub(r"\b(?:напомнить|напомни мне)\b", "напомни", t)
    t = re.sub(r"\b(?:добавить в покупки|купить|купи)\b", "добавь в покупки", t)
    action = re.search(
        r"\b(?:убери(?:сь)?|помой|вымой|пропылесось|включи|выключи|после серии|после фильма|"
        r"поставь|почисти|очисти|напомни|добавь|верни|отправь|скажи|останови|запусти)\b",
        t,
    )
    if not action:
        raise HTTPException(422, "Назови действие, например «Убери кухню, потом спальню»")
    head, content = t[: action.start()].strip(" ,."), t[action.start() :]
    due = deadline = 0
    timing = "start"
    if re.search(r"\bк\s+", head):
        deadline = due_at(re.sub(r"\bк\s+", "в ", head), tz)
        timing = "deadline"
    elif head and head not in ("сначала", "пожалуйста", "сейчас"):
        timing = "after" if "после " in head else "start"
        due = due_at(_rewrite_after_hour(head), tz)
    reminder = re.search(r"\bнапомни\s+(.+)$", content)
    if reminder:
        content = content[: reminder.start()]
    content = re.sub(
        r"\b(?:а |и )?(?:когда (?:она |он )?закончи(?:шь|т|тся)|после (?:этого|уборки|фильма|серии|просмотра))\b", " ", content
    ).strip(" .,—-")
    if movie:
        title = re.search(r"(?:сериала?|фильм)\s+[«\"]?(.+?)(?:[»\"]|,| и выключи|$)", content)
        series = title[1].strip() if title else ""
        steps.append(
            {
                "kind": "cinema",
                "params": {"title": series, "start": "включи" in content, "off": bool(re.search(r"выключи (?:телевизор|тв)", content))},
            }
        )
    else:
        parts = re.split(
            r"\s*(?:[,;.]+|\b(?:затем|потом|далее)\b|\bи (?=(?:добавь|выключи|включи|убери|поставь|почисти|помой|пропылесось|отправь|верни)))\s*",
            content,
        )
        mode = None
        for part in parts:
            part = re.sub(r"^(?:и|а) ", "", part.strip()).strip()
            if not part:
                continue
            if m := re.fullmatch(r"добавь в (покупки|дела|список покупок) (.+)", part):
                for title in re.split(r"\s+и\s+", m[2]):
                    steps.append({"kind": "todo" if m[1] == "дела" else "shopping", "params": {"text": bounded(title)}})
                mode = None
                continue
            if m := re.fullmatch(r"(?:(убери|помой|вымой|пропылесось) )?([а-я ]+)", part):
                rooms = m[2].split(" и ")
                if (m[1] or mode) and all(r in ROOM_ALIASES for r in rooms):
                    mode = ("mop" if m[1] in ("помой", "вымой") else "vacuum") if m[1] else mode
                    for room in rooms:
                        steps.append({"kind": "vacuum", "params": {"room": ROOM_ALIASES[room], "mode": mode}})
                    continue
            mode = None
            step = parse_clause(part)
            if not step or step["kind"] in ("vacuum", "wait_vacuum"):
                raise HTTPException(422, "Уточни шаг «" + part[:90] + "»")
            steps.append(step)
    if reminder and len(reminder[1]) > 500:
        raise HTTPException(422, "Сократи текст напоминания до 500 символов")
    if reminder:
        step = parse_clause("напомни " + reminder[1])
        if not step:
            raise HTTPException(422, "Укажи текст напоминания")
        steps.append(step)
    if not steps or len(steps) > 12:
        raise HTTPException(422, "В поручении должно быть от 1 до 12 шагов")
    return {"label": label, "due": due, "deadline": deadline, "timing": timing, "steps": steps}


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

    def draft(self, owner, home, payload, previous=None):
        if payload["deadline"] and payload["due"] and payload["due"] >= payload["deadline"]:
            raise HTTPException(422, "Начало должно быть раньше срока")
        with self.db:
            nonce = secrets.token_urlsafe(20)
            values = (nonce, json.dumps(payload, ensure_ascii=False), time.time() + 1800)
            if previous is not None:
                tid = previous["id"]
                self.db.execute("UPDATE task_drafts SET nonce=?,payload=?,expires=?,rev=rev+1 WHERE id=?", (*values, tid))
            else:
                tid = self.db.execute(
                    "INSERT INTO task_drafts(owner,home,nonce,payload,expires) VALUES (?,?,?,?,?)", (owner, home, *values)
                ).lastrowid
        return self.view_draft(self.db.execute("SELECT * FROM task_drafts WHERE id=?", (tid,)).fetchone())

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
            self.db.execute("UPDATE task_drafts SET plan=?,payload='{}' WHERE id=?", (pid, row["id"]))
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
                    self.db.execute("DELETE FROM task_drafts WHERE id=?", (ident,))
                return {"ok": True}
            if op == "schedule":
                payload["due"] = due_at(bounded(data.get("value")), self.tz) or now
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
    movie = bool(
        re.match(r"^(?:включи .*сери[юа]|после (?:серии|фильма))", t)
        and re.search(r"после (?:серии|фильма|просмотра)|когда (?:она |он )?(?:закончится|досмотрю)", t)
        and re.search(r"выключи (?:телевизор|тв)|напомни", t)
    )
    if not movie and not re.search(
        r"гост|пропусти|как в прошлый раз|следующие шаги|задани|поручени|^продолжи$|^а что с ним$|"
        r"вместо этого|оставь только|черновик",
        t,
    ):
        return None
    store = assistant.store
    board = Board(assistant)
    ctx = store.context(device, ttl=90)
    if ctx.get("pending"):
        return None
    focus = ctx.get("work_id") if dialog and ctx.get("dialog") == dialog else None
    draft = ctx.get("work_draft") if dialog and ctx.get("dialog") == dialog else None

    def offer(card):
        store.set_context(device, dialog=dialog, work_draft=card["id"], nonce=card["rev"])
        return (
            ("Черновик. " + ". ".join(card["lines"]) + ". " + card["summary"] + ". Для запуска скажи «подтверди поручение».")
            if any(b["action"] == "confirm" for b in card["actions"])
            else ("Черновик. " + ". ".join(card["lines"]) + ". Назови начало, например «начни задание завтра в шесть».")
        )

    try:
        if re.fullmatch(r"(?:собери|сделай|подготовь) как в прошлый раз(?:,? (?:только )?без покупок)?", t):
            template = store.db.execute("SELECT id FROM task_templates WHERE home=? ORDER BY id DESC LIMIT 1", (device,)).fetchone()
            if not template:
                return "Пока нет сохранённых общих шаблонов."
            out = await board.api(device, dict(action="use", id=template[0], skip_shopping="без покупок" in t))
            return offer(out["card"])
        if movie or ("придут гости" in t and re.search(r"\b(?:убрать|убери|купить|помой)\b", t)):
            return offer((await board.api(device, dict(action="preview", text=text)))["card"])
        if draft:
            req = dict(kind="draft", id=draft, rev=ctx["nonce"])
            if t in ("подтверди поручение", "подтверди задание", "удали черновик"):
                store.set_context(device)
                op = "discard" if "удали" in t else "confirm"
                result = await board.api(device, dict(req, action=op))
                if op == "discard":
                    return "Черновик удалён."
                store.set_context(device, dialog=dialog, work_id=result["plan"])
                return "Поручение передано дому."
            if m := re.fullmatch(r"начни (?:поручение|задание) (.+)", t):
                return offer((await board.api(device, dict(req, action="schedule", value=m[1])))["card"])
            if t == "оставь только второе":
                return offer((await board.api(device, dict(req, action="only", step=1)))["card"])
        if t in ("подтверди поручение", "подтверди задание"):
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
