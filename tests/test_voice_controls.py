import asyncio
import httpx
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import AsyncMock, Mock, patch
from datetime import datetime, timezone

from alice_server import app as app_module, intents
from alice_server.config import Config
from alice_server.uniproxy import UniproxySession
from alice_server.phrases import strip_wake_word
from alice_server import emby, lotok, vacuum
import wake_listener
import numpy as np


def voice_request(ref="old", samples=160):
    return SimpleNamespace(
        ref=ref, request_id=ref, finalized=False,
        decoder=SimpleNamespace(pcm=SimpleNamespace(size=samples)),
    )


class PhraseTests(unittest.TestCase):
    def test_stop_phrases_and_punctuation(self):
        for phrase in ("заткнись", "Завали ебало!", "Выключись.",
                       "пожалуйста, заткнись", "эй говно выключись"):
            with self.subTest(phrase=phrase):
                self.assertTrue(intents.is_end_dialog(phrase))
                self.assertTrue(intents.match(phrase).end_dialog)
                self.assertEqual(wake_listener.control_for(phrase), "cancel")

    def test_unrelated_commands_do_not_cancel(self):
        for phrase in ("выключи свет", "выключи музыку", "переключись",
                       "завали задание", "который час", "заткниська"):
            with self.subTest(phrase=phrase):
                self.assertFalse(intents.is_end_dialog(phrase))
                self.assertIsNone(wake_listener.control_for(phrase))

    def test_wake_still_works(self):
        for phrase in ("эй говно", "Говно!", "Гавно!", "говно, включи фильм", "Эй, говно!"):
            self.assertEqual(wake_listener.control_for(phrase), "listen")

    def test_single_word_wake_is_removed_before_every_local_command(self):
        self.assertEqual(emby.match("Говно, выключи фильм!").action, "stop")
        self.assertTrue(lotok.match("Говно, убери лоток!"))
        self.assertEqual(vacuum.match("Говно, останови пылесос!").action, "pause")
        self.assertEqual(intents.match_music("Говно, продолжить музыку!"), ("resume", ""))
        self.assertEqual(strip_wake_word("говно, включи фильм Говно"), "включи фильм Говно")
        self.assertEqual(strip_wake_word("говновоз"), "говновоз")

    def test_mid_phrase_rewake_is_stripped_but_titles_survive(self):
        self.assertEqual(strip_wake_word("Громкость 10. Алиса, громкость."), "Громкость 10. громкость.")
        self.assertEqual(strip_wake_word("включи музыку алиса дальше"), "включи музыку дальше")
        self.assertEqual(strip_wake_word("фильм Говно"), "фильм Говно")

    def test_wake_question_does_not_change_unrelated_commands_or_dictation(self):
        for phrase, command in (
            ("Алиса?", ""), ("Алиса? Громкость 10", "Громкость 10"),
            ("Алиса? Таймер на 10 минут", "Таймер на 10 минут"),
            ("Алиса? Запомни: напомни через час позвать Алису", "Запомни: напомни через час позвать Алису"),
            ("Алиса, запомни: напомни про Яндекс Плюс", "запомни: напомни про Яндекс Плюс"),
            ("Яндекс? Первый вариант", "Первый вариант?"),
        ):
            with self.subTest(phrase=phrase):
                self.assertEqual(strip_wake_word(phrase), command)
                self.assertEqual(strip_wake_word(command), command)

    def test_unconnected_light_never_gets_fake_success_from_llm(self):
        self.assertIn("не подключён", intents.match("Выключи свет").text)
        self.assertIsNone(intents.match("включи песню Свет"))


class CancellationTests(unittest.IsolatedAsyncioTestCase):
    async def test_station_no_speech_does_not_discard_server_detected_command(self):
        session = UniproxySession.__new__(UniproxySession)
        request = SimpleNamespace(finalized=False, detector=SimpleNamespace(speech_started=True))
        session._voice = {1: request}
        session._finalize_voice = AsyncMock()
        await session._on_stream_control({"streamId": 1, "action": 0, "reason": 8})
        self.assertTrue(request.detector.speech_started)
        session._finalize_voice.assert_awaited_once_with(request, reason="client_no_speech")

    async def test_cancels_answer_and_producers_and_finalizes_input(self):
        session = UniproxySession.__new__(UniproxySession)
        request = voice_request()
        session._voice = {1: request}
        producer = asyncio.create_task(asyncio.sleep(60))
        answer = asyncio.create_task(asyncio.sleep(60))
        session._tasks = {producer}
        session._current = answer
        session.device_id = "station"
        await asyncio.sleep(0)
        await session.cancel_dialog()
        self.assertTrue(producer.cancelled())
        self.assertTrue(answer.cancelled())
        self.assertTrue(request.finalized)
        self.assertFalse(session._voice)
        self.assertIsNone(session._current)

    async def test_cancel_from_answer_does_not_cancel_itself(self):
        session = UniproxySession.__new__(UniproxySession)
        session._voice = {}
        session._tasks = {asyncio.current_task()}
        session._current = asyncio.current_task()
        session.device_id = "station"
        await session.cancel_dialog()
        self.assertFalse(asyncio.current_task().cancelled())

    async def test_main_asr_stop_phrase_has_no_spoken_response(self):
        session = UniproxySession.__new__(UniproxySession)
        session.cfg = Config()
        session.svc = SimpleNamespace(emby=None)
        session.cancel_dialog = AsyncMock()
        session._speak_sentences = AsyncMock()
        with patch("alice_server.station_cli.send", new_callable=AsyncMock) as send:
            await session._answer("ref", "request", 0, "Завали ебало!")
        send.assert_awaited_once_with("cancel")
        session.cancel_dialog.assert_awaited_once()
        session._speak_sentences.assert_not_called()


