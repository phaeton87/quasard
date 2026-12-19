"""Bounded heap maintenance, warmup reuse and exact synthesis controls."""
import os
from types import SimpleNamespace
import unittest
from unittest.mock import AsyncMock, Mock, patch

import wake_listener as wake


class WakeMemoryTests(unittest.IsolatedAsyncioTestCase):
    def test_glibc_is_optional(self):
        with patch.dict(os.environ, VOSK_TRIM_IDLE="0"):
            self.assertIsNone(wake._heap_trim())
        with patch.dict(os.environ, VOSK_TRIM_IDLE="1"), patch("wake_listener.sys.platform", "darwin"):
            self.assertIsNone(wake._heap_trim())
        with (patch.dict(os.environ, VOSK_TRIM_IDLE="1"), patch("wake_listener.sys.platform", "linux"),
              patch("ctypes.CDLL", return_value=object())):
            self.assertIsNone(wake._heap_trim())

    async def test_trim_only_after_endpoints_without_reset(self):
        class End(BaseException):
            pass

        rec = Mock()
        rec.AcceptWaveform.side_effect = [False, True, True, True, True]
        rec.Result.return_value = '{"text":"доброе утро"}'
        vosk = SimpleNamespace(Model=Mock(), KaldiRecognizer=Mock(return_value=rec), SetLogLevel=Mock())
        loop = Mock()
        current = 0
        loop.time.side_effect = lambda: current
        trimmed = []

        def trim(value):
            trimmed.append((value, rec.Result.call_count))
            if len(trimmed) == 2:
                raise OSError("unsupported")

        stamps = iter((310, 320, 350, 630, 940))

        async def receive(*args, **kwargs):
            nonlocal current
            current = next(stamps, None)
            if not current:
                raise End
            return bytes(512), ("127.0.0.1", 3030)

        mocked = SimpleNamespace(get_running_loop=lambda: loop, wait_for=receive,
                                 to_thread=AsyncMock(side_effect=lambda fn, *args: fn(*args)))
        with (patch.dict("sys.modules", vosk=vosk), patch.dict(os.environ, DEVICE_ID="synthetic"),
              patch.object(wake, "socket", Mock()), patch.object(wake, "asyncio", mocked),
              patch.object(wake, "_heap_trim", return_value=trim), patch.object(wake, "WAKE_SENDER_PREFIX", ""),
              patch.object(wake, "send_cancel") as send, self.assertRaises(End)):
            await wake.main()
        self.assertEqual(trimmed, [(0, 1), (0, 3)])
        self.assertEqual(rec.AcceptWaveform.call_count, 5)
        self.assertEqual(vosk.Model.call_count, 1)
        rec.Reset.assert_not_called()
        send.assert_not_called()


class VoiceMemoryTests(unittest.TestCase):
    def test_synthesis_context_and_restore(self):
        import torch
        import tts_silero_server as server

        model = Mock(speakers=["kseniya"])
        model.apply_tts.return_value = torch.zeros(128)
        with (patch.object(server, "_load", return_value=model),
              patch("torch.jit.optimized_execution", wraps=torch.jit.optimized_execution) as jit):
            results = []
            for opt, cuda in (("0", False), ("1", True), ("1", False)):
                with (patch.dict(os.environ, SILERO_CPU_SIMPLE_JIT=opt),
                      patch("torch.cuda.is_available", return_value=cuda)):
                    results.append(server.speech(server.SpeechIn(input="Да.", voice="kseniya")).body)
                    if cuda or opt == "0":
                        jit.assert_not_called()
            self.assertEqual(len(set(results)), 1)
            jit.assert_called_once_with(False)
            model.apply_tts.assert_called_with(text="Да.", speaker="kseniya", sample_rate=48000)
            model.apply_tts.side_effect = ValueError("test")
            with (patch.dict(os.environ, SILERO_CPU_SIMPLE_JIT="1"),
                  patch("torch.cuda.is_available", return_value=False),
                  self.assertRaises(ValueError)):
                server.speech(server.SpeechIn(input="Да."))
            self.assertEqual(jit.call_count, 2)
