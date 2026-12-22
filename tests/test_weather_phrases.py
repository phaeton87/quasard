"""Weather wording: umbrella questions and city follow-up through the voice session."""
import unittest
from unittest.mock import AsyncMock, patch

from tests import test_voice_intent as voice


class WeatherPhrases(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.fx = voice.VoiceIntentTests()
        self.fx.addCleanup, self.fx.addAsyncCleanup = self.addCleanup, self.addAsyncCleanup
        await self.fx.asyncSetUp()
        self.session = self.fx.session
        self.f = self.fx.f
        self._ref = 0

    async def sayu(self, phrase):
        self._ref += 1
        self.session.spoken.clear()
        await self.session._answer(f"wv{self._ref}", f"wvreq{self._ref}", 1, phrase)
        return self.f.said()

    async def test_umbrella_question_goes_to_weather(self):
        with patch("alice_server.webtools.context_for", new_callable=AsyncMock,
                   return_value="Погода: завтра дождь.") as weather:
            reply = await self.sayu("Нужен ли зонт завтра?")
        weather.assert_awaited_once()
        self.assertEqual(weather.await_args.args[0], "Нужен ли зонт завтра?")
        self.assertIn("Погода: завтра дождь.", reply)

    async def test_city_followup_uses_new_city_and_keeps_it(self):
        with patch("alice_server.webtools.context_for", new_callable=AsyncMock,
                   return_value="Погода: тест.") as weather:
            await self.sayu("Какая погода в Москве?")
            await self.sayu("А в Питере?")
            await self.sayu("А завтра?")
            await self.sayu("А в Казани?")
        queries = [call.args[0] for call in weather.await_args_list]
        self.assertEqual(len(queries), 4)
        self.assertIn("москв", queries[0].lower())
        self.assertEqual(queries[1], "погода а в питере")
        self.assertEqual(queries[2], "погода а завтра Санкт-Петербург")
        self.assertEqual(queries[3], "погода а в казани")

    async def test_city_followup_requires_weather_context(self):
        with patch("alice_server.webtools.context_for", new_callable=AsyncMock,
                   return_value="Погода: тест.") as weather:
            await self.sayu("А в Питере?")
        weather.assert_not_awaited()
