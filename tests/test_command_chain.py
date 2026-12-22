"""Voice batches exercise the real session, isolated storage and inert device adapters."""
import asyncio
import json
import time
import unittest
from types import SimpleNamespace
from unittest.mock import AsyncMock, Mock

from alice_server.command_chain import parse
from tests import test_voice_intent as voice

TZ = "Europe/Moscow"


class ParseTests(unittest.TestCase):
    def test_keep_literals_and_existing_workflows(self):
        for text in ("Запиши заметку выключи телевизор и почисти лоток",
                     "Запомни купить чай и кофе", "Добавь в покупки молоко и хлеб",
                     "Поставь таймер на две минуты и двадцать секунд",
                     "Напомни через пять минут закрыть окно и выключить свет",
                     "Включи фильм «Любовь и голуби»", "Включи песню Ты и я",
                     "Включи следующую серию и выключи телевизор после неё",
                     "Завтра после восьми убери кухню, потом коридор, а когда закончишь напомни про мусор",
                     "Составь сценарий кино: выключи телевизор и включи музыку"):
            self.assertIsNone(parse(text, TZ), text)

    def test_media_targets_and_shared_verb(self):
        for text, actions in (
                ("Останови фильм и сделай потише", ["tv:pause", "tv:quieter"]),
                ("Выключи фильм и сделай потише", ["tv:stop", "tv:quieter"]),
                ("Выключи телевизор и музыку", ["tv:off", "music:pause"]),
                ("Выключи музыку и телевизор", ["music:pause", "tv:off"]),
                ("Включи музыку и телевизор", ["music:wave", "tv:on"]),
                ("Верни звук на телевизоре и продолжи", ["tv:unmute", "tv:resume"]),
                ("Включи телевизор и фильм Форсаж", ["play:play"]),
                ("Убавь звук на телевизоре, включи субтитры и отмотай на полминуты", ["tv:quieter", "tv:sub_on", "tv:seek"])):
            with self.subTest(text=text):
                batch = parse(text, TZ)
                self.assertEqual([s.kind + ":" + (s.value[0] if s.kind == "music" else s.value.action)
                                  for s in batch.steps], actions)

    def test_shared_questions_about_agenda_home_and_weather(self):
        for phrase, want in (
                ("Покажи таймеры, будильники и напоминания", ["покажи таймеры", "покажи будильники", "покажи напоминания"]),
                ("Что с пылесосом и лотком?", ["что с пылесосом", "состояние лотка"]),
                ("Поставь таймер на пять минут и скажи, какая завтра погода", ["погода на завтра"])):
            with self.subTest(phrase=phrase):
                chain = parse(phrase, TZ)
                self.assertEqual([s.value for s in chain.steps if s.kind == "read"], want)


    def test_news_question_is_read_step_in_chain(self):
        for phrase in ("Включи новости и поставь таймер на десять минут",
                       "Какие новости и поставь таймер на пять минут",
                       "Новости спорта и поставь таймер на пять минут",
                       "Что нового в мире и поставь таймер на пять минут"):
            with self.subTest(phrase=phrase):
                chain = parse(phrase, TZ)
                self.assertIsNotNone(chain)
                self.assertEqual([s.kind for s in chain.steps], ["read", "timer"])


    def test_local_intent_and_read_questions_continue_chain(self):
        for phrase, kinds in (
                ("Какой курс доллара и поставь таймер на пять минут", ["read", "timer"]),
                ("Сколько дней до Нового года и поставь таймер на пять минут", ["clock", "timer"]),
                ("Сколько дней до лета и поставь таймер на пять минут", ["clock", "timer"]),
                ("Сколько дней до 8 марта и поставь таймер на пять минут", ["clock", "timer"]),
                ("Какой день недели будет 8 марта и поставь таймер на пять минут", ["clock", "timer"]),
                ("Сколько дней в этом месяце и поставь таймер на пять минут", ["clock", "timer"]),
                ("Какой месяц сейчас и поставь таймер на пять минут", ["clock", "timer"]),
                ("Какое число будет через месяц и поставь таймер на пять минут", ["clock", "timer"]),
                ("Какой сегодня праздник и поставь таймер на пять минут", ["clock", "timer"]),
                ("Какой праздник 8 марта и поставь таймер на пять минут", ["clock", "timer"]),
                ("Какое число будет завтра и поставь таймер на пять минут", ["clock", "timer"]),
                ("Который час в Москве и поставь таймер на пять минут", ["clock", "timer"]),
                ("Что в расписании и поставь таймер на пять минут", ["read", "timer"]),
                ("Что у меня по планам на завтра и поставь таймер на пять минут", ["read", "timer"])):
            with self.subTest(phrase=phrase):
                chain = parse(phrase, TZ)
                self.assertIsNotNone(chain)
                self.assertEqual([s.kind for s in chain.steps], kinds)

    def test_room_order_and_mode(self):
        for request, want in (
                ("Помой кухню, коридор и спальню", ["кухня:mop", "коридор:mop", "спальня:mop"]),
                ("Убери кабинет и помой там полы", ["кабинет:vacuum", "кабинет:mop"]),
                ("На кухне пропылесось, а потом помой полы в прихожей и гостиной",
                 ["кухня:vacuum", "прихожая:mop", "гостиная:mop"])):
            with self.subTest(request=request):
                batch = parse(request, TZ)
                self.assertEqual([s.kind for s in batch.steps], ["rooms"])
                self.assertEqual([c.room + ":" + c.mode for c in batch.steps[0].value], want)

    def test_fail_closed_before_any_effect(self):
        for text in ("Поставь таймер на 5 минут и включи свет", "Убери кухню и не трогай спальню",
                     "Почисти лоток и почисти лоток", "Помой кухню и отправь робота на Марс",
                     "Останови пылесос и продолжи уборку", "Убери кухню и запусти пылесос в коридор если я уйду",
                     "Поставь таймер на 7 минут и поставь таймер на -5 минут", "Сделай потише и погромче",
                     "Уберись и помой спальню", "Выключи телевизор и включи телевизор", "Таймер на 5 минут и музыку",
                     "Поставь таймер на 3 минуты и включи телевизор?", "Убери кухню и коридор, отбой",
                     "Поставь два таймера на 5 и 0 минут", "Включи телевизор и поставь таймер на пять или десять минут",
                     "Скажи время и запусти таймер на пять минут и включи телевизор и продолжи музыку и "
                     "скажи дату и убери кухню и почисти лоток"):
            with self.subTest(text=text):
                batch = parse(text, TZ)
                self.assertTrue(batch and batch.error and not batch.steps)


    def test_combined_date_question_is_not_a_chain(self):
        for text in ("Какое сегодня число и день недели?", "Какое сегодня число, и какой день недели?"):
            with self.subTest(text=text):
                self.assertIsNone(parse(text, TZ))


class VoiceTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.fx = voice.VoiceIntentTests()
        self.fx.addCleanup, self.fx.addAsyncCleanup = self.addCleanup, self.addAsyncCleanup
        await self.fx.asyncSetUp()
        self.s = self.fx.session
        self.a = self.fx.f.a
        self.a.svc.cfg.memory.enabled = False
        self.a.memory.embedder = None
        self.tv = self.fx.f.emby
        self.tv.execute = AsyncMock(return_value="Телевизор принял команду.")
        self.tv.active_for = Mock(return_value=True)
        self.robot = self.s.svc.vacuum.execute
        self.tray = self.s.svc.lotok.clean
        self.db = self.a.store
        self.s._speak_sentences = AsyncMock(side_effect=self.s._speak_sentences)
        self.events = 0

    async def say(self, text, event=None):
        self.events += 1
        self.s.spoken.clear()
        await self.s._answer(event or str(self.events), f"request-{self.events}", 1, text)
        self.assertFalse(self.fx.model)
        return self.fx.f.said()

    def jobs(self):
        return self.db.jobs("speaker")

    async def test_one_response_three_effects_and_duplicate_delivery(self):
        text = "Алиса, сделай потише, поставь пятиминутный таймер и скажи который час"
        response = await self.say(text, "id1")
        self.assertIn("Таймер", response)
        self.assertIn("Сейчас", response)
        self.s._speak_sentences.assert_awaited_once()
        actions = self.s._speak_sentences.await_args.args[4]
        self.assertEqual([a["name"] for a in actions], ["sound_quiter"])
        self.assertEqual(await self.say(text, "id1"), "")
        self.assertEqual(len(self.jobs()), 1)
        self.assertAlmostEqual(self.jobs()[0]["due"], time.time() + 300, delta=2)
        self.tv.execute.assert_not_awaited()

    async def test_read_questions_and_timer_in_one_chain(self):
        for phrase, head in (
                ("Сколько дней до Нового года и поставь таймер на пять минут", "До Нового года осталось"),
                ("Который час в Москве и поставь таймер на пять минут", "В Москве сейчас"),
                ("Что в расписании и поставь таймер на пять минут", "На сегодня записанных событий"),
                ("Что у меня по планам на завтра и поставь таймер на пять минут", "На завтра записанных событий"),
                ("Какой месяц сейчас и поставь таймер на пять минут", "Сейчас "),
                ("Сколько дней в этом месяце и поставь таймер на пять минут", "года — ")):
            old = {j["id"] for j in self.jobs()}
            with self.subTest(phrase=phrase):
                answer = await self.say(phrase)
                self.assertIn(head, answer)
                self.assertIn("Таймер на пять минут запущен.", answer)
            created = [j for j in self.jobs() if j["id"] not in old]
            self.assertEqual(len(created), 1)

    async def test_currency_and_timer_chain_runs_both(self):
        from unittest.mock import patch
        with patch("alice_server.webtools.context_for", new_callable=AsyncMock,
                   return_value="Курс: тестовый.") as rates:
            answer = await self.say("Какой курс доллара и поставь таймер на пять минут")
        rates.assert_awaited_once()
        self.assertIn("Курс: тестовый.", answer)
        self.assertIn("Таймер на пять минут запущен.", answer)

    async def test_news_and_timer_chain_runs_both(self):
        from unittest.mock import patch
        with patch("alice_server.webtools.context_for", new_callable=AsyncMock,
                   return_value="Заголовки: тестовая новость.") as news:
            response = await self.say("Включи новости и поставь таймер на десять минут")
        news.assert_awaited_once()
        self.assertIn("Заголовки: тестовая новость.", response)
        self.assertIn("Таймер на десять минут запущен.", response)
        self.assertEqual(len(self.jobs()), 1)
        self.assertAlmostEqual(self.jobs()[0]["due"], time.time() + 600, delta=2)

    async def test_named_timers_and_relative_reminder(self):
        for text, wanted in (
                ("Поставь два таймера на пять и десять минут", [300, 600]),
                ("Засеки две минуты и двадцать секунд и ещё один на полчаса", [140, 1800]),
                ("Засеки семь минут для чая и напомни через полчаса выключить духовку", [420, 1800])):
            old = {j["id"] for j in self.jobs()}
            now = time.time()
            await self.say(text)
            created = [j for j in self.jobs() if j["id"] not in old]
            self.assertEqual(sorted(round(j["due"] - now) for j in created), wanted)
        self.assertEqual({(j["kind"], j["label"]) for j in created},
                         {("timer", "чая"), ("reminder", "выключить духовку")})
        self.s._music_command.assert_not_awaited()

    async def test_real_clock_and_actions(self):
        answer = await self.say("Скажи сколько сейчас времени и какая сегодня дата?")
        self.assertIn("Сейчас", answer)
        self.assertIn("Сегодня", answer)
        await self.say("Заведи будильник завтра на семь утра и выключи телевизор")
        self.assertEqual([j["kind"] for j in self.jobs()], ["alarm"])
        self.assertEqual(self.tv.execute.await_args.args[0].action, "off")

    async def test_video_context_remains_on_current_item(self):
        await self.say("Отмотай фильм на 30 секунд назад, поставь на паузу и сделай потише")
        calls = [c.args[0] for c in self.tv.execute.await_args_list]
        self.assertEqual([(c.action, c.value) for c in calls], [("seek", -30), ("pause", 0), ("quieter", 0)])
        self.assertEqual([c.kind for c in calls[:2]], ["current", "current"])
        self.s._music_command.assert_not_awaited()
        self.s._speak_sentences.assert_awaited_once()

    async def test_power_and_named_title_wake_once(self):
        self.tv.execute = AsyncMock(wraps=self.fx.f.real_execute)
        await self.say("Включи телевизор и включи фильм Форсаж")
        self.tv.execute.assert_awaited_once()
        self.assertEqual(self.fx.played, ["fast2001"])

    async def test_real_playback_confirmation_contains_other_results(self):
        self.s._music_command.return_value = ("", [{"name": "audio_play"}], (SimpleNamespace(id="42"), "Включила музыку."))
        self.s.svc.music.wait_playback_started = AsyncMock(return_value=False)
        self.s.send_json = AsyncMock()
        self.s.say_unsolicited = AsyncMock()
        await self.say("Поставь таймер на десять минут и включи музыку")
        self.s.send_json.assert_awaited_once()
        reply = self.s.say_unsolicited.await_args.args[0]
        self.assertIn("Таймер", reply)
        self.assertIn("не подтверждён", reply)
        self.assertNotIn("Включила", reply)

    async def test_cancel_or_missing_action_does_not_dispatch(self):
        for text in ("Убери кухню и включи телевизор, нет не надо", "Поставь таймер на 5 минут и включи свет",
                     "Почисти лоток и помой гараж", "Выключи телевизор и включи телевизор",
                     "Заведи таймер на пять минут и поставь таймер", "Помой кухню и кабинет, отбой"):
            await self.say(text)
        self.robot.assert_not_awaited()
        self.tray.assert_not_awaited()
        self.tv.execute.assert_not_awaited()
        self.s._music_command.assert_not_awaited()
        self.assertFalse(self.jobs() or self.db.plans("speaker"))

    async def test_cancel_in_flight_or_duplicate_cannot_start_next_step(self):
        started, proceed = asyncio.Event(), asyncio.Event()

        async def hold(*args):
            started.set()
            await proceed.wait()
            return "Жду."

        self.tray.side_effect = hold
        text = "Почисти лоток и пропылесось кухню"
        first = asyncio.create_task(self.say(text, "id2"))
        await asyncio.wait_for(started.wait(), 2)
        await self.say(text, "id2")
        self.tray.assert_awaited_once()
        self.s._clear_offers(cancel=True)
        proceed.set()
        await first
        self.robot.assert_not_awaited()

    async def test_device_failure_and_independent_result_not_confused(self):
        self.tray.side_effect = TimeoutError()
        with self.assertLogs("uniproxy", level="ERROR"):
            answer = await self.say("Почисти лоток и засеки пять минут")
        self.assertIn("Не получилось", answer)
        self.assertIn("Таймер", answer)
        self.assertEqual(len(self.jobs()), 1)
        self.tray.assert_awaited_once()

    async def test_actual_room_queue_waits_for_completion(self):
        await self.say("На кухне пропылесось, а потом помой полы в кабинете и гостиной")
        rows = self.db.plans("speaker")
        self.assertEqual(len(rows), 1)
        steps = self.db.steps(rows[0]["id"])
        self.assertEqual([json.loads(s["params"])["room"] for s in steps], ["кухня", "кабинет", "гостиная"])
        self.assertTrue(all(s["wait_after"] for s in steps))
        self.a.plans._vacuum_state = AsyncMock(side_effect=[
            "charging", "segment_cleaning", "returning_home", "docking", "charging_complete",
            "segment_mopping", "back_to_dock_washing_duster", "washing_the_mop", "idle"])
        now = time.time()
        for delta in (0, 20, 40, 60, 80, 100, 101, 120, 140, 160, 180, 181):
            await self.a.plans.tick(now + delta)
            if self.a.background:
                await asyncio.gather(*list(self.a.background.values()))
            self.assertEqual(self.robot.await_count, 1 + (delta >= 101) + (delta >= 181))
        self.assertEqual([(c.args[0].room, c.args[0].mode) for c in self.robot.await_args_list],
                         [("кухня", "vacuum"), ("кабинет", "mop"), ("гостиная", "mop")])

    async def test_bad_charge_never_starts_another_room(self):
        await self.say("Пропылесось и помой кухню")
        self.a.plans._vacuum_state = AsyncMock(side_effect=["segment_clean_mop_cleaning", "charging_problem"])
        now = time.time()
        for delta in (0, 20, 40, 41):
            await self.a.plans.tick(now + delta)
            if self.a.background:
                await asyncio.gather(*list(self.a.background.values()))
        self.robot.assert_awaited_once()
        self.assertEqual(self.db.plans("speaker")[0]["status"], "failed")

    async def test_cancellation_while_robot_accepts_first_room(self):
        started, proceed = asyncio.Event(), asyncio.Event()

        async def hold(command):
            if command.action == "clean":
                started.set()
                await proceed.wait()
            return "Принято."

        self.robot.side_effect = hold
        await self.say("Помой кухню и гостиную")
        plan, = self.db.plans("speaker")
        await self.a.plans.tick(time.time())
        await asyncio.wait_for(started.wait(), 2)
        try:
            self.assertIn("Очередь комнат отменена", await self.say("Отмени уборку"))
        finally:
            proceed.set()
        await asyncio.gather(*list(self.a.background.values()))
        await self.a.plans.tick(time.time() + 90)
        self.assertEqual([s["status"] for s in self.db.steps(plan["id"])], ["cancelled", "cancelled"])
        self.assertEqual([c.args[0].action for c in self.robot.await_args_list], ["clean", "stop"])
        self.assertFalse(self.a.plans._poll)

    async def test_robot_refusal_stops_queue(self):
        self.s.svc.vacuum.last_ok = False
        self.robot.return_value = "Не удалось связаться с пылесосом."
        await self.say("Помой кухню и коридор")
        now = time.time()
        await self.a.plans.tick(now)
        await asyncio.gather(*list(self.a.background.values()))
        await self.a.plans.tick(now + 20)
        self.robot.assert_awaited_once()
        self.assertEqual(self.db.plans("speaker")[0]["status"], "failed")

    async def test_dictation_remains_one_note(self):
        await self.say("Запиши заметку")
        await self.say("Убери кухню и почисти лоток")
        self.assertEqual([r["title"].lower() for r in self.db.items("speaker", "note")],
                         ["убери кухню и почисти лоток"])
        self.robot.assert_not_awaited()
        self.tray.assert_not_awaited()
        self.assertFalse(self.db.plans("speaker"))

    async def test_punctuation_and_shared_timer_deadline(self):
        reply = await self.say("Засеки 2 минуты и 20 секунд и скажи, который час.")
        self.assertIn("Сейчас", reply)
        self.assertIn("две минуты", reply)
        old = {j["id"] for j in self.jobs()}
        await self.say("Поставь два таймера на 5 и 10 минут и скажи время")
        new = sorted(j["due"] for j in self.jobs() if j["id"] not in old)
        self.assertEqual(len(new), 2)
        self.assertEqual(new[1] - new[0], 300)
        self.s._music_command.assert_not_awaited()

    async def test_purchases_remain_data_only(self):
        await self.say("Засеки семь минут и добавь в покупки молоко и хлеб")
        self.assertEqual({row["title"] for row in self.db.items("speaker", "shopping")}, {"молоко", "хлеб"})
        self.assertEqual(len(self.jobs()), 1)
        await self.say("Поставь таймер на 5 минут и добавь в покупки сок и включи телевизор")
        self.assertEqual(len(self.jobs()), 1)
        self.tv.execute.assert_not_awaited()
        self.assertEqual(len(self.db.items("speaker", "shopping")), 2)

    async def test_comma_separated_rooms_preserve_order(self):
        await self.say("Убери кабинет, кухню, коридор")
        plan, = self.db.plans("speaker")
        steps = self.db.steps(plan["id"])
        self.assertEqual([json.loads(s["params"])["room"] for s in steps], ["кабинет", "кухня", "коридор"])
        self.assertTrue(all(s["wait_after"] for s in steps))

    async def test_quoted_movie_is_always_a_single_title(self):
        for phrase, want in (("Включи телевизор и фильм «Любовь и голуби»", "любовь и голуби"),
                             ("Включи телевизор и включи фильм „Сначала“", "сначала"),
                             ("Включи телевизор и фильм «Ночь и почисти лоток»", "ночь и почисти лоток")):
            with self.subTest(phrase=phrase):
                self.tv.execute.reset_mock()
                await self.say(phrase)
                self.tv.execute.assert_awaited_once()
                self.assertEqual(self.tv.execute.await_args.args[0].title, want)
                self.tray.assert_not_awaited()

    async def test_exact_time_and_signals_in_one_request(self):
        answer = await self.say("Скажи, который час, и поставь таймер на семь минут")
        self.assertIn("семь минут", answer)
        self.assertIn("Сейчас", answer)
        self.assertEqual(len(self.jobs()), 1)

    async def test_cancel_cleaning_stops_only_this_route(self):
        later = self.db.add_plan("speaker", "Завтрашняя уборка", time.time() + 86400)
        await self.say("Пропылесось и помой кухню")
        queued, = self.a.plans.room_queues("speaker")
        steps = self.db.steps(queued["id"])
        self.assertEqual([json.loads(s["params"])["mode"] for s in steps], ["vacuum", "mop"])
        self.assertIn("Уже есть очередь", await self.say("Помой кухню и спальню"))
        self.assertIn("Очередь комнат отменена", await self.say("Отмени уборку"))
        self.robot.assert_awaited_once()
        self.assertEqual(self.robot.await_args.args[0].action, "stop")
        self.assertEqual(self.db.plan(later, "speaker")["status"], "planned")
        self.assertEqual(self.db.plan(queued["id"], "speaker")["status"], "cancelled")
        self.assertEqual([s["status"] for s in self.db.steps(queued["id"])], ["cancelled", "cancelled"])

    async def test_unusual_shopping_verbs_never_expose_trailing_commands(self):
        await self.say("В покупки занеси сахар и муку")
        await self.say("Закинь в покупки яблоки и выключи телевизор")
        await self.say("Добавь в покупки сахар и почисти лоток")
        self.tray.assert_not_awaited()
        await self.say("Скажи время и закинь в покупки яблоки и выключи телевизор")
        self.tv.execute.assert_not_awaited()
        self.assertEqual({r["title"] for r in self.db.items("speaker", "shopping")}, {"сахар", "муку"})

    async def test_questions_never_schedule_actions_but_deferred_plan_works(self):
        question = "Можно ли попросить убери кухню и почисти лоток?"
        await self.say(question)
        for text in (question, question.rstrip("?"), "Если я скажу убери кухню потом почисти лоток"):
            await self.a.handle("speaker", text, dialog="sess")
            self.assertFalse(self.db.plans("speaker"))
        self.robot.assert_not_awaited()
        self.tray.assert_not_awaited()
        await self.a.handle("speaker", "Завтра после восьми убери кухню, потом коридор, "
                            "а когда закончишь — напомни вынести мусор", dialog="sess")
        plan, = self.db.plans("speaker")
        steps = self.db.steps(plan["id"])
        self.assertEqual([s["kind"] for s in steps], ["vacuum", "vacuum", "remind"])
        self.assertTrue(all(s["wait_after"] for s in steps[:2]))
