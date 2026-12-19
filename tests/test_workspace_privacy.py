"""No device calls or network. Exercise privacy boundaries with the panel fixture."""

import asyncio
import json
import unittest

from tests import test_panel_chat_session as browser
from tests import test_workspace as workspace


class PrivacyTests(unittest.IsolatedAsyncioTestCase):
    asyncSetUp = workspace.WorkspaceTests.asyncSetUp
    post = workspace.WorkspaceTests.post
    ask = workspace.WorkspaceTests.ask
    login = workspace.WorkspaceTests.login
    command = workspace.WorkspaceTests.command

    async def test_temporary_reply_cannot_be_recovered_after_last_reader(self):
        # Keep the producer running while the first subscriber starts reading.
        async def slow(*args, **kwargs):
            yield "Только "
            await asyncio.sleep(0.02)
            yield "здесь"

        self.a.svc.dialog.stream = slow
        for i, temporary in enumerate((True, False)):
            if not temporary:
                await self.post(self.phone, "settings", chat_private=True)
            result = await self.ask(self.phone, i, temporary=temporary, text="Тест")
            self.assertEqual(result[-1]["answer"], "Только здесь")
            r = await self.phone.post("chat", json={"action": "resume", "request_id": f"session_{i:06}"})
            self.assertEqual(r.status_code, 409)
            self.assertNotIn("Только", r.text)
        self.assertFalse(self.store.db.execute("SELECT 1 FROM chat_receipts").fetchone())

    async def test_private_legacy_clients_do_not_run_household_actions(self):
        await self.post(self.phone, "settings", chat_private=True)

        async def reply(key, text, panel):
            self.assertEqual(panel.history, [])
            yield "Приватный ответ"

        self.a.svc.dialog.stream = reply
        for stream in (False, True):
            r = await self.phone.post("ask", json={"text": "Добавь чай в список покупок", "stream": stream})
            self.assertEqual(r.status_code, 200)
            done = json.loads(r.text.splitlines()[-1]) if stream else r.json()
            self.assertEqual(done["answer"], "Приватный ответ")
        self.assertEqual(self.store.items("speaker", "shopping"), [])
        self.assertFalse(self.store.db.execute("SELECT 1 FROM history").fetchone())

    async def test_password_change_revokes_live_stream_of_other_session(self):
        old = await self.login("admin")
        started, release, cancelled = asyncio.Event(), asyncio.Event(), asyncio.Event()

        async def slow(*args, **kwargs):
            started.set()
            try:
                await release.wait()
            except asyncio.CancelledError:
                cancelled.set()
                raise
            yield "Скрыто"

        self.a.svc.dialog.stream = slow
        pending = asyncio.create_task(self.ask(old, 1, temporary=True))
        try:
            await asyncio.wait_for(started.wait(), 3)
            await self.post(self.phone, "profile/password", password="replacement")
            await asyncio.wait_for(cancelled.wait(), 3)
        finally:
            release.set()
            result = await asyncio.wait_for(pending, 3)
        self.assertEqual(result, [])
        self.assertTrue((await self.command("list"))["ok"])

    async def test_second_admin_legacy_switch_cannot_disable_station_privacy(self):
        with self.store.db:
            self.store.db.execute("UPDATE accounts SET role='admin' WHERE username='guest'")
        await self.post(self.phone, "settings", station_private=True)
        await self.post(self.tablet, "settings", private=False)
        self.assertTrue(self.store.setting("speaker", "private"))
        await self.post(self.tablet, "settings", station_private=False)
        self.assertFalse(self.store.setting("speaker", "private"))


@unittest.skipUnless(browser.sync_playwright, "Playwright required")
class BrowserPrivacyTests(unittest.TestCase):
    setUp = browser.PanelChatSession.setUp
    tab = browser.PanelChatSession.tab

    @classmethod
    def setUpClass(cls):
        cls.pw = browser.sync_playwright().start()
        cls.addClassCleanup(cls.pw.stop)
        cls.browser = cls.pw.chromium.launch(headless=True)
        cls.addClassCleanup(cls.browser.close)

    def test_missing_stream_support_preserves_private_route_and_sync_order(self):
        page = self.page
        page.evaluate("store.snapshot.settings.workspace=4")
        self.tab("Чат")
        page.evaluate("switchTopic(-1); window.TextDecoder=undefined")
        payloads = []

        def ask(route):
            payloads.append(route.request.post_data_json)
            event = {"type": "done", "ok": True, "answer": "Временный ответ"}
            route.fulfill(body=json.dumps(event) + "\n", content_type="application/x-ndjson")

        page.route("**/assistant/ask", ask)
        box = page.get_by_label("Вопрос или команда")
        box.fill("Временный вопрос")
        box.press("Enter")
        page.get_by_text("Временный ответ", exact=True).wait_for()
        self.assertTrue(payloads[0]["temporary"])
        self.assertTrue(payloads[0]["request_id"])
        self.assertFalse(payloads[0]["stream"])
        messages = [dict(id=i, role="assistant", content=f"Ответ {i}") for i in range(1, 5)]
        page.route("**/assistant/chat", lambda route: route.fulfill(json={"messages": messages}))
        page.evaluate("""async () => {
            desk.id = 7;
            store.messages = [1, 4].map(id => ({id, role:"assistant", text:"Ответ " + id}));
            await getPage();
            await getPage();
        }""")
        self.assertEqual(page.locator(".bubble-text").all_text_contents(), [m["content"] for m in messages])