class ClockTests(unittest.TestCase):
    def test_exact_time_is_local_and_never_uses_language_model(self):
        moment = datetime(2026, 12, 7, 15, 12, tzinfo=timezone.utc)
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            self.assertEqual(intents.match("Который час?").text,
                             "Сейчас восемнадцать часов двенадцать минут.")
            self.assertEqual(intents.match("Сколько сейчас времени?", timezone="UTC").text,
                             "Сейчас пятнадцать часов двенадцать минут.")

    def test_colloquial_time_questions_all_use_the_system_clock(self):
        moment = datetime(2026, 12, 8, 5, 12, tzinfo=timezone.utc)
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase in ("Сколько время?", "Сколько сейчас время?", "Сколько времени сейчас?",
                           "Сейчас сколько времени?", "Скажи время", "Какое время?", "Время?",
                           "Говно, сколько время?", "Скажи, пожалуйста, сколько время?"):
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, "Сейчас восемь часов двенадцать минут.")
        for phrase in ("сколько времени осталось до конца фильма", "сколько времени убирается пылесос"):
            self.assertIsNone(intents.match(phrase))

    def test_calendar_questions_use_system_date_spelled_out(self):
        moment = datetime(2026, 12, 8, 5, 12, tzinfo=timezone.utc)
        expected = "Сегодня вторник, восьмое декабря две тысячи двадцать шестого года."
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase in ("Какая дата?", "Какая сегодня дата?", "Какая дата сегодня?", "Какое число?",
                           "Какое сейчас число?", "Какой сегодня день недели?", "Скажи дату", "Говно, какая дата?"):
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, expected)
                    self.assertFalse(any(c.isdigit() for c in result.text))

    def test_calendar_uses_device_timezone_at_year_boundary(self):
        moment = datetime(2026, 12, 31, 23, 1, tzinfo=timezone.utc)
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            self.assertEqual(intents.match("Какая дата?").text,
                             "Сегодня пятница, первое января две тысячи двадцать седьмого года.")
            self.assertEqual(intents.match("Какая дата?", timezone="UTC").text,
                             "Сегодня четверг, тридцать первое декабря две тысячи двадцать шестого года.")



    def test_new_year_countdown_and_date_are_deterministic(self):
        moment = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase in ("Сколько дней до Нового года?", "Сколько осталось до Нового года?",
                           "Скажи, пожалуйста, сколько дней осталось до Нового года?",
                           "А сколько дней до нового года?"):
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, "До Нового года осталось десять дней.")
                    self.assertFalse(any(c.isdigit() for c in result.text))
            for phrase in ("Когда Новый год?", "Когда будет Новый год?", "Какого числа Новый год?"):
                with self.subTest(phrase=phrase):
                    self.assertEqual(intents.match(phrase).text,
                                     "Новый год — первое января две тысячи двадцать седьмого года.")
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: datetime(2026, 12, 31, 12, 0, tzinfo=timezone.utc).astimezone(tz)
            self.assertEqual(intents.match("Сколько дней до Нового года?").text,
                             "До Нового года осталось один день.")
        boundary = datetime(2026, 12, 31, 22, 30, tzinfo=timezone.utc)  # в Москве уже 1 января
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: boundary.astimezone(tz)
            self.assertEqual(intents.match("Сколько дней до Нового года?", timezone="UTC").text,
                             "До Нового года осталось один день.")
            self.assertEqual(intents.match("Сколько дней до Нового года?").text,
                             "До Нового года осталось триста шестьдесят пять дней.")
            self.assertEqual(intents.match("Когда Новый год?").text,
                             "Новый год — первое января две тысячи двадцать восьмого года.")



    def test_relative_dates_and_countdowns_use_system_clock(self):
        moment = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)
        expected = {
            "Какое число будет завтра?": "Завтра среда, двадцать третье декабря две тысячи двадцать шестого года.",
            "Какая дата завтра?": "Завтра среда, двадцать третье декабря две тысячи двадцать шестого года.",
            "Какой день недели будет завтра?": "Завтра среда, двадцать третье декабря две тысячи двадцать шестого года.",
            "Какое число будет послезавтра?": "Послезавтра четверг, двадцать четвёртое декабря две тысячи двадцать шестого года.",
            "Какое число было вчера?": "Вчера — понедельник, двадцать первое декабря две тысячи двадцать шестого года.",
            "Какой день недели был вчера?": "Вчера — понедельник, двадцать первое декабря две тысячи двадцать шестого года.",
            "Какое число было позавчера?": "Позавчера — воскресенье, двадцатое декабря две тысячи двадцать шестого года.",
            "Какая дата через неделю?": "Через неделю — вторник, двадцать девятое декабря две тысячи двадцать шестого года.",
            "Сколько дней до конца года?": "До конца года осталось девять дней.",
            "Сколько дней осталось до конца года?": "До конца года осталось девять дней.",
            "Сколько дней до лета?": "До лета осталось сто шестьдесят один день.",
            "Сколько дней до весны?": "До весны осталось шестьдесят девять дней.",
            "Сколько дней до осени?": "До осени осталось двести пятьдесят три дня.",
            "Сколько дней до зимы?": "До зимы осталось триста сорок четыре дня.",
        }
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase, answer in expected.items():
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, answer)
                    self.assertFalse(any(c.isdigit() for c in result.text))
        boundary = datetime(2026, 12, 31, 22, 30, tzinfo=timezone.utc)  # в Москве уже 1 января
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: boundary.astimezone(tz)
            self.assertEqual(intents.match("Какое число будет завтра?", timezone="UTC").text,
                             "Завтра пятница, первое января две тысячи двадцать седьмого года.")
            self.assertEqual(intents.match("Какое число будет завтра?").text,
                             "Завтра суббота, второе января две тысячи двадцать седьмого года.")




    def test_fixed_holiday_countdowns(self):
        moment = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)
        expected = {
            "Сколько дней до 8 марта?": "До восьмого марта осталось семьдесят шесть дней.",
            "Сколько дней осталось до 8 марта?": "До восьмого марта осталось семьдесят шесть дней.",
            "Сколько дней до 23 февраля?": "До двадцать третьего февраля осталось шестьдесят три дня.",
            "Сколько дней до 1 мая?": "До первого мая осталось сто тридцать дней.",
            "Сколько дней до 9 мая?": "До девятого мая осталось сто тридцать восемь дней.",
            "Сколько дней до 1 сентября?": "До первого сентября осталось двести пятьдесят три дня.",
            "Сколько дней до 31 декабря?": "До тридцать первого декабря осталось девять дней.",
            "Сколько дней до 14 февраля?": "До четырнадцатого февраля осталось пятьдесят четыре дня.",
            "Сколько дней до 12 апреля?": "До двенадцатого апреля осталось сто одиннадцать дней.",
            "Сколько дней до 12 июня?": "До двенадцатого июня осталось сто семьдесят два дня.",
            "Сколько дней до 4 ноября?": "До четвертого ноября осталось триста семнадцать дней.",
            "Сколько дней до 1 января?": "До первого января осталось десять дней.",
            "Сколько дней до дня победы?": "До девятого мая осталось сто тридцать восемь дней.",
            "Сколько дней до Рождества?": "До Рождества осталось шестнадцать дней.",
        }
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase, answer in expected.items():
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, answer)
                    self.assertFalse(any(c.isdigit() for c in result.text))
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: datetime(2027, 3, 8, 12, 0, tzinfo=timezone.utc).astimezone(tz)
            self.assertEqual(intents.match("Сколько дней до 8 марта?").text, "Сегодня восьмое марта.")
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: datetime(2027, 3, 9, 12, 0, tzinfo=timezone.utc).astimezone(tz)
            self.assertEqual(intents.match("Сколько дней до 8 марта?").text,
                             "До восьмого марта осталось триста шестьдесят пять дней.")


    def test_weekday_of_date_month_length_and_next_month_answers(self):
        moment = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)
        expected = {
            "Какой день недели будет 8 марта?": "Восьмое марта две тысячи двадцать седьмого года — понедельник.",
            "Какой день недели 31 декабря?": "Тридцать первое декабря две тысячи двадцать шестого года — четверг.",
            "Какой день недели был 1 января?": "Первое января две тысячи двадцать шестого года — четверг.",
            "В какой день недели Новый год?": "Первое января две тысячи двадцать седьмого года — пятница.",
            "Какой день недели будет 29 февраля 2028 года?": "Двадцать девятое февраля две тысячи двадцать восьмого года — вторник.",
            "Сколько дней в этом месяце?": "В декабре 2026 года — тридцать один день.",
            "Сколько дней в следующем месяце?": "В январе 2027 года — тридцать один день.",
            "Сколько дней в прошлом месяце?": "В ноябре 2026 года — тридцать дней.",
            "Сколько дней в феврале?": "В феврале 2027 года — двадцать восемь дней.",
            "Сколько дней в феврале 2028 года?": "В феврале 2028 года — двадцать девять дней.",
            "Какой месяц сейчас?": "Сейчас декабрь.",
            "Какой сейчас месяц?": "Сейчас декабрь.",
            "Какое число будет через месяц?": "Через месяц — пятница, двадцать второе января две тысячи двадцать седьмого года.",
            "Какая дата будет через месяц?": "Через месяц — пятница, двадцать второе января две тысячи двадцать седьмого года.",
            "Сегодня вторник?": "Да, сегодня вторник.",
            "Сегодня среда?": "Нет, сегодня вторник.",
        }
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase, answer in expected.items():
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, answer)


    def test_holiday_name_questions(self):
        def on(moment, phrase):
            with patch("alice_server.intents.datetime") as clock:
                clock.now.side_effect = lambda tz: moment.astimezone(tz)
                result = intents.match(phrase)
            self.assertIsNotNone(result, phrase)
            return result.text

        march = datetime(2027, 3, 8, 12, 0, tzinfo=timezone.utc)
        self.assertEqual(on(march, "Какой сегодня праздник?"), "Сегодня восьмое марта — Международный женский день.")
        self.assertEqual(on(march, "Сегодня есть праздник?"), "Сегодня восьмое марта — Международный женский день.")
        self.assertEqual(on(march, "Какой праздник сегодня?"), "Сегодня восьмое марта — Международный женский день.")
        self.assertEqual(on(datetime(2027, 1, 1, 12, 0, tzinfo=timezone.utc), "Сегодня праздник?"),
                         "Сегодня первое января — Новый год.")
        self.assertEqual(on(datetime(2027, 2, 23, 12, 0, tzinfo=timezone.utc), "Какой сегодня праздник?"),
                         "Сегодня двадцать третье февраля — День защитника Отечества.")
        self.assertEqual(on(datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc), "Какой сегодня праздник?"),
                         "Сегодня праздника нет.")
        self.assertEqual(on(datetime(2026, 12, 31, 12, 0, tzinfo=timezone.utc), "Сегодня праздник?"),
                         "Сегодня праздника нет.")
        self.assertEqual(on(datetime(2027, 3, 7, 12, 0, tzinfo=timezone.utc), "Какой завтра праздник?"),
                         "Завтра восьмое марта — Международный женский день.")
        for phrase, answer in (
                ("Какой праздник 8 марта?", "Восьмого марта — Международный женский день."),
                ("Что за праздник 8 марта?", "Восьмого марта — Международный женский день."),
                ("Какой праздник отмечают 8 марта?", "Восьмого марта — Международный женский день."),
                ("Какой праздник 23 февраля?", "Двадцать третьего февраля — День защитника Отечества."),
                ("Какой праздник 1 января?", "Первого января — Новый год."),
                ("Когда День Победы?", "День Победы — девятого мая."),
                ("Когда День космонавтики?", "День космонавтики — двенадцатого апреля."),
                ("Когда Рождество?", "Рождество Христово — седьмого января."),
                ("Когда 8 марта?", "Международный женский день — восьмого марта."),
                ("Когда День России?", "День России — двенадцатого июня."),
                ("Когда День народного единства?", "День народного единства — четвёртого ноября.")):
            with self.subTest(phrase=phrase):
                self.assertEqual(on(march, phrase), answer)
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: march.astimezone(tz)
            self.assertIsNone(intents.match("Какой праздник 31 декабря?"))

    def test_yesterday_holiday_questions(self):
        def on(moment, phrase):
            with patch("alice_server.intents.datetime") as clock:
                clock.now.side_effect = lambda tz: moment.astimezone(tz)
                result = intents.match(phrase)
            self.assertIsNotNone(result, phrase)
            return result.text

        self.assertEqual(on(datetime(2027, 3, 9, 12, 0, tzinfo=timezone.utc), "Какой праздник был вчера?"),
                         "Вчера восьмого марта — Международный женский день.")
        self.assertEqual(on(datetime(2027, 1, 2, 12, 0, tzinfo=timezone.utc), "Какой праздник был вчера?"),
                         "Вчера первого января — Новый год.")
        self.assertEqual(on(datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc), "Какой праздник был вчера?"),
                         "Вчера праздника не было.")
        self.assertEqual(on(datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc), "Вчера был праздник?"),
                         "Вчера праздника не было.")
        self.assertEqual(on(datetime(2027, 2, 24, 12, 0, tzinfo=timezone.utc), "Вчера был праздник?"),
                         "Вчера двадцать третьего февраля — День защитника Отечества.")


    def test_extra_countdown_phrasings_and_month_week_ends(self):
        moment = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)
        expected = {
            "Через сколько дней Новый год?": "До Нового года осталось десять дней.",
            "Через сколько дней 8 марта?": "До восьмого марта осталось семьдесят шесть дней.",
            "Через сколько дней лето?": "До лета осталось сто шестьдесят один день.",
            "Через сколько дней до конца года?": "До конца года осталось девять дней.",
            "Сколько дней прошло с Нового года?": "С начала года прошло триста пятьдесят пять дней.",
            "Сколько дней прошло с начала года?": "С начала года прошло триста пятьдесят пять дней.",
            "Сколько дней до конца месяца?": "До конца месяца осталось девять дней.",
            "Сколько дней осталось до конца недели?": "До конца недели осталось пять дней.",
        }
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase, answer in expected.items():
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, answer)
        sunday = datetime(2026, 12, 27, 12, 0, tzinfo=timezone.utc)
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: sunday.astimezone(tz)
            self.assertEqual(intents.match("Сколько дней осталось до конца недели?").text,
                             "Сегодня воскресенье — последний день недели.")
            self.assertEqual(intents.match("Сколько дней до конца месяца?").text,
                             "До конца месяца осталось четыре дня.")
        last_day = datetime(2026, 12, 31, 12, 0, tzinfo=timezone.utc)
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: last_day.astimezone(tz)
            self.assertEqual(intents.match("Сколько дней до конца месяца?").text,
                             "Сегодня последний день месяца.")
            self.assertEqual(intents.match("Сколько дней прошло с Нового года?").text,
                             "С начала года прошло триста шестьдесят четыре дня.")



    def test_more_calendar_questions(self):
        moment = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)  # Tuesday, Dec 22 2026, 15:00 MSK
        expected = {
            "Какое сейчас время года?": "Сейчас зима.",
            "Какой сейчас сезон?": "Сейчас зима.",
            "Сколько дней в году?": "В 2026 году — триста шестьдесят пять дней.",
            "Сколько дней в 2028 году?": "В 2028 году — триста шестьдесят шесть дней.",
            "Сколько дней в этом году?": "В 2026 году — триста шестьдесят пять дней.",
            "Сколько недель в году?": "В 2026 году — пятьдесят три недели.",
            "Сколько недель в 2028 году?": "В 2028 году — пятьдесят две недели.",
            "Високосный ли 2028 год?": "Да, 2028 год високосный — в нём триста шестьдесят шесть дней.",
            "Високосный ли 2026 год?": "Нет, 2026 год не високосный — в нём триста шестьдесят пять дней.",
            "2028 год високосный?": "Да, 2028 год високосный — в нём триста шестьдесят шесть дней.",
            "Какой завтра день недели?": "Завтра среда.",
            "Какой вчера день недели?": "Вчера понедельник.",
            "Сегодня 22 декабря?": "Да, сегодня двадцать второе декабря.",
            "Сегодня 23 декабря?": "Нет, сегодня двадцать второе декабря.",
            "Сегодня 22 декабря 2026 года?": "Да, сегодня двадцать второе декабря.",
            "Сегодня 22 декабря 2027 года?": "Нет, сегодня двадцать второе декабря.",
            "Когда начинается зима?": "Зима начинается первого декабря.",
            "Когда начинается весна?": "Весна начинается первого марта.",
            "Когда начинается лето?": "Лето начинается первого июня.",
            "Когда начинается осень?": "Осень начинается первого сентября.",
        }
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase, answer in expected.items():
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, answer)


    def test_days_since_specific_date(self):
        moment = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)
        expected = {
            "Сколько дней прошло с 1 января?": "С начала года прошло триста пятьдесят пять дней.",
            "Сколько дней прошло с 8 марта?": "С восьмого марта прошло двести восемьдесят девять дней.",
            "Сколько дней прошло с 8 марта 2026 года?": "С восьмого марта прошло двести восемьдесят девять дней.",
            "Сколько дней прошло с 8 марта 2025 года?": "С восьмого марта прошло шестьсот пятьдесят четыре дня.",
            "Сколько дней прошло с 1 сентября?": "С первого сентября прошло сто двенадцать дней.",
            "Сколько дней прошло с 31 декабря?": "С тридцать первого декабря прошло триста пятьдесят шесть дней.",
            "Сколько дней прошло с 22 декабря?": "С двадцать второго декабря прошло ноль дней.",
        }
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase, answer in expected.items():
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, answer)
            self.assertIsNone(intents.match("Сколько дней прошло с 30 февраля?"))


    def test_current_year_question(self):
        for year, answer in ((2026, "Сейчас две тысячи двадцать шестой год."),
                             (2027, "Сейчас две тысячи двадцать седьмой год."),
                             (2030, "Сейчас две тысячи тридцатый год."),
                             (2040, "Сейчас две тысячи сороковой год."),
                             (2051, "Сейчас две тысячи пятьдесят первый год.")):
            moment = datetime(year, 3, 1, 12, 0, tzinfo=timezone.utc)
            with patch("alice_server.intents.datetime") as clock:
                clock.now.side_effect = lambda tz: moment.astimezone(tz)
                for phrase in ("Какой сейчас год?", "Сейчас какой год?", "Какой год сейчас?"):
                    with self.subTest(year=year, phrase=phrase):
                        self.assertEqual(intents.match(phrase).text, answer)


    def test_time_date_postfix_phrasings(self):
        moment = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)  # 15:00 MSK
        expected = {
            "Время сколько?": "Сейчас пятнадцать часов ноль минут.",
            "Месяц какой?": "Сейчас декабрь.",
            "Год какой?": "Сейчас две тысячи двадцать шестой год.",
            "День недели какой?": "Сегодня вторник, двадцать второе декабря две тысячи двадцать шестого года.",
            "Какое сегодня число и день недели?": "Сегодня вторник, двадцать второе декабря две тысячи двадцать шестого года.",
        }
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase, answer in expected.items():
                with self.subTest(phrase=phrase):
                    self.assertEqual(intents.match(phrase).text, answer)

    def test_hour_and_minute_countdowns(self):
        def ask(moment, phrase):
            with patch("alice_server.intents.datetime") as clock:
                clock.now.side_effect = lambda tz: moment.astimezone(tz)
                result = intents.match(phrase)
            self.assertIsNotNone(result, phrase)
            return result.text

        moment = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)  # 15:00 MSK
        self.assertEqual(ask(moment, "Сколько часов осталось до Нового года?"),
                         "До Нового года осталось девять дней девять часов.")
        self.assertEqual(ask(moment, "Сколько минут осталось до Нового года?"),
                         "До Нового года осталось девять дней девять часов.")
        self.assertEqual(ask(moment, "Сколько часов до конца года?"),
                         "До конца года осталось девять дней девять часов.")
        self.assertEqual(ask(moment, "Сколько минут до полуночи?"), "До полуночи осталось девять часов.")
        evening = datetime(2026, 12, 31, 20, 30, tzinfo=timezone.utc)  # 23:30 MSK
        self.assertEqual(ask(evening, "Сколько минут осталось до Нового года?"),
                         "До Нового года осталось тридцать минут.")
        self.assertEqual(ask(evening, "Сколько минут до полуночи?"), "До полуночи осталось тридцать минут.")
        after = datetime(2027, 1, 1, 0, 0, tzinfo=timezone.utc)  # 03:00 MSK, уже 1 января
        self.assertEqual(ask(after, "Сколько часов осталось до Нового года?"),
                         "До Нового года осталось триста шестьдесят четыре дня двадцать один час.")

    def test_city_time_questions_use_city_timezone(self):
        moment = datetime(2026, 12, 7, 15, 12, tzinfo=timezone.utc)
        expected = {
            "Который час в Москве?": "В Москве сейчас восемнадцать часов двенадцать минут.",
            "Который час в Питере?": "В Питере сейчас восемнадцать часов двенадцать минут.",
            "Сколько времени в Новосибирске?": "В Новосибирске сейчас двадцать два часа двенадцать минут.",
            "Который час во Владивостоке?": "Во Владивостоке сейчас один час двенадцать минут.",
            "Сколько времени в Лондоне?": "В Лондоне сейчас пятнадцать часов двенадцать минут.",
            "Который час в Санкт-Петербурге?": "В Санкт-Петербурге сейчас восемнадцать часов двенадцать минут.",
            "Какое время в Нью-Йорке?": "В Нью-Йорке сейчас десять часов двенадцать минут.",
        }
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase, answer in expected.items():
                with self.subTest(phrase=phrase):
                    result = intents.match(phrase)
                    self.assertIsNotNone(result)
                    self.assertEqual(result.text, answer)
                    self.assertFalse(any(c.isdigit() for c in result.text))
            self.assertIsNone(intents.match("Который час в Атлантиде?"))


