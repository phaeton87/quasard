"""Правило позиции wake-word: обращение к колонке, а не фоновая речь/телевизор."""
import os
import unittest

os.environ["WAKE_WORDS"] = "говно,гавно,гoвно"

import wake_listener


class WakePositionTests(unittest.TestCase):
    def test_latin_wake_words_are_normalized(self):
        self.assertIn("говно", wake_listener.WAKE_WORDS)
        self.assertEqual(wake_listener.fix_hypothesis("гoвно"), "говно")

    def test_wake_word_must_be_first_or_after_interjection(self):
        self.assertEqual(wake_listener.control_for("говно"), "listen")
        self.assertEqual(wake_listener.control_for("эй говно"), "listen")
        self.assertEqual(wake_listener.control_for("говно поставь таймер"), "listen")
        self.assertIsNone(wake_listener.control_for("давно говно"))
        self.assertIsNone(wake_listener.control_for("плетей говно"))
        self.assertIsNone(wake_listener.control_for("и кирпича формы говно"))

    def test_stop_phrases_work_anywhere(self):
        self.assertEqual(wake_listener.control_for("заткнись"), "cancel")
        self.assertEqual(wake_listener.control_for("ну заткнись"), "cancel")


if __name__ == "__main__":
    unittest.main()

class WakeEnvGuardTests(unittest.TestCase):
    def test_safe_int_fallback_and_clamp(self):
        from unittest.mock import patch

        with patch.dict(os.environ, {"WAKE_PORT": "abc"}):
            self.assertEqual(wake_listener._safe_int("WAKE_PORT", 5999, 1, 65535), 5999)
        with patch.dict(os.environ, {"WAKE_PORT": "99999"}):
            self.assertEqual(wake_listener._safe_int("WAKE_PORT", 5999, 1, 65535), 65535)
        with patch.dict(os.environ, {"MAX_WAKE_WORDS": ""}):
            self.assertEqual(wake_listener._safe_int("MAX_WAKE_WORDS", 5, 0, 1000), 5)

    def test_cancel_token_with_punctuation_anywhere(self):
        self.assertEqual(wake_listener.control_for("ну заткнись!"), "cancel")
        self.assertEqual(wake_listener.control_for("заткнись, пожалуйста"), "cancel")


class WakeWiringTests(unittest.IsolatedAsyncioTestCase):
    async def test_flush_path_processes_hypothesis(self):
        import asyncio
        from types import SimpleNamespace
        from unittest.mock import AsyncMock, Mock, patch

        class End(BaseException):
            pass

        decoder = Mock()
        decoder.AcceptWaveform.return_value = False
        decoder.FinalResult.return_value = '{"text":"заткнись"}'
        vosk = SimpleNamespace(Model=Mock(), KaldiRecognizer=Mock(return_value=decoder), SetLogLevel=Mock())
        current = 0
        loop = Mock()
        loop.time.side_effect = lambda: current
        jobs = []

        async def receive(*args, **kwargs):
            nonlocal current
            current += 1
            if current == 1:
                return bytes(512), ("127.0.0.1", 1234)
            if current < 4:
                raise TimeoutError
            raise End

        def schedule(coro):
            task = asyncio.create_task(coro)
            jobs.append(task)
            return task

        mocked = SimpleNamespace(get_running_loop=lambda: loop, wait_for=receive, create_task=schedule,
                                 to_thread=AsyncMock(side_effect=lambda fn, *args: fn(*args)))
        with (patch.dict("sys.modules", vosk=vosk), patch.dict("os.environ", DEVICE_ID="synthetic"),
              patch.object(wake_listener, "WAKE_SENDER_PREFIX", ""), patch.object(wake_listener, "asyncio", mocked),
              patch.object(wake_listener, "socket", Mock()), patch.object(wake_listener, "_heap_trim", return_value=None),
              patch.object(wake_listener, "send_cancel", return_value=True) as send):
            with self.assertRaises(End):
                await wake_listener.main()
            await asyncio.gather(*jobs)
            self.assertEqual(len(jobs), 1)
            decoder.FinalResult.assert_called_once_with()
            decoder.Reset.assert_called_once_with()
            send.assert_called_once_with("synthetic", "заткнись")
