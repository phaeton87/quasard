"""Real voice dispatch and prompt assembly, with entirely synthetic devices and model."""

import time
import unittest
from unittest.mock import AsyncMock

from alice_server.llm import Dialog
from alice_server.spoken_dialogue import SpokenDialogue
from tests import test_voice_intent as fixture


class SpokenTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.v = fixture.VoiceIntentTests()
        self.v.addCleanup, self.v.addAsyncCleanup = self.addCleanup, self.addAsyncCleanup
        await self.v.asyncSetUp()
        self.s = self.v.session
        self.a = self.v.f.a
        self.a.memory.embedder = None
        self.a.svc.connections = {"speaker": {self.s}}
        self.store = self.a.store
        self.model = []
        self.n = 0
        self.d = self.s.svc.dialog = Dialog(self.s.cfg.llm)
        self.d.assistant = self.a
        self.d._internet_context = AsyncMock(return_value="")
        self.addAsyncCleanup(self.d._client.aclose)
        self.response = "Для начала измерь ширину ниши."

        async def reply(messages, session_id=None, *, effort="none", incremental=False):
            self.assertEqual(effort, "none")
            self.model.append((messages(False), messages(True)))
            yield False, self.response

        self.d._reply = reply
        self.d._local_cache = lambda: True
        self.d._system_prompt = lambda: "Тест"
        self.d.cfg.semantic_commands = False

    async def asyncTearDown(self):
        self.s._music_command.assert_not_called()
        self.v.f.emby.execute.assert_not_called()
        self.s.svc.vacuum.execute.assert_not_called()
        self.s.svc.lotok.clean.assert_not_called()

    async def ask(self, text):
        self.n += 1
        self.s.spoken.clear()
        await self.s._answer(f"voice{self.n}", f"request{self.n}", self.n, text)
        return self.v.f.said()

    async def test_ambiguous_numbers_do_not_select_or_delete_and_next_page_remains_local(self):
        for name in ("спальня", "кабинет", "кухня"):
            self.a.memory.add("speaker", "idea", "полка, " + name)
        for number in ("номер один два", "1 2", "номер первый второй", "один, два"):
            await self.ask("Покажи память")
            await self.ask("Удали из памяти " + number)
            self.assertEqual(len(self.store.memories("speaker")), 3)
        self.assertIn("что ещё", await self.ask("Что ты помнишь про полку?"))
        self.assertIn("спальня", await self.ask("Что ещё?"))
        self.assertFalse(self.model)

    async def test_voice_place_correction_source_and_unrelated_command(self):
        await self.ask("Я положил ключи от машины на полку")
        self.assertTrue(self.s.spoken[-1]["listen"])
        self.assertIn("ящике", await self.ask("Нет, в нижнем ящике"))
        place = await self.ask("А где мои ключи от машины?")
        self.assertIn("в нижнем ящике", place)
        self.assertNotIn("полку", place)
        self.assertIn("голосом", await self.ask("Откуда ты это знаешь?"))
        await self.ask("Составь поручение, завтра в 18:00 убери кухню")
        self.assertTrue(self.store.context("speaker").get("work_draft"))
        self.assertFalse(self.model)

    async def test_save_preview_restart_pick_up_topic_and_discuss(self):
        self.assertIn("ниши", await self.ask("Как сделать полку для книг?"))
        preview = await self.ask("Сохрани разговор как полка")
        self.assertIn("общую память", preview)
        self.assertIn("ниши", preview)
        self.assertFalse(self.store.memories("speaker"))
        self.assertIn("Сохранила тему", await self.ask("Сохрани в память"))
        self.assertEqual(len(self.store.memories("speaker")), 1)
        self.s.session_id = "another"
        self.store.forget_history("speaker")
        self.d.reset("speaker")
        self.assertIn("обсудим", await self.ask("Вернёмся к разговору про полку"))
        self.response = "Начни с чертежа."
        self.assertIn("чертежа", await self.ask("Да, давай"))
        self.assertEqual(len(self.model), 2)
        for messages in self.model[-1]:
            self.assertIn("ширину ниши", messages[-1]["content"])
            self.assertNotIn("ширину ниши", messages[0]["content"])
        self.assertTrue(self.s.spoken[-1]["listen"])
        self.assertEqual(self.d._internet_context.await_count, 1)

    async def test_confirmation_is_one_turn_scoped_and_must_be_explicit(self):
        await self.ask("Как сделать полку для книг?")
        for interruption in ("не сохраняй", "сохрани в память?", "сколько времени", "давай о другом"):
            with self.subTest(interruption=interruption):
                await self.ask("Как сделать полку для книг?")
                await self.ask("Сохрани разговор как полка")
                await self.ask(interruption)
                await self.ask("Сохрани в память")
                self.assertFalse(self.store.memories("speaker"))
        await self.ask("Как сделать полку для книг?")
        await self.ask("Запомни мои слова")
        self.s._thread().clip.expires = time.monotonic() - 1
        await self.ask("Сохрани в память")
        self.assertFalse(self.store.memories("speaker"))
        await self.ask("Запомни мои слова")
        self.s.session_id = "another"
        await self.ask("Сохрани в память")
        self.assertFalse(self.store.memories("speaker"))

    async def test_selection_invalidated_while_speaking(self):
        ident = self.a.memory.add("speaker", "idea", "полка для книг")
        self.assertIn("обсудим", await self.ask("Продолжим идею с полкой"))
        self.store.delete_memory(ident, "speaker")
        self.assertIn("Уточни", await self.ask("Да"))
        self.assertFalse(self.model)

    async def test_only_relevant_explicit_memory_is_sent_to_either_model(self):
        self.store.add_memory("speaker", "fact", "закрытая строка про багаж")
        self.store.add_memory("speaker", "fact", "закрытая строка про полку", source="history")
        self.store.add_memory("speaker", "fact", "полку сделать закрытой", source="panel", provenance="import")
        self.store.add_memory("speaker", "fact", "полку делаем из дуба")
        self.store.remember_turn("speaker", "запомни старое место", "старый адрес")
        self.store.set_context("speaker", other_id="закрытый идентификатор")
        await self.ask("Какую полку сделать?")
        for messages in self.model[-1]:
            self.assertNotIn("закрыт", str(messages))
            self.assertNotIn("старый адрес", str(messages))
            self.assertIn("из дуба", messages[-1]["content"])
            self.assertNotIn("из дуба", messages[0]["content"])

    async def test_follow_up_is_streamed_not_rerouted_or_saved_as_a_command(self):
        await self.ask("Как сделать полку для книг?")
        for request, hint in (
            ("Объясни попроще", "бытовой пример"),
            ("А можно пример?", "конкретный пример"),
            ("Нет, я имел в виду выключи телевизор", "поправка"),
            ("Расскажи подробнее", "новую деталь"),
        ):
            with self.subTest(request=request):
                self.assertIn("ниши", await self.ask(request))
                for messages in self.model[-1]:
                    self.assertIn("полку для книг", str(messages))
                    self.assertIn(hint, str(messages))
                self.assertTrue(self.s.spoken[-1]["listen"])
        self.assertEqual(self.d._internet_context.await_count, 1)
        self.assertFalse(self.store.memories("speaker"))

    async def test_topic_pause_clear_and_privacy(self):
        await self.ask("Как сделать полку для книг?")
        self.s._clear_offers()
        self.assertIn("полку", await self.ask("На чём мы остановились?"))
        self.s._thread().updated -= 3600
        self.assertNotIn("полку", await self.ask("На чём мы остановились?"))
        await self.ask("Как сделать полку для книг?")
        await self.ask("Давай сменим тему")
        await self.ask("Почему море синее?")
        self.assertNotIn("полку", str(self.model[-1]))
        await self.ask("Включи приватный режим")
        self.store.add_memory("speaker", "fact", "полку делаем из дуба")
        await self.ask("Как сделать полку для книг?")
        self.assertNotIn("из дуба", str(self.model[-1]))
        self.assertIn("приватном", await self.ask("Сохрани разговор как полка"))
        self.assertFalse(self.s._thread().turns)
        self.assertFalse(self.store.history("speaker"))
        await self.ask("Выключи приватный режим")
        self.assertNotIn("полку", await self.ask("На чём мы остановились?"))

    async def test_earlier_confirmation_and_web_search_cannot_consume_answers_to_memory(self):
        from alice_server.command_plan import Plan

        self.a.memory.add("speaker", "idea", "полка для книг")
        self.s._command_offer = (
            self.s.session_id,
            time.monotonic() + 40,
            "event",
            Plan(command="убери кухню", action=True, voice_only=True),
        )
        self.s._search_offer = (self.s.session_id, time.monotonic() + 30)
        self.assertIn("обсудим", await self.ask("Продолжим идею с полкой"))
        self.assertIsNone(self.s._command_offer)
        self.assertIsNone(self.s._search_offer)
        self.assertIn("ниши", await self.ask("Да"))
        await self.ask("А если сделать её из фанеры?")
        for messages in self.model[-1]:
            self.assertIn("полка для книг", messages[-1]["content"])
        self.assertEqual(self.d._internet_context.await_count, 0)
        self.assertFalse(self.store.plans("speaker"))

    async def test_all_resets_and_timeouts_break_the_chain(self):
        for text in ("Сбрось контекст", "Начнём сначала", "Новый диалог", "Давай сменим тему", "истечение срока"):
            with self.subTest(text=text):
                await self.ask("Как сделать полку для книг?")
                self.store.remember_turn("speaker", "вопрос из истории", "старое место")
                if text == "истечение срока":
                    self.s._thread().updated -= 3600
                else:
                    await self.ask(text)
                before = len(self.model)
                reply = await self.ask("Расскажи подробнее")
                self.assertIn("тему", reply)
                self.assertEqual(before, len(self.model))
                self.assertFalse(self.s._thread().turns)

    async def test_no_bookmark_from_quoted_confirm_or_composite_command(self):
        await self.ask("Как сделать полку для книг?")
        for phrase in ('"сохрани в память"', "Сохрани в память и выключи телевизор"):
            self.assertIn("общую память", await self.ask("Сохрани этот разговор"))
            self.assertIn("Ничего не записала", await self.ask(phrase))
            self.assertEqual(self.store.memories("speaker"), [])
        await self.ask("Сохрани в память идею о книжной полке")
        self.assertEqual(self.store.memories("speaker")[0]["kind"], "idea")

    def test_interruption_preserves_question_without_the_buffered_tail(self):
        for finished in (True, False):
            with self.subTest(finished=finished):
                thread = SpokenDialogue("s", "d")
                turn = thread.begin("Как сделать полку?", self.s.cfg.llm)
                turn.audio = True
                turn.delivered = [(time.monotonic() - 2, "Уже сказано."), (time.monotonic() + 4, "Скрытый хвост.")]
                if finished:
                    thread.finish(turn, "Полный ответ")
                thread.interrupt()
                if not finished:
                    thread.finish(turn, "Поздний ответ")
                follow = thread.begin("Нет, я про кухню.", self.s.cfg.llm)
                self.assertIn("полку", str(follow.history))
                self.assertIn("Уже сказано", str(follow.history))
                self.assertNotIn("хвост", str(follow.history))
                self.assertNotIn("ответ", str(follow.history))
                self.assertIn("перебили", follow.style)


