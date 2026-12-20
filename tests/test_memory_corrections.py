"""Household memory edits against temporary SQLite with no external services."""

import json
import time
import unittest
from unittest.mock import AsyncMock

from tests import test_memory as fixture
from tests import test_workspace as panel


class CorrectionTests(unittest.IsolatedAsyncioTestCase):
    asyncSetUp = fixture.MemoryVoiceTests.asyncSetUp

    async def say(self, text, dialog="room"):
        reply = await self.a.handle("s", text, dialog=dialog)
        return reply.text if reply else ""

    def active(self):
        return self.a.store.memories("s")

    def expire(self):
        self.a.store.set_context("s", **dict(self.a.store.context("s"), ts=time.time() - 90))

    async def test_identical_panel_submissions_use_one_id_but_distinct_bookmarks_survive(self):
        store = self.a.store

        def bookmark(device, body):
            return store.add_memory(device, "idea", "Полка", body, source="panel", meta={"bookmark": True})

        first = bookmark("s", "дуб")
        self.assertEqual(first, bookmark("s", "дуб"))
        self.assertNotEqual(first, bookmark("s", "сосна"))
        self.assertNotEqual(first, bookmark("other", "дуб"))
        self.assertEqual(len(self.active()), 2)

    async def test_moving_an_object_twice_keeps_one_location_and_correct_preposition(self):
        answer = await self.say("Я положил ключи от машины на полку")
        self.assertIn("на полку", answer)
        self.assertNotIn("в полку", answer)
        original = self.active()[0]
        self.a.store.set_memory_vec(original["id"], "fake", 1, b"1234")
        await self.say("Нет, в нижнем ящике")
        await self.say("Точнее, под столом")
        current = self.active()[0]
        for field in ("title", "body"):
            self.assertIn("ключи от машины", current[field])
            self.assertIn("под столом", current[field])
            self.assertNotIn("полку", current[field])
            self.assertNotIn("ящике", current[field])
        self.assertEqual(current["kind"], "place")
        self.assertFalse(self.a.store.memory_vecs("fake"))
        await self.say("Я оставил ключи от машины на тумбе")
        await self.say("Я оставила ключи от дома в сумке")
        self.assertEqual(len(self.active()), 2)
        self.assertIn("на тумбе", self.active()[0]["body"])
        self.assertIn("от дома", self.active()[1]["body"])

    async def test_duplicate_commands_and_ideas_preferences(self):
        for _ in range(2):
            await self.say("Запомни идею: сделать полку на кухне")
            await self.say("Запомни, что я предпочитаю чай без сахара")
            await self.say("Мы решили поехать на море")
        self.assertEqual([r["kind"] for r in self.active()], ["idea", "preference", "decision"])
        self.assertEqual(len(self.a.store.memories("s", statuses=("active", "superseded"))), 3)
        await self.say("Не предлагай фильмы про вампиров")
        await self.say("Нет, фильмы про зомби")
        row = self.active()[-1]
        self.assertTrue(json.loads(row["meta"])["negative"])
        self.assertIn("не предлагать", row["title"])
        self.assertNotIn("вампиров", row["body"])

    async def test_alias_or_semantic_match_does_not_authorize_a_write(self):
        await self.say("Запомни летние каникулы у моря")
        original = self.active()
        self.a.memory.search = AsyncMock(side_effect=AssertionError("No semantic write selection"))
        await self.say("забудь отпуск")
        await self.say("исправь запись отпуск на поездку в горы")
        await self.say("забудь каникулы?")
        self.assertEqual(self.active(), original)
        self.a.memory.search.assert_not_awaited()

    async def test_stale_and_foreign_snapshots_cannot_change_the_current_version(self):
        store = self.a.store
        mid = store.add_memory("s", "fact", "паспорт", "паспорт в шкафу", "panel", "import", {"tag": 9})
        old = store.memory(mid, "s")
        self.assertIsNone(self.a.memory.supersede(old, "other", "fact", "чужой"))
        new_id = self.a.memory.supersede(old, "s", "fact", "паспорт в сумке", "паспорт в сумке")
        self.assertIsNone(self.a.memory.supersede(old, "s", "fact", "просроченный"))
        self.assertFalse(self.a.memory.forget("s", mid))
        row = store.memory(new_id, "s")
        self.assertEqual((row["provenance"], row["source"], json.loads(row["meta"])), ("import", "panel", {"tag": 9}))
        self.assertEqual(len(self.active()), 1)
        self.assertTrue(self.a.memory.forget("s", new_id))
        self.assertIsNone(store.memory_row(mid))

    async def test_panel_edits_invalidate_the_vector_and_voice_correction(self):
        await self.say("Запомни ключи в шкафу")
        mid = self.active()[0]["id"]
        store = self.a.store
        store.set_memory_vec(mid, "model", 1, b"1234")
        store.update_memory(mid, "other", title="не моя запись")
        self.assertIn(mid, store.memory_vecs("model"))
        store.update_memory(mid, "s", title="ключи в сумке", body="ключи в сумке")
        self.assertNotIn(mid, store.memory_vecs("model"))
        await self.say("нет, в ящике")
        self.assertEqual(self.active()[0]["title"], "ключи в сумке")

    async def test_ambiguous_delete_is_scoped_to_the_spoken_choices(self):
        for thing in ("машины", "дома"):
            await self.say(f"я положил ключи от {thing} в коробку")
        self.assertIn("номер", await self.say("забудь ключи"))
        ctx = self.a.store.context("s")
        selected = ctx["memory_list"]["ids"][1]
        await self.say("вторую", dialog="another")
        self.assertEqual(len(self.active()), 2)
        await self.say("вторую")
        self.assertIsNone(self.a.store.memory(selected, "s"))
        self.assertEqual(len(self.active()), 1)

    async def test_expired_and_changed_choices_cannot_correct_records(self):
        for name in ("дома", "машины"):
            await self.say(f"я оставил ключи от {name} на столе")
        request = "исправь память ключи на в сумке"
        await self.say(request)
        self.assertEqual(self.a.store.context("s")["pending"], "memory_fix")
        self.expire()
        await self.say("один")
        self.assertTrue(all("на столе" in r["title"] for r in self.active()))
        await self.say(request)
        mid = self.a.store.context("s")["memory_list"]["ids"][0]
        self.a.store.update_memory(mid, "s", title="ключи в ящике", body="ключи в ящике")
        await self.say("один")
        self.assertEqual(self.a.store.memory(mid, "s")["title"], "ключи в ящике")

    async def test_displayed_page_not_global_row_order_defines_numbers(self):
        ids = [self.a.memory.add("s", "fact", f"текст {i}") for i in range(14)]
        await self.say("удали из памяти номер 1")
        self.assertEqual(len(self.active()), 14)
        await self.say("покажи память")
        await self.say("удали из памяти номер 1")
        self.assertEqual([r["id"] for r in self.active()], ids[:2] + ids[3:])
        await self.say("покажи память")
        self.expire()
        await self.say("удали из памяти номер 2")
        self.assertEqual(len(self.active()), 13)

    async def test_explicit_location_fact_updates_only_the_same_subject(self):
        await self.say("запомни, что ключи от машины в ящике")
        await self.say("запомни ключи от дома в шкафу")
        await self.say("запомни ключи от машины на полке")
        self.assertEqual([r["title"] for r in self.active()], ["ключи от дома в шкафу", "ключи от машины на полке"])
        self.assertNotIn("ящике", self.active()[-1]["body"])

    async def test_list_number_never_crosses_panel_sessions_or_other_topics(self):
        await self.say("запомни ключи в шкафу", "panel-one")
        await self.say("покажи память", "panel-one")
        await self.say("удали из памяти один", "panel-two")
        self.assertEqual(len(self.active()), 1)
        await self.say("сколько сейчас времени", "panel-one")
        await self.say("удали из памяти один", "panel-one")
        self.assertEqual(len(self.active()), 1)
        await self.say("покажи память", "panel-one")
        await self.say("удали из памяти один", "panel-one")
        self.assertEqual(self.active(), [])

    async def test_contradictory_selection_is_not_a_deletion(self):
        await self.say("я оставил ключи от машины в сумке")
        await self.say("я оставил ключи от дома на тумбе")
        expected = self.active()
        await self.say("забудь ключи")
        await self.say("исправь первую")
        self.assertEqual(self.active(), expected)

    async def test_clear_requires_exact_confirmation_same_dialog_and_unchanged_snapshot(self):
        other = self.a.memory.add("other", "fact", "чужая запись")
        await self.say("запомни ключи в ящике")
        await self.say("нет, в шкафу")
        self.a.store.add_item("s", "note", "не трогать")
        clear = "удали всю память"
        confirm = "подтверждаю очистку памяти"
        for unsafe in ("да", confirm + "?", "нет", "подтверждаю"):
            await self.say(clear)
            await self.say(unsafe)
            self.assertEqual(len(self.active()), 1)
        await self.say(clear)
        await self.say(confirm, "another")
        self.assertEqual(len(self.active()), 1)
        self.expire()
        await self.say(confirm)
        self.assertEqual(len(self.active()), 1)
        await self.say(clear)
        self.a.memory.add("s", "idea", "поездка")
        await self.say(confirm)
        self.assertEqual(len(self.active()), 2)
        await self.say(clear)
        await self.say(confirm)
        self.assertFalse(self.a.store.memories("s", statuses=("superseded", "active")))
        self.assertIsNotNone(self.a.store.memory(other, "other"))
        self.assertEqual(len(self.a.store.items("s", "note")), 1)