class WakeAckTests(unittest.IsolatedAsyncioTestCase):
    async def test_native_spotter_on_other_connection_marks_recent_voice_only(self):
        import time
        recent = SimpleNamespace(started=time.monotonic(), finalized=False)
        stale = SimpleNamespace(started=time.monotonic()-5, finalized=False)
        target = SimpleNamespace(_voice={1:recent,2:stale}, mark_wake=Mock())
        session = UniproxySession.__new__(UniproxySession)
        session.device_id = "speaker"
        session.svc = SimpleNamespace(connections={"speaker":[target]})
        session.send_json = AsyncMock()
        await session._on_log_spotter({"messageId":"spotter"},{})
        target.mark_wake.assert_called_once_with(recent)

    def session(self, speech=False):
        req = SimpleNamespace(ref="ref", request_id="request", stream_id=1, partial_no=0,
                              sequence_number=0, spotter_validation=False, finalized=False, wake_ack=False,
                              detector=SimpleNamespace(speech_started=speech, duration_ms=0))
        session = UniproxySession.__new__(UniproxySession)
        session.device_id = "speaker"
        session._voice = {1: req}
        session._current = None
        session.send_json = AsyncMock()
        session.session_id = "dialog"
        session._spawn = Mock()
        session._speak_sentences = AsyncMock()
        session._answer = AsyncMock()
        req.decoder = SimpleNamespace(pcm=np.zeros(12000))
        req.detector.speech_only = lambda pcm: pcm
        req.detector.has_speech = lambda: False
        session.svc = SimpleNamespace(recognizer=SimpleNamespace(transcribe=AsyncMock(return_value="")))
        return session, req

    async def test_wake_does_not_close_or_schedule_a_spoken_ack(self):
        session, req = self.session()
        session.mark_wake(req)
        session.mark_wake(req)
        self.assertTrue(req.wake_ack)
        self.assertFalse(req.finalized)
        session._spawn.assert_not_called()
        session.send_json.assert_not_awaited()

    async def test_command_after_a_pause_is_not_interrupted(self):
        session, req = self.session()
        session.mark_wake(req)
        req.detector.speech_started = True
        session.svc.recognizer.transcribe.return_value = "Алиса, напомни через час про чай"
        await session._process_voice(req, "vad")
        session._answer.assert_awaited_once_with("ref", "request", 0, "Напомни через час про чай")
        session._speak_sentences.assert_not_awaited()

    async def test_cancelled_or_replaced_request_never_gets_acknowledgement(self):
        for replaced in (False, True):
            session, req = self.session()
            if replaced:
                session._voice.clear()
            else:
                req.finalized = True
            session.mark_wake(req)
            self.assertFalse(req.wake_ack)
            session._spawn.assert_not_called()

    async def assert_wake_only(self, text):
        session, req = self.session(speech=True)
        session.mark_wake(req)
        session.svc.recognizer.transcribe.return_value = text
        await session._process_voice(req)
        session._answer.assert_not_awaited()
        session._speak_sentences.assert_not_awaited()
        self.assertFalse(session.send_json.await_args.args[0]["directive"]["payload"]["voice_response"]["should_listen"])

    async def test_wake_misrecognized_as_insult_does_not_go_to_llm(self):
        await self.assert_wake_only("Ты говно.")

    async def test_short_wake_tail_is_not_treated_as_command(self):
        await self.assert_wake_only("Ну.")

    async def test_real_detector_waits_through_pause_then_closes_silently(self):
        from alice_server.asr import EndpointDetector
        session, req = self.session()
        with patch("alice_server.asr._get_silero", return_value=None):
            detector = req.detector = EndpointDetector(Config().asr)
        session.mark_wake(req)
        detector.feed(np.zeros(16000))
        self.assertFalse(detector.is_end())
        detector.feed(np.zeros(16 * detector.cfg.no_speech_timeout_ms))
        self.assertTrue(detector.is_end())
        await session._process_voice(req, "vad")
        session.svc.recognizer.transcribe.assert_not_awaited()
        session._answer.assert_not_awaited()
        session._speak_sentences.assert_not_awaited()


