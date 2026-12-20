"""Release scenarios using the real panel router and synthetic devices. No LAN calls."""

import asyncio
import json
import time
import unittest
from unittest.mock import AsyncMock

from alice_server import chat, taskboard
from tests import test_household as fixture


GUESTS = "В пятницу к восьми придут гости. Надо убрать кухню и коридор, купить чай, а после уборки напомнить мне вынести мусор"
MOVIE = "Включи следующую непросмотренную серию, а когда она закончится, выключи телевизор и напомни вынуть бельё"


class WorkspaceTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        await fixture.HouseholdTests.asyncSetUp(self)
        self.a.memory.embedder = None

    post = fixture.HouseholdTests.post
    get = fixture.HouseholdTests.get
    login = fixture.HouseholdTests.login

    async def ask(self, client, number, **args):
        body = {"text": "Проверка", "stream": True, "request_id": f"session_{number:06}", **args}
        r = await client.post("ask", json=body)
        self.assertEqual(r.status_code, 200, r.text[:400])
        return [json.loads(s) for s in r.text.splitlines() if s.strip()]

    async def command(self, op, **kw):
        return await self.post(self.phone, "chat", action=op, **kw)

    async def tasks(self, op, card=None, **kw):
        if card:
            kw.update({k: card[k] for k in ("rev", "id", "kind")})
        return await self.post(self.phone, "tasks", action=op, **kw)

    async def test_topic_sync_keeps_archives_and_revokes_deleted_ids_per_owner(self):
        second = await self.login("admin")
        topic = (await self.command("create", title="Для двух клиентов"))["topics"][0]
        self.assertEqual((await self.get(second))["settings"]["topic_ids"], [topic["id"]])
        self.assertEqual((await self.get(self.tablet))["settings"]["topic_ids"], [])
        archived = (await self.command("archive", topic=topic["id"], rev=topic["rev"]))["topics"][0]
        self.assertEqual((await self.get(second))["settings"]["topic_ids"], [topic["id"]])
        await self.command("delete", topic=topic["id"], rev=archived["rev"])
        self.assertEqual((await self.get(second))["settings"]["topic_ids"], [])
        self.assertNotEqual((await self.command("create", title="Другая"))["topic"], topic["id"])

    async def test_p1_no_chat_writes_or_cross_account_preferences(self):
        await self.post(self.phone, "settings", chat_private=True)
        for index, connected in enumerate((True, False, True)):
            self.a.svc.connections = {"speaker": {self.v.session}} if connected else {}
            self.assertTrue((await self.get(self.phone))["settings"]["chat_private"])
            self.assertFalse((await self.get(self.tablet))["settings"]["chat_private"])
            self.assertTrue((await self.ask(self.phone, index, text="2+2"))[-1]["ok"])
            self.assertTrue((await self.ask(self.phone, 10 + index, text="личная фраза"))[-1]["ok"])
            self.assertEqual((await self.get(self.phone))["history"], [])
            self.assertFalse(self.store.setting("acc:admin", "last_answer"))
            self.assertNotIn("acc:admin", self.a.last_answers)
            self.assertEqual((await self.command("search", query="личная фраза"))["results"], [])
        for table in ("history", "chat_receipts", "chat_messages", "chat_decisions"):
            self.assertFalse(self.store.db.execute(f"SELECT 1 FROM {table}").fetchone())
        self.assertEqual((await self.tablet.post("settings", json={"station_private": True})).status_code, 403)
        await self.post(self.phone, "settings", private=False)
        self.assertTrue((await self.get(self.phone))["settings"]["chat_private"])

    async def test_p2_late_answer_after_privacy_delete_and_logout(self):
        for i, op in enumerate(("delete", "privacy", "stop", "logout")):
            topic = (await self.command("create", title="Секрет"))["topic"]
            started = asyncio.Event()

            async def late(*args, **opts):
                yield "Скрытый"
                started.set()
                try:
                    await asyncio.sleep(60)
                except asyncio.CancelledError:
                    yield " финал"

            self.a.svc.dialog.stream = late
            task = asyncio.create_task(self.ask(self.phone, i, topic=topic, say_out=True))
            await asyncio.wait_for(started.wait(), 3)
            if op == "delete":
                await self.command("delete", topic=topic, rev=1)
            elif op == "privacy":
                await self.post(self.phone, "settings", chat_private=True)
                await self.post(self.phone, "settings", chat_private=False)
            elif op == "stop":
                await self.command("stop", request_id=f"session_{i:06}")
            else:
                await self.post(self.phone, "logout")
            self.assertFalse(any(e.get("type") == "done" for e in await asyncio.wait_for(task, 3)))
            self.assertFalse(self.store.db.execute("SELECT count(*) FROM chat_messages").fetchone()[0])
            self.assertEqual((await self.tablet.post("chat", json={"action": "page", "topic": topic})).status_code, 404)

    async def test_c1_c3_full_history_paging_and_isolation(self):
        topic = (await self.command("create", title="Гости"))["topic"]
        other = (await self.command("create", title="Полка"))["topic"]
        response = "й" * 11987 + "\n~~~\n🙂код\n~~~"
        contexts = []

        async def gen(key, text, panel):
            contexts.append(panel.history)
            panel.source = "DeepSeek Flash"
            yield response if text == "49" else "выбран " + text

        self.a.svc.dialog.stream = gen
        for n in range(50):
            answer = (await self.ask(self.phone, n, topic=topic, text=str(n)))[-1]
            self.assertTrue(answer["ok"])
        await self.ask(self.phone, 50, topic=other, text="другая тема")
        self.assertEqual(contexts[-1], [])
        self.assertTrue(contexts[-2])
        second = await self.login("admin")
        messages = []
        while True:
            data = await self.post(second, "chat", action="page", topic=topic, before=messages[0]["id"] if messages else 0)
            messages[:0] = data["messages"]
            if not data["more"]:
                break
        self.assertEqual(len(messages), 100)
        self.assertEqual([m["id"] for m in messages], sorted(set(m["id"] for m in messages)))
        self.assertEqual(messages[-1]["content"], response)
        self.assertEqual(messages[-1]["source"], "DeepSeek Flash")
        self.assertFalse((await self.post(self.tablet, "chat", action="list"))["topics"])
        self.assertFalse((await self.get(self.phone))["history"])

    async def test_c2_reconnect_and_idempotence(self):
        topic = (await self.command("create", title="Тест"))["topic"]
        first = await self.ask(self.phone, 1, topic=topic)
        self.assertEqual(len(first), 2)
        again = await self.ask(self.phone, 1, topic=topic)
        self.assertEqual(first[-1]["message_id"], again[-1]["message_id"])
        for after in (0, 1):
            retry = await self.phone.post("chat", json={"action": "resume", "request_id": "session_000001", "after": after})
            self.assertEqual([json.loads(s) for s in retry.text.splitlines()], first[after:])
        self.assertEqual(len(self.v.model), 1)
        self.assertEqual((await self.phone.post("ask", json={"request_id": "session_000001", "text": "другое"})).status_code, 409)
        await self.command("stop", request_id="session_000001")
        self.assertTrue((await self.command("resume", request_id="session_000001"))["replayed"])

    async def test_m1_m2_source_revision_removal_and_no_device_side_effect(self):
        topic = (await self.command("create", title="Полка"))["topic"]
        mid = (await self.ask(self.phone, 1, topic=topic, text="выключи телевизор"))[-1]["message_id"] - 1
        first = (await self.command("remember", topic=topic, message=mid, text="Полка шириной 90 см"))["id"]
        new = (await self.command("revise", id=first, text="Полка шириной 85 см"))["id"]
        self.assertEqual(len((await self.command("versions", id=new))["versions"]), 2)
        result = (await self.ask(self.phone, 2, topic=topic, text="Что мы решили насчёт полки?"))[-1]["answer"]
        self.assertIn("85", result)
        self.assertNotIn("90", result)
        hit = (await self.command("search", query="выключи телевизор"))["results"][0]
        self.assertEqual(hit["message"], mid)
        await self.tasks("preview", text=hit["body"])
        self.a.svc.emby.execute.assert_not_called()
        await self.command("delete", topic=topic, rev=3)
        self.assertIsNone((await self.command("list"))["decisions"][0]["message"])
        await self.command("forget", id=new)
        self.assertFalse((await self.command("search", query="полка"))["results"])

    async def plan(self, text):
        card = (await self.tasks("preview", text=text))["card"]
        return (await self.tasks("confirm", card))["plan"]

    async def test_d1_d2_guests_real_voice_and_one_reminder(self):
        card = (await self.tasks("preview", text=GUESTS))["card"]
        self.assertNotIn("confirm", [a["action"] for a in card["actions"]])
        first = (await self.tasks("schedule", card, value="сейчас"))["card"]
        second = await self.login("admin")
        changed = (
            await self.post(second, "tasks", action="replace", step=1, id=first["id"], kind="draft", rev=first["rev"], value="гостиную")
        )["card"]
        stale = await self.phone.post("tasks", json={**first, "action": "confirm"})
        self.assertEqual(stale.status_code, 409)
        pid = (await self.tasks("confirm", changed))["plan"]
        self.assertEqual(pid, (await self.tasks("confirm", changed))["plan"])
        self.assertEqual(len(self.store.items("speaker", "shopping")), 1)
        self.assertEqual(len(self.store.plans("speaker")), 1)
        engine = self.a.plans
        engine._vacuum_state = AsyncMock(side_effect=["charging", "cleaning", "charging"])
        now = time.time() + 1

        async def tick(delta):
            await engine.tick(now + delta)
            await asyncio.sleep(0.01)

        await tick(0)
        self.assertEqual(self.store.steps(pid)[0]["status"], "waiting")
        self.assertIn("гостин", (await self.say("что осталось к приходу гостей")).lower())
        self.v.session.spoken.clear()
        await self.v.session._answer("ref-2", "req-2", 2, "гостиную пропусти")
        self.assertIn("пропущу", self.v.f.said().lower())
        self.assertEqual(self.store.steps(pid)[1]["status"], "cancelled")
        await tick(30)
        self.assertEqual(self.store.jobs("speaker"), [])
        await tick(60)
        await tick(61)
        await tick(62)
        self.assertEqual(len(self.store.jobs("speaker")), 1)
        self.a.svc.vacuum.execute.assert_awaited_once()
        self.assertEqual(self.store.plan(pid, "speaker")["status"], "done")
        self.assertFalse(self.v.model)

    async def test_d2_durable_unknown_needs_explicit_resolution(self):
        pid = await self.plan("Убери кухню, после уборки напомни вынести мусор")
        step = self.store.steps(pid)[0]
        self.store.update_step(step["id"], status="running", attempts=1)
        self.store.recover_plans()
        self.store.recover_plans()
        await self.a.plans.tick(time.time() + 10)
        self.assertEqual(self.store.step(step["id"])["status"], "unknown")
        self.a.svc.vacuum.execute.assert_not_called()
        self.assertFalse(self.store.jobs("speaker"))
        card = (await self.tasks("list"))["cards"][0]
        await self.tasks("resolve", card, step=step["id"])
        await self.a.plans.tick(time.time() + 11)
        await asyncio.sleep(0.01)
        self.assertEqual(len(self.store.jobs("speaker")), 1)

    async def test_d3_cinema_fail_closed(self):
        pid = await self.plan(MOVIE)
        tv = self.a.svc.emby
        media = {"Id": "a", "SeriesId": "b", "SeriesName": "Сериал"}
        frame = {"Id": "tv", "UserId": "profile", "InternalDeviceId": 32, "NowPlayingItem": media}
        tv.session = AsyncMock(return_value=frame)
        tv.execute = AsyncMock(return_value="Включаю: Сериал")
        engine = self.a.plans
        start = time.time() + 1
        for delta, current in enumerate((frame, dict(frame, PlayState={"IsPaused": True}), dict(frame, NowPlayingItem={}), {})):
            tv.session.return_value = current
            await engine.tick(start + delta * 30)
            await asyncio.sleep(0.01)
        self.assertEqual(tv.execute.await_count, 1)
        self.assertEqual(self.store.steps(pid)[0]["status"], "unknown")
        card = (await self.tasks("list"))["cards"][0]
        mismatch = await self.phone.post("tasks", json={**card, "action": "power", "step": self.store.steps(pid)[0]["id"]})
        self.assertEqual(mismatch.status_code, 409)
        self.assertFalse(self.store.jobs("speaker"))
        tv.session.return_value = dict(frame, NowPlayingItem={})
        tv.execute.return_value = "Выключаю телевизор"
        await self.tasks("power", card, step=self.store.steps(pid)[0]["id"])
        self.assertEqual(tv.execute.await_count, 2)

    async def test_r1_repeat_migration_with_inflight_work(self):
        await self.plan("убери кухню и коридор")
        self.store.enqueue("speaker", "тест")
        await self.ask(self.phone, 1, text="2+2")
        db = self.store.db

        def snapshot():
            return {
                t: [tuple(r) for r in db.execute("SELECT * FROM " + t)]
                for t in ("plans", "plan_steps", "history", "outbox", "chat_receipts", "task_drafts")
            }

        before = snapshot()
        for _ in range(2):
            chat.schema(db)
            taskboard.schema(db)
        self.assertEqual(before, snapshot())

    async def test_private_semantic_index_dropped_during_embedding(self):
        from types import SimpleNamespace

        import numpy as np

        began, release = asyncio.Event(), asyncio.Event()

        async def slow(texts):
            began.set()
            await release.wait()
            return np.asarray([[1.0, 0.0]], dtype=np.float32)

        self.a.memory.embedder = SimpleNamespace(embed=slow, model="fixture")
        mid = (await self.command("remember", text="светильник на стене"))["id"]
        await asyncio.wait_for(began.wait(), 2)
        await self.command("forget", id=mid)
        release.set()
        await asyncio.gather(*list(self.a.background.values()))
        self.assertIsNone(self.store.db.execute("SELECT id FROM decision_vectors").fetchone())
        new = (await self.command("remember", text="рабочее место"))["id"]
        await asyncio.gather(*list(self.a.background.values()))
        matches = (await self.command("search", query="стол"))["results"]
        self.assertEqual(matches[0]["id"], new)
        self.assertFalse((await self.post(self.tablet, "chat", action="search", query="стол"))["results"])

    async def test_correction_in_current_topic_only(self):
        tid = (await self.command("create", title="Полка"))["topic"]
        mid = (await self.ask(self.phone, 1, topic=tid, text="проект"))[-1]["message_id"]
        await self.command("remember", text="Полка шириной 90 см из дуба", topic=tid, message=mid)
        found = (await self.ask(self.phone, 2, topic=tid, text="Что решили насчёт полки?"))[-1]
        self.assertEqual(found["sources"][0]["message"], mid)
        updated = (await self.ask(self.phone, 3, topic=tid, text="Нет, ширина 85"))[-1]
        self.assertIn("85 см", updated["answer"])
        self.assertNotIn("90", updated["answer"])
        self.assertEqual((await self.command("list"))["decisions"][0]["text"], "Полка шириной 85 см из дуба")

    async def test_v1_template_pause_and_ambiguous_continuation(self):
        pid = await self.plan("Убери кухню, купи чай")
        card = (await self.tasks("list"))["cards"][0]
        await self.tasks("template", card, value="Для гостей")
        await self.tasks("pause", card)
        self.store.set_setting("speaker", "last_domain", "conversation")
        self.assertIn("поручение", (await self.say("продолжи")).lower())
        self.assertEqual(self.store.plan(pid, "speaker")["status"], "paused")
        self.v.session.spoken.clear()
        await self.v.session._answer("ref-2", "req-2", 2, "собери как в прошлый раз только без покупок")
        self.assertIn("черновик", self.v.f.said().lower())
        self.assertNotIn("чай", self.v.f.said().lower())
        self.assertEqual(len(self.store.items("speaker", "shopping")), 1)
        self.a.svc.vacuum.execute.assert_not_called()

    async def test_sequential_devices_not_dispatched_twice_on_loss(self):
        pid = await self.plan("Убери кухню и спальню, после уборки напомни вынести мусор")
        await self.plan("Помой гостиную")
        engine = self.a.plans
        engine._vacuum_state = AsyncMock(side_effect=["charging", "cleaning", "offline"])
        for i in range(5):
            await engine.tick(time.time() + i * 30)
            await asyncio.sleep(0.01)
        self.assertEqual(self.store.steps(pid)[0]["status"], "unknown")
        self.a.svc.vacuum.execute.assert_awaited_once()
        self.assertFalse(self.store.jobs("speaker"))

    async def test_legacy_switch_and_explicit_home_export(self):
        await self.post(self.phone, "settings", private=True)
        self.assertTrue(self.store.setting("speaker", "private"))
        self.assertTrue((await self.get(self.phone))["settings"]["chat_private"])
        await self.post(self.phone, "settings", chat_private=False)
        self.assertTrue(self.store.setting("speaker", "private"))
        self.assertFalse((await self.get(self.phone))["settings"]["chat_private"])
        r = await self.phone.post("chat", json={"action": "note", "text": "тест"})
        self.assertEqual(r.status_code, 409)
        await self.command("note", text="тест", confirm=True)
        self.assertEqual((await self.get(self.tablet))["items"][0]["value"], "тест")

    async def test_robot_stop_does_not_start_next_room_or_cancel_a_future_plan(self):
        current = await self.plan("убери кухню и спальню")
        other = await self.plan("завтра после восьми убери коридор")
        self.a.plans._vacuum_state = AsyncMock(return_value="charging")
        await self.a.plans.tick(time.time() + 1)
        await asyncio.sleep(0.02)
        self.assertEqual(self.store.steps(current)[0]["status"], "waiting")
        await self.say("останови пылесос")
        self.assertEqual(self.a.svc.vacuum.execute.await_args.args[0].action, "stop")
        self.assertEqual(self.store.plan(current, "speaker")["status"], "cancelled")
        self.assertEqual(self.store.plan(other, "speaker")["status"], "planned")
        self.assertTrue(all(s["status"] == "cancelled" for s in self.store.steps(current)))

    async def test_other_tab_cookie_swap_and_station_only_setting(self):
        key = (await self.get(self.phone))["settings"]["panel_session"]
        r = await self.tablet.post("chat", headers={"x-panel-session": key}, json={"action": "list"})
        self.assertEqual(r.status_code, 401)
        await self.post(self.phone, "settings", station_private=True)
        for client in (self.phone, self.tablet):
            settings = (await self.get(client))["settings"]
            self.assertTrue(settings["station_private"])
            self.assertFalse(settings["chat_private"])
