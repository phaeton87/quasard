"""Station ASR entry -> local classification -> real prompt assembly, with synthetic adapters."""

import time
import unittest
from unittest.mock import patch

from alice_server import auto_extract, vacuum
from alice_server.auto_dialogue import AutomaticTurn
from tests import test_spoken_dialogue as voice


class AutomaticVoiceTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        await voice.SpokenTests.asyncSetUp(self)
        self.tokens = []

        async def tokens(messages, **kwargs):
            self.tokens.append(messages)
            yield '{"servings":1,"ingredients":[[10,"граммов кофе"]],"steps":["Отмерь воду."]}'

        self.d._tokens = tokens
        await self.d._client.aclose()

    asyncTearDown = voice.SpokenTests.asyncTearDown
    ask = voice.SpokenTests.ask

    def rows(self):
        return self.a.auto_memory.rows("speaker")

    async def test_personalises_a_fresh_session_without_adding_to_shared_or_panel_memory(self):
        await self.ask("Я предпочитаю кофе без сахара")
        self.assertEqual(len(self.rows()), 1)
        self.assertFalse(self.store.memories("speaker"))
        self.assertEqual(await self.a.relevant_memories("speaker", "кофе"), "")
        self.s.session_id = "second"
        await self.ask("Как приготовить кофе?")
        self.assertEqual(len(self.model), 2)
        self.assertFalse(self.tokens)
        for prompt in self.model[-1]:
            self.assertIn("кофе без сахара", prompt[-1]["content"])
            self.assertNotIn("кофе без сахара", prompt[0]["content"])
        self.assertIn("голосового разговора", await self.ask("Откуда ты это знаешь?"))
        self.assertNotIn("кофе", str(self.d._messages("speaker", "Как приготовить напиток?")))
        self.s.session_id = "third"
        await self.ask("Почему море синее?")
        self.assertNotIn("кофе", str(self.model[-1]))
        self.assertEqual(self.d._internet_context.await_count, 3)

    async def test_explicit_recipes_remain_in_cooking_mode(self):
        await self.ask("Я предпочитаю кофе без сахара")
        self.assertIn("Готовим кофе", await self.ask("Помоги приготовить кофе"))
        self.assertEqual(len(self.tokens), 1)
        self.assertNotIn("без сахара", str(self.tokens))
        self.assertEqual(len(self.model), 1)

    async def test_mine_is_not_a_mop_and_revision_replaces_the_old_value(self):
        self.assertIsNone(vacuum.match("Мой любимый цвет — зелёный"))
        self.assertIsNotNone(vacuum.match("Мой кухню"))
        await self.ask("Мой любимый цвет — зелёный")
        self.assertIn("зелёный", await self.ask("Какой у меня любимый цвет?"))
        await self.ask("Нет, мой любимый цвет теперь синий")
        self.assertEqual(len(self.rows()), 1)
        self.s.session_id = "next"
        result = await self.ask("Какой у меня любимый цвет?")
        self.assertIn("синий", result)
        self.assertNotIn("зелёный", result)
        self.assertEqual(len(self.model), 2)

    async def test_answer_to_actual_question_only_in_immediate_turn(self):
        self.response = "А как ты пьёшь кофе?"
        await self.ask("Поговорим про утро")
        self.response = "Понятно."
        await self.ask("Без сахара")
        self.assertEqual([r["text"] for r in self.rows()], ["Я пью кофе без сахара"])
        await self.ask("С молоком")
        self.assertIn("без сахара", self.rows()[0]["text"])
        self.response = "Какой твой любимый цвет?"
        await self.ask("Поболтаем?")
        self.s._thread().updated -= 80
        await self.ask("Синий")
        self.response = "Как ты обычно пьёшь кофе?"
        await self.ask("Поболтаем ещё?")
        await self.ask("Посоветуй что-нибудь")
        self.assertEqual(len(self.rows()), 1)
        self.assertIn("без сахара", self.rows()[0]["text"])
        self.assertIn("без сахара", await self.ask("Как я обычно пью кофе?"))
        await self.ask("Моего кота зовут Барсик")
        self.assertIn("Барсик", await self.ask("Как зовут моего кота?"))

    async def test_dont_store_assistant_words_old_history_or_quoted_facts(self):
        self.store.remember_turn("speaker", "Я люблю фантастику", "Я люблю пиццу")
        self.response = "Я люблю шахматы"
        await self.ask("Как ты относишься к спорту?")
        await self.ask("Я люблю фантастику?")
        await self.ask("Он сказал, что я люблю кофе")
        await self.ask("Я люблю джаз, но не запоминай это")
        await self.ask("Я люблю комедии, мой пароль абракадабра")
        self.assertEqual(self.rows(), [])
        self.assertEqual(self.store.memories("speaker"), [])

    async def test_off_private_and_explicit_modes(self):
        await self.ask("Я люблю джаз")
        self.assertIn("выключена", await self.ask("Выключи автопамять, пожалуйста"))
        await self.ask("Я люблю боевики")
        self.assertEqual(len(self.rows()), 1)
        self.assertNotIn("Я люблю джаз", str(self.model[-1]))
        self.assertIn("включена", await self.ask("Включи автоматическую память"))
        await self.ask("Включи приватный режим")
        self.assertTrue(self.store.setting("speaker", "private"))
        await self.ask("Я люблю комедии")
        self.assertIn("паузе", await self.ask("Покажи автопамять"))
        self.assertEqual(len(self.rows()), 1)
        await self.ask("Запомни, что корм в шкафу")
        await self.ask("Выключи приватный режим")
        self.assertEqual(len(self.store.memories("speaker")), 1)
        await self.ask("Моя идея сделать полку")
        self.assertEqual(len(self.store.memories("speaker")), 2)
        self.assertEqual(len(self.rows()), 1)

    async def test_stale_approvals_are_not_deletions(self):
        await self.ask("Я люблю рок")
        for interruption in ("да", "нет", "время", "session", "silence", "clock", "version"):
            with self.subTest(interruption=interruption):
                await self.ask("Очисти автопамять")
                if interruption == "session":
                    self.s.session_id = "next"
                elif interruption == "silence":
                    self.s._clear_offers()
                elif interruption == "clock":
                    self.s._thread().automatic.focus.until = time.monotonic() - 2
                elif interruption == "version":
                    self.a.auto_memory.save("speaker", auto_extract.extract("Я люблю плавание"))
                else:
                    await self.ask(interruption)
                await self.ask("Подтверждаю очистку автопамяти")
                self.assertTrue(self.rows())
        self.a.memory.add("speaker", "fact", "явная запись")
        await self.ask("Очисти автопамять")
        self.assertIn("очищена", await self.ask("Подтверждаю очистку автопамяти"))
        self.assertFalse(self.rows())
        self.assertEqual(len(self.store.memories("speaker")), 1)

    async def test_forget_by_number_is_page_bound_and_stale_safe(self):
        for phrase in ("Я люблю шахматы", "Я люблю мясо", "Я люблю джаз", "Я люблю рок"):
            await self.ask(phrase)
        self.assertEqual(len(self.rows()), 4)
        await self.ask("Что ты запомнила сама?")
        await self.ask("Удали из автопамяти один два")
        self.assertEqual(len(self.rows()), 4)
        await self.ask("Покажи автопамять")
        self.assertIn("шахматы", await self.ask("Читай дальше"))
        self.assertIn("Удалила", await self.ask("Удали из автопамяти один"))
        self.assertNotIn("шахматы", str(self.rows()))
        await self.ask("Покажи автопамять")
        self.a.auto_memory.save("speaker", auto_extract.extract("Я люблю классическую музыку"))
        size = len(self.rows())
        await self.ask("Удали из автопамяти один")
        self.assertEqual(len(self.rows()), size)

    async def test_do_not_store_this_cannot_remove_a_prior_fact_supplied_to_model(self):
        await self.ask("Я предпочитаю кофе без сахара")
        self.s.session_id = "next"
        await self.ask("Как приготовить кофе?")
        await self.ask("Не запоминай это")
        self.assertEqual(len(self.rows()), 1)
        await self.ask("Забудь про кофе")
        await self.ask("Да")
        self.assertEqual(len(self.rows()), 1)
        await self.ask("Забудь про кофе")
        await self.ask("Подтверждаю удаление записи")
        self.assertFalse(self.rows())
        self.assertFalse(self.s._thread().turns)
        await self.ask("У меня есть кот Барсик")
        self.assertIn("Барсик", await self.ask("Как зовут моего кота?"))
        await self.ask("Я увлекаюсь фотографией")
        self.assertIn("Удалила", await self.ask("Это не запоминай"))
        self.assertEqual(len(self.rows()), 1)
        self.assertIn("Барсик", str(self.rows()))

    async def test_replayed_delivery_does_not_restore_old_preference(self):
        await self.ask("Я люблю джаз")
        await self.ask("Я люблю джаз")
        await self.ask("Нет, я имел в виду, я не люблю джаз")
        self.assertIn("не люблю", self.rows()[0]["text"])
        await self.s._answer("voice2", "request2", 2, "Я люблю джаз")
        self.assertIn("не люблю", self.rows()[0]["text"])

    async def test_no_capture_after_cancel_inflight_private_change_or_internet_search(self):
        original = self.d._reply

        async def cancelled(*args, **kwargs):
            async for part in original(*args, **kwargs):
                yield part
                self.s._thread().interrupt()

        self.d._reply = cancelled
        await self.ask("Я люблю рок")
        self.d._reply = original
        self.assertFalse(self.rows())
        self.assertIsNone(AutomaticTurn.prepare(self.a, "speaker", "Я люблю кофе", "Найди в интернете кофе", []))
        self.a.auto_memory.save("speaker", auto_extract.extract("Я люблю кофе"))
        turn = AutomaticTurn([])
        self.assertIn("люблю кофе", turn.context(self.a, "speaker", "Как приготовить кофе?"))
        self.store.set_setting("speaker", "private", True)
        self.assertFalse(turn.context(self.a, "speaker", "Как приготовить кофе?"))
        self.assertFalse(turn.supplied)
        with patch.object(self.a.auto_memory, "rows", side_effect=AssertionError("private lookup")):
            await self.ask("Как приготовить кофе?")

    async def test_repeating_transient_reply_never_copies_it_to_chat(self):
        self.a.record("speaker", "Я люблю кофе", "Можно попробовать латте.", transient=True)
        self.a.record("speaker", "Повтори", "Можно попробовать латте.")
        self.assertFalse(self.store.history("speaker"))
        self.assertFalse(self.store.setting("speaker", "last_answer"))

    async def test_preferences_support_mixed_turns_and_projects(self):
        await self.ask("Я люблю детективы, посоветуй что посмотреть")
        await self.ask("Я решил провести отпуск в Сочи")
        self.s.session_id = "future"
        self.assertIn("Сочи", await self.ask("Что я решил насчёт отпуска?"))
        self.assertIn("детективы", await self.ask("Что я люблю?"))
        self.assertFalse(self.store.memories("speaker"))
