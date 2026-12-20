"""Recommendation exclusions are explicit, reversible and never a playback veto."""

import unittest
from unittest.mock import AsyncMock, Mock

from tests import test_voice_intent as fixture

MOVIE = {"Id": "a", "Name": "Форсаж", "Type": "Movie"}
SEQUEL = {"Id": "b", "Name": "Форсаж 10", "Type": "Movie"}
SERIES = {"Id": "c", "Name": "Форсаж", "Type": "Series"}
OTHER = {"Id": "d", "Name": "Дюна", "Type": "Movie"}


class RecommendationMemoryTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.v = fixture.VoiceIntentTests()
        self.v.addCleanup, self.v.addAsyncCleanup = self.addCleanup, self.addAsyncCleanup
        await self.v.asyncSetUp()
        self.a = self.v.f.a
        self.a.memory.embedder = None
        self.a.remember_background = Mock()
        self.tv = self.v.f.emby
        self.tv.execute = AsyncMock(return_value="Включаю: Форсаж.")
        self.tv._request = AsyncMock(return_value={"Items": [MOVIE, SEQUEL, SERIES, OTHER]})

    async def say(self, text):
        reply = await self.a.memory_turn("speaker", text, self.a.store.context("speaker"), "sess")
        self.assertIsNotNone(reply, text)
        return reply

    async def picks(self, *, suggest=False):
        self.a.store.set_context("speaker")
        if suggest:
            text = "подбери что-нибудь в эмби на вечер"
            await self.a.suggest("speaker", text, text, "sess")
        else:
            await self.a.recommend("speaker", "посоветуй фильм", "sess")
        self.tv.execute.assert_not_called()
        ids = [r["Id"] for r in self.a.store.context("speaker").get("choices", [])]
        self.v.session._clear_offers(cancel=True)
        return ids

    async def test_named_movie_excluded_from_both_routes_until_forgotten(self):
        await self.say("Не предлагай фильм «Форсаж»")
        for suggest in (True, False):
            self.assertEqual(await self.picks(suggest=suggest), ["b", "c", "d"])
        await self.say("Забудь про Форсаж")
        self.assertEqual(await self.picks(), ["a", "b", "c"])

    async def test_rating_updates_and_series_do_not_affect_same_named_movie(self):
        await self.say("Фильм Форсаж не понравился")
        self.assertEqual(await self.picks(), ["b", "c", "d"])
        await self.say("Мне понравился фильм Форсаж")
        self.assertEqual(await self.picks(), ["a", "b", "c"])
        await self.say("Больше не предлагай мне сериал Форсаж")
        self.assertEqual(await self.picks(suggest=True), ["a", "b", "d"])

    async def test_direct_play_is_unchanged(self):
        await self.say("Не предлагай фильм Форсаж")
        await self.v.say("Включи фильм Форсаж")
        self.tv.execute.assert_awaited_once()
        command = self.tv.execute.await_args.args[0]
        self.assertEqual((command.action, command.title), ("play", "форсаж"))
        self.assertFalse(self.v.model)

    async def test_no_substring_fuzzy_or_unrelated_veto(self):
        await self.say("Не предлагай фильмы про машины")
        await self.say("Не предлагай фильм Форс")
        self.a.memory.add("speaker", "preference", "Форсаж")
        self.a.memory.add("speaker", "movie", "Форсаж", meta={"rating": "good"})
        self.a.memory.add("other", "rejected", "Форсаж")
        self.assertEqual(await self.picks(), ["a", "b", "c"])
        self.a.memory.add("speaker", "rejected", "Форсаж")
        self.assertEqual(await self.picks(suggest=True), ["b", "d"])
