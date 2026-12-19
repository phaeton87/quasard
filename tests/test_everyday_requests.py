"""Exercise new phrasing through the real voice entry and isolated device adapters."""
import time
import unittest
from unittest.mock import AsyncMock, Mock

from alice_server import emby, intents
from alice_server.spoken_requests import spoken_control
from alice_server.spoken_time import media_move, seconds, timer_request
from alice_server.voice_intent import interpret_voice
from tests import test_voice_intent as voice


class SpokenForms(unittest.TestCase):
    def test_intervals_require_one_unambiguous_amount(self):
        for phrase, want in (("полторы минуты", 90), ("пол минуты", 30), ("пару минут", 120),
                             ("одну минуту и 20 секунд", 80), ("два с половиной часа", 9000),
                             ("двадцать три секунды", 23), ("1 час 15 минут 30 секунд", 4530)):
            self.assertEqual(seconds(phrase), want, phrase)
        for phrase in ("1 2 минуты", "три четыре минуты", "пять минут и", "полторы", "часа", "0 сек",
                       "20", "минус 3 минуты", "1 минуту 2 минуты", "25 часов", "2 минуты или 3"):
            self.assertIsNone(seconds(phrase), phrase)

    def test_dont_take_an_instruction_out_of_another_sentence(self):
        for phrase in (
                "Нужно ли на кухне помыть полы?", "Я на кухне сам пропылесошу", "Я хотел узнать как помыть полы",
                "Пусть робот не моет полы в кабинете", "Пусть робот помоет пол в кабинете, если я уйду",
                "В спальне завтра нужно помыть полы", "Запиши в заметки на кухне пропылесось",
                "Включи песню «Песню сначала»", "Через пять минут скажи что пылесос на паузе",
                "Можешь ли ты выключить звук на телевизоре?", "Если скажу выруби телек",
                "Убери не кухню и гостиную", "Дай знать через пять минут если пойдёт дождь",
                "Через десять минут подай сигнал и включи телевизор", "Засеки для пельменей три четыре минуты",
                "Верни на три или пять минут назад", "Повтори последние пять секунд фильма?",
                "Перемотай трек на -15 секунд вперёд", "Маякни через 1,5 минуты", "Отмотай трек на минуту вперед",
                "Верни трек на 5-10 секунд", "Сыграй песню «Сначала»", "Повтори последние слова"):
            with self.subTest(phrase=phrase):
                self.assertIsNone(spoken_control(phrase))
                self.assertIsNone(timer_request(phrase))
                self.assertIsNone(media_move(phrase))

    def test_replay_needs_an_explicit_target_or_active_screen(self):
        self.assertIsNone(emby.match("Повтори последние 20 секунд"))
        self.assertEqual(emby.match("Повтори последние 20 секунд", active=True).value, -20)
        self.assertIsNone(emby.match("Повтори последние 20 секунд песни", active=True))
        self.assertIsNone(intents.match_music("Повтори последние 20 секунд фильма"))
        self.assertIsNone(intents.match_music("Отмотай трек на минуту вперёд"))
        self.assertEqual(intents.match_music("Включи песню «Сначала»")[0], "search")
        self.assertEqual(emby.match("Включи фильм «Сначала»").action, "play")

    def test_narrow_asr_repairs_leave_titles_and_dictation_intact(self):
        from alice_server.voice_repairs import local_transcript
        self.assertEqual(local_transcript("Роботы на зарядку."), "Робота на зарядку")
        self.assertEqual(local_transcript("Фильм «Продолжай» с того же места."), "Фильм продолжай с того же места")
        self.assertEqual(local_transcript("Засей полторы минуты для чая."), "Засеки полторы минуты для чая.")
        for text in ("Засей поле для чая.", "Засей пять или семь минут для чая", "Засей минуту для чая?",
                     "Запиши засей полторы минуты для чая", "Засей полторы минуты для чая, не надо",
                     "Включи фильм «Продолжай» с того же места", "Найди фильм «Продолжай»",
                     "Фильм «Продолжай» с того же места?", "Запиши в заметки роботы на зарядку",
                     "Роботы на зарядке", "Включи песню «Роботы на зарядку»"):
            self.assertEqual(local_transcript(text), text)

    def test_only_real_room_actions_can_be_cancelled(self):
        for text in ("В спальне нужно помыть полы, отбой", "Пройдись пылесосом по кухне, нет, не надо",
                     "Робота на зарядку, я передумал", "Почисти кошачий лоток, не надо"):
            self.assertTrue(interpret_voice(text).declined, text)


