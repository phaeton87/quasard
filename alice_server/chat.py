"""Personal topics, source links and reconnectable chat streams. No device dispatch here."""

import asyncio
import hashlib
import json
import re
import time

from fastapi import HTTPException
from fastapi.responses import StreamingResponse

from .memory import lexical_score
from .native import core


def schema(db):
    db.executescript("""
    CREATE TABLE IF NOT EXISTS chat_topics(
        id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, title TEXT NOT NULL,
        pinned INTEGER DEFAULT 0, archived INTEGER DEFAULT 0, rev INTEGER DEFAULT 1, updated REAL NOT NULL);
    CREATE INDEX IF NOT EXISTS topics_owner ON chat_topics(owner,pinned,updated);
    CREATE TABLE IF NOT EXISTS chat_messages(
        id INTEGER PRIMARY KEY AUTOINCREMENT, topic INTEGER NOT NULL, role TEXT NOT NULL, content TEXT NOT NULL,
        created REAL NOT NULL, source TEXT, effort TEXT, rid TEXT);
    CREATE INDEX IF NOT EXISTS topic_history ON chat_messages(topic,id);
    CREATE TABLE IF NOT EXISTS chat_receipts(
        owner TEXT NOT NULL, rid TEXT NOT NULL, topic INTEGER NOT NULL, stamp TEXT NOT NULL, created REAL NOT NULL,
        answer INTEGER, source TEXT, effort TEXT, PRIMARY KEY(owner,rid));
    CREATE INDEX IF NOT EXISTS receipt_message ON chat_receipts(owner,topic,answer);
    CREATE TRIGGER IF NOT EXISTS forget_receipt AFTER DELETE ON history BEGIN
        UPDATE chat_receipts SET answer=NULL WHERE owner=old.device AND topic=0 AND answer=old.id;
    END;
    CREATE TABLE IF NOT EXISTS chat_decisions(
        id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, topic INTEGER, message INTEGER,
        text TEXT NOT NULL, created REAL NOT NULL, replaces INTEGER, current INTEGER DEFAULT 1);
    CREATE TRIGGER IF NOT EXISTS forget_quick_source AFTER DELETE ON history BEGIN
        UPDATE chat_decisions SET message=NULL WHERE owner=old.device AND topic=0 AND message=old.id;
    END;
    CREATE TABLE IF NOT EXISTS decision_vectors(id INTEGER PRIMARY KEY, model TEXT, vec BLOB);
    CREATE TABLE IF NOT EXISTS decision_links(owner TEXT,topic INTEGER,answer INTEGER,decision INTEGER,
        PRIMARY KEY(owner,topic,answer,decision));
    CREATE TRIGGER IF NOT EXISTS clear_links AFTER DELETE ON chat_decisions BEGIN
        DELETE FROM decision_vectors WHERE id=old.id;
        DELETE FROM decision_links WHERE decision=old.id;
    END;
    CREATE TRIGGER IF NOT EXISTS clear_vector AFTER UPDATE OF current ON chat_decisions BEGIN
        DELETE FROM decision_vectors WHERE id=old.id;
    END;
    CREATE TRIGGER IF NOT EXISTS clear_quick_links AFTER DELETE ON history BEGIN
        DELETE FROM decision_links WHERE owner=old.device AND topic=0 AND answer=old.id;
    END;
    CREATE TRIGGER IF NOT EXISTS clear_topic_links AFTER DELETE ON chat_topics BEGIN
        DELETE FROM decision_links WHERE owner=old.owner AND topic=old.id;
    END;
    CREATE INDEX IF NOT EXISTS decisions_owner ON chat_decisions(owner,current);
    """)


def number(value):
    if type(value) is not int or not 0 <= value < 2**63:
        raise HTTPException(422, "Неверный номер")
    return value


def bounded(value, limit=160):
    if not isinstance(value, str) or not 1 <= len(value.strip()) <= limit:
        raise HTTPException(422, f"Нужно от 1 до {limit} символов")
    return value.strip()


def rows(db, sql, *args):
    return [dict(r) for r in db.execute(sql, args)]


def conflict():
    raise HTTPException(409, "Данные изменились. Открой ещё раз.")


