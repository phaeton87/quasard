"""Draft corrections never leave the parser or touch a live household."""

import unittest
from copy import deepcopy
from datetime import datetime
from unittest.mock import patch
from zoneinfo import ZoneInfo

from fastapi import HTTPException

from alice_server.draft_edits import is_edit, revise
from alice_server.taskboard import preview

TZ = "Europe/Moscow"


class FixedDateTime(datetime):
    @classmethod
    def now(cls, tz=None):
        return cls(2030, 5, 6, 12, 10, tzinfo=ZoneInfo(TZ)).astimezone(tz)


def ts(day, hour, minute=0):
    return datetime(2030, 5, day, hour, minute, tzinfo=ZoneInfo(TZ)).timestamp()


class DraftEditTests(unittest.TestCase):
    def setUp(self):
        self.start_patch("alice_server.assistant_time.datetime", FixedDateTime)
        self.start_patch("alice_server.taskboard.time.time", lambda: ts(6, 12, 10))
        self.base = preview("Убери кухню, потом коридор, после уборки напомни вынести мусор", TZ)

    def start_patch(self, name, replacement):
        context = patch(name, replacement)
        context.start()
        self.addCleanup(context.stop)

    def edit(self, text, payload=None):
        original = self.base if payload is None else payload
        before = deepcopy(original)
        self.assertTrue(is_edit(text), text)
        result = revise(original, text, TZ)
        self.assertEqual(original, before)
        self.assertIsNot(result["steps"], original["steps"])
        self.assertIn("Было", result["difference"])
        self.assertIn("Теперь", result["difference"])
        return result

    def reject(self, text, payload=None):
        original = self.base if payload is None else payload
        before = deepcopy(original)
        self.assertTrue(is_edit(text), text)
        with self.assertRaises(HTTPException, msg=text) as error:
            revise(original, text, TZ)
        self.assertEqual(error.exception.status_code, 422)
        self.assertRegex(error.exception.detail, r"[а-я]")
        self.assertEqual(original, before)

    def test_replace_room_and_mode_then_reorder(self):
        for text in ("Замени коридор на спальню!", "Вместо коридора спальню", "В задании вместо коридора, спальню"):
            result = self.edit(text)
            self.assertEqual(result["steps"][1]["params"], dict(room="спальня", mode="vacuum"))
            self.assertIn("коридор", result["difference"])
            self.assertIn("спальня", result["difference"])
        washed = self.edit("Кухню помой вместо уборки")
        self.assertEqual(washed["steps"][0]["params"]["mode"], "mop")
        for verb in ("переставь", "поменяй"):
            result = self.edit(f"{verb} местами первый и второй шаг", washed)
            self.assertEqual(result["steps"][1]["params"], dict(room="кухня", mode="mop"))
            self.assertEqual(result["steps"][-1], self.base["steps"][-1])
        changed = self.edit("Вместо кухни в прихожую", washed)
        self.assertEqual(changed["steps"][0]["params"], dict(room="прихожая", mode="mop"))

    def test_replace_pronoun_keeps_the_only_condition_and_cleaning_mode(self):
        original = preview("Помой коридор, после уборки напомни вынести мусор", TZ)
        for text in (
            "Коридор убери из задания, вместо него спальню",
            "Убери коридор из задания, вместо него спальню",
            "Коридор убери из поручения а вместо него в спальню",
        ):
            result = self.edit(text, original)
            self.assertEqual(result["steps"], [dict(kind="vacuum", params=dict(room="спальня", mode="mop")), original["steps"][1]])
        result = self.edit("Кухню убери из задания, вместо неё спальню")
        self.assertEqual(result["steps"][0]["params"]["room"], "спальня")
        self.assertEqual(result["steps"][1:], self.base["steps"][1:])
        self.reject("Убери коридор из задания, вместо него спальню и кухню", original)
        self.reject("Убери коридор из задания, вместо него включи телевизор", original)
        self.reject("Коридор убери из задания, вместо него спальню и подтверди", original)

    def test_remove_one_or_keep_only_one(self):
        for text in (
            "коридор убери из задания",
            "убери из поручения коридор",
            "убери коридор из плана",
            "пропусти второй шаг",
            "пропусти шаг номер 2",
            "коридор пропусти",
        ):
            result = self.edit(text)
            self.assertEqual(result["steps"], self.base["steps"][::2])
        for text in ("Оставь только второе", "Оставь только 2-й шаг", "Оставь только коридор"):
            self.assertEqual(self.edit(text)["steps"], self.base["steps"][1:2])

    def test_conditions_survive_edits(self):
        single = self.edit("пропусти коридор")
        self.reject("пропусти кухню", single)
        self.reject("оставь только последнее", single)
        self.reject("поменяй местами первый и третий шаг")
        shopping = self.edit("добавь в покупки чай", single)
        shopping["steps"].insert(0, shopping["steps"].pop())
        self.reject("кухню убери из задания", shopping)
        cinema = deepcopy(single)
        cinema["steps"][0] = dict(kind="cinema", params=dict(title="Сериал", start=True, off=True))
        self.reject("пропусти первый шаг", cinema)
        alone = self.edit("пропусти напоминание", single)
        self.reject("пропусти первый шаг", alone)

    def test_insert_before_reminder_and_add_items(self):
        original = preview("Помой коридор, после уборки напомни проверить пол", TZ)
        more = self.edit("Добавь ещё кухню", original)
        self.assertEqual(more["steps"][1], dict(kind="vacuum", params=dict(room="кухня", mode="mop")))
        self.assertEqual(more["steps"][-1], original["steps"][-1])
        full = self.edit("Добавь в покупки молоко и хлеб", more)
        self.assertEqual(full["steps"][:3], more["steps"])
        self.assertEqual([s["params"]["text"] for s in full["steps"][3:]], ["молоко", "хлеб"])
        self.assertTrue(all(s["kind"] == "shopping" for s in full["steps"][3:]))
        self.reject("добавь в покупки чай и молоко", full)
        self.reject("добавь в покупки " + " и ".join(f"товар {n}" for n in range(10)))

    def test_list_decimals_and_separators_are_data(self):
        text = "Добавь в список покупок: молоко 3,2%, хлеб, а ещё масло"
        result = self.edit(text)
        self.assertEqual(result["steps"][-3:], preview(text, TZ)["steps"])
        self.assertEqual([s["params"]["text"] for s in result["steps"][-3:]], ["молоко 3,2%", "хлеб", "масло"])
        self.reject("добавь в покупки молоко и разблокируй дверь")
        self.reject("добавь в покупки хлеб и включить пылесос")

    def test_ambiguity_unknown_rooms_and_noops_are_rejected(self):
        repeated = deepcopy(self.base)
        repeated["steps"].insert(0, deepcopy(repeated["steps"][0]))
        self.reject("замени кухню на кабинет", repeated)
        mixed = self.edit("кухню помой вместо уборки")
        self.reject("добавь ещё спальню", mixed)
        self.assertEqual(self.edit("добавь мытьё спальни", mixed)["steps"][2]["params"]["mode"], "mop")
        for text in (
            "замени кухню на коридор",
            "вместо спальни кабинет",
            "замени коридор на ванную",
            "добавь еще кухню",
            "переставь местами первый и первый шаг",
            "пропусти шаг 0",
            "пропусти шаг 4",
            "замени напоминание на кухню",
        ):
            self.reject(text)

    def test_clock_and_date_only_move_preserve_local_time(self):
        planned = self.edit("Начни завтра в 18:00")
        self.assertEqual(planned["due"], ts(7, 18))
        for text in ("перенеси на субботу", "перенеси на 11 мая", "перенеси на 11.05.2030", "перенеси на 2030-05-11"):
            moved = self.edit(text, planned)
            self.assertEqual(moved["due"], ts(11, 18), text)
            self.assertEqual(moved["steps"], self.base["steps"])
        after = self.edit("начни задание завтра после восьми утра")
        self.assertEqual(after["timing"], "after")
        self.assertEqual(after["due"], ts(7, 8))
        self.assertEqual(self.edit("перенеси на субботу", after)["timing"], "after")
        self.reject("перенеси на субботу")
        self.reject("начни сегодня в 08:00")
        self.reject("перенеси на завтра в субботу в 18:00", planned)
        self.reject("начни завтра в 18:00 и в 19:00")
        self.assertEqual(self.edit("перенеси на 2030-05-11 08:45", planned)["due"], ts(11, 8, 45))
        self.assertEqual(self.edit("перенеси на субботу в 09:17", planned)["due"], ts(11, 9, 17))

    def test_deadline_is_not_an_implicit_start(self):
        original = dict(self.base, due=0, timing="deadline", deadline=ts(7, 20, 25))
        moved = self.edit("перенеси на субботу", original)
        self.assertEqual((moved["due"], moved["deadline"]), (0, ts(11, 20, 25)))
        started = self.edit("начни завтра в 18:00", original)
        self.assertEqual((started["due"], started["deadline"]), (ts(7, 18), ts(7, 20, 25)))
        self.assertEqual(self.edit("перенеси срок на субботу", started)["due"], started["due"])
        self.reject("начни завтра в 20:25", original)
        self.reject("начни завтра в 22:00", original)
        self.reject("перенеси на субботу", started)

    def test_other_intents_are_not_edits(self):
        for text in (
            "Да",
            "Подтверди задание",
            "удали черновик",
            "подтверди поручение",
            "Убери кухню",
            "Что осталось из задания?",
            "Что можно приготовить вместо супа?",
            "добавь заметку",
            "пропусти трек",
            "поменяй громкость",
            "поменяй канал на первый",
            "Начни уборку",
        ):
            self.assertFalse(is_edit(text), text)
            self.assertIsNone(revise(self.base, text, TZ))

    def test_mixed_or_conditional_commands_do_not_partially_apply(self):
        for text in (
            "да, замени кухню на кабинет",
            "подтверждаю и поменяй местами первый и второй",
            "добавь в покупки молоко и подтверждаю",
            "замени кухню на кабинет и подтверди поручение",
            "не пропусти второй шаг",
            "подтверди задание и добавь в покупки хлеб",
            "добавь в покупки хлеб и включи телевизор",
            "добавь в покупки молоко, убери лоток",
            "перенеси на завтра в 15:00 и отправь пылесос",
            "поменяй местами первый и второй шаг, затем пропусти первый",
            "пропусти первый или второй шаг",
            "оставь только второе, если можно",
            "добавь ещё спальню и кухню",
            "начни завтра в 18:00 или в 20:00",
        ):
            self.reject(text)
