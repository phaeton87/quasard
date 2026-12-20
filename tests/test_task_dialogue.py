"""Full household router, station dialogue and two independent client sessions, all offline."""

import json
import time
import unittest

from fastapi import HTTPException

from alice_server import taskboard
from tests import test_workspace as fixture

TASK = "Составь поручение, завтра в 18:30 убери кухню, затем коридор, после уборки напомни вынести мусор"


class DraftDialogue(unittest.IsolatedAsyncioTestCase):
    asyncSetUp = fixture.WorkspaceTests.asyncSetUp
    login = fixture.WorkspaceTests.login
    post = fixture.WorkspaceTests.post
    tasks = fixture.WorkspaceTests.tasks
    command = fixture.WorkspaceTests.command
    ask = fixture.WorkspaceTests.ask
    seq = 0

    async def voice(self, text):
        self.seq += 1
        self.v.session.spoken.clear()
        await self.v.session._answer(str(self.seq), "msg" + str(self.seq), self.seq, text)
        return self.v.f.said()

    async def ask_in(self, topic, text, *, client=None, **kwargs):
        self.seq += 1
        frames = await self.ask(client or self.phone, self.seq, topic=topic, text=text, **kwargs)
        return frames[-1]["answer"]

    async def asyncTearDown(self):
        self.v.session._music_command.assert_not_called()
        self.v.f.emby.execute.assert_not_called()
        self.v.session.svc.vacuum.execute.assert_not_called()
        self.v.session.svc.lotok.clean.assert_not_called()

    async def test_station_revise_and_undo_then_explicit_single_commit(self):
        self.assertIn("Черновик", await self.voice(TASK))
        reply = await self.voice("вместо коридора спальню")
        self.assertIn("Пропылесосить спальню", reply)
        self.assertNotIn("коридор", reply)
        self.assertIn("коридор", await self.voice("верни как было"))
        self.assertIn("кабинет", await self.voice("замени коридор на кабинет"))
        self.assertIn("молоко", await self.voice("добавь в покупки молоко и чай"))
        self.assertFalse(self.store.items("speaker", "shopping"))
        await self.voice("да")
        self.assertFalse(self.store.plans("speaker"))
        self.assertIn("передано", await self.voice("подтверди поручение"))
        await self.voice("подтверди поручение")
        plans = self.store.plans("speaker")
        self.assertEqual(len(plans), 1)
        steps = self.store.steps(plans[0]["id"])
        rooms = [json.loads(s["params"])["room"] for s in steps if s["kind"] == "vacuum"]
        self.assertEqual(rooms, ["кухня", "кабинет"])
        self.assertEqual(len(self.store.items("speaker", "shopping")), 2)
        self.assertEqual(self.v.model, [])

    async def test_station_invalid_edit_requires_review_and_stop_disarms(self):
        await self.voice(TASK)
        self.assertIn("покажи черновик", await self.voice("замени коридор на балкон"))
        self.assertIn("покажи черновик", await self.voice("подтверди поручение"))
        self.assertIn("коридор", await self.voice("покажи черновик"))
        self.v.session._clear_offers(cancel=True)
        await self.voice("подтверди поручение")
        self.assertFalse(self.store.plans("speaker"))

    async def test_no_quoted_or_compound_approval(self):
        await self.voice(TASK)
        for text in (
            "подтверди поручение?",
            "«подтверди задание»",
            "подтверди поручение и выключи телевизор",
            "не удали черновик",
            "удали черновик и убери кухню",
        ):
            with self.subTest(text=text):
                self.assertIn("покажи черновик", await self.voice(text))
                self.assertIn("покажи черновик", await self.voice("подтверди поручение"))
                self.assertIn("коридор", await self.voice("покажи черновик"))
        self.assertFalse(self.store.plans("speaker"))

    async def test_no_implicit_voice_approval_after_other_request(self):
        await self.voice(TASK)
        await self.voice("сколько сейчас времени")
        await self.voice("подтверди поручение")
        self.assertFalse(self.store.plans("speaker"))

    async def test_two_clients_same_topic_and_stale_rev(self):
        topic = (await self.command("create", title="Гости"))["topic"]
        second = await self.login("admin")
        self.assertIn("Черновик", await self.ask_in(topic, TASK))
        self.assertIn("коридор", await self.ask_in(topic, "Покажи черновик", client=second))
        first = (await self.tasks("list"))["cards"][0]
        self.assertIn("спальня", await self.ask_in(topic, "замени коридор на спальню", client=second))
        self.assertIn("изменился", await self.ask_in(topic, "оставь только второе"))
        self.assertIn("спальня", await self.ask_in(topic, "покажи черновик"))
        self.assertIn("Последняя правка отменена", await self.ask_in(topic, "отмени правку"))
        changed = (await self.tasks("list"))["cards"][0]
        self.assertEqual(changed["id"], first["id"])
        self.assertNotEqual(changed["rev"], first["rev"])
        self.assertIn("коридор", str(changed["lines"]))
        resp = await self.phone.post("tasks", json=dict(first, action="confirm"))
        self.assertEqual(resp.status_code, 409)
        self.assertIn("карточке", await self.ask_in(topic, "подтверди поручение"))
        self.assertFalse(self.store.plans("speaker"))
        pid = (await self.tasks("confirm", changed))["plan"]
        self.assertEqual(pid, (await self.tasks("confirm", changed))["plan"])
        self.assertIn("коридор", await self.ask_in(topic, "какие поручения на завтра"))
        self.assertIn("шаг", (await self.voice("сколько шагов осталось")).lower())
        self.assertEqual(self.v.model, [])

    async def test_guarded_by_owner_topic_and_privacy(self):
        topic = (await self.command("create", title="Гости"))["topic"]
        other = (await self.command("create", title="Полка"))["topic"]
        await self.ask_in(topic, TASK)
        self.assertNotIn("коридор", await self.ask_in(other, "покажи черновик"))
        self.assertNotIn("коридор", await self.ask_in(0, "покажи черновик", client=self.tablet))
        self.assertFalse((await self.post(self.tablet, "tasks", action="list"))["cards"])
        await self.post(self.phone, "settings", chat_private=True)
        await self.ask_in(0, TASK)
        await self.post(self.phone, "settings", chat_private=False)
        self.assertNotIn("коридор", await self.ask_in(topic, "покажи черновик"))
        await self.ask_in(0, TASK, temporary=True)
        self.assertEqual(len((await self.tasks("list"))["cards"]), 1)
        self.assertFalse(self.store.plans("speaker"))

    async def test_quick_draft_reply_cannot_add_shopping_without_review(self):
        await self.ask_in(0, TASK)
        self.assertIn("сыр", await self.ask_in(0, "добавь в покупки сыр"))
        self.assertFalse(self.store.items("speaker", "shopping"))
        self.assertIn("сыр", str((await self.tasks("list"))["cards"][0]["lines"]))
        self.assertEqual(self.v.model, [])

    async def test_second_client_does_not_edit_an_older_card_or_execute_shopping(self):
        second = await self.login("admin")
        await self.ask_in(0, TASK)
        self.assertIn("карточку", await self.ask_in(0, "добавь в покупки чай", client=second))
        self.assertFalse(self.store.items("speaker", "shopping"))
        topic = (await self.command("create", title="Планы"))["topic"]
        await self.ask_in(topic, TASK)
        reply = await self.ask_in(topic, "Создай задание на завтра в 17:30 убрать кабинет и кухню", client=second)
        self.assertIn("кабинет", reply)
        before = (await self.tasks("list"))["cards"]
        self.assertIn("карточку", await self.ask_in(topic, "оставь только второе"))
        self.assertEqual(before, (await self.tasks("list"))["cards"])
        self.assertIn("кабинет", await self.ask_in(topic, "покажи черновик"))

    async def test_natural_spoken_rooms_dates_and_delays(self):
        reply = await self.voice(
            "Составь поручение, завтра после восьми помой кухню и прихожую, после уборки напомни через минуту забрать бельё"
        )
        self.assertIn("Помыть кухню. Помыть прихожую", reply)
        self.assertIn("через одну минуту забрать белье", reply)
        self.assertIn("завтра в двадцать часов или позже", reply)
        self.assertNotRegex(reply, r"\d|ноль минут")
        self.assertFalse(self.store.plans("speaker"))

    async def test_missing_start_can_be_fixed_after_early_approval(self):
        self.assertIn("Когда начать", await self.voice("Составь поручение, завтра к 20:00 убери кухню"))
        self.assertIn("Назначь начало", await self.voice("подтверди поручение"))
        self.assertIn("Начало", await self.voice("начни завтра в шесть вечера"))
        self.assertFalse(self.store.plans("speaker"))
        self.assertIn("передано", await self.voice("подтверди поручение"))

    async def test_expired_voice_edit_cannot_change_live_work(self):
        await self.voice(TASK)
        await self.voice("подтверди поручение")
        await self.voice(TASK)
        with self.store.db:
            self.store.db.execute("UPDATE context SET updated=updated-95 WHERE device='speaker'")
        for text in ("коридор пропусти", "добавь в покупки чай", "подтверди задание"):
            self.assertIn("истекло", await self.voice(text))
        self.assertFalse(self.store.items("speaker", "shopping"))
        self.assertEqual(len(self.store.plans("speaker")), 1)

    async def test_card_undo_bounded_revoked_and_expired(self):
        card = (await self.tasks("preview", text="Убери кухню и коридор"))["card"]
        self.assertIn("revise", [a["action"] for a in card["actions"]])
        for n in range(6):
            card = (await self.tasks("revise", card, value="поменяй местами первый и второй шаг"))["card"]
        for n in range(5):
            old = card
            card = (await self.tasks("undo", card))["card"]
            self.assertNotEqual(card["rev"], old["rev"])
            self.assertNotEqual(card["lines"], old["lines"])
        self.assertNotIn("undo", [a["action"] for a in card["actions"]])
        with self.store.db:
            self.store.db.execute("UPDATE task_drafts SET expires=?", (time.time() - 1,))
        result = await self.phone.post("tasks", json=dict(card, action="revise", value="добавь еще спальню"))
        self.assertEqual(result.status_code, 409)
        self.assertFalse(self.store.plans("speaker"))

    async def test_concurrent_confirmation_rolls_back_even_after_initial_read(self):
        card = (await self.tasks("preview", text="Убери кухню, купи чай"))["card"]
        stale = self.store.db.execute("SELECT * FROM task_drafts WHERE id=?", (card["id"],)).fetchone()
        await self.tasks("confirm", card)
        with self.assertRaises(HTTPException):
            taskboard.Board(self.a).commit(stale, "speaker")
        self.assertEqual(len(self.store.items("speaker", "shopping")), 1)
        self.assertEqual(len(self.store.plans("speaker")), 1)