def private(store, owner):
    personal = store.setting(owner, "chat_private")
    if personal is not None:
        return bool(personal)
    return bool(store.setting(owner, "private") or store.setting(store.household(owner)[0], "private"))


class Transfer:
    """The network subscriber can detach. Only a single producer writes the final message."""

    def __init__(self, hub, key, session, topic, stamp, temporary):
        self.hub, self.key, self.session = hub, key, session
        self.topic, self.stamp, self.temporary = topic, stamp, temporary
        self.frames = core.ChatFrames() if core else []
        self.signal = asyncio.Event()
        self.subscribers = 0
        self.expiry = self.task = None
        self.closed = False

    def cancel(self):
        self.closed = True
        if self.hub.active.get(self.key) is self:
            self.hub.active.pop(self.key)
        if self.expiry:
            self.expiry.cancel()
        if self.task and not self.task.done() and self.task is not asyncio.current_task():
            self.task.cancel()
        self.frames.clear()
        self.signal.set()

    async def emit(self, event):
        if self.closed:
            raise asyncio.CancelledError
        if core:
            self.frames.append(json.dumps(event, ensure_ascii=False))
        else:
            if len(self.frames) >= 32768 and event["type"] == "delta":
                raise ValueError("Ответ слишком длинный")
            self.frames.append(dict(event, seq=len(self.frames) + 1))
        self.signal.set()

    async def produce(self, callback):
        try:
            result = await callback(self.emit)
            await self.emit({"type": "done", **result})
        except asyncio.CancelledError:
            raise
        except Exception:
            await self.emit({"type": "error"})
        finally:
            self.signal.set()
            # A slow reader is still connected. Start the grace period on detach,
            # or here if the response never acquired a subscriber.
            if not self.closed and not self.subscribers and not self.expiry:
                self.expiry = asyncio.get_running_loop().call_later(30, self.cancel)

    async def events(self, after):
        self.subscribers += 1
        if self.expiry:
            self.expiry.cancel()
            self.expiry = None
        try:
            while not self.closed:
                if after < len(self.frames):
                    if core:
                        delta, data = self.frames.read(after)
                    else:
                        event = self.frames[after]
                        delta = event["type"] == "delta"
                        data = (json.dumps(event, ensure_ascii=False) + "\n").encode()
                    after += 1
                    yield data
                    if not delta:
                        break
                elif self.task.done():
                    break
                else:
                    self.signal.clear()
                    try:
                        await asyncio.wait_for(self.signal.wait(), 15)
                    except TimeoutError:
                        yield b"\n"
        finally:
            self.subscribers -= 1
            if not self.closed and not self.subscribers:
                if self.temporary:
                    self.cancel()
                elif not self.expiry:
                    self.expiry = asyncio.get_running_loop().call_later(30, self.cancel)

    def response(self, after=0):
        if after > len(self.frames):
            conflict()
        return StreamingResponse(
            self.events(after),
            media_type="application/x-ndjson",
            headers={"X-Accel-Buffering": "no", "Cache-Control": "no-store, no-transform"},
        )


