"""Synthetic, in-process tests. Nothing here opens a store or contacts an embedder."""

import unittest

from alice_server.auto_relevance import matches, select


def record(i, text, kind="preference", created=None):
    return dict(id=i, text=text, kind=kind, device="synthetic", slot=f"opaque{i}", created=i if created is None else created)


class AutoRelevanceTests(unittest.TestCase):
    def setUp(self):
        self.rows = [
            record(1, "Я люблю научную фантастику"),
            record(2, "Я не люблю ужастики"),
            record(3, "Мой любимый цвет — зелёный"),
            record(4, "Я предпочитаю кофе без сахара"),
            record(5, "Я люблю острую еду"),
            record(6, "У меня есть кот Барсик", "fact"),
            record(7, "Моё хобби — фотография", "fact"),
            record(8, "Я увлекаюсь астрономией", "fact"),
            record(9, "Я занимаюсь плаванием", "fact"),
            record(10, "Я люблю отдыхать у моря"),
            record(11, "У меня есть идея сделать полку в кабинете", "idea"),
            record(12, "Я решил собрать стеллаж для книг", "decision"),
            record(13, "Я люблю итальянскую кухню"),
            record(14, "Я планирую провести отпуск в Карелии", "decision"),
        ]

    def test_direct_subject_and_general_recommendations(self):
        for question, expected in (
            ("Что посмотреть вечером?", [2, 1]),
            ("Посоветуй мне фильм на вечер", [2, 1]),
            ("Какой сериал посмотреть?", [2, 1]),
            ("Чем занять кота?", [6]),
            ("Как кормить моего кота?", [6]),
            ("Как приготовить кофе?", [4]),
            ("Что приготовить на ужин?", [13, 5]),
            ("Что посоветуешь приготовить к обеду?", [13, 5]),
            ("Куда поехать в отпуск?", [14, 10]),
            ("Чем заняться в свободное время?", [9, 8, 7]),
            ("Какой проект продолжить?", [12, 11]),
            ("Что посоветуешь по проекту с полкой?", [11]),
            ("Что насчёт стеллажа?", [12]),
            ("Какой у меня любимый цвет?", [3]),
        ):
            with self.subTest(question=question):
                self.assertEqual([r["id"] for r in select(self.rows, question)], expected)

    def test_read_only_explicit_lookup_requires_the_whole_named_subject(self):
        extras = [
            record(15, "Мои любимые цветы — лилии"),
            record(16, "Я люблю котлеты"),
            record(17, "Я обожаю фильмы про науку"),
            record(18, "Я предпочитаю чай без сахара"),
        ]
        for topic, expected in (
            ("моего кота", [6]),
            ("моём коте Барсике", [6]),
            ("КОТА Барсика!", [6]),
            ("моего кота Василия", []),
            ("мой любимый цвет", [3]),
            ("любимый цвет машины", []),
            ("цветах", [15]),
            ("чай", [18]),
            ("кофе с сахаром", []),
            ("кофе без сахара", [4]),
            ("зелёный чай", []),
            ("хоррорах", [2]),
            ("научной фантастике", [1]),
            ("плавание", [9]),
            ("полке в кабинете", [11]),
            ("полке в прихожей", []),
            ("Что посмотреть вечером?", []),
        ):
            with self.subTest(topic=topic):
                self.assertEqual([r["id"] for r in matches(self.rows + extras, topic)], expected)

    def test_negative_constraint_stays_bound_to_its_own_word(self):
        rows = [record(1, "Я пью кофе без молока с сахаром"), record(2, "Я пью кофе без сахара с молоком")]
        for lookup in (select, matches):
            self.assertEqual(lookup(rows, "кофе с молоком без сахара"), [rows[1]])
            self.assertEqual(lookup(rows, "кофе с сахаром без молока"), [rows[0]])

    def test_do_not_expand_a_specific_or_unrelated_query(self):
        for question in (
            "",
            "Привет, Алиса!",
            "А что ещё?",
            "Добрый вечер",
            "Продолжи",
            "Давай подробнее",
            "Сколько времени?",
            "Что ты думаешь?",
            "Какая погода вечером?",
            "Что посмотреть в Казани?",
            "Как посмотреть заряд телефона?",
            "Кто снял фильм?",
            "Что приготовить для котёнка?",
            "Как приготовить котлеты?",
            "Где купить кофеварку?",
            "Почему небо голубое?",
            "Какая температура у воды?",
            "Поставь фильм на паузу",
            "Запусти пылесос в кабинете",
        ):
            with self.subTest(question=question):
                self.assertFalse(select(self.rows, question))

    def test_medium_and_specific_subject_take_priority_over_related_categories(self):
        more = [
            record(15, "Я люблю читать фантастику"),
            record(16, "Я предпочитаю смотреть детективы"),
            record(17, "Я люблю кота", "fact"),
        ]
        self.assertEqual(select(more, "Что посмотреть?"), [more[1]])
        self.assertEqual(select(more, "Что почитать?"), [more[0]])
        self.assertEqual(select(self.rows + more, "Как приготовить кофе?"), [self.rows[3]])

    def test_stable_order_no_stale_or_cross_device_results(self):
        rows = [
            record(1, "У меня кот Рыжик", "fact", created=10),
            record(3, "У меня кот Барсик", "fact", created=10),
            record(5, "У меня кот Снежок", "fact", created=6),
            record(7, "Я люблю своего кота", created=12),
        ]
        expected = [rows[3], rows[1], rows[0], rows[2]]
        before = [r.copy() for r in rows]
        for lookup in (select, matches):
            with self.subTest(lookup=lookup.__name__):
                self.assertEqual(lookup(rows, "кота", limit=10), expected)
                self.assertEqual(lookup(rows[::-1], "кота", limit=2), expected[:2])
                self.assertFalse(lookup(rows, "кота", limit=0))
                self.assertFalse(lookup(rows, "кота", limit=-1))
                self.assertFalse(lookup(rows + [dict(rows[0], device="other")], "кота"))
                self.assertFalse(lookup(rows[1:], "Рыжика"))
                self.assertEqual(rows, before)
        self.assertEqual(select(rows, "кота"), expected[:3])
        self.assertEqual(matches(rows, "кота"), expected)
