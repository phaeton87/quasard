"""Read-only task reporting on synthetic scheduler state. No device adapters."""

import tempfile
import unittest
from datetime import datetime
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

from alice_server import taskboard
from alice_server.assistant_store import AssistantStore
from alice_server.task_status import report


class TaskStatusTests(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.store = AssistantStore(Path(root.name) / "synthetic.sqlite")
        self.db = self.store.db
        self.addCleanup(self.db.close)
        self.live = ["speaker"]
        self.store.connected = lambda: self.live
        self.assistant = SimpleNamespace(store=self.store, tz="Europe/Moscow")
        self.board = taskboard.Board(self.assistant)
        with self.db:
            self.db.execute("INSERT INTO accounts VALUES('tester', '', 'user', '', 0)")

    async def confirm(self, text="Убери кухню, потом коридор, после уборки напомни вынести мусор"):
        card = (await self.board.api("acc:tester", {"action": "preview", "text": text}))["card"]
        result = await self.board.api("acc:tester", dict(card, action="confirm"))
        return result["plan"]

    def ask(self, text, spoken=False, device=None):
        before = self.db.total_changes
        result = report(self.assistant, device or ("speaker" if spoken else "acc:tester"), text, spoken=spoken)
        self.assertEqual(self.db.total_changes, before)
        return result

    def test_unrelated_utterances_do_not_even_look_up_a_household(self):
        for phrase in (
            "А что с ним?",
            "Что у меня сегодня?",
            "Что у тебя нового?",
            "Почему фильм остановился?",
            "Что сейчас делает телевизор?",
            "Статус",
            "Сколько шагов я прошёл?",
            "Какие задания бывают?",
            "Нет, статус поручений",
            "Включи фильм «Статус поручений»",
            "Запиши: что требует внимания",
            "Что требует внимания и убери кухню",
            "Статус поручений? Потом продолжи кино",
            "Пылесос на базу",
            "Отмени поручение",
            "Что сейчас делает пылесос и когда он приедет?",
            "Станция, покажи мои черновики",
        ):
            with self.subTest(phrase=phrase):
                self.assertIsNone(report(None, "speaker", phrase))

    async def test_guests_are_filtered_in_the_panel_and_keep_existing_voice_focus(self):
        for phrase in ("Что осталось к приходу гостей?", "Что осталось до прихода гостей?", "Что осталось к гостям?"):
            self.assertIsNone(report(None, "speaker", phrase, spoken=True))
        await self.confirm("Убери спальню")
        self.assertIn("гостей нет", self.ask("Что осталось к приходу гостей?"))
        await self.confirm("Завтра в 19:30 придут гости. Убери кухню, потом кабинет")
        answer = self.ask("Что осталось к гостям?")
        self.assertIn("К приходу гостей", answer)
        self.assertIn("кабинет", answer)
        self.assertNotIn("спальню", answer)

    async def test_voice_and_panel_status_leave_follow_up_focus_untouched(self):
        from alice_server.task_dialogue import PanelDrafts

        pid = await self.confirm("Убери кухню")
        self.store.set_context("speaker", dialog="turn", work_id=pid)
        panel = PanelDrafts()
        args = (self.board, "acc:tester", "session", 7)
        await panel.handle(*args, "Составь поручение, помой спальню")
        self.assertTrue(panel.focus)
        saved = panel.focus.copy()
        self.db.execute("PRAGMA query_only=ON")
        response = await panel.handle(*args, "Что у тебя в работе?")
        self.assertIn("кухню", response)
        self.assertNotIn("спальню", response)
        self.assertEqual(panel.focus, saved)
        speech = await taskboard.voice(self.assistant, "speaker", "Сколько шагов осталось?", "turn")
        self.assertEqual(speech, "Остался один шаг.")
        self.assertEqual(self.store.context("speaker"), {"dialog": "turn", "work_id": pid})

    async def test_unconfirmed_and_legacy_plans_are_never_read(self):
        await self.board.api("acc:tester", {"action": "preview", "text": "Убери спальню"})
        for device, source in (("speaker", "voice"), ("speaker", "voice_rooms"), ("other", "workspace")):
            pid = self.store.add_plan(device, "Лишний план", 1, source=source)
            self.store.add_step(pid, 0, "lotok")
        # store.plans() deliberately includes legacy per-account records in
        # a shared household. The status query must not expose those either.
        with self.db:
            pid = self.db.execute(
                "INSERT INTO plans(device,label,created,updated,source) VALUES('acc:tester','Личное',0,0,'workspace')"
            ).lastrowid
        self.store.add_step(pid, 0, "lotok")
        statements = []
        self.db.set_trace_callback(statements.append)
        self.db.execute("PRAGMA query_only=ON")
        self.assertEqual(self.ask("Статус поручений"), "Активных общих поручений нет.")
        self.assertIsNone(self.ask("Что сейчас делает пылесос?", True))
        self.assertFalse(any("task_drafts" in sql or "history" in sql for sql in statements))

    async def test_permissions_and_disconnection(self):
        await self.confirm()
        self.store.remember_station()
        self.live.clear()
        self.assertIn("кухню", self.ask("Покажи поручения"))
        for target in ("acc:unregistered", "unknown", "wrong"):
            self.assertIn("определить колонку", self.ask("Статус заданий", device=target))
        self.live.extend(("speaker", "other"))
        for target in ("acc:tester", "speaker", "other"):
            self.assertIn("определить колонку", self.ask("Статус поручений", device=target))
            self.assertIsNone(self.ask("Что сейчас делает пылесос", device=target))

    async def test_channel_specific_progress_and_confirmation(self):
        pid = await self.confirm()
        self.store.update_plan(pid, "speaker", status="running")
        first, second, _ = self.store.steps(pid)
        self.store.update_step(first["id"], status="waiting")
        taskboard.mark(self.store, first, "Отправлено. Жду начала уборки")
        self.db.execute("PRAGMA query_only=ON")
        panel = self.ask("Что у тебя в работе?")
        self.assertIn("Осталось 3 шага", panel)
        self.assertIn("жду подтверждения начала", panel)
        self.assertIn("вынести мусор", panel)
        self.assertIn("последняя отметка", panel)
        self.assertIn("Europe/Moscow", panel)
        speech = self.ask("Скажи, что сейчас делает пылесос?", True)
        self.assertIn("кухню", speech)
        self.assertNotIn("коридор", speech)
        self.assertNotRegex(speech, r"\d|мусор|начал уборку")
        self.db.execute("PRAGMA query_only=OFF")
        taskboard.mark(self.store, first, "Робот начал уборку")
        self.assertIn("начал уборку", self.ask("Почему задание ждёт?", True))
        self.assertIn("Осталось 3 шага", self.ask("Что сейчас делает пылесос"))
        self.store.update_step(first["id"], status="done")
        self.store.update_step(second["id"], status="cancelled")
        self.assertIsNone(self.ask("Что сейчас делает пылесос"))
        self.assertEqual(self.ask("Сколько шагов осталось?", True), "Остался один шаг.")

    async def test_restart_and_unknown_take_precedence_over_stale_success(self):
        pid = await self.confirm()
        self.store.update_plan(pid, "speaker", status="paused")
        first = self.store.steps(pid)[0]
        self.store.update_step(first["id"], status="waiting", result="Скрытая диагностика")
        taskboard.mark(self.store, first, "Робот начал уборку")
        self.store.recover_plans()
        panel = self.ask("Что требует внимания?")
        self.assertIn("результат неизвестен", panel)
        self.assertIn("Проверить шаг 1", panel)
        self.assertIn("Возобновить", panel)
        for reply in (panel, self.ask("Почему поручение остановилось?", True)):
            self.assertNotIn("начал уборку", reply)
            self.assertNotIn("Скрытая", reply)
            self.assertIn("на паузе", reply)
        taskboard.mark(self.store, first, "Секретное сообщение адаптера")
        self.assertNotIn("Секретное", self.ask("Что требует внимания?"))

    async def test_failure_reason_only_uses_recognised_scheduler_messages(self):
        pid = await self.confirm("Убери кухню")
        sid = self.store.steps(pid)[0]["id"]
        self.store.update_step(sid, status="failed", result="Пылесос так и не начал уборку.")
        self.assertIn("начало уборки не подтверждено", self.ask("Почему остановилось задание?", True))
        self.store.update_step(sid, result="Скрытое сообщение сервиса")
        reply = self.ask("Покажи мне статус поручений")
        self.assertIn("ошибка выполнения", reply)
        self.assertNotIn("Скрытое", reply)

    async def test_date_filter_uses_the_house_timezone_and_rolls_over_the_year(self):
        a = await self.confirm("Убери кухню")
        b = await self.confirm("Помой прихожую")
        # 20:59 UTC and 21:00 UTC are on different local dates in Moscow.
        midnight = datetime.fromisoformat("2030-12-31T21:00+00:00").timestamp()
        self.store.update_plan(a, "speaker", due=midnight - 60)
        self.store.update_plan(b, "speaker", due=midnight)
        with patch("alice_server.task_status.time.time", return_value=midnight - 3600):
            today = self.ask("Какие поручения на сегодня?")
            tomorrow = self.ask("Какие поручения на завтра?")
            self.assertIn("31.12.2030 23:59", today)
            self.assertNotIn("прихожую", today)
            self.assertIn("01.01.2031 00:00", tomorrow)
            self.assertNotIn("кухню", tomorrow)
            self.assertNotRegex(self.ask("Поручения на завтра", True), r"\d")
            self.store.update_plan(b, "speaker", status="cancelled")
            self.assertIn("завтра нет", self.ask("Поручения на завтра"))

    async def test_concurrent_plans_are_not_treated_as_a_single_job(self):
        a = await self.confirm("Убери кухню")
        b = await self.confirm("После фильма выключи телевизор")
        self.assertIn("несколько", self.ask("Сколько осталось шагов?", True))
        self.assertIn("несколько", self.ask("Почему поручение остановилось?"))
        self.assertIn("Два поручения", self.ask("Что у нас в работе?", True))
        self.store.update_step(self.store.steps(b)[0]["id"], status="unknown")
        attention = self.ask("Какие задания требуют внимания?")
        self.assertIn("окончание просмотра не подтверждено", attention)
        self.assertNotIn("кухню", attention)
        self.store.update_plan(a, "speaker", status="done")
        self.store.update_plan(b, "speaker", status="cancelled")
        self.assertIn("нет шагов", self.ask("Что требует внимания?"))
