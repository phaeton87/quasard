"""No inference, devices, network, or production state."""

import datetime
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from alice_server import llm, qwen_warmup as q
from alice_server.config import LlmCfg


def metrics(count=7, held=(991, 0, 832)):
    return {
        "engine": {"model": "local", "batch_slots": 3, "slot_cache": 1, "gen": 1},
        "live": {
            "state": "idle",
            "running": 0,
            "queued": 0,
            "waiting": 0,
            "admitting": 0,
            "slots": [{"state": "idle", "slot": i, "held_tokens": v} for i, v in enumerate(held)],
        },
        "totals": {"since": 10.6, "requests": count},
        "requests": [{"gen": 1, "prompt_tokens": n, "finish": "stop", "output_tokens": 1} for n in (820, 944)],
    }


class WarmProof(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(patch.object(q, "STAMP", self.folder / "qwen.sha256"))
        self.pids = self.enterContext(patch.object(llm, "_qwen_pids", return_value=("42", "63")))
        self.identity = self.enterContext(patch.object(q, "identity", return_value=("boot", (10, 20))))
        self.cfg = LlmCfg(
            preload_fallback=True,
            reuse_warmup=True,
            semantic_commands=True,
            fallback_model="local",
            plan_model="local",
            plan_base_url=q.LOCAL,
            fallback_base_url=q.LOCAL,
            system_prompt_file=str(self.folder / "prompt"),
            system_prompt="test-private-system-message",
        )
        self.metrics = self.enterContext(patch.object(q, "_metrics", side_effect=[metrics(5), metrics(7)]))
        self.calls = []
        await self.warm()
        self.assertEqual(self.calls, [False, True])
        self.saved = q.STAMP.read_bytes()
        self.calls.clear()
        self.metrics.side_effect = None
        self.metrics.return_value = metrics()

    async def warm(self, fail=False):
        d = llm.Dialog(self.cfg)

        async def tokens(messages, *, fallback, max_tokens, json_mode):
            self.assertTrue(fallback)
            self.calls.append(json_mode)
            if fail and json_mode:
                raise TimeoutError
            yield '{"action":"none","arg":""}' if json_mode else "А"

        d._tokens = tokens
        try:
            await d.warm_local()
            self.assertEqual(d.local_stats()["warmed"], not fail)
        finally:
            await d._client.aclose()

    async def test_new_bridge_skips_exact_live_pair(self):
        await self.warm()
        self.assertFalse(self.calls)
        self.assertEqual(q.STAMP.stat().st_mode & 0o777, 0o600)
        self.assertRegex(q.STAMP.read_text(), r"^[0-9a-f]{64}$")
        self.assertEqual(list(self.folder.iterdir()), [q.STAMP])

    async def test_pid_reuse_missing_identity_prompt_and_new_date(self):
        self.identity.return_value = ("boot", (10, 21))
        await self.warm()
        self.identity.return_value = ()
        await self.warm()
        self.identity.return_value = ("boot", (10, 20))
        self.pids.return_value = ()
        await self.warm()
        self.pids.return_value = ("42", "63")
        q.STAMP.write_bytes(self.saved)
        with patch("alice_server.command_plan._PROMPT", "different"):
            await self.warm()
        q.STAMP.write_bytes(self.saved)
        with patch("alice_server.llm.datetime") as clock:
            clock.now.return_value = datetime.datetime(2040, 1, 1, 4)
            await self.warm()
        q.STAMP.write_bytes(self.saved)
        self.cfg.system_prompt = "other"
        await self.warm()
        self.assertEqual(self.calls, [False, True] * 6)

    async def test_missing_prompt_and_missing_identity_cannot_reuse(self):
        d = llm.Dialog(self.cfg)
        self.addAsyncCleanup(d._client.aclose)
        prompt = Path(self.cfg.system_prompt_file)
        prompt.write_text("local custom greeting")

        async def tokens(messages, *, fallback, max_tokens, json_mode):
            self.calls.append(json_mode)
            yield '{"action":"none","arg":""}' if json_mode else "А"

        d._tokens = tokens
        await d.warm_local()
        self.assertFalse(q.STAMP.exists())
        prompt.unlink()
        await d.warm_local()
        self.identity.return_value = ()
        await d.warm_local()
        await d.warm_local()
        self.assertEqual(self.calls, [False, True] * 4)

    async def test_busy_replaced_engine_partial_or_new_request(self):
        for key, field, value in [
            ("engine", "gen", 2),
            ("engine", "model", "other"),
            ("engine", "slot_cache", 0),
            ("live", "running", 1),
            ("live", "queued", 1),
            ("live", "state", "unloaded"),
            ("live", "slots", []),
            ("totals", "since", 20.3),
            ("totals", "requests", 8),
        ]:
            with self.subTest(field=field):
                q.STAMP.write_bytes(self.saved)
                data = metrics()
                data[key][field] = value
                self.metrics.return_value = data
                self.calls.clear()
                await self.warm()
                self.assertEqual(self.calls, [False, True])
        q.STAMP.write_bytes(self.saved)
        self.metrics.return_value = metrics(held=(991, 0, 0))
        self.calls.clear()
        await self.warm()
        self.assertEqual(self.calls, [False, True])

    async def test_no_persistence_on_concurrency_or_failure(self):
        q.STAMP.unlink()
        self.metrics.side_effect = [metrics(5), metrics(8)]
        await self.warm()
        self.assertFalse(q.STAMP.exists())
        self.metrics.side_effect = [metrics(5)]
        await self.warm(fail=True)
        self.assertFalse(q.STAMP.exists())

    async def test_invalid_stamp_unavailable_and_other_origin(self):
        q.STAMP.write_bytes(b"corrupt")
        await self.warm()
        self.metrics.side_effect = OSError()
        await self.warm()
        self.metrics.reset_mock()
        self.cfg.plan_base_url = self.cfg.fallback_base_url = "http://127.0.0.1:19138/v1"
        await self.warm()
        self.metrics.assert_not_called()
        self.assertEqual(self.calls, [False, True] * 3)
