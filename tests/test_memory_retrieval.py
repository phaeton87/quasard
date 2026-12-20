"""Small offline retrieval corpus. No model, provider, or household connection."""

import asyncio
import tempfile
import unittest
from pathlib import Path
from unittest.mock import AsyncMock, patch

import numpy as np

from alice_server.assistant_store import AssistantStore
from alice_server.memory import Memory, lexical_score


class RetrievalTests(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.store = AssistantStore(Path(tmp.name) / "synthetic.sqlite")
        self.addCleanup(self.store.db.close)
        self.embedder = AsyncMock()
        self.embedder.model = "synthetic"
        self.embedder.embed.return_value = [[1.0, 0.0]]
        self.memory = Memory(self.store, self.embedder)

    def record(self, title, vec=None, *, device="s", kind="fact", model="synthetic"):
        mid = self.memory.add(device, kind, title)
        if vec is not None:
            self.store.set_memory_vec(mid, model, len(vec), np.asarray(vec, np.float32).tobytes())
        return mid

    @staticmethod
    def ids(items):
        return [item["row"]["id"] for item in items]

    async def test_case_endings_synonyms_and_composition_offline(self):
        for query, title in (
            ("Где я положил ключи от автомобиля?", "Ключи от машины в прихожей"),
            ("Что мы решили насчёт отпуска?", "Каникулы проведём в Карелии"),
            ("Продолжим идею с полкой", "Полка из дуба"),
            ("Починка ноутбука", "Ремонт ноута в среду"),
            ("В каком отеле?", "Гостиница у вокзала"),
            ("А что с моей полкой?", "Сделать полку под книги"),
            ("про Марину", "Марина любит чай"),
            ("зелёный чай", "Марина любит зелёный чай без сахара"),
            ("Где ключи от машины?", "Автомобильные ключи под зеркалом"),
            ("Пульт от ТВ", "Пульт от телевизора на кухне"),
            ("счёт", "Оплатить счет"),
        ):
            with self.subTest(query=query):
                self.assertGreaterEqual(lexical_score(query, {"title": title}), 0.55)
        self.embedder.embed.assert_not_awaited()

    def test_weak_overlaps_never_pass_even_the_old_panel_cutoff(self):
        for query, title in (
            ("полка", "Полковник приехал вчера"),
            ("ключи", "ключица"),
            ("отпуск", "отпускные начислили"),
            ("дача", "Датчик света"),
            ("поставка", "поставить таймер"),
            ("синий рюкзак", "синий карандаш"),
            ("Ключи от машины", "Ключи от квартиры у соседей"),
            ("Где очки?", "Почки на дереве"),
            ("Марина", "Маринад для мяса"),
            ("полка 90 см", "полка 85 см"),
        ):
            with self.subTest(query=query):
                self.assertLess(lexical_score(query, {"title": title}), 0.3)

    def test_edits_require_all_terms_no_synonyms_no_missing_negation(self):
        first = self.record("Кофе без сахара")
        second = self.record("Кофе с сахаром")
        third = self.record("Пульт от телевизора")
        self.assertEqual(self.ids(self.memory.exact("s", "кофе без сахара")), [first])
        self.assertEqual(self.ids(self.memory.exact("s", "кофе с сахаром")), [second])
        self.assertEqual(self.ids(self.memory.exact("s", "пульт от телевизора")), [third])
        for query in ("ТВ", "пульт от кондиционера", "не надо", "без", "а что ещё"):
            with self.subTest(query=query):
                self.assertEqual(self.memory.exact("s", query), [])
        self.embedder.embed.assert_not_awaited()

    def test_items_include_the_body_but_not_checked_tasks_or_shopping(self):
        note = self.store.add_item("s", "note", "Отель", "Каникулы в августе")
        todo = self.store.add_item("s", "todo", "Купить билеты в отпуск")
        old = self.store.add_item("s", "todo", "В отпуск")
        self.store.add_item("s", "shopping", "Крем в отпуск")
        self.store.add_item("foreign", "note", "Скрытый отпуск")
        self.store.db.execute("UPDATE items SET done=1 WHERE id=?", (old,))
        self.assertEqual(self.ids(self.memory.search_items("s", "отпуск")), [todo, note])
        self.assertEqual(self.ids(self.memory.search_items("s", "отпуск", kinds=["note"])), [note])
        self.assertFalse(self.memory.search_items("s", "отпуск", kinds=["shopping"]))
        self.assertFalse(self.memory.lexical("s", "отпуск"))

    async def test_skip_embedding_when_no_vector_in_scope_or_exact_match(self):
        self.record("Каникулы на даче", [1, 0], device="other")
        self.record("Отдых", [0, 1], model="other")
        self.record("Летняя поездка", [1, 0], kind="decision")
        self.assertTrue(await self.memory.search("s", "отпуск", kinds=["fact"]))
        self.assertEqual(await self.memory.search("s", "кот", kinds=["fact"]), [])
        self.assertTrue(await self.memory.search("s", "про поездку"))
        self.assertFalse(await self.memory.search("s", "телефон", limit=0))
        self.embedder.embed.assert_not_awaited()

    async def test_no_embedding_for_empty_greetings_or_continuations(self):
        self.record("Книга", [1, 0])
        for text in (
            "",
            "???",
            "И что дальше?",
            "а почему",
            "угу",
            "привет",
            "привет, Алиса",
            "Добрый вечер!",
            "спасибо большое",
            "Давай поподробнее",
            "а что насчёт этого",
            "давай продолжим",
            "повтори ещё раз",
        ):
            with self.subTest(text=text):
                self.assertFalse(await self.memory.search("s", text))
        self.embedder.embed.assert_not_awaited()

    async def test_hybrid_keeps_synonyms_and_rejects_noise(self):
        good = self.record("Сменить обстановку", [1, 0])
        keyword = self.record("Зимние каникулы", [0, -1])
        self.record("Купить чай", [0.48, 0.88])
        self.record("Недоступное", [1, 0], device="other")
        results = await self.memory.search("s", "отпуск")
        self.assertEqual(self.ids(results), [keyword, good])
        self.assertEqual([r["method"] for r in results], ["lexical", "semantic"])
        self.assertTrue(all(0 < r["score"] <= 1 for r in results))
        self.embedder.embed.assert_awaited_once_with(["отпуск"])

    async def test_partial_overlap_and_a_weak_vector_do_not_qualify_together(self):
        self.record("Ключи от квартиры", [0.6, 0.8])
        self.assertFalse(await self.memory.search("s", "ключи от машины"))

    async def test_contradictory_sizes_do_not_match_even_with_identical_vectors(self):
        self.record("Полка 85 см", [1, 0])
        self.assertFalse(await self.memory.search("s", "полка 90 см"))

    async def test_shape_mismatch_bad_blobs_nan_and_zero_vectors_do_not_break_search(self):
        for vec in ([], [1], [1, 0, 1], [0, 0], [np.inf, 0], [np.nan, 0]):
            self.record("Битый вектор", vec)
        self.store.set_memory_vec(self.record("Оборванная запись"), "synthetic", 2, b"abc")
        valid = self.record("Смысл", [1, 0])
        self.assertEqual(self.ids(await self.memory.search("s", "отпуск")), [valid])
        for result in (None, [], [1, 0], [[1, 0], [1, 0]], [[np.nan]], [["abc"]], [[0, 0]]):
            self.embedder.embed.return_value = result
            self.assertFalse(await self.memory.search("s", "отпуск"))

    async def test_timeout_falls_back_once_and_external_cancellation_propagates(self):
        mid = self.record("Каникулы", [1, 0])

        async def stalled(texts):
            await asyncio.Event().wait()

        self.embedder.embed.side_effect = stalled
        with patch("alice_server.memory.SEARCH_EMBED_TIMEOUT", 0.01):
            found = await asyncio.wait_for(self.memory.search("s", "отпуск"), timeout=1)
        self.assertEqual(self.ids(found), [mid])
        self.assertEqual(await self.memory.search("s", "отпуск"), found)
        self.embedder.embed.assert_awaited_once()
        self.embedder.embed.side_effect = asyncio.CancelledError
        with self.assertRaises(asyncio.CancelledError):
            await Memory(self.store, self.embedder).search("s", "отпуск")

    async def test_delete_or_revise_during_embed_even_on_failure(self):
        for change in ("delete", "revise", "supersede", "hide"):
            with self.subTest(change=change):
                mem = Memory(self.store, self.embedder)
                target = self.record("Каникулы", [1, 0], device=change)

                async def race(texts):
                    if change == "delete":
                        self.store.delete_memory(target, change)
                        raise OSError("offline")
                    if change == "revise":
                        self.store.update_memory(target, change, title="Иной текст")
                    if change == "supersede":
                        self.store.update_memory(target, change, status="superseded")
                    if change == "hide":
                        self.store.connected = lambda: ["another"]
                        self.store.db.execute("UPDATE memory SET device='other' WHERE id=?", (target,))
                    return [[1, 0]]

                self.embedder.embed.side_effect = race
                self.assertFalse(await mem.search(change, "отпуск"))

    async def test_change_during_index_cannot_recreate_old_vector(self):
        mid = self.record("На даче")

        async def race(texts):
            self.store.delete_memory(mid, "s")
            return [[1, 0]]

        self.embedder.embed.side_effect = race
        self.assertFalse(await self.memory.embed_row(self.store.memory_row(mid)))
        self.assertFalse(self.store.memory_vecs("synthetic"))

    async def test_local_index_repair_picks_up_missing_vectors_after_restart(self):
        from alice_server.memory import Embedder

        self.record("Готово", [0.0, 1.0])
        target = self.record("Новый дом")
        expired = self.record("Устарело")
        self.store.update_memory(expired, "s", status="superseded")
        self.record("Другая модель", [0.0, 1.0], model="old")
        local = Embedder("http://127.0.0.1:11434", "synthetic")
        local.embed = AsyncMock(return_value=[[1.0, 0.0]])
        first = Memory(self.store, local)
        self.assertTrue(await first.repair_one(target))
        local.embed.assert_awaited_once_with(["Новый дом."], background=True)
        second = Memory(self.store, local)
        self.assertTrue(await second.repair_one())
        self.assertFalse(await second.repair_one())
        self.assertEqual(local.embed.await_count, 2)
        self.assertNotIn(expired, self.store.memory_vecs("synthetic"))
        self.assertEqual(self.store.memory_vec_count("synthetic"), 3)

    async def test_background_repair_is_local_skips_stale_and_failed_rows_do_not_block_next_one(self):
        from alice_server.memory import Embedder

        first = self.record("Первая")
        second = self.record("Вторая")
        for url in ("http://external.invalid:11434", "http://127.0.0.1:11434@external.invalid"):
            client = Embedder(url, "synthetic")
            client.embed = AsyncMock()
            self.assertFalse(await Memory(self.store, client).repair_one())
            client.embed.assert_not_called()
        local = Embedder("http://127.0.0.1:11434", "synthetic")
        local.embed = AsyncMock(side_effect=[None, [[1.0, 0.0]]])
        m = Memory(self.store, local)
        self.assertFalse(await m.repair_one())
        self.assertTrue(await m.repair_one())
        self.assertEqual(list(self.store.memory_vecs("synthetic")), [second])

        async def change(texts, **kwargs):
            self.store.update_memory(first, "s", title="Исправлено")
            return [[1.0, 0.0]]

        local.embed.side_effect = change
        self.assertFalse(await m.repair_one())
        self.assertNotIn(first, self.store.memory_vecs("synthetic"))

    async def test_single_background_writer_does_not_block_memory_save_or_read(self):
        from alice_server.memory import Embedder
        from tests.test_memory import MemoryVoiceTests

        fx = MemoryVoiceTests()
        fx.addCleanup, fx.addAsyncCleanup = self.addCleanup, self.addAsyncCleanup
        await fx.asyncSetUp()
        entered, release = asyncio.Event(), asyncio.Event()

        async def cold_model(texts, **kwargs):
            entered.set()
            await release.wait()
            return [[1.0, 0.0]]

        local = Embedder("http://127.0.0.1:11434", "synthetic")
        local.embed = AsyncMock(side_effect=cold_model)
        fx.a.memory.embedder = local
        async with asyncio.timeout(5):
            await fx.a.handle("s", "Запомни, что ключи от квартиры в ящике")
            await entered.wait()
            await fx.a.handle("s", "Запомни, что очки в шкафу")
            self.assertIn("ящике", (await fx.a.handle("s", "Где мои ключи от квартиры?")).text)
            self.assertEqual(local.embed.await_count, 1)
            release.set()
            await fx.a.background["memory-index"]
            await asyncio.sleep(0)
            fx.a.remember_background(None)
            await fx.a.background["memory-index"]
        self.assertEqual(fx.a.store.memory_vec_count("synthetic"), 2)