class Hub:
    def __init__(self, assistant):
        self.a = assistant
        self.store = assistant.store
        self.db = self.store.db
        self.active = {}
        self.generations = {}
        from .task_dialogue import PanelDrafts

        self.drafts = PanelDrafts()

    def invalidate(self, owner, *, session=None, topic=None):
        self.drafts.forget(owner, session, topic)
        if session is None and topic is None:
            self.generations[owner] = self.generations.get(owner, 0) + 1
        for (user, _), transfer in list(self.active.items()):
            if user == owner and (session is None or transfer.session == session) and (topic is None or topic == transfer.topic):
                transfer.cancel()
        getattr(self.a, "last_answers", {}).pop(owner, None)
        reset = getattr(getattr(self.a.svc, "dialog", None), "reset", None)
        if reset:
            reset(owner)

    def purge(self, owner):
        self.invalidate(owner)
        self.db.execute("DELETE FROM chat_messages WHERE topic IN (SELECT id FROM chat_topics WHERE owner=?)", (owner,))
        for table in ("chat_topics", "chat_receipts", "chat_decisions", "task_drafts"):
            self.db.execute(f"DELETE FROM {table} WHERE owner=?", (owner,))

    def topic(self, owner, topic):
        row = self.db.execute("SELECT * FROM chat_topics WHERE owner=? AND id=?", (owner, topic)).fetchone()
        if not row:
            raise HTTPException(404, "Тема недоступна")
        return row

    def page(self, owner, topic, before=0, limit=32):
        if topic:
            self.topic(owner, topic)
            found = rows(
                self.db,
                """SELECT id,role,content,created,source,effort AS reasoning_effort,rid
                FROM chat_messages WHERE topic=? AND id<? ORDER BY id DESC LIMIT ?""",
                topic,
                before or 2**63 - 1,
                limit + 1,
            )
        elif private(self.store, owner):
            found = []
        else:
            found = rows(
                self.db,
                """SELECT h.id,h.role,h.content,h.created,r.source,r.effort AS reasoning_effort,r.rid
                FROM history h LEFT JOIN chat_receipts r ON r.owner=h.device AND r.topic=0 AND r.answer=h.id
                WHERE h.device=? AND h.id<? ORDER BY h.id DESC LIMIT ?""",
                owner,
                before or 2**63 - 1,
                limit + 1,
            )
        for item in found:
            if item["role"] == "assistant":
                item["sources"] = self.sources(owner, topic, item["id"])
        return {"messages": list(reversed(found[:limit])), "more": len(found) > limit}

    def history(self, owner, topic):
        history, budget = [], 12000
        for msg in reversed(self.page(owner, topic, limit=16)["messages"]):
            if msg["role"] == "assistant" and msg["content"].startswith("Сохранённые решения"):
                continue
            text = msg["content"][-budget:]
            history.append({"role": msg["role"], "content": text})
            budget -= len(text)
            if not budget:
                break
        return history[::-1]

    def message(self, owner, topic, mid):
        if topic:
            self.topic(owner, topic)
            row = self.db.execute("SELECT content FROM chat_messages WHERE id=? AND topic=?", (mid, topic)).fetchone()
        else:
            row = self.db.execute("SELECT content FROM history WHERE id=? AND device=?", (mid, owner)).fetchone()
        if not row:
            raise HTTPException(404, "Источник недоступен")
        return row[0]

    def receipt(self, owner, rid):
        r = self.db.execute("SELECT * FROM chat_receipts WHERE owner=? AND rid=?", (owner, rid)).fetchone()
        if not r or not r["answer"]:
            raise HTTPException(409, "Ответ прерван. Автоматического повтора не будет.")
        return {
            "ok": True,
            "answer": self.message(owner, r["topic"], r["answer"]),
            "message_id": r["answer"],
            "sources": self.sources(owner, r["topic"], r["answer"]),
            "source": r["source"] or "Колонка",
            "reasoning_effort": r["effort"],
            "spoken": True,
            "replayed": True,
        }

    def launch(self, owner, session, data, callback):
        rid = data.get("request_id")
        if not isinstance(rid, str) or not re.fullmatch(r"[\w-]{12,80}", rid):
            raise HTTPException(422, "Неверный идентификатор запроса")
        topic = number(data.get("topic", 0))
        if type(data.get("temporary", False)) is not bool:
            raise HTTPException(422, "Неверный режим")
        if topic and self.topic(owner, topic)["archived"]:
            raise HTTPException(409, "Сначала верни тему из архива")
        transient = data.get("temporary") is True or private(self.store, owner)
        stamp = hashlib.sha256(json.dumps(data, sort_keys=True).encode()).hexdigest()
        key = (owner, rid)
        running = self.active.get(key)
        if running:
            if running.session != session or running.stamp != stamp:
                conflict()
            return running.response()
        if sum(k[0] == owner and not t.task.done() for k, t in self.active.items()) >= 4:
            raise HTTPException(429, "Дождись ответа в открытых темах")
        if not transient:
            existing = self.db.execute("SELECT stamp FROM chat_receipts WHERE owner=? AND rid=?", key).fetchone()
            if existing:
                if existing[0] != stamp:
                    conflict()
                return self.receipt(owner, rid)
            with self.db:
                self.db.execute("DELETE FROM chat_receipts WHERE owner=? AND answer IS NULL AND created<?", (owner, time.time() - 86400))
                self.db.execute(
                    "INSERT INTO chat_receipts(owner,rid,topic,stamp,created) VALUES(?,?,?,?,?)", (owner, rid, topic, stamp, time.time())
                )
        x = self.active[key] = Transfer(self, key, session, topic, stamp, transient)
        x.task = asyncio.create_task(x.produce(callback))
        return x.response()

    def current(self, owner, data):
        rid = data.get("request_id")
        if not rid:
            return True
        transfer = self.active.get((owner, rid))
        return transfer is not None and transfer.emit == data.get("_send")

    def save(self, owner, data, text, answer, meta):
        rid = data.get("request_id")
        topic = data.get("topic", 0)
        if not self.current(owner, data):
            return None
        if private(self.store, owner) or data.get("temporary") is True:
            return None
        now = time.time()
        if not topic:
            self.a.record(owner, text, answer)
            if not rid:
                return None
            mid = self.db.execute("SELECT max(id) FROM history WHERE device=?", (owner,)).fetchone()[0]
        with self.db:
            if topic:
                self.topic(owner, topic)
                self.db.execute("INSERT INTO chat_messages(topic,role,content,created) VALUES(?,'user',?,?)", (topic, text, now))
                mid = self.db.execute(
                    """INSERT INTO chat_messages(topic,role,content,created,source,effort,rid)
                    VALUES(?,'assistant',?,?,?,?,?)""",
                    (topic, answer, now, meta.get("source"), meta.get("reasoning_effort"), rid),
                ).lastrowid
                self.db.execute("UPDATE chat_topics SET updated=?,rev=rev+1 WHERE id=?", (now, topic))
            for source in meta.get("sources", []):
                self.db.execute("INSERT INTO decision_links VALUES(?,?,?,?)", (owner, topic, mid, source["id"]))
            self.db.execute(
                "UPDATE chat_receipts SET answer=?,source=?,effort=? WHERE owner=? AND rid=?",
                (mid, meta.get("source"), meta.get("reasoning_effort"), owner, rid),
            )
        return mid

    async def action(self, owner, session, data):
        op = data.get("action", "list")
        tid = number(data.get("topic", 0))
        rid = data.get("request_id")
        if op in ("resume", "stop"):
            if not isinstance(rid, str):
                conflict()
            transfer = self.active.get((owner, rid))
            if transfer and transfer.session == session:
                if op == "resume":
                    return transfer.response(number(data.get("after", 0)))
                transfer.cancel()
            if op == "resume":
                return self.receipt(owner, rid)
            return {"ok": True}
        if op == "page":
            before = number(data.get("before", 0))
            anchor = number(data.get("anchor", 0))
            if anchor:
                self.message(owner, tid, anchor)
                before = anchor + 1
            return {"ok": True, **self.page(owner, tid, before)}
        if op == "create":
            if private(self.store, owner):
                raise HTTPException(409, "Сначала отключи приватный режим")
            title = bounded(data.get("title"))
            with self.db:
                tid = self.db.execute("INSERT INTO chat_topics(owner,title,updated) VALUES(?,?,?)", (owner, title, time.time())).lastrowid
        elif op in ("rename", "pin", "archive", "delete"):
            topic = self.topic(owner, tid)
            if number(data.get("rev")) != topic["rev"]:
                conflict()
            with self.db:
                if op == "delete":
                    self.invalidate(owner, topic=tid)
                    self.db.execute("DELETE FROM chat_messages WHERE topic=?", (tid,))
                    self.db.execute("DELETE FROM chat_receipts WHERE topic=? AND owner=?", (tid, owner))
                    self.db.execute("UPDATE chat_decisions SET topic=NULL,message=NULL WHERE topic=? AND owner=?", (tid, owner))
                    self.db.execute("DELETE FROM chat_topics WHERE id=?", (tid,))
                    tid = 0
                else:
                    field = {"rename": "title", "pin": "pinned", "archive": "archived"}[op]
                    value = bounded(data.get("title")) if op == "rename" else int(not topic[field])
                    self.db.execute(f"UPDATE chat_topics SET {field}=?,rev=rev+1 WHERE id=?", (value, tid))
        elif op in ("remember", "revise", "forget", "versions", "note", "share"):
            return self.decision(owner, tid, data)
        elif op == "search":
            return await self.search(owner, bounded(data.get("query"), 300))
        elif op != "list":
            raise HTTPException(422, "Неизвестное действие")
        return {
            "ok": True,
            "topic": tid,
            "topics": rows(
                self.db,
                """SELECT id,title,rev,pinned,archived,updated
                FROM chat_topics WHERE owner=? ORDER BY pinned DESC, updated DESC,id DESC""",
                owner,
            ),
            "decisions": rows(
                self.db,
                """SELECT id,topic,message,text,created FROM chat_decisions
                    WHERE owner=? AND current=1 ORDER BY id DESC LIMIT 100""",
                owner,
            ),
            "private": private(self.store, owner),
        }

    def decision(self, owner, tid, data):
        op = data["action"]
        if op in ("revise", "forget", "versions"):
            prior = self.db.execute(
                "SELECT * FROM chat_decisions WHERE owner=? AND id=? AND current=1", (owner, number(data.get("id")))
            ).fetchone()
            if not prior:
                conflict()
            tid, mid = prior["topic"], prior["message"]
            if op != "revise":
                versions = rows(
                    self.db,
                    """WITH RECURSIVE chain(id,replaces,text,created) AS (
                  SELECT id,replaces,text,created FROM chat_decisions WHERE owner=? AND id=? UNION ALL
                  SELECT d.id,d.replaces,d.text,d.created FROM chat_decisions d JOIN chain ON d.id=chain.replaces
                  WHERE d.owner=?) SELECT * FROM chain ORDER BY id DESC""",
                    owner,
                    prior["id"],
                    owner,
                )
                if op == "versions":
                    return {"ok": True, "versions": versions}
                with self.db:
                    self.db.executemany("DELETE FROM chat_decisions WHERE owner=? AND id=?", [(owner, v["id"]) for v in versions])
                return {"ok": True}
        else:
            mid = number(data.get("message", 0))
            if mid:
                self.message(owner, tid, mid)
            elif tid:
                self.topic(owner, tid)
        text = bounded(data.get("text"), 4000 if op == "note" else 1000)
        if op in ("note", "share"):
            if data.get("confirm") is not True:
                conflict()
            if op == "note":
                self.store.add_item(owner, "note", text[:80], text)
            else:
                memory_id = self.store.add_memory(owner, "decision", text[:200], text, source="panel")
                self.a.remember_background(memory_id)
            return {"ok": True}
        with self.db:
            old = prior["id"] if op == "revise" else None
            if old:
                self.db.execute("UPDATE chat_decisions SET current=0 WHERE id=?", (old,))
            new = self.db.execute(
                """INSERT INTO chat_decisions(owner,topic,message,text,created,replaces)
                VALUES(?,?,?,?,?,?)""",
                (owner, tid, mid, text, time.time(), old),
            ).lastrowid
        if self.a.memory.embedder:
            self.a.background_task(("decision", new), self.index(owner, new, text))
        return {"ok": True, "id": new}

    async def relevant(self, owner, query):
        import numpy as np

        query = re.sub(r"(?i)\b(?:что|решили|мы|насчет|насчёт|договорились|запомнил[аи]?|про)\b", " ", query).strip()
        embedder = self.a.memory.embedder
        vector = None
        if query and embedder and self.db.execute("SELECT 1 FROM chat_decisions WHERE owner=? AND current=1", (owner,)).fetchone():
            vec = await embedder.embed([query])
            if vec is not None:
                vector = vec[0]
        candidates = rows(
            self.db,
            """SELECT d.id,d.text AS title,d.created,d.topic,d.message,v.vec
                        FROM chat_decisions d LEFT JOIN decision_vectors v ON v.id=d.id AND v.model=?
                        WHERE d.owner=? AND d.current=1 ORDER BY d.id DESC""",
            embedder.model if embedder else "",
            owner,
        )
        for item in candidates:
            blob = item.pop("vec")
            score = lexical_score(query, item)
            if blob and vector is not None:
                stored = np.frombuffer(blob, dtype=np.float32)
                if stored.size == vector.size:
                    cos = np.dot(stored, vector) / (float(np.linalg.norm(stored) * np.linalg.norm(vector)) or 1)
                    if cos >= 0.52:
                        score = max(score, float(cos) * 0.8)
            item["score"] = score
        return sorted((r for r in candidates if r["score"] >= 0.32), key=lambda r: -r["score"])[:10]

    async def index(self, owner, mid, text):
        vec = await self.a.memory.embedder.embed([text])
        if vec is not None:
            with self.db:
                self.db.execute(
                    """INSERT OR REPLACE INTO decision_vectors SELECT id,?,? FROM chat_decisions
                           WHERE id=? AND owner=? AND current=1 AND text=?""",
                    (self.a.memory.embedder.model, vec[0].astype("float32").tobytes(), mid, owner, text),
                )

    async def recall(self, owner, topic, text):
        """Only correct a single, unambiguous value in the immediately preceding result."""
        query = re.search(r"решили|договорились|запомнил", text, re.I)
        correction = re.fullmatch(r"нет,?\s+(ширина|длина|высота|глубина)\s+(\d{1,5})(?: см)?[.!]?", text, re.I)
        if not query and not correction:
            return None
        if query:
            matches = (await self.relevant(owner, text))[:4]
            return matches
        prev = self.page(owner, topic, limit=1)["messages"]
        if not prev:
            return None
        linked = self.sources(owner, topic, prev[0]["id"])
        if len(linked) != 1:
            return None
        item = linked[0]
        pattern = r"(\b" + correction[1][:-1] + r"\w*\s+)\d+\b(?![.,]\d)"
        value, count = re.subn(pattern, lambda m: m[1] + correction[2], item["title"], flags=re.I)
        if count != 1:
            return None
        new = self.decision(owner, topic, dict(id=item["id"], action="revise", text=value))
        return [dict(item, id=new["id"], title=value, created=time.time())]

    def sources(self, owner, topic, mid):
        return rows(
            self.db,
            """SELECT d.id,d.text AS title,d.topic,d.message,d.created FROM decision_links l
                     JOIN chat_decisions d ON d.id=l.decision WHERE l.owner=? AND d.owner=? AND l.topic=?
                     AND l.answer=? AND d.current=1""",
            owner,
            owner,
            topic,
            mid,
        )

    async def search(self, owner, query):
        # Filter access before ranking. Private topics never enter the shared embedding index.
        q = query.casefold()
        candidates = []
        shared = await self.a.memory.search(owner, query, limit=10)
        for item in await self.relevant(owner, query):
            candidates.append(dict(item, kind="decision"))
        for item in rows(
            self.db,
            """SELECT m.id AS message,t.id AS topic,t.title,m.content AS body,m.created
                FROM chat_topics t JOIN chat_messages m ON m.topic=t.id WHERE t.owner=? AND
                m.content NOT LIKE 'Сохранённые решения%' ORDER BY m.id DESC""",
            owner,
        ):
            pos = item["body"].casefold().find(q)
            if pos >= 0 or q in item["title"].casefold() or lexical_score(q, dict(title=item["title"], body=item["body"][:500])) >= 0.6:
                item["body"] = item["body"][max(0, pos - 50) : max(0, pos) + 140]
                candidates.append(dict(item, kind="topic", score=1))
                if len(candidates) >= 40:
                    break
        for note in self.store.items(owner, "note"):
            item = dict(title=note["title"], body=note["value"], created=note["created"], kind="note")
            score = lexical_score(query, item)
            if score >= 0.32 or q in item["body"].casefold():
                candidates.append(dict(item, score=score, body=item["body"][:500]))
        for match in shared:
            row = match["row"]
            current = self.store.memory(row["id"], owner)
            if current and current["status"] == "active" and current["updated"] == row["updated"]:
                candidates.append(
                    dict(kind="memory", title=row["title"], body=row["body"][:500], created=row["created"], score=match["score"])
                )
        return {"ok": True, "results": sorted(candidates, key=lambda r: -r["score"])[:40]}
