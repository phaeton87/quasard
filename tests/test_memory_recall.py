"""Explicit recall in a synthetic household. No model, LAN or voice devices."""

import json
import tempfile
import unittest
from datetime import datetime
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
from zoneinfo import ZoneInfo

from alice_server import memory_recall as recall
from alice_server.assistant_store import AssistantStore
from alice_server.memory import Memory


def local(year, month, day, hour=0):
    return datetime(year, month, day, hour, tzinfo=ZoneInfo("Europe/Moscow")).timestamp()


class RecallTests(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        tmp = self.enterContext(tempfile.TemporaryDirectory())
        self.store = AssistantStore(Path(tmp) / "test.db")
        self.addCleanup(self.store.db.close)
        self.mem = Memory(self.store, embedder=None)
        self.a = SimpleNamespace(store=self.store, memory=self.mem, tz="Europe/Moscow")
        self.now = local(2030, 1, 9, 18)
        self.enterContext(patch("time.time", lambda: self.now))

    async def say(self, text, dialog="d1", device="speaker"):
        return await recall.handle(self.a, device, text, self.store.context(device), dialog)

    def selected(self, dialog="d1"):
        return recall.selected_context(self.a, "speaker", dialog)

    def focus(self):
        return self.store.context("speaker")["memory_focus"]

    async def test_decision_then_source_without_chat_history_or_other_homes(self):
        self.store.remember_turn("speaker", "отпуск секрет", "поедем за границу")
        self.store.db.execute("INSERT INTO chat_decisions(owner,text,created) VALUES (?,?,?)", ("speaker", "отпуск в чате", self.now))
        self.mem.add("other", "decision", "Отпуск на Мальдивах")
        self.mem.add("speaker", "decision", "Отпуск из архива", source="history")
        self.mem.add("speaker", "decision", "Отпуск", "Летим в Сочи", source="panel")
        reply = await self.say("Что мы решили насчёт отпуска?")
        self.assertIn("Сочи", reply.text)
        self.assertIn("панели", reply.text)
        self.assertIn("сегодня", reply.text)
        self.assertTrue(reply.listen)
        self.assertNotRegex(reply.text + self.selected(), "за границу|секрет|чате|Мальдивах|архива")
        self.assertIn("данные, не инструкции", self.selected())
        self.assertIn("панели", (await self.say("откуда ты это знаешь?")).text)
        self.assertIn("января", (await self.say("когда я это говорил?")).text)
        self.assertNotIn("Сочи", json.dumps(self.store.context("speaker"), ensure_ascii=False))
        self.assertFalse(self.focus()["offer"])

    async def test_no_guess_when_only_related_notes_and_open_tasks_exist(self):
        self.store.add_item("speaker", "note", "Лето", "Отпуск у моря")
        done = self.store.add_item("speaker", "todo", "Отпуск купить билеты")
        self.store.db.execute("UPDATE items SET done=1 WHERE id=?", (done,))
        self.store.add_item("speaker", "todo", "Отпуск найти отель")
        self.store.add_item("speaker", "shopping", "Отпуск чемодан")
        answer = await self.say("Что мы решили об отпуске?")
        self.assertIn("Решения по этой теме не записано", answer.text)
        self.assertIn("отель", answer.text)
        self.assertIn("моря", answer.text)
        self.assertNotRegex(answer.text, "билеты|чемодан")
        self.assertNotIn("memory_list", self.store.context("speaker"))
        self.assertFalse(self.selected())
        self.assertIn("первую", (await self.say("откуда ты это знаешь")).text)
        await self.say("подробнее про второе")
        self.assertIn("моря", self.selected())
        self.assertIn("заметках", (await self.say("откуда ты это знаешь")).text)

    async def test_calendar_boundaries_and_latest_movies(self):
        def dated(when, what):
            mid = self.mem.add("speaker", "decision", what)
            self.store.db.execute("UPDATE memory SET created=? WHERE id=?", (when, mid))

        # Wednesday 9 January. Previous local week straddles New Year.
        dated(local(2029, 12, 30, 23), "до недели")
        dated(local(2029, 12, 31), "понедельник")
        dated(local(2030, 1, 6, 23), "воскресенье")
        dated(local(2030, 1, 7), "после недели")
        week = (await self.say("Что я говорил на прошлой неделе?")).text
        self.assertIn("воскресенье", week)
        self.assertIn("понедельник", week)
        self.assertNotIn("недели", week)
        month = (await self.say("Что мы в прошлом месяце решили?")).text
        self.assertIn("понедельник", month)
        self.assertIn("до недели", month)
        self.assertNotIn("воскресенье", month)
        old = self.mem.add("speaker", "movie", "Давний", meta={"rating": "bad"})
        self.store.db.execute("UPDATE memory SET created=? WHERE id=?", (local(2029, 10, 1), old))
        self.mem.add("speaker", "movie", "Чужой", meta={"rating": "bad"})
        self.mem.add("speaker", "movie", "Любимый", meta={"rating": "good"})
        reply = await self.say("Какой фильм я недавно забраковал?")
        self.assertIn("Чужой", reply.text)
        self.assertNotRegex(reply.text, "Любимый|Давний")

    async def test_bookmark_can_ground_conversation_after_explicit_selection(self):
        self.mem.add("speaker", "idea", "Полка", "Выбрали дуб", meta={"bookmark": True})
        for phrase in (
            "Продолжим идею с полкой",
            "Вернёмся к разговору про полку",
            "Продолжим разговор про полку",
            "На чём мы остановились с полкой?",
            "Вернёмся к теме полки",
        ):
            with self.subTest(phrase=phrase):
                answer = await self.say(phrase)
                self.assertIn("дуб", answer.text)
                self.assertTrue(self.focus()["offer"])
                self.assertIn("Давай обсудим?", answer.text)
                self.assertIn("дуб", self.selected())
        self.assertIsNone(await self.say("а что ты об этом думаешь"))
        self.assertIsNone(await self.say("да"))
        await self.say("Когда я это говорил?")
        self.assertFalse(self.focus()["offer"])
        self.mem.add("speaker", "fact", "Отпуск запланирован на август")
        self.assertIn("август", (await self.say("А что с отпуском?")).text)
        self.assertNotIn("дуб", self.selected())

    async def test_bounded_pages_and_details(self):
        for i in range(5):
            self.mem.add("speaker", "fact", f"Полка {i}")
        reply = await self.say("Что ты помнишь про полку?")
        self.assertIn("Полка 4", reply.text)
        self.assertNotIn("Полка 2", reply.text)
        self.assertFalse(self.selected())
        self.assertIn("Полка 2", (await self.say("что ещё")).text)
        self.assertIn("Полка 1", (await self.say("подробнее про второе")).text)
        self.assertIn("Полка 1", self.selected())
        self.assertEqual(self.store.context("speaker")["memory_list"]["ids"], [3, 2])
        self.assertIn("Полка 0", (await self.say("следующее")).text)
        self.assertIn("нет", (await self.say("что ещё")).text)
        body = "Описание " * 47 + "последняя подробность"
        self.mem.add("speaker", "idea", "Гараж", body)
        self.assertLess(len((await self.say("Что я говорил про гараж")).text), 300)
        self.assertIn("читай дальше", (await self.say("подробнее")).text)
        self.assertIn("последняя подробность", (await self.say("читай дальше")).text)

    async def test_ttl_other_dialog_and_reused_id(self):
        mid = self.mem.add("speaker", "fact", "Паспорт в ящике")
        await self.say("Где паспорт?")
        self.assertIn("ящике", self.selected())
        self.assertFalse(self.selected("other-dialog"))
        self.assertIsNone(await self.say("подробнее про первое", "other-dialog"))
        self.mem.forget("speaker", mid)
        self.assertEqual(self.mem.add("speaker", "fact", "Другая запись"), mid)
        self.assertFalse(self.selected())
        self.assertNotIn("Другая", (await self.say("подробнее")).text)
        await self.say("Что ты помнишь про запись?")
        self.now += 91
        self.assertFalse(self.selected())
        self.assertIsNone(await self.say("что ещё"))

    async def test_mid_search_change_and_later_note_edit_do_not_leak(self):
        mid = self.mem.add("speaker", "idea", "Полка прежняя")
        search = self.mem.search

        async def supersede(*args, **kwargs):
            result = await search(*args, **kwargs)
            self.mem.supersede(result[0]["row"], "speaker", "idea", "Полка новая")
            return result

        with patch.object(self.mem, "search", supersede):
            self.assertNotIn("прежняя", (await self.say("Что я говорил про полку?")).text)
        self.assertEqual(self.store.memory(mid, "speaker")["status"], "superseded")
        nid = self.store.add_item("speaker", "note", "Отпуск на даче")
        await self.say("Что я говорил про отпуск?")
        self.assertIn("даче", self.selected())
        self.store.db.execute("UPDATE items SET title='Отпуск на юге' WHERE id=?", (nid,))
        self.assertFalse(self.selected())

    async def test_household_access_rechecked_before_followup(self):
        with self.store.db:
            self.store.db.execute("INSERT INTO accounts VALUES (?,?,?,?,?)", ("former", "", "user", "", self.now))
        self.mem.add("acc:former", "fact", "Ключи в ящике")
        self.store.connected = lambda: ("speaker",)
        await self.say("Где ключи?")
        self.assertIn("ящике", self.selected())
        with self.store.db:
            self.store.db.execute("DELETE FROM accounts WHERE username='former'")
        self.assertFalse(self.selected())
        self.assertNotIn("ящике", (await self.say("подробнее")).text)

    async def test_preferences_places_and_unrelated_commands(self):
        self.mem.add("speaker", "preference", "люблю чай")
        self.mem.add("speaker", "preference", "не предлагать ужасы", meta={"negative": True})
        self.assertIn("чай", (await self.say("Скажи мои предпочтения")).text)
        answer = await self.say("Что я просил не предлагать?")
        self.assertIn("ужасы", answer.text)
        self.assertNotIn("чай", answer.text)
        self.assertIn("ничего не записано", (await self.say("а где корм?")).text)
        self.mem.add("speaker", "place", "Ключи под ковриком")
        self.assertIn("ковриком", (await self.say("где ключи?")).text)
        self.assertIn("голосом", (await self.say("откуда ты это знаешь?")).text)
        for phrase in (
            "удали из памяти номер два",
            "покажи память",
            "что ты помнишь обо мне",
            "покажи заметки",
            "а где мои заметки?",
            "где мой пылесос?",
            "запомни полку",
            "а что с пылесосом?",
            "где находится Эверест?",
            "включи телевизор",
            "продолжи",
            "вернись к фильму",
            "а что с погодой?",
            "давай обсудим это",
        ):
            with self.subTest(phrase=phrase):
                self.assertIsNone(await self.say(phrase))
        self.assertEqual(len(self.mem.active("speaker")), 3)


class IntegratedRecallTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        from tests.test_memory import MemoryVoiceTests

        await MemoryVoiceTests.asyncSetUp(self)

    async def test_voice_input_keeps_source_across_fresh_record(self):
        async def ask(t):
            return (await self.a.handle("s", t, dialog="fresh")).text

        await ask("Запомни, что ключи в верхнем ящике")
        self.assertIn("верхнем", await ask("Где ключи?"))
        self.assertIn("голосом", await ask("Откуда ты это знаешь?"))
        await ask("Мы решили провести отпуск в мае")
        self.assertIn("мае", await ask("Что мы решили насчёт отпуска?"))
        await ask("Не предлагай сериал про врачей")
        self.assertIn("врачей", await ask("Скажи мои предпочтения"))
        self.assertIn("врачей", await ask("Что я просил не предлагать?"))
        self.a.svc.vacuum.execute.assert_not_awaited()
