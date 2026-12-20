"""Exercise the workspace scheduler with the real station router and offline device doubles."""

import asyncio
import time
import unittest
from unittest.mock import AsyncMock

from tests import test_workspace as fixture


CLEAN = "Убери кухню, после уборки напомни вынести мусор"
FRAME = {
    "Id": "tv",
    "UserId": "user",
    "InternalDeviceId": 1,
    "NowPlayingItem": {"Id": "episode1", "SeriesId": "series1", "SeriesName": "Сериал"},
}


class RecoveryTests(unittest.IsolatedAsyncioTestCase):
    asyncSetUp = fixture.WorkspaceTests.asyncSetUp
    login = fixture.WorkspaceTests.login
    post = fixture.WorkspaceTests.post
    tasks = fixture.WorkspaceTests.tasks
    plan = fixture.WorkspaceTests.plan

    async def tick(self, n):
        await self.a.plans.tick(time.time() + 1 + n * 30)
        await asyncio.gather(*list(self.a.background.values()))

    async def card(self):
        return (await self.tasks("list"))["cards"][0]

    async def test_lost_ack_blocks_other_plans_and_survives_restart(self):
        pid = await self.plan(CLEAN)
        vacuum = self.a.svc.vacuum
        vacuum.last_ok = False
        vacuum.execute.return_value = "Не удалось связаться с пылесосом. Попробуй ещё раз."
        self.a.plans._vacuum_state = AsyncMock(return_value="charging")
        await self.tick(0)
        await self.plan("Убери коридор")
        self.store.recover_plans()
        await self.tick(1)
        await self.tick(2)
        vacuum.execute.assert_awaited_once()
        self.assertEqual(self.store.steps(pid)[0]["status"], "unknown")
        self.assertFalse(self.store.jobs("speaker"))

    async def test_paused_plan_stays_paused_across_recovery_and_confirmation(self):
        pid = await self.plan(CLEAN)
        self.a.plans._vacuum_state = AsyncMock(return_value="charging")
        await self.tick(0)
        await self.tasks("pause", await self.card())
        self.store.recover_plans()
        await self.tick(1)
        await self.tasks("resolve", await self.card(), step=self.store.steps(pid)[0]["id"])
        await self.tick(2)
        self.assertFalse(self.store.jobs("speaker"))
        await self.tasks("unpause", await self.card())
        await self.tick(3)
        self.store.recover_plans()
        await self.tick(4)
        self.a.svc.vacuum.execute.assert_awaited_once()
        self.assertEqual(len(self.store.jobs("speaker")), 1)

    async def test_cinema_voice_is_a_preview(self):
        answer = await self.say(fixture.MOVIE)
        self.assertIn("черновик", answer.lower())
        self.a.svc.emby.execute.assert_not_awaited()
        self.assertFalse(self.store.plans("speaker"))
        self.assertFalse(self.v.model)

    async def start_series(self):
        pid = await self.plan(fixture.MOVIE)
        tv = self.a.svc.emby
        tv.session = AsyncMock(return_value=FRAME)
        tv.execute = AsyncMock(return_value="Включаю: Сериал")
        await self.tick(0)
        self.assertEqual(self.store.steps(pid)[0]["status"], "waiting")
        return tv

    async def test_connection_loss_cannot_authorize_power(self):
        tv = await self.start_series()
        tv.session.side_effect = TimeoutError
        await self.tick(1)
        self.assertNotIn("power", [a["action"] for a in (await self.card())["actions"]])
        tv.execute.assert_awaited_once()
        self.assertFalse(self.store.jobs("speaker"))

    async def test_reboot_during_playback_does_not_offer_power(self):
        tv = await self.start_series()
        self.store.recover_plans()
        self.assertNotIn("power", [a["action"] for a in (await self.card())["actions"]])
        tv.execute.assert_awaited_once()

    async def test_autoplay_cannot_authorize_power(self):
        tv = await self.start_series()
        tv.session.return_value = dict(FRAME, NowPlayingItem={"Id": "episode2", "SeriesId": "series1"})
        await self.tick(1)
        self.assertNotIn("power", [a["action"] for a in (await self.card())["actions"]])
        tv.execute.assert_awaited_once()
        self.assertFalse(self.store.jobs("speaker"))

    async def test_busy_player_cannot_queue_power_off_or_send_reminder(self):
        tv = await self.start_series()
        tv.session.return_value = dict(FRAME, NowPlayingItem={})
        await self.tick(1)
        card = await self.card()
        step = self.store.steps(card["id"])[0]["id"]
        async with tv._command_lock:
            response = await self.phone.post("tasks", json={**card, "action": "power", "step": step})
        self.assertEqual(response.status_code, 409)
        tv.execute.assert_awaited_once()
        self.assertFalse(self.store.jobs("speaker"))
        tv.execute.return_value = "Выключаю телевизор."
        await self.tasks("power", card, step=step)
        replay = await self.phone.post("tasks", json={**card, "action": "power", "step": step})
        self.assertEqual(replay.status_code, 409)
        await self.tick(2)
        await self.tick(3)
        self.assertEqual(tv.execute.await_count, 2)
        self.assertEqual(len(self.store.jobs("speaker")), 1)

    async def test_skipping_the_only_room_does_not_announce_success(self):
        pid = await self.plan(CLEAN)
        await self.tasks("skip", await self.card(), step=self.store.steps(pid)[0]["id"])
        await self.tick(0)
        self.assertEqual(self.store.plan(pid, "speaker")["status"], "cancelled")
        self.assertFalse(self.store.jobs("speaker"))
        self.a.svc.vacuum.execute.assert_not_awaited()

    async def test_reminder_insert_failure_rolls_back_claim(self):
        pid = await self.plan(CLEAN)
        db = self.store.db
        self.store.update_step(self.store.steps(pid)[0]["id"], status="done")
        db.execute("CREATE TEMP TRIGGER fail_insert BEFORE INSERT ON jobs BEGIN SELECT RAISE(ABORT,'fault injection'); END")
        with self.assertLogs(level="ERROR"):
            await self.tick(0)
        self.assertEqual(self.store.steps(pid)[1]["status"], "pending")
        db.execute("DROP TRIGGER fail_insert")
        self.store.recover_plans()
        await self.tick(1)
        self.store.recover_plans()
        await self.tick(2)
        self.assertEqual(len(self.store.jobs("speaker")), 1)
