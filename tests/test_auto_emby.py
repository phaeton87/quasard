"""Genre-aware suggestions at the real voice entry, with a synthetic catalogue only."""

import unittest
from unittest.mock import AsyncMock, patch

from alice_server.auto_extract import extract
from tests import test_voice_intent as fixture


def movie(i, name, *genres):
    return {"Id": i, "Name": name, "Type": "Movie", "Genres": list(genres)}


CATALOG = [
    movie("a", "Дом", "Horror"),
    movie("b", "Море", "Drama"),
    movie("c", "Шутка", "Comedy"),
    movie("d", "Горизонт", "Sci-Fi", "Ужасы"),
    movie("e", "Марс", "научная фантастика"),
    movie("f", "Орбита", "Science Fiction"),
    movie("g", "Дюна", "Sci-Fi & Fantasy"),
]


class AutoEmbyTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.network = self.enterContext(patch("httpx.AsyncClient.request", side_effect=AssertionError("offline test")))
        self.v = fixture.VoiceIntentTests()
        self.v.addCleanup, self.v.addAsyncCleanup = self.addCleanup, self.addAsyncCleanup
        await self.v.asyncSetUp()
        self.a = self.v.f.a
        self.a.memory.embedder = None
        self.tv = self.v.f.emby
        self.tv.execute = AsyncMock(return_value="Включаю.")
        self.tv._request = AsyncMock(return_value={"Items": CATALOG})
        self.memory = self.a.auto_memory

    async def asyncTearDown(self):
        self.network.assert_not_called()
        self.assertFalse(self.v.model)
        self.tv.session.assert_not_called()
        self.tv.tv.ensure_emby.assert_not_called()
        for call in self.tv._request.await_args_list:
            self.assertEqual(call.args, ("GET", "/Users/u1/Items"))
            self.assertEqual(call.kwargs["params"]["IsPlayed"], "false")

    def save(self, *phrases, device="speaker"):
        for phrase in phrases:
            self.assertTrue(self.memory.save(device, extract(phrase)), phrase)

    async def picks(self, phrase="Что посмотреть вечером?"):
        self.a.store.set_context("speaker")
        await self.v.say(phrase)
        self.tv.execute.assert_not_called()
        return [item["Id"] for item in self.a.store.context("speaker").get("choices", [])]

    async def test_stable_ranking_and_negative_overrides_positive(self):
        self.save("Я люблю научную фантастику", "Я не люблю ужастики")
        self.assertEqual(await self.picks(), ["e", "f", "g"])
        self.assertEqual(await self.picks("Подбери что-нибудь в Эмби, но пока не включай"), ["e", "f", "g"])
        self.assertTrue(self.a.store.context("speaker")["require_explicit_play"])
        self.assertEqual([m["Id"] for m in CATALOG], list("abcdefg"))
        self.a.memory.add("speaker", "rejected", "Орбита")
        self.assertEqual(await self.picks(), ["e", "g", "b"])

    async def test_current_genre_overrides_tastes_but_never_a_title_exclusion(self):
        self.save("Я не люблю ужастики", "Я обожаю комедии")
        self.assertEqual(await self.picks("Посоветуй фильм ужасов"), ["a", "d"])
        self.a.memory.add("speaker", "movie", "фильм Дом", meta={"rating": "bad"})
        self.assertEqual(await self.picks("Подбери фильм ужасов в Эмби"), ["d"])
        self.assertEqual(await self.picks("Предложи фантастику в Эмби"), ["d", "e", "f"])

    async def test_scope_and_opt_out_are_checked_before_loading_tastes(self):
        self.save("Мой любимый жанр кино — фантастика")
        with patch.object(self.memory, "rows", side_effect=AssertionError("must not access station tastes")) as rows:
            for device, dialog in (("acc:demo", "sess"), ("speaker", "speaker"), ("speaker", None), ("speaker", "panel-1")):
                await self.a.recommend(device, "посоветуй фильм", dialog)
                self.assertEqual([item["Id"] for item in self.a.store.context(device)["choices"]], ["a", "b", "c"])
            self.a.store.set_setting("speaker", "private", True)
            self.assertEqual(await self.picks(), ["a", "b", "c"])
            self.a.store.set_setting("speaker", "private", False)
            self.memory.set_enabled("speaker", False)
            self.assertEqual(await self.picks("Подбери фильм в Эмби"), ["a", "b", "c"])
            rows.assert_not_called()

    async def test_unrelated_tastes_and_other_speakers_do_not_change_order(self):
        self.assertEqual(await self.picks(), ["a", "b", "c"])
        self.save("Я не люблю ужастики", device="other")
        self.save("Я люблю читать фантастику", "Я предпочитаю кофе без сахара")
        self.assertEqual(await self.picks(), ["a", "b", "c"])
        self.save("Мне не нравятся фильмы ужасов")
        self.assertEqual(await self.picks(), ["b", "c", "e"])
        self.save("Мне нравятся ужастики")
        self.assertEqual(await self.picks(), ["a", "d", "b"])
        self.memory.clear("speaker", self.memory.rows("speaker"))
        self.assertEqual(await self.picks(), ["a", "b", "c"])

    async def test_genre_does_not_veto_explicit_playback(self):
        self.save("Я не люблю ужастики")
        self.a.memory.add("speaker", "rejected", "Дом")
        await self.v.say("Включи фильм Дом")
        self.tv.execute.assert_awaited_once()
        command = self.tv.execute.await_args.args[0]
        self.assertEqual((command.action, command.title), ("play", "дом"))

    async def test_missing_metadata_and_exhausted_catalogue(self):
        self.save("Я люблю научную фантастику", "Я ненавижу ужасы")
        items = [{"Id": "x", "Name": "Лес"}, {"Id": "y", "Name": "Река", "Genres": None}]
        self.tv._request.return_value = {"Items": [*items, CATALOG[0], CATALOG[4]]}
        self.assertEqual(await self.picks(), ["e", "x", "y"])
        self.tv._request.return_value = {"Items": [CATALOG[0], CATALOG[3]]}
        self.assertEqual(await self.picks(), [])