class LiveSettingsTests(unittest.IsolatedAsyncioTestCase):
    async def test_station_privacy_from_panel_invalidates_live_and_pending_turns(self):
        from tests import test_household

        fx = test_household.HouseholdTests()
        fx.addCleanup, fx.addAsyncCleanup = self.addCleanup, self.addAsyncCleanup
        await fx.asyncSetUp()
        self.a, self.s = fx.a, fx.v.session
        thread = self.s._thread()
        self.a.record("speaker", "прошлый вопрос", "прошлый ответ")
        turn = thread.begin("секретная тема", self.s.cfg.llm)
        thread.finish(turn, "секретная тема")
        pending = thread.begin("текущий вопрос", self.s.cfg.llm)
        self.s._answer_users = {("test", "1"): "текущий вопрос"}
        await fx.post(fx.phone, "settings", station_private=True)
        self.assertFalse(self.s._answer_users)
        self.a.record("speaker", "приватный вопрос", "приватный ответ")
        self.assertNotIn("speaker", self.a.last_answers)
        self.assertNotIn("секретная", await fx.say("На чём мы остановились?"))
        await fx.post(fx.phone, "settings", station_private=False)
        thread.finish(pending, "запоздалый ответ")
        self.assertFalse(thread.turns)
        self.assertFalse(self.a.store.history("speaker"))
        self.assertNotIn("приватный", await fx.say("Повтори"))
