"""Exercise indirect requests at the real voice entry, with synthetic adapters."""
from datetime import datetime, timezone
from types import SimpleNamespace
import unittest
from unittest.mock import AsyncMock

from alice_server.voice_intent import interpret_voice
import tests.test_emby_suggest as existing


class VoiceIntentTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.f = existing.SuggestE2ETests()
        await self.f.asyncSetUp()
        self.addCleanup(self.f.tmp.cleanup)
        self.addAsyncCleanup(self.f.a.close)
        self.session = self.f.s
        self.session.cfg = self.session.svc.cfg
        self.session._last_female = False
        self.f.emby.execute = AsyncMock(wraps=self.f.real_execute)
        self.f.emby.session = AsyncMock(side_effect=self.tv_session)
        self.session._music_command = AsyncMock(return_value=("Музыка принята", [], None))
        self.session.svc.music.enabled = True
        self.session.svc.music.has_exact_catalog_title = AsyncMock(return_value=False)
        self.session.svc.vacuum.last_ok = True
        self.session.svc.vacuum.execute.return_value = "Команда пылесоса принята."
        self.session.svc.lotok = SimpleNamespace(clean=AsyncMock(return_value="Лоток очищен."))
        self.model = []
        def stream(*args, **kwargs):
            self.model.append(args[1])
            async def responses():
                yield "Ответ свободного чата."
            return responses()
        self.session.svc.dialog.stream = stream
        self.original = {"Id": "fast2001", "Name": "Форсаж", "Type": "Movie", "ProductionYear": 2001}
        self.sequel = {"Id": "fast2023", "Name": "Форсаж 10", "Type": "Movie", "ProductionYear": 2023}
        self.played = []
        self.f.emby._request = AsyncMock(side_effect=self.request)

    async def tv_session(self, **kwargs):
        return {"Id": "tv-session", "UserId": "u1", "InternalDeviceId": 51, "RemoteEndPoint": "192.168.200.33",
                "SupportsRemoteControl": True, "LastActivityDate": datetime.now(timezone.utc).isoformat(),
                "NowPlayingItem": {"Id": self.played[-1]} if self.played else {}, "PlayState": {"IsPaused": False}}

    async def request(self, method, path, **kwargs):
        if method == "GET" and path == "/Users/u1/Items":
            title = kwargs["params"]["SearchTerm"]
            return {"Items": [self.sequel, self.original] if title == "форсаж" else []}
        if method == "GET" and path == "/Users/u1/Items/fast2001":
            return self.original
        if method == "GET" and path == "/Sessions":
            return [await self.tv_session()]
        if method == "POST" and path == "/Sessions/tv-session/Playing":
            self.played.extend(kwargs["body"]["ItemIds"])
            return {}
        raise AssertionError((method, path))

    async def say(self, utterance):
        self.session.spoken.clear()
        await self.f.answer(utterance)
        return self.f.said()

    async def test_real_asr_forms_and_indirect_play_use_first_movie(self):
        for utterance in ("Оформить просмотр фильма Форсаж.",
                          "А Хулио недоступен-то? Включи мне Форсаж, заебало.",
                          "Включи Форсаж", "Включи первый Форсаж",
                          "Хочу посмотреть Форсаж", "Давай глянем первый Форсаж",
                          "Не могла бы ты включить фильм Форсаж?"):
            with self.subTest(utterance=utterance):
                self.played.clear()
                self.assertIn("Включаю: Форсаж", await self.say(utterance))
                self.assertEqual(self.played, ["fast2001"])
        self.session._music_command.assert_not_awaited()
        self.assertEqual(self.model, [])

    async def test_genitive_movie_title_plays_on_tv_through_word_stem(self):
        movie = {"Id": "potter1", "Name": "Гарри Поттер и философский камень",
                 "Type": "Movie", "ProductionYear": 2001}

        async def request(method, path, **kwargs):
            if method == "GET" and path == "/Users/u1/Items":
                term = kwargs["params"]["SearchTerm"]
                return {"Items": [movie] if term == "гарри поттер и философский камень" else []}
            if method == "GET" and path == "/Users/u1/Items/potter1":
                return movie
            if method == "GET" and path == "/Sessions":
                return [await self.tv_session()]
            if method == "POST" and path == "/Sessions/tv-session/Playing":
                self.played.extend(kwargs["body"]["ItemIds"])
                return {}
            raise AssertionError((method, path))

        self.f.emby._request = AsyncMock(side_effect=request)
        self.played.clear()
        said = await self.say("Включи Гарри Поттера и философский камень")
        self.assertIn("Включаю: Гарри Поттер и философский камень", said)
        self.assertEqual(self.played, ["potter1"])
        self.session._music_command.assert_not_awaited()

    async def test_fresh_emby_library_lists_recent_unwatched_and_offers_choice(self):
        fresh = [
            {"Id": "new1", "Name": "Камбэк. В лето", "Type": "Movie", "ProductionYear": 2026,
             "DateCreated": "2026-12-21T10:01:48", "UserData": {"Played": False}},
            {"Id": "seen", "Name": "Старое", "Type": "Movie", "ProductionYear": 2020,
             "DateCreated": "2026-12-21T09:00:00", "UserData": {"Played": True}},
            {"Id": "new2", "Name": "Психопатка", "Type": "Movie", "ProductionYear": 2026,
             "DateCreated": "2026-12-18T16:28:35", "UserData": {"Played": False}},
        ]
        seen_params = []

        async def request(method, path, **kwargs):
            if method == "GET" and path == "/Users/u1/Items":
                seen_params.append(kwargs["params"])
                return {"Items": fresh}
            raise AssertionError((method, path))

        self.f.emby._request = AsyncMock(side_effect=request)
        said = await self.say("Что есть из свежих фильмов, сериалов?")
        self.assertIn("Свежие поступления в Эмби", said)
        self.assertIn("Камбэк. В лето", said)
        self.assertNotIn("Старое", said)
        self.assertEqual(seen_params[0]["SortBy"], "DateCreated")
        self.assertEqual(seen_params[0]["SortOrder"], "Descending")
        ctx = self.f.a.store.context("speaker")
        self.assertEqual(ctx.get("pending"), "media_choice")
        self.assertEqual([c["Id"] for c in ctx["choices"]], ["new1", "new2"])
        self.f.emby.execute.assert_not_called()
        self.session._music_command.assert_not_awaited()

    async def test_fresh_emby_separates_series_question_from_movies(self):
        async def request(method, path, **kwargs):
            return {"Items": [{"Id": "s1", "Name": "Дорогуша", "Type": "Series", "ProductionYear": 2024,
                               "UserData": {"Played": False}}]}

        self.f.emby._request = AsyncMock(side_effect=request)
        said = await self.say("Какие свежие сериалы есть в Эмби?")
        self.assertIn("Дорогуша", said)
        params = self.f.emby._request.await_args.kwargs["params"]
        self.assertEqual(params["IncludeItemTypes"], "Series")

    async def test_torrmon_voice_help_lists_commands_without_emby_requests(self):
        self.f.emby._request = AsyncMock(side_effect=AssertionError("no Emby request expected"))
        said = await self.say("Что ты умеешь в TorrMon?")
        self.assertIn("TorrMon", said)
        self.assertIn("озвучки", said)
        self.assertIn("Скачай три серии вперёд", said)
        self.f.emby.execute.assert_not_called()
        self.session._music_command.assert_not_awaited()

    async def test_general_voice_help_mentions_torrmon(self):
        said = await self.say("что ты умеешь")
        self.assertIn("TorrMon", said)
        self.assertIn("таймеры", said)
        self.assertIn("праздника", said)
        self.assertIn("в другом городе", said)

    async def test_general_voice_help_natural_phrasings(self):
        for phrase in ("расскажи, что ты умеешь", "что ты ещё умеешь", "перечисли свои команды"):
            with self.subTest(phrase=phrase):
                said = await self.say(phrase)
                self.assertIn("TorrMon", said)
                self.assertIn("праздника", said)

    async def test_fresh_emby_trigger_covers_natural_phrasings(self):
        async def request(method, path, **kwargs):
            return {"Items": [{"Id": "n1", "Name": "Камбэк. В лето", "Type": "Movie",
                               "ProductionYear": 2026, "UserData": {"Played": False}}]}

        self.f.emby._request = AsyncMock(side_effect=request)
        for phrase in ("Что нового в библиотеке?", "Какие новинки?", "Что появилось нового?",
                       "Что недавно добавили?", "Что нового в Эмби?"):
            self.f.a.store.set_context("speaker")
            with self.subTest(phrase=phrase):
                said = await self.say(phrase)
                self.assertIn("Камбэк. В лето", said)

    def test_fresh_request_matcher(self):
        from alice_server.assistant import fresh_request
        for phrase in ("что нового в библиотеке", "что нового в эмби", "какие новинки",
                       "что новенького", "что появилось нового", "что недавно добавили",
                       "что нового вышло в эмби", "какие новые сериалы вышли"):
            with self.subTest(phrase=phrase):
                self.assertTrue(fresh_request(phrase), phrase)
        for phrase in ("что нового дома", "что у тебя нового", "что нового в погоде",
                       "что нового в новостях", "что нового в заметках", "что нового в покупках",
                       "что ты сегодня сделала", "что сегодня вышло из моих сериалов"):
            with self.subTest(phrase=phrase):
                self.assertFalse(fresh_request(phrase), phrase)

    async def test_general_help_broad_phrasings(self):
        for phrase in ("Что ты можешь?", "Что ты умеешь делать?", "Какие у тебя команды?",
                       "Какие у тебя есть возможности?", "Твои возможности"):
            self.f.a.store.set_context("speaker")
            with self.subTest(phrase=phrase):
                said = await self.say(phrase)
                self.assertIn("TorrMon", said)
                self.assertIn("погоду", said)

    def test_help_request_matcher(self):
        from alice_server.assistant import help_request
        for phrase in ("что ты умеешь", "что ты умеешь делать", "что ты можешь", "какие у тебя команды",
                       "какие у тебя есть команды", "какие команды", "какие команды ты знаешь",
                       "какие у тебя возможности",
                       "твои возможности", "что умеет колонка", "помощь", "справка",
                       "расскажи, что ты умеешь", "расскажи что ты можешь", "что ты ещё умеешь",
                       "расскажи о своих возможностях", "перечисли свои команды", "покажи команды",
                       "чем ты можешь помочь", "чем можешь помочь", "в чём ты можешь помочь",
                       "чем колонка может помочь", "чем ты умеешь помочь",
                       "список команд", "покажи список команд", "что можно спросить",
                       "что можно спросить у тебя", "что спросить у тебя"):
            with self.subTest(phrase=phrase):
                self.assertTrue(help_request(phrase), phrase)
        for phrase in ("что ты умеешь в эмби", "что ты умеешь в torrmon", "что ты можешь приготовить",
                       "что умеешь готовить", "какие фильмы есть", "что ты знаешь о погоде"):
            with self.subTest(phrase=phrase):
                self.assertFalse(help_request(phrase), phrase)

    async def test_repeat_and_conversation_phrasings(self):
        self.f.a.record("speaker", "который час", "Сейчас двадцать часов.")
        for phrase in ("Повтори ещё раз", "Скажи ещё раз", "Повтори последний ответ", "Повтори что сказала"):
            with self.subTest(phrase=phrase):
                self.assertIn("Сейчас двадцать часов.", await self.say(phrase))
        self.f.a.store.set_context("speaker")
        said = await self.say("Давай поболтаем")
        self.assertIn("на уме", said)

    def test_repeat_and_conversation_matchers(self):
        from alice_server.assistant import conversation_request, repeat_request
        for phrase in ("повтори", "повтори ответ", "повтори еще раз", "повтори последний ответ",
                       "повтори что сказала", "скажи еще раз", "еще раз", "что ты сказала",
                       "что ты ответила", "что ты сказала последнее"):
            with self.subTest(phrase=phrase):
                self.assertTrue(repeat_request(phrase), phrase)
        for phrase in ("повтори за мной", "скажи что-нибудь", "что ты сказала о погоде", "еще разок",
                       "что ты говорила"):
            with self.subTest(phrase=phrase):
                self.assertFalse(repeat_request(phrase), phrase)
        for phrase in ("давай поговорим", "давай поболтаем", "хочу поговорить", "поболтай со мной",
                       "режим собеседника", "поговорим", "давай пообщаемся", "хочу поболтать с тобой"):
            with self.subTest(phrase=phrase):
                self.assertTrue(conversation_request(phrase), phrase)
        for phrase in ("давай поговорим о фильмах", "поговори со мной о погоде",
                       "хочу поговорить с тобой о жизни", "поговорим позже"):
            with self.subTest(phrase=phrase):
                self.assertFalse(conversation_request(phrase), phrase)

    async def test_plan_question_case_forms_answer_from_agenda(self):
        for phrase in ("Что у меня по планам на завтра?", "Что у меня в расписании на завтра?"):
            self.f.a.store.set_context("speaker")
            with self.subTest(phrase=phrase):
                said = await self.say(phrase)
                self.assertIn("завтра", said)
                self.assertIn("записанных событий", said)

    async def test_periodless_agenda_questions_default_to_today(self):
        for phrase in ("Что в расписании?", "Что у меня в расписании?", "Что по планам?",
                       "Что у меня по планам?", "Что запланировано?"):
            self.f.a.store.set_context("speaker")
            with self.subTest(phrase=phrase):
                said = await self.say(phrase)
                self.assertIn("На сегодня", said)
                self.assertIn("записанных событий", said)

    async def test_napominay_recurring_reminders(self):
        said = await self.say("Напоминай каждый день в 8 утра пить таблетки")
        self.assertIn("Напоминание: пить таблетки", said)
        self.assertIn("С повторением", said)
        said = await self.say("Напоминай по будням в 9 утра про зарядку")
        self.assertIn("Напоминание: про зарядку", said)
        self.assertIn("По будням", said)

    async def test_add_to_schedule_creates_reminder(self):
        said = await self.say("Добавь в расписание завтра в 10 утра стоматолог")
        self.assertIn("Напоминание: стоматолог", said)
        self.assertIn("десять часов", said)
        said = await self.say("Запланируй завтра в 10 утра встречу")
        self.assertIn("Напоминание: встречу", said)
        said = await self.say("Добавь в расписание стоматолога")
        self.assertIn("На какое время записать", said)

    async def test_calendar_word_questions_use_agenda(self):
        for phrase in ("Что у меня в календаре?", "Какие события в календаре?", "Что в календаре на завтра?",
                       "Покажи календарь", "Что у меня в календаре на сегодня?", "Есть ли события на неделе?"):
            self.f.a.store.set_context("speaker")
            with self.subTest(phrase=phrase):
                said = await self.say(phrase)
                self.assertIn("записанных событий", said)

    async def test_what_watching_with_idle_tv_replies_honestly(self):
        for phrase in ("Что я смотрю?", "Что я сейчас смотрю?"):
            with self.subTest(phrase=phrase):
                said = await self.say(phrase)
                self.assertIn("ничего не воспроизводится", said.lower())

    async def test_identical_music_title_requires_clarification_then_uses_prior_title(self):
        self.session.svc.music.has_exact_catalog_title.return_value = True
        self.assertIn("в Эмби или музыку в ЗГПД", await self.say("Включи Форсаж"))
        self.assertEqual(self.played, [])
        self.session._music_command.assert_not_awaited()
        self.assertIn("Включаю: Форсаж", await self.say("фильм"))
        self.assertEqual(self.played, ["fast2001"])

    async def test_generic_music_search_falls_back_and_explicit_music_skips_video(self):
        self.assertIn("Музыка принята", await self.say("Включи Земфиру"))
        self.assertEqual(self.played, [])
        self.f.emby._request.reset_mock()
        self.assertIn("Музыка принята", await self.say("Я бы хотела послушать песню Форсаж"))
        self.f.emby._request.assert_not_awaited()
        self.assertEqual(self.model, [])

    async def test_timers_reminders_notes_and_purchases_share_indirect_phrases(self):
        await self.say("Мне нужен таймер на пять минут")
        await self.say("Хочу, чтобы ты напомнила завтра в девять позвонить маме")
        await self.say("Не могла бы ты записать в заметки проверить фильтр?")
        await self.say("Надо купить хлеб")
        self.assertEqual(len(self.f.a.store.jobs("speaker", ("timer",))), 1)
        self.assertEqual(len(self.f.a.store.jobs("speaker", ("reminder",))), 1)
        self.assertEqual(self.f.a.store.items("speaker", "note")[0]["title"], "проверить фильтр")
        self.assertEqual(self.f.a.store.items("speaker", "shopping")[0]["title"], "хлеб")
        self.assertIn("хлеб", await self.say("Список покупок покажи"))
        self.assertEqual(self.model, [])

    async def test_vacuum_conditional_reminder_tolerates_commas(self):
        for phrase in (
            "Напомни, когда пылесос вернётся на базу, забрать вещи",
            "Напомни мне, когда пылесос вернётся на базу, забрать вещи",
            "Напомни, после уборки, забрать вещи",
            "Напомни, когда пылесос закончит, забрать вещи",
            "Напомни, когда пылесос вернётся на базу, полить цветы",
        ):
            with self.subTest(phrase=phrase):
                self.assertIn("Напомню, когда пылесос вернётся на базу.", await self.say(phrase))
        self.assertEqual(len(self.f.a.store.jobs("speaker", ("condition",))), 5)
        self.assertIn("О чём напомнить после уборки?",
                      await self.say("Напомни, когда пылесос вернётся на базу"))
        self.assertEqual(len(self.f.a.store.jobs("speaker", ("condition",))), 5)
        self.assertEqual(self.model, [])

    async def test_particles_zhe_i_ka_do_not_break_commands(self):
        for phrase in (
            "Поставь же таймер на пять минут",
            "Поставь же мне таймер на пять минут",
            "Ну-ка поставь таймер на пять минут",
        ):
            with self.subTest(phrase=phrase):
                self.assertIn("Таймер на пять минут запущен.", await self.say(phrase))
        for phrase in ("Включи же телевизор", "Включи-ка телевизор"):
            with self.subTest(phrase=phrase):
                self.assertIn("Телевизор включён", await self.say(phrase))
        self.assertEqual(self.model, [])

    async def test_polite_forms_and_particles_keep_single_commands(self):
        for phrase in (
            "А можно поставить таймер на пять минут?",
            "Слушай, а поставь таймер на пять минут",
            "А поставь таймер на пять минут",
            "Поставь-ка таймер на пять минут",
            "Поставь таймер на пять минут, будь добра",
        ):
            with self.subTest(phrase=phrase):
                self.assertIn("Таймер на пять минут запущен.", await self.say(phrase))
        self.assertIn("Список покупок пуст.", await self.say("Покажи, пожалуйста, список покупок"))
        for phrase in ("Напомни, будь добра, через десять минут позвонить маме",
                       "Напомни, будь любезна, через десять минут позвонить маме"):
            with self.subTest(phrase=phrase):
                said = await self.say(phrase)
                self.assertIn("Напоминание: позвонить маме", said)
                self.assertNotIn("будь", said)
        self.assertEqual(self.model, [])

    async def test_mid_sentence_politeness_keeps_single_commands(self):
        self.assertIn("Таймер на пять минут запущен.", await self.say("поставь, пожалуйста, таймер на пять минут"))
        self.assertIn("Заметка сохранена.", await self.say("Запиши, пожалуйста, заметку купить хлеб"))
        self.assertIn("Добавила: молоко.", await self.say("Добавь, пожалуйста, молоко в покупки"))
        self.assertIn("Будильник: Пора вставать.", await self.say("Поставь, пожалуйста, будильник на семь утра"))
        self.assertIn("Напомню, когда пылесос вернётся на базу.",
                      await self.say("Напомни, пожалуйста, после уборки забрать вещи"))
        self.assertIn("Напоминание: позвонить маме",
                      await self.say("Напомни, пожалуйста, через десять минут позвонить маме"))
        self.assertEqual(len(self.f.a.store.jobs("speaker", ("timer",))), 1)
        self.assertEqual(len(self.f.a.store.jobs("speaker", ("alarm",))), 1)
        self.assertEqual(self.f.a.store.items("speaker", "note")[0]["title"], "купить хлеб")
        self.assertEqual(self.f.a.store.items("speaker", "shopping")[0]["title"], "молоко")
        self.assertEqual(self.model, [])

    async def test_cancelled_device_request_never_reuses_previous_destination(self):
        await self.say("Уберись")
        robot = self.session.svc.vacuum.execute
        self.assertEqual(robot.await_args.args[0].room, "все")
        robot.reset_mock()
        for phrase in ("Убери кухню. Нет, не надо.", "Помой кухню, я передумала",
                       "Убери спальню, хотя нет", "Отправь пылесос, отбой",
                       "Убери лоток нет не нужно", "Почисти лоток, не надо",
                       "Выключи телевизор. Нет, не надо.", "Включи телевизор, отбой"):
            with self.subTest(phrase=phrase):
                self.assertIn("ничего не меняю", await self.say(phrase))
                self.assertNotEqual(self.f.a.store.context("speaker").get("pending"), "vacuum_room")
        robot.assert_not_awaited()
        self.session.svc.lotok.clean.assert_not_awaited()
        self.f.emby.execute.assert_not_awaited()
        self.assertEqual(self.model, [])

    async def test_one_cleaning_action_only_for_a_clear_room_correction(self):
        robot = self.session.svc.vacuum.execute
        for phrase, target, mode in (
                ("Убери кухню, нет, лучше спальню", "спальня", "vacuum"),
                ("Помой не кабинет, а гостиную", "гостиная", "mop"),
                ("Отправь пылесос мыть на кухню, нет, в прихожую", "прихожая", "mop"),
                ("Убери кухню. Нет, не кухню, а коридор", "коридор", "vacuum")):
            with self.subTest(phrase=phrase):
                robot.reset_mock()
                await self.say(phrase)
                robot.assert_awaited_once()
                command = robot.await_args.args[0]
                self.assertEqual((command.room, command.mode, command.action), (target, mode, "clean"))
                self.assertEqual(self.f.a.store.setting("speaker", "vacuum_last")["room"], target)
        self.assertEqual(self.model, [])

    async def test_ambiguous_request_requires_fresh_room_and_respects_mode(self):
        robot = self.session.svc.vacuum.execute
        await self.say("Уберись")
        robot.reset_mock()
        for phrase in ("Помой балкон", "Убери кухню или спальню", "Убери кухню нет не кабинет а спальню",
                       "Убери на", "Убери кухню нет лучше балкон"):
            with self.subTest(phrase=phrase):
                self.assertIn("Какую комнату", await self.say(phrase))
                robot.assert_not_awaited()
                await self.say("Нет")
                self.assertNotEqual(self.f.a.store.context("speaker").get("pending"), "vacuum_room")
        self.assertIn("Какую комнату", await self.say("Помой балкон"))
        await self.say("На кухне")
        robot.assert_awaited_once()
        command = robot.await_args.args[0]
        self.assertEqual((command.room, command.mode), ("кухня", "mop"))
        robot.reset_mock()
        await self.say("А теперь убери")
        robot.assert_awaited_once()
        command = robot.await_args.args[0]
        self.assertEqual((command.room, command.mode), ("кухня", "vacuum"))

    async def test_room_prompt_cannot_outlive_a_topic_change_or_cancellation(self):
        for phrase in ("Сколько сейчас времени?", "Убери кухню, нет, не надо"):
            with self.subTest(phrase=phrase):
                self.assertIn("Какую комнату", await self.say("Помой балкон"))
                await self.say(phrase)
                self.assertNotEqual(self.f.a.store.context("speaker").get("pending"), "vacuum_room")
                self.session.svc.vacuum.execute.assert_not_awaited()

    def test_device_refusal_is_not_extracted_from_dictation_or_titles(self):
        for phrase in ("Запиши заметку убери лоток нет не надо", "Напомни завтра что мыть кухню не надо",
                       "Включи песню «Убери кухню, отбой»"):
            with self.subTest(phrase=phrase):
                self.assertFalse(interpret_voice(phrase).declined)

    async def test_indirect_household_commands_use_only_corresponding_adapters(self):
        await self.say("Нужно убрать кухню")
        command = self.session.svc.vacuum.execute.await_args.args[0]
        self.assertEqual((command.action, command.mode, command.room), ("clean", "vacuum", "кухня"))
        await self.say("Сделай так, чтобы пылесос вернулся на базу")
        self.assertEqual(self.session.svc.vacuum.execute.await_args.args[0].action, "dock")
        await self.say("Пора почистить лоток")
        self.session.svc.lotok.clean.assert_awaited_once()
        self.f.emby.tv.power_off = AsyncMock(return_value=True)
        await self.say("Телевизор, пожалуйста, выключи")
        self.f.emby.tv.power_off.assert_awaited_once()
        self.assertEqual(self.model, [])

    async def test_shared_polite_form_with_read_and_control_commands(self):
        for phrase, target in (
            ("Можешь добавить в список покупок йогурт?", "добавь в список покупок йогурт?"),
            ("Будь добра, приостановить уборку", "приостанови уборку"),
            ("Я бы хотел продолжить музыку", "продолжи музыку"),
            ("Не могла бы ты показать какие есть озвучки?", "какие есть озвучки?"),
            ("Нужно, чтобы музыка замолчала", "останови музыку"),
            ("Сделай так, чтобы телевизор выключился", "выключи телевизор"),
            ("Список дел покажи", "список дел"),
            ("Можешь сказать, сколько сейчас времени?", "сколько сейчас времени?"),
            ("Можно сделать потише?", "сделай потише?"),
        ):
            with self.subTest(phrase=phrase):
                self.assertEqual(interpret_voice(phrase).text, target)

    async def test_negation_and_information_never_trigger_adapters(self):
        for phrase in ("Пока не включай Форсаж", "А почему не работает? Не включай Форсаж",
                       "Включи Форсаж, но не сейчас", "Мне не нужно выключать телевизор",
                       "Я хочу посмотреть Форсаж, но не сейчас", "Оформить просмотр фильма Форсаж, но не сейчас"):
            with self.subTest(phrase=phrase):
                await self.say(phrase)
        self.assertIn("Ответ свободного чата", await self.say("О чём фильм Форсаж?"))
        self.assertEqual(self.played, [])
        self.session._music_command.assert_not_awaited()
        self.f.emby.execute.assert_not_awaited()

    def test_literal_note_and_unqualified_discussion_are_preserved(self):
        self.assertEqual(interpret_voice("Пожалуйста, запиши заметку не выключать фильтр, блин").text,
                         "запиши заметку не выключать фильтр, блин")
        self.assertEqual(interpret_voice("Хочу посмотреть что-нибудь в Эмби").text,
                         "Хочу посмотреть что-нибудь в Эмби")
        self.assertEqual(interpret_voice("Я хочу включить телевизор сам").text,
                         "Я хочу включить телевизор сам")

    async def test_compound_unplanned_actions_ask_before_any_change(self):
        self.assertIn("Какое выполнить первым?", await self.say("Включи Форсаж и выключи телевизор"))
        self.assertIn("Какое выполнить первым?", await self.say("Хочу посмотреть Форсаж, потом запусти пылесос"))
        self.assertEqual(self.played, [])
        self.f.emby.execute.assert_not_awaited()
        self.session.svc.vacuum.execute.assert_not_awaited()
        self.assertEqual(self.model, [])

    async def test_unhandled_device_request_clarifies_without_chat(self):
        response = await self.say("Сделай что-нибудь с лотком")
        self.assertIn("какое действие нужно", response)
        self.session.svc.lotok.clean.assert_not_awaited()
        self.assertEqual(self.model, [])
