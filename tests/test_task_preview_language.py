"""Pure parsing only. No model, database, household or live devices."""

import unittest
from datetime import datetime
from unittest.mock import patch
from zoneinfo import ZoneInfo

from fastapi import HTTPException

from alice_server.taskboard import due_at, preview


TZ = "Europe/Moscow"
MSK = ZoneInfo(TZ)


def draft(text):
    return preview(text, TZ)


def vacuum(room, mode="vacuum"):
    return {"kind": "vacuum", "params": {"room": room, "mode": mode}}


def remind(text, delay=0):
    return {"kind": "remind", "params": {"text": text, "delay": delay}}


class FixedDateTime(datetime):
    @classmethod
    def now(cls, tz=None):
        return cls(2030, 5, 6, 17, 13, tzinfo=MSK).astimezone(tz)


class TaskPreviewLanguageTests(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch("alice_server.assistant_time.datetime", FixedDateTime))
        self.enterContext(patch("alice_server.taskboard.time.time", lambda: FixedDateTime.now(MSK).timestamp()))

    def test_ordered_rooms_and_dependent_reminder(self):
        plan = draft("Завтра в 18:30 убери сначала кухню, затем коридор и после уборки напомни мне вынести мусор")
        self.assertEqual(plan["steps"], [vacuum("кухня"), vacuum("коридор"), remind("вынести мусор")])
        self.assertEqual(plan["timing"], "start")
        self.assertEqual(datetime.fromtimestamp(plan["due"], MSK).strftime("%H:%M"), "18:30")
        self.assertFalse(plan["deadline"])

    def test_wet_route_preserves_mode_until_next_action(self):
        plan = draft("Завтра после восьми вечера помой кухню и прихожую, а когда закончишь — напомни развесить бельё")
        self.assertEqual(plan["steps"], [vacuum("кухня", "mop"), vacuum("прихожая", "mop"), remind("развесить белье")])
        self.assertEqual(plan["timing"], "after")
        self.assertEqual(datetime.fromtimestamp(plan["due"], MSK).hour, 20)
        self.assertEqual(
            draft("Сперва помой на кухне, потом в прихожей, а затем пропылесось в кабинете и в спальне")["steps"],
            [vacuum("кухня", "mop"), vacuum("прихожая", "mop"), vacuum("кабинет"), vacuum("спальня")],
        )

    def test_room_prepositions_and_enumeration(self):
        for text in (
            "Пропылесось в кабинете, потом в спальне",
            "Уберись сначала в кабинете, а затем в спальне",
            "Сначала убери кабинет и спальню",
            "Пропылесось кабинет, спальню",
            "Отправь пылесос в кабинет, потом в спальню",
            "Пожалуйста, пропылесось в кабинете и потом в спальне",
        ):
            with self.subTest(text=text):
                self.assertEqual(draft(text)["steps"], [vacuum("кабинет"), vacuum("спальня")])

    def test_after_hour_and_explicit_meridiem(self):
        for phrase, expected in (
            ("после восьми", "20:00"),
            ("после восьми утра", "08:00"),
            ("после восьми вечера", "20:00"),
            ("после 08:15", "08:15"),
            ("после 8 вечера", "20:00"),
            ("в 18 часов", "18:00"),
        ):
            with self.subTest(phrase=phrase):
                target = datetime.fromtimestamp(due_at("завтра " + phrase, TZ), MSK)
                self.assertEqual(target.date(), datetime(2030, 5, 7).date())
                self.assertEqual(target.strftime("%H:%M"), expected)

    def test_guest_deadline_and_list(self):
        plan = draft("В пятницу к восьми придут гости. Надо убрать кухню и коридор, купить чай, а после уборки напомнить мне вынести мусор")
        self.assertEqual(plan["label"], "К приходу гостей")
        self.assertEqual(plan["timing"], "deadline")
        self.assertFalse(plan["due"])
        self.assertEqual(datetime.fromtimestamp(plan["deadline"], MSK).weekday(), 4)
        self.assertEqual([s["kind"] for s in plan["steps"]], ["vacuum", "vacuum", "shopping", "remind"])
        self.assertEqual(plan["steps"][-1], remind("вынести мусор"))

    def test_list_boundaries(self):
        for text in (
            "Добавь в покупки молоко, хлеб и чай",
            "Купи молоко, хлеб, чай",
            "Добавь в список покупок: молоко, хлеб, а ещё чай",
            "Запиши в покупки молоко и хлеб и чай",
        ):
            with self.subTest(text=text):
                self.assertEqual(draft(text)["steps"], [{"kind": "shopping", "params": {"text": x}} for x in ("молоко", "хлеб", "чай")])
        plan = draft("Убери на кухне, добавь в покупки молоко 3,2%, хлеб и чай, а после уборки напомни вынести мусор")
        self.assertEqual([s["kind"] for s in plan["steps"]], ["vacuum", "shopping", "shopping", "shopping", "remind"])
        self.assertEqual(plan["steps"][1]["params"]["text"], "молоко 3,2%")
        self.assertEqual(plan["steps"][-1], remind("вынести мусор"))

    def test_preserve_data_without_running_it(self):
        self.assertEqual(draft("Напомни мне через 10 минут купить хлеб и молоко")["steps"], [remind("купить хлеб и молоко", 600)])
        self.assertEqual(draft("Напомни убрать лоток")["steps"], [remind("убрать лоток")])
        self.assertEqual(
            draft("Добавь в дела забрать посылку, купить корм и убрать лоток")["steps"],
            [{"kind": "todo", "params": {"text": x}} for x in ("забрать посылку", "купить корм", "убрать лоток")],
        )
        self.assertEqual(draft("Напомни мне помыть пол")["steps"], [remind("помыть пол")])

    def test_acknowledgement_after_cleaning(self):
        plan = draft("Отправь пылесос мыть кухню и прихожую, а когда закончишь — скажи готово")
        self.assertEqual(
            plan["steps"], [vacuum("кухня", "mop"), vacuum("прихожая", "mop"), {"kind": "notify", "params": {"text": "готово"}}]
        )

    def test_previous_devices_and_movie(self):
        steps = draft("Поставь музыку на паузу, убери лоток, верни пылесос на базу и выключи телевизор")["steps"]
        self.assertEqual([s["kind"] for s in steps], ["music_pause", "lotok", "vacuum_dock", "tv"])
        plan = draft("Включи следующую непросмотренную серию, а когда она закончится, выключи телевизор и напомни вынуть бельё")
        self.assertEqual(plan["steps"][0], {"kind": "cinema", "params": {"title": "", "start": True, "off": True}})
        self.assertEqual(plan["steps"][1], remind("вынуть белье"))

    def test_ambiguous_or_incomplete_time_cannot_be_silently_ignored(self):
        for phrase in ("завтра в 19:00 и в 20:00", "завтра в 19:00 удали всё", "каждый день в 7", "не завтра в 6", "завтра в 25:00"):
            with self.subTest(phrase=phrase):
                with self.assertRaises(HTTPException) as err:
                    due_at(phrase, TZ)
                self.assertEqual(err.exception.status_code, 422)

    def test_reject_entire_draft_on_ambiguity_or_unsupported_tail(self):
        for text in (
            "Убери кухню, а в спальне не надо",
            "Убери кухню или коридор",
            "Если я уйду, убери кухню",
            "Завтра в 19:00 удали всё и включи телевизор",
            "Убери кухню и в непонятной комнате",
            "Выключи телевизор и разблокируй дверь",
            "Убери лоток кроме спальни",
            "Убери кухню с балконом и лоток",
            "Добавь в покупки молоко, хлеб, удали всё",
            "Добавь в покупки хлеб и включить пылесос",
            "Добавь в покупки хлеб и выключи телевизор",
            "Добавь в покупки хлеб, убери лоток",
            "Убери кухню, после уборки купи чай",
            "Купи молоко, выключи телевизор и уничтожь лоток",
            "Напомни выключи телевизор",
            "Убери кухню, напомни вынести мусор и выключи телевизор",
            "Убери кухню, после уборки напомни",
            "Выключи телевизор, после уборки напомни вынести мусор",
            "После уборки напомни вынести мусор",
            "Убери кухню, а потом",
            "Убери кухню, а после уборки",
            "Купи " + ", ".join("товар" + str(i) for i in range(13)),
        ):
            with self.subTest(text=text):
                with self.assertRaises(HTTPException) as err:
                    draft(text)
                self.assertEqual(err.exception.status_code, 422)
