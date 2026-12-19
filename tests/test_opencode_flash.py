"""DeepSeek Go streaming, routing and account isolation without live credentials."""
import asyncio
import json
import os
import unittest
from unittest.mock import AsyncMock, patch

import httpx

from alice_server.config import LlmCfg
from alice_server.llm import DEEPSEEK_FLASH, OPENCODE_BASE, Dialog, PanelTurn


def sse(model, text):
    events = [{"model": model, "choices": [{"delta": delta}]} for delta in (
        {"role": "assistant", "reasoning_content": "Не озвучивать."}, {"content": text}, {})]
    data = "".join(f"data: {json.dumps(item)}\n\n" for item in events)
    return httpx.Response(200, text=data + "data: [DONE]\n\n")


class FlashTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.requests = []
        self.cfg = LlmCfg(base_url=OPENCODE_BASE + "/", api_key="only-primary", model=DEEPSEEK_FLASH,
                          fallback_base_url="http://127.0.0.1:19137/v1", fallback_model="qwen4-kolonka",
                          system_prompt_file="/does-not-exist", fallback_api_key="only-local",
                          preload_fallback=True)
        self.dialog = Dialog(self.cfg)
        self.dialog._internet_context = AsyncMock(return_value="")
        await self.dialog._client.aclose()
        self.dialog._client = httpx.AsyncClient(transport=httpx.MockTransport(self.route))
        self.primary = lambda request: sse(DEEPSEEK_FLASH, "Столица Италии — Рим.")

    async def asyncTearDown(self):
        await self.dialog._client.aclose()

    def route(self, request):
        self.requests.append(request)
        if request.url.host == "127.0.0.1":
            return sse("qwen4-kolonka", "Ответ резерва.")
        return self.primary(request)

    async def answer(self, user="example-user"):
        return " ".join([p async for p in self.dialog.stream(user, "Назови столицу Италии")])

    async def test_stream_and_private_sessions(self):
        for user in ("alice-device", "alice-device", "bob-panel"):
            self.assertEqual(await self.answer(user), "Столица Италии — Рим.")
        sessions = []
        for req in self.requests:
            self.assertEqual(str(req.url), OPENCODE_BASE + "/chat/completions")
            self.assertEqual(req.headers["Authorization"], "Bearer only-primary")
            session = req.headers["x-opencode-session"]
            self.assertRegex(session, "^ses_[0-9a-f]{32}$")
            sessions.append(session)
            data = json.loads(req.content)
            self.assertEqual(data["model"], "deepseek-v4.1-flash")
            self.assertTrue(data["stream"])
            self.assertEqual(data["thinking"], {"type": "disabled"})
            self.assertNotIn("reasoning_effort", data)
            self.assertNotIn("alice-device", req.content.decode())
        self.assertEqual(sessions[0], sessions[1])
        self.assertNotEqual(sessions[0], sessions[2])
        stats = self.dialog.local_stats()["last_answer"]
        self.assertEqual(stats["source"], "DeepSeek Flash")
        self.assertGreaterEqual(stats["ms"], 0)
        self.assertNotIn("Италии", str(stats))

    async def test_web_tokens_private_tags_and_voice_boundaries(self):
        tokens = ["<th", "ink>не показывать</thi", "nk>Пр", "ив", "ет", " ", "из <th",
                  "ink>секрет</think>Москвы", "!\n", "Х = 2 < 3"]

        def answer(request):
            data = "".join("data: " + json.dumps({"model": DEEPSEEK_FLASH, "choices": [{"delta": {
                "content": piece, "reasoning_content": "скрыто"}}]}) + "\n\n" for piece in tokens)
            return httpx.Response(200, text=data + "data: [DONE]\n\n")

        self.primary = answer
        turn = PanelTurn("high", incremental=True)
        parts = [part async for part in self.dialog.stream("acc:tester", "Вопрос", panel=turn)]
        self.assertEqual(parts[:3], ["Пр", "ив", "ет"])
        self.assertEqual("".join(parts), "Привет из Москвы!\nХ = 2 < 3")
        self.assertEqual(self.dialog._history["acc:tester"][-1]["content"], "".join(parts))
        self.assertEqual(turn.source, "DeepSeek Flash")
        tokens[:] = ["Пр", "ив", "ет, ", "это проверка", "."]
        voice = [part async for part in self.dialog.stream("station", "Вопрос")]
        self.assertEqual(voice, ["Привет, это проверка."])
        self.assertEqual(json.loads(self.requests[-1].content)["thinking"], {"type": "disabled"})

    async def test_web_stream_requires_provider_completion(self):
        data = {"model": DEEPSEEK_FLASH, "choices": [{"delta": {"content": "Начало"}}]}
        self.primary = lambda _: httpx.Response(200, text="data: " + json.dumps(data) + "\n\n")
        turn = PanelTurn(incremental=True)
        stream = self.dialog.stream("acc:test", "Вопрос", panel=turn)
        self.assertEqual(await anext(stream), "Начало")
        with self.assertRaisesRegex(RuntimeError, "оборвался"):
            await anext(stream)
        self.assertFalse(self.dialog._history["acc:test"])
        self.assertEqual(len(self.requests), 1)

    async def test_web_fallback_only_streams_the_winner(self):
        self.primary = lambda request: httpx.Response(503)
        turn = PanelTurn(incremental=True)
        self.assertEqual([p async for p in self.dialog.stream("acc:test", "Вопрос", panel=turn)],
                         ["Ответ резерва."])
        self.assertEqual(turn.source, "Qwen4")
        self.assertEqual(self.dialog._primary_retry_at, 0)

    async def test_selected_effort_waits_for_final_content_without_local_race(self):
        self.cfg.local_race_ms = 1
        self.cfg.first_token_timeout = 0.001
        self.cfg.max_tokens = 400

        async def route(request):
            if request.url.host != "127.0.0.1":
                await asyncio.sleep(.025)
            return self.route(request)

        await self.dialog._client.aclose()
        self.dialog._client = httpx.AsyncClient(transport=httpx.MockTransport(route))
        limits = []
        for level in ("low", "high", "max"):
            turn = PanelTurn(level)
            answer = " ".join([p async for p in self.dialog.stream("acc:one", "Вопрос", panel=turn)])
            self.assertEqual((answer, turn.source), ("Столица Италии — Рим.", "DeepSeek Flash"))
            req = json.loads(self.requests[-1].content)
            self.assertEqual(req["thinking"], {"type": "enabled"})
            self.assertEqual(req["reasoning_effort"], level)
            self.assertNotIn("temperature", req)
            self.assertGreater(req["max_tokens"], self.cfg.max_tokens)
            limits.append(req["max_tokens"])
        self.assertEqual(len(self.requests), 3)
        self.assertEqual(limits, sorted(set(limits)))
        self.assertNotIn("Не озвучивать", str(self.dialog._history))
        self.assertEqual(self.cfg.max_tokens, 400)

    async def test_panel_and_voice_in_parallel_keep_independent_settings(self):
        async def ask(key, panel=None):
            return [p async for p in self.dialog.stream(key, key, panel=panel)]

        a, b = PanelTurn("low"), PanelTurn("max")
        await asyncio.gather(ask("one", a), ask("two", b), ask("voice"))
        bodies = [json.loads(req.content) for req in self.requests]
        by_user = {body["messages"][-1]["content"]: body for body in bodies}
        self.assertEqual(by_user["one"]["reasoning_effort"], "low")
        self.assertEqual(by_user["two"]["reasoning_effort"], "max")
        self.assertEqual(by_user["voice"]["thinking"]["type"], "disabled")
        self.assertNotIn("reasoning_effort", by_user["voice"])
        self.assertEqual(by_user["voice"]["max_tokens"], self.cfg.max_tokens)
        self.assertEqual(len({req.headers["x-opencode-session"] for req in self.requests}), 3)

    async def test_reasoning_failure_uses_clean_reserve_without_affecting_voice(self):
        self.primary = lambda request: httpx.Response(429)
        panel = PanelTurn("high")
        parts = [part async for part in self.dialog.stream("acc:test", "Вопрос", panel=panel)]
        self.assertEqual(parts, ["Ответ резерва."])
        self.assertEqual(panel.source, "Qwen4")
        self.assertEqual(self.dialog._primary_retry_at, 0)
        req = json.loads(self.requests[-1].content)
        self.assertNotIn("reasoning_effort", req)
        self.assertNotIn("thinking", req)
        self.assertFalse(req["think"])
        self.assertEqual(req["max_tokens"], self.cfg.max_tokens)
        self.primary = lambda request: sse(DEEPSEEK_FLASH, "Обычный ответ.")
        self.assertEqual(await self.answer(), "Обычный ответ.")
        self.assertEqual(json.loads(self.requests[-1].content)["thinking"]["type"], "disabled")

    async def test_quota_falls_back_without_sharing_credentials(self):
        self.primary = lambda request: httpx.Response(429, text="ignored body")
        self.assertEqual(await self.answer(), "Ответ резерва.")
        self.assertEqual(await self.answer(), "Ответ резерва.")
        self.assertEqual(len(self.requests), 3)
        for req in self.requests[1:]:
            self.assertEqual(req.url.host, "127.0.0.1")
            self.assertEqual(req.headers["Authorization"], "Bearer only-local")
            self.assertNotIn("x-opencode-session", req.headers)
            self.assertNotIn("thinking", json.loads(req.content))
        self.assertEqual(self.dialog.local_stats()["last_answer"]["source"], "Qwen4")

    async def test_no_substitution_of_wrong_model(self):
        self.primary = lambda request: sse("wrong", "Чужой ответ.")
        self.assertEqual(await self.answer(), "Ответ резерва.")

    async def test_missing_secret_does_not_send_another_provider_key(self):
        self.cfg.api_key = ""
        with patch.dict(os.environ, {"GROQ_API_KEY": "unrelated"}):
            self.assertEqual(await self.answer(), "Ответ резерва.")
        self.assertEqual([x.url.host for x in self.requests], ["127.0.0.1"])

    async def test_no_key_or_query_leak_from_rejected_request(self):
        self.primary = lambda request: httpx.Response(403, text="only-primary secret payload")
        with self.assertRaisesRegex(RuntimeError, "^LLM HTTP 403$"):
            _ = [p async for p in self.dialog._tokens([])]

    async def test_structured_response_without_reasoning(self):
        self.primary = lambda req: sse(DEEPSEEK_FLASH, '{"steps":[]}')
        tokens = [p async for p in self.dialog._tokens([], json_mode=True, max_tokens=50)]
        self.assertEqual(json.loads("".join(tokens)), {"steps": []})
        body = json.loads(self.requests[0].content)
        self.assertEqual(body["response_format"], {"type": "json_object"})
        self.assertEqual(body["max_tokens"], 50)
        self.assertEqual(body["thinking"], {"type": "disabled"})

    async def test_parallel_requests_keep_separate_sessions(self):
        answers = await asyncio.gather(self.answer("one"), self.answer("two"))
        self.assertEqual(len(answers), 2)
        self.assertEqual({r.headers["x-opencode-session"] for r in self.requests},
                         {self.dialog._go_session("one"), self.dialog._go_session("two")})
