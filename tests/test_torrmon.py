import unittest
from alice_server.torrmon import parse


class StationTests(unittest.TestCase):
    def test_six_shortcuts(self):
        for text, intent, term in [
            ("Скачай последний сезон Клиники", "latest", "Клиника"),
            ("Найди этот фильм в хорошем качестве", "better", ""),
            ("Что сегодня вышло из моих сериалов?", "today", ""),
            ("Включи то, что только что скачалось", "last", ""),
            ("Поменяй озвучку на LostFilm", "audio", "lostfilm"),
            ("Выключи телевизор после этой серии", "after", ""),
        ]:
            with self.subTest(text=text):
                self.assertEqual(parse(text), (intent, term))

    def test_ordinary_commands_are_not_hijacked(self):
        for text in ("Включи телевизор", "Переключи озвучку на Рэд Хэд Саунд", "Смени озвучку на TVShows", "Запиши заметку поменяй озвучку на LostFilm", "Что сегодня вышло", "Скачай"):
            self.assertIsNone(parse(text))

class DialogueTests(unittest.IsolatedAsyncioTestCase):
    async def test_dialogue(self):
        from unittest.mock import patch, AsyncMock
        from alice_server import torrmon
        with patch.object(torrmon, "request", new_callable=AsyncMock) as send:
            send.return_value = "Добавлен сериал Клиника, сезон 11"
            await torrmon.dialogue("a", "Скачай последний сезон Клиники")
            self.assertIsNone(await torrmon.dialogue("b", "Включи первую"))
            await torrmon.dialogue("a", "А сколько там серий?")
            send.assert_awaited_with("count", "Клиника")
            await torrmon.dialogue("a", "Включи первую")
            send.assert_awaited_with("first", "Клиника")
            await torrmon.dialogue("a", "Погода в Москве")
            self.assertIsNone(await torrmon.dialogue("a", "Включи первую"))

    def test_scenarios(self):
        self.assertEqual(parse("Включи следующую серию и выключи телевизор после неё"), ("next-after", ""))
        self.assertEqual(parse("Скачай фильм Дюна и сообщи, когда можно смотреть"), ("movie-wait", "дюна"))


class CinemaTests(unittest.IsolatedAsyncioTestCase):
    def test_shortcuts(self):
        for text, intent, term in [
            ("Что у меня сегодня вышло и уже можно смотреть?", "ready-today", ""),
            ("Почему нет следующей серии Клиники?", "missing", "Клиника"),
            ("Какие сериалы я начал и не досмотрел?", "unfinished", ""),
            ("Напомни вечером посмотреть последнюю серию", "later-series", "evening:"),
            ("Напомни завтра посмотреть последнюю серию Клиники", "later-series", "tomorrow:Клиника"),
            ("Напомни на выходных посмотреть последнюю серию", "later-series", "weekend:"),
            ("Найди этот сериал в другой озвучке", "other-audio", ""),
            ("Какие ещё озвучки есть у Клиники?", "other-audio", "Клиника"),
            ("Что можно посмотреть за полчаса?", "fits", "30"),
            ("Что я могу посмотреть за сорок пять минут?", "fits", "45"),
            ("Что можно посмотреть за час?", "fits", "60"),
        ]:
            with self.subTest(text=text):
                self.assertEqual(parse(text), (intent, term))

    def test_target_episode(self):
        import json
        for text, expected in [
            ("Скачай третью серию второго сезона и сообщи, когда будет готова", [2, 3, "", ""]),
            ("Скачай третью серию второго сезона Клиники в озвучке Лостфильм и сообщи когда будет готова", [2, 3, "Клиника", "LostFilm"]),
            ("Загрузи 4 серию 10 сезона сериала Восемь дней и скажи когда можно смотреть", [10, 4, "восемь дней", ""]),
            ("Скачай двадцать первую серию второго сезона в озвучке HDRezka и сообщи, когда она будет готова.", [2, 21, "", "hdrezka"]),
        ]:
            with self.subTest(text=text):
                intent, term = parse(text)
                self.assertEqual(intent, "episode-wait")
                self.assertEqual(json.loads(term), expected)
                self.assertLessEqual(len(term), 150)

    async def test_dialogue_no_side_effects_for_unrelated_text(self):
        from unittest.mock import patch, AsyncMock
        from alice_server import torrmon
        with patch.object(torrmon, "request", new_callable=AsyncMock, return_value="Готово") as send:
            for text in ("Запиши заметку что можно посмотреть за полчаса", "Напомни вечером посмотреть прогноз",
                         "Скачай серию", "Скачай любую серию второго сезона и сообщи когда будет готова",
                         "Не скачивай третью серию второго сезона", "Поменяй озвучку", "Какие сериалы я смотрел?"):
                self.assertIsNone(await torrmon.dialogue("test", text))
            send.assert_not_awaited()
            self.assertEqual(await torrmon.dialogue("test", "Почему нет следующей серии Клиники?"), "Готово")
            send.assert_awaited_once_with("missing", "Клиника")

    async def test_assistant_routes_before_calendar_and_emby(self):
        import tempfile
        from types import SimpleNamespace
        from unittest.mock import AsyncMock, patch
        from alice_server.assistant import Assistant
        from alice_server.config import Config
        from alice_server import torrmon

        with tempfile.TemporaryDirectory() as tmp, patch.object(torrmon, "request", new_callable=AsyncMock,
                                                                 return_value="Ответ TorrMon") as send:
            cfg = Config()
            cfg.server.data_dir = tmp
            assistant = Assistant(SimpleNamespace(cfg=cfg, connections={}, dialog=SimpleNamespace(reset=lambda d: None)))
            try:
                for query in ("Скачай третью серию второго сезона и сообщи, когда будет готова",
                              "Напомни вечером посмотреть последнюю серию", "Почему нет следующей серии Клиники?",
                              "Найди этот сериал в другой озвучке",
                              "Какие озвучки есть у этой серии?", "Включи эту серию в TVShows",
                              "Какие серии уже есть в LostFilm?", "Скачай недостающие серии этого сезона",
                              "Если до завтра не будет LostFilm, скачай HDRezka", "Какие сериалы я жду?",
                              "Что появилось с моего последнего просмотра?", "Почему выбрана именно эта раздача?",
                              "Включи следующую серию с той же озвучкой", "Больше не предлагай эту озвучку для этого сериала"):
                    reply = await assistant.handle("test", query)
                    self.assertEqual(reply.text, "Ответ TorrMon")
                    send.assert_awaited_with(*parse(query))
            finally:
                await assistant.close()


