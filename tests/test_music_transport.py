import tempfile
import time
from types import SimpleNamespace
import unittest
from pathlib import Path
from unittest.mock import AsyncMock

from alice_server import intents
from alice_server.config import MusicCfg
from alice_server.music import GET_NEXT, Session, TrackInfo
from alice_server.music_zgpd import Music
from alice_server.uniproxy import UniproxySession


class MusicTransportTests(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.music = Music(MusicCfg(), Path(self.temp.name))
        self.track = TrackInfo("42", "Трек", "Исполнитель", 200000, "")
        self.session = Session("list", "Плейлист", queue=[self.track], pos=0)
        self.music.sessions["speaker"] = self.session

    def playing(self):
        session = UniproxySession.__new__(UniproxySession)
        session.device_id = "speaker"
        session.svc = SimpleNamespace(music=self.music)
        self.music._token = "fake"
        self.music.stream_url = AsyncMock(return_value=("http://localhost/track", 320))
        session._note_player_state({"PlayerState": "Playing", "CurrentlyPlaying": {"StreamId": "42"},
                                    "OffsetMs": 47123, "DurationMs": 200000})
        return session

    async def test_media_seek_keeps_playlist_and_exact_offset(self):
        session = self.playing()
        self.session.queue.append(TrackInfo("43", "Следующая", "Автор", 60000, ""))
        for phrase, target in (("Повтори последние 15 секунд песни", 32123),
                               ("Промотай песню на полминуты", 77123),
                               ("Перемотай трек на минуту назад", 0), ("Начни песню сначала", 0)):
            with self.subTest(phrase=phrase):
                speech, actions, _ = await session._music_command("req", *intents.match_music(phrase))
                self.assertEqual(speech, "")
                self.assertEqual([a["name"] for a in actions], ["audio_play", GET_NEXT])
                self.assertEqual(actions[0]["payload"]["stream"]["offset_ms"], target)
                self.assertEqual(actions[0]["payload"]["stream"]["id"], "42")
                self.assertEqual(self.session.pos, 0)
                self.assertEqual(len(self.session.queue), 2)
                self.assertIs(self.music.sessions["speaker"], self.session)

    async def test_track_time_is_read_only_even_on_pause(self):
        session = self.playing()
        session._last_player_state["PlayerState"] = "Paused"
        for phrase, want in (("Сколько осталось до конца песни?", "две минуты тридцать три секунды"),
                             ("На какой минуте трека?", "сорок семь секунд")):
            answer, actions, _ = await session._music_command("req", *intents.match_music(phrase))
            self.assertIn(want, answer)
            self.assertFalse(actions)
        self.music.stream_url.assert_not_called()

    async def test_media_seek_refuses_stale_unknown_or_paused(self):
        for problem in ("changed", "stale", "paused", "stopped", "missing", "past-end", "radio", "negative"):
            with self.subTest(problem=problem):
                s = self.playing()
                state = s._last_player_state
                if problem in ("changed", "radio"):
                    state["CurrentlyPlaying"]["StreamId"] = "99" if problem == "changed" else "radio:42"
                if problem == "stale":
                    s._last_player_state_at = time.time() - 90
                if problem in ("paused", "stopped"):
                    state["PlayerState"] = problem.capitalize()
                if problem in ("missing", "past-end", "negative"):
                    state["OffsetMs"] = {"missing": None, "past-end": 197000, "negative": -1}[problem]
                speech, actions, _ = await s._music_command("req", "seek", "10")
                self.assertTrue(speech)
                self.assertFalse(actions)
                self.music.stream_url.assert_not_called()

    async def test_media_seek_discards_directive_after_change_during_lookup(self):
        s = self.playing()

        async def change(*args):
            s._note_player_state({"PlayerState": "Playing", "CurrentlyPlaying": {"StreamId": "99"}})
            return "http://localhost/old", 320

        self.music.stream_url.side_effect = change
        speech, actions, _ = await s._music_command("req", "seek", "10")
        self.music.stream_url.assert_awaited_once()
        self.assertIn("Не перематываю", speech)
        self.assertFalse(actions)

    async def test_pause_keeps_track_and_queue(self):
        directives = await self.music.pause_directives("speaker", "request")
        self.assertEqual([d["name"] for d in directives], ["playback_pause"])
        self.assertIs(self.session.current, self.track)
        self.assertEqual(self.session.pos, 0)
        self.assertEqual(self.session.queue, [self.track])

    async def test_resume_uses_exact_device_offset(self):
        self.music.observe_player_state("speaker", {
            "PlayerState": "Paused", "OffsetMs": 47123,
            "CurrentlyPlaying": {"StreamId": "42"},
        })
        self.music.stream_url = AsyncMock(return_value=("http://local/t/42", 320))
        directives = await self.music.resume_directives("speaker", "request")
        self.assertEqual(directives[0]["payload"]["stream"]["offset_ms"], 47123)
        self.assertEqual(directives[0]["payload"]["stream"]["id"], "42")
        self.assertEqual(self.session.pos, 0)

    async def test_resume_already_playing_does_not_restart(self):
        self.music.observe_player_state("speaker", {
            "PlayerState": "Playing", "CurrentlyPlaying": {"StreamId": "42"}, "OffsetMs": 9999,
        })
        self.music.play_directives = AsyncMock()
        self.assertEqual(await self.music.resume_directives("speaker", "request"), [])
        self.music.play_directives.assert_not_called()

    async def test_unsolicited_transport_command_is_push(self):
        session = UniproxySession.__new__(UniproxySession)
        session.send_json = AsyncMock()
        await session.speak_directives([{"name": "playback_pause", "type": "client_action"}])
        message = session.send_json.await_args.args[0]
        self.assertEqual(message["directive"]["header"]["namespace"], "System")
        self.assertEqual(message["directive"]["header"]["name"], "Push")

    async def test_pause_and_resume_phrases(self):
        for phrase in ("стоп", "пауза", "останови музыку", "выключи музыку"):
            self.assertEqual(intents.match_music(phrase), ("pause", ""))
        for phrase in ("продолжи", "продолжи музыку", "продолжай", "возобнови"):
            self.assertEqual(intents.match_music(phrase), ("resume", ""))

class RateFailureTests(unittest.IsolatedAsyncioTestCase):
    def test_info_missing_id_defaults_empty(self):
        from alice_server.music_zgpd import Music

        info = Music._info({"title": "x"})
        self.assertEqual(info.id, "")

    async def test_rate_failure_returns_none_not_current(self):
        import contextlib
        from types import SimpleNamespace

        from alice_server.music_zgpd import Music

        music = Music.__new__(Music)
        current = Music._info({"id": 7, "title": "Семь", "artist_name": "A", "duration": 1})
        music.sessions = {"speaker": SimpleNamespace(current=current)}

        class DeadClient:
            async def post(self, url):
                raise RuntimeError("zgpd down")

        @contextlib.asynccontextmanager
        async def dead_http():
            yield DeadClient()

        music._http = dead_http
        result = await music.rate("speaker", True)
        self.assertIsNone(result)

class RadioDeadlineTests(unittest.IsolatedAsyncioTestCase):
    async def test_radio_genre_loop_stops_at_deadline(self):
        import asyncio as _asyncio
        from unittest.mock import patch

        from alice_server import music_zgpd
        from alice_server.music_zgpd import Music

        music = Music.__new__(Music)
        calls = []

        async def fake_get(path):
            calls.append(path)
            if path.endswith("/api/radio/genres"):
                return {"genres": [{"key": f"g{i}", "label": f"жанр{i}"} for i in range(6)]}
            await _asyncio.sleep(0.2)
            return {"stations": []}

        music._get = fake_get
        with patch.object(music_zgpd, "_RADIO_DEADLINE_S", 0.35):
            result = await music._radio_station("джаз")
        self.assertIsNone(result)
        station_calls = [c for c in calls if "stations?genre=" in c]
        self.assertLessEqual(len(station_calls), 3)