class PanelCorrections(unittest.IsolatedAsyncioTestCase):
    asyncSetUp = panel.WorkspaceTests.asyncSetUp
    login = panel.WorkspaceTests.login
    ask = panel.WorkspaceTests.ask

    async def test_source_is_the_panel_for_new_and_corrected_records(self):
        await self.ask(self.phone, 1, text="Я положил ключи от машины на полку")
        self.assertEqual(self.store.memories("speaker")[0]["source"], "panel")
        await self.ask(self.phone, 2, text="Нет, в нижнем ящике")
        row = self.store.memories("speaker")[0]
        self.assertIn("нижнем ящике", row["body"])
        self.assertEqual(row["source"], "panel")
        await self.ask(self.phone, 3, text="Где мои ключи от машины?")
        result = await self.ask(self.phone, 4, text="Откуда ты это знаешь?")
        self.assertIn("в панели", str(result))
        self.assertFalse(self.v.model)

    async def test_same_account_different_sessions_cannot_answer_for_each_other(self):
        other = await self.login("admin")
        await self.ask(self.phone, 1, text="запомни ключи в ящике")
        await self.ask(other, 2, text="нет, в шкафу")
        self.assertEqual(self.store.memories("speaker")[0]["title"], "ключи в ящике")
        await self.ask(self.phone, 3, text="покажи память")
        await self.ask(other, 4, text="удали из памяти один")
        self.assertEqual(len(self.store.memories("speaker")), 1)
        await self.ask(self.phone, 5, text="удали из памяти один")
        self.assertEqual(self.store.memories("speaker"), [])
        self.assertFalse(self.v.model)