class VoiceRequests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.fx = voice.VoiceIntentTests()
        self.fx.addCleanup, self.fx.addAsyncCleanup = self.addCleanup, self.addAsyncCleanup
        await self.fx.asyncSetUp()
        self.say = self.fx.say
        self.s = self.fx.session
        self.robot = self.s.svc.vacuum.execute
        self.tv = self.fx.f.emby
        self.tv.active_for = Mock(return_value=True)
        self.tv.execute = AsyncMock(return_value="Эмби.")
        self.store = self.fx.f.a.store
        if self.fx.f.a.memory.embedder is not None:
            self.fx.f.a.memory.embedder.embed = AsyncMock(return_value=None)

    async def test_cleaning_order_cases_modes_and_named_devices(self):
        for phrase, expected in (
                ("Пройдись пылесосом по кухне", ("кухня", "vacuum")),
                ("Пусть робот протрёт пол в кабинете", ("кабинет", "mop")),
                ("Сделай влажную уборку гостиной", ("гостиная", "mop")),
                ("Пропылесосишь в спальне?", ("спальня", "vacuum")),
                ("В коридоре нужно помыть полы", ("коридор", "mop")),
                ("А в прихожей пропылесось", ("прихожая", "vacuum")),
                ("Собери пыль на кухне", ("кухня", "vacuum")),
                ("В гостиной сделай сухую уборку", ("гостиная", "vacuum"))):
            with self.subTest(phrase=phrase):
                self.robot.reset_mock()
                await self.say(phrase)
                self.robot.assert_awaited_once()
                cmd = self.robot.await_args.args[0]
                self.assertEqual((cmd.room, cmd.mode), expected)
        for phrase, action in (("Пылесос на паузу", "pause"), ("Робота на зарядку", "dock"),
                               ("Сними пылесос с паузы", "resume")):
            self.robot.reset_mock()
            await self.say(phrase)
            self.robot.assert_awaited_once()
            self.assertEqual(self.robot.await_args.args[0].action, action)
        self.robot.reset_mock()
        await self.say("Почисти кошачий лоток")
        self.s.svc.lotok.clean.assert_awaited_once()
        self.robot.assert_not_awaited()
        self.tv.execute.assert_not_awaited()
        self.assertFalse(self.fx.model)

    async def test_same_operation_in_another_room(self):
        await self.say("В спальне помой полы")
        await self.say("А в коридоре тоже")
        await self.say("Теперь на кухне")
        self.assertEqual([(c.args[0].room, c.args[0].mode) for c in self.robot.await_args_list],
                         [("спальня", "mop"), ("коридор", "mop"), ("кухня", "mop")])
        self.assertFalse(self.fx.model)

    async def test_followup_needs_fresh_success_in_same_conversation(self):
        for reason in ("failed", "timeout", "new-session", "question", "changed-topic", "whole-flat", "cancelled"):
            with self.subTest(reason=reason):
                self.s.svc.vacuum.last_ok = reason != "failed"
                await self.say("Уберись" if reason == "whole-flat" else "Убери кухню")
                if reason == "timeout":
                    self.s._cleaning_offer = (self.s.session_id, time.monotonic() - 1, "vacuum")
                if reason == "new-session":
                    self.s.session_id += "x"
                if reason == "changed-topic":
                    await self.say("Сколько времени?")
                if reason == "cancelled":
                    await self.say("Нет, не надо")
                self.robot.reset_mock()
                await self.say("А в спальне тоже" + ("?" if reason == "question" else ""))
                self.robot.assert_not_awaited()

    async def test_screen_and_music_have_separate_targets(self):
        for phrase, action, value in (
                ("Верни на полминуты назад", "seek", -30),
                ("Повтори последние двадцать секунд фильма", "seek", -20),
                ("Пропусти полторы минуты", "seek", 90),
                ("Фильм продолжай с того же места", "resume", 0),
                ("Серию с начала", "start", 0),
                ("Звук на телеке выключи", "mute", 0),
                ("Сделай телевизор потише", "quieter", 0),
                ("Прибавь звук на телевизоре", "louder", 0),
                ("Выруби телек", "off", 0)):
            with self.subTest(phrase=phrase):
                self.tv.execute.reset_mock()
                await self.say(phrase)
                self.tv.execute.assert_awaited_once()
                command = self.tv.execute.await_args.args[0]
                self.assertEqual((command.action, command.value), (action, value))
                if action in ("seek", "start", "resume"):
                    self.assertEqual(command.kind, "current")
                self.s._music_command.assert_not_awaited()
        self.tv.execute.reset_mock()
        for phrase, expected in (
                ("Повтори последние 20 секунд песни", ("seek", "-20")),
                ("Песню сначала", ("seek", "0")),
                ("Перемотай трек на пятнадцать секунд вперёд", ("seek", "15")),
                ("Музыку пока притормози", ("pause", "")),
                ("Я хочу дальше слушать музыку", ("resume", "")),
                ("Кто исполняет эту песню?", ("what", "")),
                ("Что будет играть следующим?", ("queue", "")),
                ("Сколько осталось до конца песни?", ("remaining", "")),
                ("На какой минуте трека?", ("position", ""))):
            with self.subTest(phrase=phrase):
                self.s._music_command.reset_mock()
                await self.say(phrase)
                self.s._music_command.assert_awaited_once()
                self.assertEqual(self.s._music_command.await_args.args[1:], expected)
                self.tv.execute.assert_not_awaited()
        self.assertFalse(self.fx.model)

    async def test_implicit_seek_preserves_seconds_and_sign_for_one_answer(self):
        self.s._note_player_state({"PlayerState": "Playing", "CurrentlyPlaying": {"StreamId": "42"}})
        self.assertIn("Что перемотать", await self.say("Верни на полминуты назад"))
        self.tv.execute.assert_not_awaited()
        self.s._music_command.assert_not_awaited()
        await self.say("Музыку")
        self.s._music_command.assert_awaited_once()
        self.assertEqual(self.s._music_command.await_args.args[1:], ("seek", "-30"))
        self.s._music_command.reset_mock()
        self.assertIn("Что перемотать", await self.say("Пропусти полторы минуты"))
        await self.say("Фильм")
        self.tv.execute.assert_awaited_once()
        cmd = self.tv.execute.await_args.args[0]
        self.assertEqual((cmd.action, cmd.kind, cmd.value), ("seek", "current", 90))
        self.s._music_command.assert_not_awaited()
        self.assertIsNone(self.s._player_offer)

    async def test_explicit_and_unambiguous_seek_skip_the_question(self):
        self.s._note_player_state({"PlayerState": "Playing", "CurrentlyPlaying": {"StreamId": "42"}})
        await self.say("Повтори последние десять секунд фильма")
        self.tv.execute.assert_awaited_once()
        self.s._music_command.assert_not_awaited()
        self.tv.active_for.return_value = False
        await self.say("Верни на двадцать секунд назад")
        self.s._music_command.assert_awaited_once()
        self.assertEqual(self.s._music_command.await_args.args[1:], ("seek", "-20"))

    async def test_seek_choice_refusal_and_new_track_do_nothing(self):
        for changed in (False, True):
            self.s._note_player_state({"PlayerState": "Playing", "CurrentlyPlaying": {"StreamId": "42"}})
            self.assertIn("Что перемотать", await self.say("Повтори последние 15 секунд"))
            if changed:
                self.s._note_player_state({"PlayerState": "Playing", "CurrentlyPlaying": {"StreamId": "43"}})
            await self.say("Музыку" if changed else "Нет, не надо")
            self.tv.execute.assert_not_awaited()
            self.s._music_command.assert_not_awaited()
            self.assertIsNone(self.s._player_offer)

    async def test_retracted_lengths_do_not_play_or_schedule(self):
        for phrase in ("Поставь пятиминутный таймер, отбой", "Поставь пятиминутный таймер?",
                       "Поставь 5-10 минутный таймер", "Поставь десятиминутный таймер, нет, лучше на",
                       "Поставь пятиминутный таймер, нет, лучше на три или пять"):
            with self.subTest(phrase=phrase):
                self.assertIn("ничего не меняю", await self.say(phrase))
                self.assertFalse(self.store.jobs("speaker"))
                self.tv.execute.assert_not_awaited()
                self.s._music_command.assert_not_awaited()

    async def test_room_request_in_a_dictated_note_is_literal(self):
        for phrase in ("На кухне пропылесось", "Маякни через полчаса", "Пылесос на паузу"):
            await self.say("Запиши заметку")
            await self.say(phrase)
            self.assertIn(phrase.lower(), [r["title"] for r in self.store.items("speaker", "note")])
        self.assertFalse(self.store.jobs("speaker"))
        self.robot.assert_not_awaited()

    async def test_duration_and_purpose_persist_as_one_timer(self):
        for phrase, duration, name in (
                ("Поставь пятиминутный таймер", 300, "таймер"),
                ("Поставь пятиминутный таймер, нет, лучше на три", 180, "таймер"),
                ("Поставь часовой таймер, нет, на полминуты", 30, "таймер"),
                ("Запусти 15-минутный таймер", 900, "таймер"),
                ("Маякни мне через полчаса", 1800, "таймер"),
                ("Через полторы минуты подай сигнал", 90, "таймер"),
                ("Дай знать через две минуты и двадцать секунд", 140, "таймер"),
                ("Засеки для пельменей семь минут", 420, "пельменей"),
                ("Засеки полторы минуты для чая", 90, "чая")):
            with self.subTest(phrase=phrase):
                old = {j["id"] for j in self.store.jobs("speaker")}
                now = time.time()
                await self.say(phrase)
                created = [j for j in self.store.jobs("speaker") if j["id"] not in old]
                self.assertEqual([(j["kind"], j["label"]) for j in created], [("timer", name)])
                self.assertAlmostEqual(created[0]["due"] - now, duration, delta=2)
        self.s._music_command.assert_not_awaited()
        self.tv.execute.assert_not_awaited()
        self.assertFalse(self.fx.model)