class VersionTests(unittest.IsolatedAsyncioTestCase):
    def test_version_shortcuts(self):
        import json
        for query, intent, term in [
            ("Какие озвучки есть у этой серии?", "episode-audio", ""),
            ("Включи эту серию в TVShows.", "play-audio", "tvshows"),
            ("Включи эту серию в озвучке Ти Ви Шоус.", "play-audio", "ти ви шоус"),
            ("Какие серии уже есть в LostFilm?", "episodes-in", "lostfilm"),
            ("Скачай недостающие серии этого сезона.", "repair-season", ""),
            ("Если до завтра не будет LostFilm, скачай HDRezka.", "fallback-audio", json.dumps(["lostfilm", "hdrezka"])),
            ("Какие сериалы я жду?", "waiting", ""),
            ("Что появилось с моего последнего просмотра?", "since-view", ""),
            ("Почему выбрана именно эта раздача?", "why-release", ""),
            ("Включи следующую серию с той же озвучкой.", "next-same", ""),
            ("Больше не предлагай эту озвучку для этого сериала.", "ignore-audio", ""),
            ("Поменяй озвучку на Ти Ви Шоус", "audio", "ти ви шоус"),
            ("Поменяй озвучку на вторую", "audio", "2"),
            ("Поменяй озвучку на дорожку номер два", "audio", "2"),
        ]:
            with self.subTest(query=query):
                self.assertEqual(parse(query), (intent, term))
                self.assertLessEqual(len(term), 150)
                self.assertIsNone(parse("Запиши заметку " + query))
                self.assertIsNone(parse("Не " + query))

    async def test_repeated_numbers_never_trigger_a_subscription(self):
        import json
        from unittest.mock import AsyncMock, patch
        from alice_server import torrmon

        with patch.object(torrmon, "request", new_callable=AsyncMock) as send:
            for numbers in ("вторую третью серию первого", "третью третью серию первого",
                            "третью серию первого второго", "3 3 серию 1", "третью серию 2 3",
                            "двадцатую первую серию третьего", "двадцать двадцать серию первого"):
                reply = await torrmon.dialogue("test", f"Скачай {numbers} сезона Клиники и сообщи, когда будет готова")
                self.assertIn("Уточните", reply)
            send.assert_not_awaited()
            for ordinal, number in (("двадцать первую", 21), ("сто двадцать третью", 123), ("семнадцатую", 17)):
                intent, term = parse(f"Скачай {ordinal} серию первого сезона Клиники и сообщи, когда будет готова")
                self.assertEqual(intent, "episode-wait")
                self.assertEqual(json.loads(term), [1, number, "Клиника", ""])
