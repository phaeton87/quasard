"""Local observations, scoped to one station rather than the shared household."""

import time
from contextlib import contextmanager

LIMIT = 100
_SETTING = "auto_memory_enabled"
_KINDS = ("preference", "fact", "decision", "idea")


def _station(device):
    return (
        isinstance(device, str)
        and bool(device)
        and device == device.strip()
        and device.casefold() not in ("unknown", "panel", "household")
        and not device.casefold().startswith(("acc:", "panel:", "panel-"))
    )


def _batch(entries):
    # Only the final observation for a slot in this utterance can be current.
    latest = {}
    for entry in entries:
        if not isinstance(entry, dict) or entry.get("kind") not in _KINDS:
            continue
        slot, text = entry.get("slot"), entry.get("text")
        if not isinstance(slot, str) or not isinstance(text, str):
            continue
        slot, text = slot.strip(), text.strip()
        if not 1 <= len(slot) <= 80 or not 1 <= len(text) <= 160 or "\0" in slot or "\0" in text:
            continue
        latest.pop(slot, None)
        latest[slot] = (entry["kind"], text)
    return latest


class AutoStore:
    """Use only the station key. Never project through AssistantStore.household()."""

    def __init__(self, store):
        self.store = store
        self.db = store.db
        self.db.execute("""
            CREATE TABLE IF NOT EXISTS auto_memory (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                device TEXT NOT NULL, kind TEXT NOT NULL, text TEXT NOT NULL,
                slot TEXT NOT NULL, created REAL NOT NULL,
                UNIQUE(device, slot)
            )
        """)

    def enabled(self, device) -> bool:
        return _station(device) and self.store.setting(device, _SETTING, True) is True

    def set_enabled(self, device, value: bool):
        if _station(device) and isinstance(value, bool):
            self.store.set_setting(device, _SETTING, value)

    def rows(self, device) -> list[dict]:
        if not _station(device):
            return []
        return [dict(r) for r in self.db.execute("SELECT * FROM auto_memory WHERE device=? ORDER BY id DESC", (device,))]

    @contextmanager
    def _write(self):
        # Take the SQLite writer lock before checking settings and snapshots.
        # Preserve an enclosing transaction on the shared connection, if any.
        if not self.db.in_transaction:
            with self.db:
                self.db.execute("BEGIN IMMEDIATE")
                yield
            return
        self.db.execute("SAVEPOINT auto_memory_write")
        try:
            yield
        except BaseException:
            self.db.execute("ROLLBACK TO auto_memory_write")
            raise
        finally:
            self.db.execute("RELEASE auto_memory_write")

    def save(self, device, entries: list[dict]) -> list[dict]:
        if not _station(device) or not (latest := _batch(entries)):
            return []
        with self._write():
            if not self.enabled(device) or self.store.setting(device, "private", False):
                return []
            current = self.rows(device)
            known = {r["slot"]: (r["kind"], r["text"]) for r in current}
            changes = [(slot, kind, text) for slot, (kind, text) in latest.items() if known.get(slot) != (kind, text)]
            saved = []
            for slot, kind, text in changes[-LIMIT:]:
                created = time.time()
                # A new id is the revision token. REPLACE removes the prior row,
                # including on a return to the same value after a correction.
                cur = self.db.execute(
                    "INSERT OR REPLACE INTO auto_memory(device, kind, text, slot, created) VALUES (?,?,?,?,?)",
                    (device, kind, text, slot, created),
                )
                saved.append(dict(id=cur.lastrowid, device=device, kind=kind, text=text, slot=slot, created=created))
            if len(current) + len(saved) > LIMIT:
                self.db.execute(
                    """DELETE FROM auto_memory WHERE device=? AND id IN
                       (SELECT id FROM auto_memory WHERE device=? ORDER BY id DESC LIMIT -1 OFFSET ?)""",
                    (device, device, LIMIT),
                )
            return saved

    def forget(self, device, rows: list[dict]) -> bool:
        return self._delete(device, rows, everything=False)

    def clear(self, device, rows: list[dict]) -> bool:
        return self._delete(device, rows, everything=True)

    def _delete(self, device, rows, *, everything):
        if not _station(device) or not rows:
            return False
        with self._write():
            current = {r["id"]: r for r in self.rows(device)}
            for row in rows:
                if not isinstance(row, dict) or type(row.get("id")) is not int or current.pop(row["id"], None) != row:
                    return False
            if everything and current:
                return False
            self.db.executemany("DELETE FROM auto_memory WHERE device=? AND id=?", ((device, row["id"]) for row in rows))
            return True