class SpeechFlowTests(unittest.IsolatedAsyncioTestCase):
    async def test_leading_profanity_is_stripped_from_spoken_responses(self):
        session = UniproxySession.__new__(UniproxySession)
        session.cfg = Config()
        session.session_id = "test"
        session._tasks = set()
        session._next_out_stream = 2
        session._answer_users = {("ref", "id"): "сколько время"}
        session.svc = SimpleNamespace(tts=SimpleNamespace(synth_pcm=AsyncMock(return_value=(np.ones(480),48000))))
        session.send_json = AsyncMock()
        session._send_audio = AsyncMock()
        encoder = SimpleNamespace(add=lambda *a: b"", close=lambda: b"", silence=lambda *a: b"")
        async def sentences(text):
            yield text
        with patch("alice_server.uniproxy.OggOpusStreamEncoder",return_value=encoder):
            await session._speak_sentences("ref","id",0,sentences("Бля, сейчас восемь часов."),[],False)
            await session._speak_sentences("wake","wake-id",0,sentences("Да?"),[],True)
        self.assertEqual(session.svc.tts.synth_pcm.await_args_list[0].args[0],"Сейчас восемь часов.")
        self.assertEqual(session.svc.tts.synth_pcm.await_args_list[1].args[0],"Да?")

    async def test_fixed_lists_read_entries_separately_and_preserve_transcript(self):
        session = UniproxySession.__new__(UniproxySession)
        session.cfg = Config()
        session.session_id = "test"
        session._tasks = set()
        session._next_out_stream = 2
        session.svc = SimpleNamespace(tts=SimpleNamespace(synth_pcm=AsyncMock(return_value=(np.ones(480), 48000))))
        session.send_json = AsyncMock()
        session._send_audio = AsyncMock()
        encoder = SimpleNamespace(add=lambda *args: b"", close=lambda: b"", silence=lambda *args: b"")
        examples = (
            ("Нашла: 1) Scrubs; 2) Форсаж. Какой включить?",
             ["Нашла.", "Номер один. скрубс.", "Номер два. Форсаж. Какой включить?"], True),
            ("Нужно купить: хлеб; молоко; сыр.", ["Нужно купить.", "хлеб.", "молоко.", "сыр."], False),
            ("Что отложить? 1: Чайник; 2: Плита. Какой таймер?",
             ["Что отложить?", "Номер один. Чайник.", "Номер два. Плита. Какой таймер?"], True),
        )
        for original, segments, listen in examples:
            with self.subTest(original=original):
                session.svc.tts.synth_pcm.reset_mock()
                session.send_json.reset_mock()
                async def sentences():
                    yield original
                with patch("alice_server.uniproxy.OggOpusStreamEncoder", return_value=encoder):
                    await session._speak_sentences("ref", "id", 0, sentences(), [], listen_on_question=True)
                self.assertEqual([call.args[0] for call in session.svc.tts.synth_pcm.await_args_list], segments)
                payload = next(call.args[0]["directive"]["payload"] for call in session.send_json.await_args_list
                               if call.args[0].get("directive", {}).get("header", {}).get("name") == "VinsResponse")
                self.assertEqual(payload["voice_response"]["should_listen"], listen)
                self.assertIn(original, str(payload))

    async def test_slow_chat_one_notice_same_stream_and_clean_history(self):
        session = UniproxySession.__new__(UniproxySession)
        session.cfg = Config()
        session.session_id = "test"
        session.device_id = "device"
        session._last_female = False
        session._tasks = set()
        session._next_out_stream = 2
        session._answer_users = {("ref", "id"): "вопрос"}
        session._speaker_busy = Mock()
        session.send_json = AsyncMock()
        started = asyncio.Event()
        session._send_audio = AsyncMock(side_effect=lambda *args: started.set())
        assistant = Mock()
        assistant.conversational.return_value = True
        assistant.media_dialogue.references = {}
        assistant.media_dialogue.pending = {}

        async def answer(*args, **kwargs):
            await started.wait()
            yield "Получился ответ."

        tts = SimpleNamespace(synth_pcm=AsyncMock(return_value=(np.ones(480), 48000)))
        session.svc = SimpleNamespace(tts=tts, assistant=assistant, dialog=SimpleNamespace(stream=answer))
        enc = SimpleNamespace(add=lambda *args: b"", close=lambda: b"", silence=lambda *args: b"")
        with patch("alice_server.uniproxy.OggOpusStreamEncoder", return_value=enc) as encoder:
            with patch("alice_server.uniproxy._CONVERSATION_NOTICE_S", 0.01):
                await asyncio.wait_for(session._conversation("ref", "id", 1, "вопрос"), 2)
            encoder.assert_called_once()
            self.assertEqual([x.args[0] for x in tts.synth_pcm.await_args_list], ["Секунду.", "Получился ответ."])
            assistant.record.assert_called_once_with("device", "вопрос", "Получился ответ.")
            self.assertTrue(session.send_json.await_args_list[0].args[0]["directive"]["payload"]["voice_response"]["should_listen"])
            tts.synth_pcm.reset_mock()
            await session._conversation("ref", "id", 2, "вопрос")
            tts.synth_pcm.assert_awaited_once_with("Получился ответ.")

    async def test_first_opus_pages_precede_remainder_without_altering_audio(self):
        from alice_server.audio import OggOpusStreamEncoder, split_ogg_pages

        def pages(data):
            # Exclude the random stream serial number and its dependent page CRC.
            return [page[:14] + page[18:22] + page[26:] for page in split_ogg_pages(data, max_chunk=1)]

        async def answer():
            yield "Проверка."

        for rate in (16000, 24000, 48000):
            session = UniproxySession.__new__(UniproxySession)
            session.cfg = Config()
            session.session_id = "test"
            session._tasks = set()
            session._next_out_stream = 2
            session._speaker_busy = Mock()
            session.send_json = AsyncMock()
            session._send_audio = AsyncMock()
            pcm = np.sin(np.arange(rate * 2) * np.pi * 440 / rate).astype("float32") * 0.15
            session.svc = SimpleNamespace(tts=SimpleNamespace(synth_pcm=AsyncMock(return_value=(pcm, rate))))
            await session._speak_sentences("ref", "id", 1, answer(), [], False, force_listen=True)
            session._forget_reference()
            parts = [call.args[1] for call in session._send_audio.await_args_list]
            self.assertGreaterEqual(len(parts[0].split(b"OggS")) - 1, 3)
            self.assertGreaterEqual(len(parts), 3)
            reference = OggOpusStreamEncoder()
            self.assertEqual(pages(b"".join(parts)), pages(reference.add(pcm, rate) + reference.close()))

    async def test_forced_listening_sends_audio_while_model_still_generates(self):
        session = UniproxySession.__new__(UniproxySession)
        session.cfg = Config()
        session.cfg.llm.hold_response_ms = 30000
        session.session_id = "test"
        session._tasks = set()
        session._next_out_stream = 2
        session._speaker_busy = Mock()
        session.send_json = AsyncMock()
        sent = asyncio.Event()
        session._send_audio = AsyncMock(side_effect=lambda *args: sent.set())
        session.svc = SimpleNamespace(tts=SimpleNamespace(synth_pcm=AsyncMock(return_value=(np.ones(480), 48000))))
        encoder = SimpleNamespace(add=lambda *args: b"ogg", close=lambda: b"end", silence=lambda *args: b"")

        async def answer():
            yield "Рим."
            await sent.wait()
            yield "Столица Италии."

        with patch("alice_server.uniproxy.OggOpusStreamEncoder", return_value=encoder):
            await asyncio.wait_for(session._speak_sentences("ref", "id", 1, answer(), [],
                                   listen_on_question=True, force_listen=True), 2)
        session._forget_reference()
        self.assertEqual(session.svc.tts.synth_pcm.await_count, 2)
        payload = session.send_json.await_args_list[0].args[0]["directive"]["payload"]
        self.assertTrue(payload["voice_response"]["should_listen"])

    async def test_streamed_question_waits_for_last_sentence_before_listen_decision(self):
        session = UniproxySession.__new__(UniproxySession)
        session.cfg = Config()
        session.session_id = "test"
        session._tasks = set()
        session._next_out_stream = 2
        session.svc = SimpleNamespace(tts=SimpleNamespace(synth_pcm=AsyncMock(return_value=(np.ones(480),48000))))
        session.send_json = AsyncMock()
        session._send_audio = AsyncMock()
        encoder = SimpleNamespace(add=lambda *a: b"", close=lambda: b"", silence=lambda *a: b"")
        async def sentences():
            yield "Понятно."
            await asyncio.sleep(.02)
            yield "Что будем делать дальше?"
        with patch("alice_server.uniproxy.OggOpusStreamEncoder",return_value=encoder):
            await session._speak_sentences("ref","id",0,sentences(),[],True,wait_for_complete=True)
        responses = [c.args[0]["directive"]["payload"] for c in session.send_json.await_args_list
                     if c.args[0].get("directive",{}).get("header",{}).get("name")=="VinsResponse"]
        self.assertTrue(responses[0]["voice_response"]["should_listen"])

    async def test_clock_and_calendar_never_go_to_llm_even_with_tv_selected(self):
        session = UniproxySession.__new__(UniproxySession)
        session.cfg = Config()
        session.device_id = "speaker"
        session.svc = SimpleNamespace(emby=SimpleNamespace(active_for=lambda d: True),
                                      dialog=SimpleNamespace(stream=Mock(side_effect=AssertionError("LLM must not answer time"))))
        session._speak_sentences = AsyncMock()
        moment = datetime(2026, 12, 8, 5, 12, tzinfo=timezone.utc)
        with patch("alice_server.intents.datetime") as clock:
            clock.now.side_effect = lambda tz: moment.astimezone(tz)
            for phrase, expected in (("Говно, сколько время?", "Сейчас восемь часов двенадцать минут."),
                                     ("Какая дата?", "Сегодня вторник, восьмое декабря две тысячи двадцать шестого года.")):
                await session._answer("ref", "id", 0, phrase)
                sentences = session._speak_sentences.await_args.args[3]
                self.assertEqual(await anext(sentences), expected)
        session.svc.dialog.stream.assert_not_called()

    async def test_microphone_reopens_only_after_a_finished_question(self):
        for text, expected in (("Готово.", False), ("Сейчас восемнадцать часов.", False), ("Какую комнату убрать?", True)):
            with self.subTest(text=text):
                session = UniproxySession.__new__(UniproxySession)
                session.cfg = Config()
                session.session_id = "test"
                session._tasks = set()
                session._next_out_stream = 2
                session.svc = SimpleNamespace(tts=SimpleNamespace(synth_pcm=AsyncMock(return_value=(np.ones(480), 48000))))
                session.send_json = AsyncMock()
                session._send_audio = AsyncMock()
                encoder = SimpleNamespace(add=lambda *a: b"", close=lambda: b"", silence=lambda *a: b"")
                async def sentences():
                    yield text
                with patch("alice_server.uniproxy.OggOpusStreamEncoder", return_value=encoder):
                    await session._speak_sentences("ref", "id", 0, sentences(), [], listen_on_question=True)
                responses = [c.args[0]["directive"]["payload"] for c in session.send_json.await_args_list
                             if c.args[0].get("directive", {}).get("header", {}).get("name") == "VinsResponse"]
                self.assertEqual(responses[0]["voice_response"]["should_listen"], expected)

    async def test_tv_subtitle_and_favorite_commands_do_not_go_to_vacuum(self):
        session = UniproxySession.__new__(UniproxySession)
        session.cfg = Config()
        session.device_id = "speaker"
        tv = SimpleNamespace(active_for=lambda d: True, execute=AsyncMock(return_value="Готово."))
        robot = SimpleNamespace(execute=AsyncMock())
        session.svc = SimpleNamespace(emby=tv, vacuum=robot)
        session._speak_sentences = AsyncMock()
        for text in ("Говно, убери субтитры", "Говно, убери из избранного", "Говно, выключи фильм"):
            await session._answer("ref", "request", 0, text)
        self.assertEqual(tv.execute.await_count, 3)
        robot.execute.assert_not_called()


