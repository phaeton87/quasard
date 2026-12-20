"""Storage boundaries for local speech memory, using only temporary synthetic data."""

import sqlite3
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from alice_server.assistant_store import AssistantStore
from alice_server.auto_store import AutoStore


def fact(slot, text, kind="fact"):
    return {"kind": kind, "text": text, "slot": slot}


COFFEE = fact("taste:кофе", "Мне нравится кофе", "preference")
NO_COFFEE = fact("taste:кофе", "Я больше не люблю кофе", "preference")
SHELF = fact("plan:полка", "Сделать книжную полку", "idea")


class AutoStoreTests(unittest.TestCase):
    def setUp(self):
        directory = self.enterContext(tempfile.TemporaryDirectory())
        self.path = Path(directory) / "assistant.sqlite3"
        self.open_store()

    def open_store(self):
        self.store = AssistantStore(self.path)
        self.addCleanup(self.store.db.close)
        self.auto = AutoStore(self.store)

    def test_restart_keeps_only_current_version_and_never_reuses_identity(self):
        first = self.auto.save("speaker", [COFFEE])[0]
        self.assertEqual(self.auto.save("speaker", [COFFEE, COFFEE]), [])
        self.assertEqual(self.auto.rows("speaker"), [first])
        current = self.auto.save("speaker", [NO_COFFEE])[0]
        self.assertGreater(current["id"], first["id"])
        self.assertEqual(self.store.db.execute("SELECT count(*) FROM auto_memory").fetchone()[0], 1)
        self.auto.set_enabled("other", False)
        self.store.db.close()
        self.open_store()
        self.assertEqual(self.auto.rows("speaker"), [current])
        self.assertFalse(self.auto.enabled("other"))
        self.assertFalse(self.auto.forget("speaker", [first]))
        self.assertTrue(self.auto.forget("speaker", [current]))
        self.store.db.close()
        self.open_store()
        self.assertFalse(self.auto.rows("speaker"))
        self.assertGreater(self.auto.save("speaker", [COFFEE])[0]["id"], current["id"])

    def test_exact_station_only_not_account_household_or_shared_memory(self):
        self.store.connected = lambda: ("speaker",)
        with self.store.db:
            self.store.db.execute("INSERT INTO accounts VALUES (?,?,?,?,?)", ("phone", "", "user", "", 1))
        self.store.add_memory("acc:phone", "fact", "Общая память")
        self.store.add_item("speaker", "note", "Общая заметка")
        self.assertEqual(self.auto.rows("speaker"), [])
        rows = self.auto.save("speaker", [COFFEE])
        second = self.auto.save("Speaker", [NO_COFFEE])
        for invalid in ("acc:phone", "panel", "panel-hash", "panel:test", "unknown", "", " ", None):
            with self.subTest(invalid=invalid):
                self.auto.set_enabled(invalid, True)
                self.assertFalse(self.auto.enabled(invalid))
                self.assertFalse(self.auto.save(invalid, [SHELF]))
                self.assertFalse(self.auto.rows(invalid))
                self.assertFalse(self.auto.clear(invalid, rows))
                self.assertFalse(self.auto.forget(invalid, rows))
        self.assertFalse(self.auto.forget("Speaker", rows))
        self.assertEqual(self.auto.rows("Speaker"), second)
        self.assertEqual(self.auto.rows("speaker"), rows)
        self.assertEqual([r["title"] for r in self.store.memories("acc:phone")], ["Общая память"])
        self.assertEqual([r["title"] for r in self.store.items("speaker")], ["Общая заметка"])
        self.assertFalse(self.store.history("speaker"))
        self.assertFalse(self.store.context("speaker"))
        self.assertFalse(self.store.db.execute("SELECT 1 FROM settings WHERE name='auto_memory_enabled'").fetchone())

    def test_private_and_disabled_suppress_new_observations_and_replacements(self):
        self.assertTrue(self.auto.enabled("speaker"))
        original = self.auto.save("speaker", [COFFEE])
        self.store.set_setting("speaker", "private", True)
        self.assertFalse(self.auto.save("speaker", [NO_COFFEE, SHELF]))
        self.assertEqual(self.auto.rows("speaker"), original)
        self.auto.set_enabled("speaker", False)
        self.store.set_setting("speaker", "private", False)
        self.assertFalse(self.auto.save("speaker", [NO_COFFEE]))
        self.assertEqual(self.auto.rows("speaker"), original)
        self.assertTrue(self.auto.enabled("other"))
        self.assertTrue(self.auto.clear("speaker", original))
        self.auto.set_enabled("speaker", True)
        self.assertEqual(self.auto.rows("speaker"), [])
        self.assertTrue(self.auto.save("speaker", [SHELF]))

    def test_bulk_delete_checks_complete_snapshots_under_competing_writer(self):
        self.auto.save("speaker", [COFFEE, SHELF])
        before = self.auto.rows("speaker")
        peer = AssistantStore(self.path)
        self.addCleanup(peer.db.close)
        other = AutoStore(peer)
        other.save("speaker", [NO_COFFEE])
        current = other.rows("speaker")
        self.assertFalse(self.auto.forget("speaker", before))
        self.assertFalse(self.auto.clear("speaker", before))
        self.assertFalse(self.auto.forget("speaker", [dict(current[0], text="Изменено")]))
        self.assertFalse(self.auto.forget("speaker", [current[0], current[0]]))
        self.assertFalse(self.auto.clear("speaker", current[:1]))
        self.assertEqual(other.rows("speaker"), current)
        other.save("speaker", [fact("trip", "В отпуск едем в июне", "decision")])
        self.assertFalse(self.auto.clear("speaker", current))
        self.assertTrue(self.auto.forget("speaker", current))
        self.assertEqual([r["slot"] for r in other.rows("speaker")], ["trip"])

    def test_last_update_in_batch_wins_cap_and_station_independence(self):
        untouched = self.auto.save("other", [COFFEE])
        with patch("alice_server.auto_store.time.time", return_value=100.0):
            changed = self.auto.save("speaker", [COFFEE, SHELF, NO_COFFEE])
            self.assertEqual(len(changed), 2)
            self.assertEqual([r["text"] for r in self.auto.rows("speaker")], [NO_COFFEE["text"], SHELF["text"]])
            self.assertFalse(self.auto.save("speaker", [COFFEE, NO_COFFEE]))
            changed = self.auto.save("speaker", [fact(str(n), f"Факт {n}") for n in range(120)])
        rows = self.auto.rows("speaker")
        self.assertEqual(len(changed), 100)
        self.assertEqual({r["id"] for r in changed}, {r["id"] for r in rows})
        self.assertEqual([r["slot"] for r in rows], [str(n) for n in range(119, 19, -1)])
        self.assertEqual(self.auto.rows("other"), untouched)
        self.assertTrue(self.auto.clear("speaker", rows))
        self.assertEqual(self.auto.rows("other"), untouched)

    def test_sql_failure_rolls_back_replacement_and_prior_insert(self):
        original = self.auto.save("speaker", [COFFEE])
        self.store.db.execute("""CREATE TEMP TRIGGER reject_insert BEFORE INSERT ON auto_memory
            WHEN new.slot='broken' BEGIN SELECT RAISE(ABORT,'synthetic failure'); END""")
        with self.assertRaises(sqlite3.IntegrityError):
            self.auto.save("speaker", [SHELF, NO_COFFEE, fact("broken", "Ошибка")])
        self.assertEqual(self.auto.rows("speaker"), original)

    def test_nested_writes_never_commit_or_undo_caller_work(self):
        initial = self.auto.save("speaker", [COFFEE])
        db = self.store.db
        db.execute("""CREATE TEMP TRIGGER reject_shelf BEFORE INSERT ON auto_memory
            WHEN new.slot='plan:полка' BEGIN SELECT RAISE(ABORT,'synthetic failure'); END""")
        db.execute("INSERT INTO settings VALUES ('speaker','unrelated','true')")
        with self.assertRaises(sqlite3.IntegrityError):
            self.auto.save("speaker", [NO_COFFEE, SHELF])
        self.assertTrue(db.in_transaction)
        self.assertTrue(self.store.setting("speaker", "unrelated"))
        self.assertEqual(self.auto.rows("speaker"), initial)
        self.assertTrue(self.auto.clear("speaker", initial))
        db.rollback()
        self.assertFalse(self.store.setting("speaker", "unrelated"))
        self.assertEqual(self.auto.rows("speaker"), initial)

    def test_same_text_returning_after_correction_does_not_revive_old_confirmation(self):
        with patch("alice_server.auto_store.time.time", return_value=100.0):
            initial = self.auto.save("speaker", [COFFEE])
            self.auto.save("speaker", [NO_COFFEE])
            final = self.auto.save("speaker", [COFFEE])
        self.assertFalse(self.auto.clear("speaker", initial))
        self.assertFalse(self.auto.forget("speaker", initial))
        self.assertEqual(self.auto.rows("speaker"), final)

    def test_invalid_facts_do_not_pollute_storage(self):
        invalid = [
            None,
            {},
            fact(" ", "Пустой ключ"),
            fact("x", ""),
            fact("x", "текст", "history"),
            fact("x", "a" * 161),
            fact("x" * 81, "текст"),
            fact("x", None),
        ]
        self.assertEqual(self.auto.save("speaker", invalid), [])
        self.assertEqual(self.auto.rows("speaker"), [])
