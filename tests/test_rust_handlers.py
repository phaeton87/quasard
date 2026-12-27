"""Ensure signatures and dispatch stay in sync after moving implementations to Rust."""
import ast
import asyncio
from collections import Counter
from pathlib import Path
import operator
import re
import unittest

import kolonka_native
from kolonka_async import iterate, wait

ROOT = Path(__file__).resolve().parents[1]
RUST = ROOT / "rust"
BINDINGS = [*sorted((ROOT / "alice_server").glob("*.py")), ROOT / "home/vacuum_service.py",
            ROOT / "wake_listener.py", ROOT / "tts_silero_server.py"]


class BindingTests(unittest.TestCase):
    def test_registered_handlers_have_matching_signatures(self):
        actual = Counter()
        expected = Counter()
        for source in BINDINGS:
            for call in ast.walk(ast.parse(source.read_text())):
                if isinstance(call, ast.Call) and isinstance(call.func, ast.Attribute):
                    if call.func.attr == "run" and isinstance(call.func.value, ast.Name) and call.func.value.id == "_rust":
                        expected[call.args[0].value] += 1
        for path in RUST.glob("*/src/*.rs"):
            actual.update(re.findall(r'^\s*"(\w+\.\w+)"\s*=>', path.read_text(), re.M))
        self.assertGreater(len(expected), 1100)
        self.assertEqual(actual, expected)
        self.assertEqual(set(actual.values()), {1})

    def test_operators_and_word_boundaries(self):
        for path in RUST.glob("*/src/*.rs"):
            text = path.read_text()
            for name in set(re.findall(r'\bop\(\s*"(\w+)"', text)):
                self.assertTrue(callable(getattr(operator, name, None)), (path, name))
            self.assertFalse(r"\\u{8}" in text, str(path))

    def test_unknown_entry_point_is_rejected(self):
        with self.assertRaises(NameError):
            kolonka_native.run("app.unregistered", {}, {})

    def test_generator_exit_reaches_cleanup(self):
        class Job:
            def step(self, value, failure):
                if failure:
                    cleanup.append(failure)
                    raise failure
                return 2, "value"

        cleanup = []
        stream = iterate(Job())
        self.assertEqual(next(stream), "value")
        stream.close()
        self.assertIsInstance(cleanup[0], GeneratorExit)


class CancellationTests(unittest.IsolatedAsyncioTestCase):
    async def test_cancel_allows_async_cleanup_in_same_task(self):
        started = asyncio.Event()
        finished = []
        owners = []

        class Job:
            def step(self, value, failure):
                owners.append(asyncio.current_task())
                if isinstance(failure, asyncio.CancelledError):
                    self.error = failure
                    return 1, asyncio.sleep(0)
                if hasattr(self, "error"):
                    finished.append(True)
                    raise self.error
                started.set()
                return 1, asyncio.sleep(60)

        owner = asyncio.create_task(wait(Job()))
        await started.wait()
        owner.cancel()
        with self.assertRaises(asyncio.CancelledError):
            await owner
        self.assertEqual(owners, [owner] * 3)
        self.assertEqual(finished, [True])


    async def test_failed_websocket_close_keeps_the_cause_in_the_log(self):
        from types import SimpleNamespace
        from unittest.mock import AsyncMock
        from alice_server.uniproxy import Services, log

        cause = OSError("mock transport closed")
        session = SimpleNamespace(session_id="test", close=AsyncMock(side_effect=cause))
        owner = SimpleNamespace(connections={"fixture": [session]})
        with self.assertLogs(log, level="WARNING") as calls:
            await Services.close_connections(owner)
        self.assertIs(calls.records[0].exc_info[1], cause)
        self.assertIn("mock transport closed", calls.output[0])
