"""Alarm/timer/notes question wording variants through the voice session."""
import unittest

from tests import test_voice_intent as voice


class PhraseVariants(unittest.IsolatedAsyncioTestCase):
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
        await self.session._answer(f"pv{self._ref}", f"pvreq{self._ref}", 1, phrase)
        return self.f.said()

    async def test_timer_running_and_alarm_when_questions(self):
        self.assertIn("Таймер на пять минут запущен", await self.sayu("Поставь таймер на пять минут"))
        self.assertIn("Осталось пять минут", await self.sayu("Какие таймеры запущены?"))
        await self.sayu("Поставь будильник на семь утра")
        for phrase in ("На когда будильник?", "На когда у меня будильник?",
                       "Когда будильник?", "Во сколько будильник?"):
            with self.subTest(phrase=phrase):
                reply = await self.sayu(phrase)
                self.assertIn("Ближайший будильник прозвенит", reply)
                self.assertIn("семь часов ноль минут", reply)

    async def test_notes_listing_phrasings(self):
        await self.sayu("Запиши заметку купить хлеб")
        for phrase in ("Покажи заметки", "Какие заметки?", "Какие у меня есть заметки?",
                       "Что в заметках?", "Мои заметки", "Какие у меня заметки?"):
            with self.subTest(phrase=phrase):
                self.assertIn("купить хлеб", await self.sayu(phrase))

    async def test_otklyuchi_cancels_alarm_and_reminder(self):
        await self.sayu("Поставь будильник на семь утра")
        self.assertIn("Отменила: Пора вставать.", await self.sayu("Отключи будильник"))
        await self.sayu("Поставь будильник на восемь утра")
        await self.sayu("Поставь будильник на девять утра")
        self.assertIn("Отменено заданий: 2.", await self.sayu("Отключи все будильники"))
        await self.sayu("Напомни завтра в девять утра позвонить")
        self.assertIn("Отменила: позвонить.", await self.sayu("Отключи напоминание"))
