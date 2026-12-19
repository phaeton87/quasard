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
        for text in ("Включи телевизор", "Запиши заметку поменяй озвучку на LostFilm", "Что сегодня вышло", "Скачай"):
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