class EndpointTests(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        cfg = Config()
        cfg.server.data_dir = self.temp.name
        self.svc = SimpleNamespace(connections={}, assistant=SimpleNamespace(stop=Mock()))
        with patch.object(app_module, "Services", return_value=self.svc):
            self.app = app_module.create_app(cfg).app

    def endpoint(self, name):
        return next(route.endpoint for route in self.app.routes if route.name == name)

    def connect(self):
        session = SimpleNamespace(_voice={1: voice_request()}, cancel_dialog=AsyncMock(), mark_wake=Mock())
        self.svc.connections["station"] = [session]
        return session

    async def test_disconnected_station_never_reports_success(self):
        with patch("alice_server.station_cli.send", new_callable=AsyncMock) as send:
            for name in ("start_listening", "cancel_listening"):
                result = await self.endpoint(name)("station")
                self.assertEqual(result["status"], "error")
        send.assert_not_called()

    async def test_cancel_stops_every_session_and_station(self):
        first = self.connect()
        second = SimpleNamespace(cancel_dialog=AsyncMock())
        self.svc.connections["station"].append(second)
        with patch("alice_server.station_cli.send", new_callable=AsyncMock, return_value=True) as send:
            result = await self.endpoint("cancel_listening")("station")
        self.assertEqual(result["status"], "ok")
        first.cancel_dialog.assert_awaited_once()
        second.cancel_dialog.assert_awaited_once()
        send.assert_awaited_once_with("cancel")

    async def test_cancel_reports_cli_failure(self):
        self.connect()
        with patch("alice_server.station_cli.send", new_callable=AsyncMock, return_value=False):
            result = await self.endpoint("cancel_listening")("station")
        self.assertEqual(result["status"], "error")

    async def test_listen_requires_new_audio_not_old_request(self):
        self.connect()
        with patch("alice_server.station_cli.send", new_callable=AsyncMock, return_value=True):
            result = await self.endpoint("start_listening")("station")
        self.assertEqual(result["status"], "error")

    async def test_music_now_failure_returns_error_not_raise(self):
        self.svc.music = SimpleNamespace(
            start_wave=AsyncMock(side_effect=RuntimeError("zgpd down")),
            player_states={})
        sess = Mock(speak_directives=AsyncMock())
        self.svc.connections["station"] = {sess}
        result = await self.endpoint("music_now")("station", {})
        self.assertEqual(result["status"], "error")

    async def test_listen_waits_for_frames_after_header(self):
        session = self.connect()
        request = voice_request("new", samples=0)

        async def deliver_frames():
            await asyncio.sleep(0.02)
            request.decoder.pcm.size = 160

        async def listen(_):
            session._voice[2] = request
            self.frames = asyncio.create_task(deliver_frames())
            return True

        with patch("alice_server.station_cli.send", side_effect=listen):
            result = await self.endpoint("start_listening")("station")
        await self.frames
        self.assertEqual(result, {"status": "ok", "request_id": "new"})
        session.mark_wake.assert_called_once_with(request)



class InternalOnlyMiddlewareTests(unittest.IsolatedAsyncioTestCase):
    async def test_proxied_internal_request_is_403_direct_is_not(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        cfg = Config()
        cfg.server.data_dir = temp.name
        svc = SimpleNamespace(connections={}, assistant=SimpleNamespace(stop=Mock()))
        with patch.object(app_module, "Services", return_value=svc):
            app = app_module.create_app(cfg).app
        transport = httpx.ASGITransport(app=app)
        async with httpx.AsyncClient(transport=transport, base_url="http://test") as client:
            proxied = await client.get("/_status", headers={"X-Real-IP": "203.0.113.9"})
            direct = await client.get("/_status")
        self.assertEqual(proxied.status_code, 403)
        self.assertEqual(direct.status_code, 200)

if __name__ == "__main__":
    unittest.main()
