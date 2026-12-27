# CPython signatures, imports and data for rust/memory/src/assistant_store.rs.
"""Локальные данные помощника. Сроки и очередь озвучивания коммитятся атомарно."""
from __future__ import annotations
import json  # noqa: F401 - exported to Rust
import logging
import math  # noqa: F401 - exported to Rust
import secrets  # noqa: F401 - exported to Rust
import sqlite3  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from datetime import datetime, timedelta  # noqa: F401 - exported to Rust
from pathlib import Path
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
from .native import core  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
log = logging.getLogger('store')

def next_due(due: float, recurrence: dict, now: float, tz: str) -> float:
    return _rust.run('assistant_store.next_due', globals(), locals())

class AssistantStore:

    def __init__(self, path: Path):
        return _rust.run('assistant_store.AssistantStore___init__', globals(), locals())

    def setting(self, device: str, name: str, default=None):
        return _rust.run('assistant_store.AssistantStore_setting', globals(), locals())

    def set_setting(self, device, name, value):
        return _rust.run('assistant_store.AssistantStore_set_setting', globals(), locals())

    def set_settings(self, device, values):
        return _rust.run('assistant_store.AssistantStore_set_settings', globals(), locals())

    def context(self, device, ttl=600):
        return _rust.run('assistant_store.AssistantStore_context', globals(), locals())

    def set_context(self, device, **value):
        return _rust.run('assistant_store.AssistantStore_set_context', globals(), locals())
    connected = staticmethod(tuple)
    _HOUSE = "(device=? OR (? AND device IN (SELECT 'acc:' || username FROM accounts)))"
    _last_station = None

    def remember_station(self):
        return _rust.run('assistant_store.AssistantStore_remember_station', globals(), locals())

    def household(self, device):
        """One station and its registered accounts. Never guess between stations.

        The second value enables reading pre-existing rows in place. New records
        use the station ID so removing a login cannot remove shared new records.
        Authentication, pending dialogue, history and undo remain session scoped.
        """
        return _rust.run('assistant_store.AssistantStore_household', globals(), locals())

    def add_job(self, device, kind, label, due, recurrence=None, payload=None):
        return _rust.run('assistant_store.AssistantStore_add_job', globals(), locals())

    def recover_inflight(self):
        return _rust.run('assistant_store.AssistantStore_recover_inflight', globals(), locals())

    def mark_missed(self, now: float) -> int:
        """Отложенные шаги, чей срок наступил до старта планировщика: не выполняются задним
        числом, помечаются как пропущенные с причиной (одна запись в журнале)."""
        return _rust.run('assistant_store.AssistantStore_mark_missed', globals(), locals())

    def retire_stale_ringing(self, now: float, max_age: float=600.0) -> int:
        """Завершить сигнал, который звенит дольше max_age: пользователь его давно не сбросил."""
        return _rust.run('assistant_store.AssistantStore_retire_stale_ringing', globals(), locals())

    def job(self, job_id, device):
        return _rust.run('assistant_store.AssistantStore_job', globals(), locals())

    def jobs(self, device, kinds=None, statuses=('active', 'paused', 'ringing', 'notifying')):
        return _rust.run('assistant_store.AssistantStore_jobs', globals(), locals())

    def update_job(self, job_id, device, **values):
        return _rust.run('assistant_store.AssistantStore_update_job', globals(), locals())

    def change_timers(self, device, expected, selected, **values):
        """Apply one choice only if the entire advertised timer list is still current."""
        return _rust.run('assistant_store.AssistantStore_change_timers', globals(), locals())

    def set_timers_paused(self, device, expected, now, *, paused, exclude_id=None):
        """Freeze each countdown independently, or restore its own saved interval."""
        return _rust.run('assistant_store.AssistantStore_set_timers_paused', globals(), locals())

    def shift_timers(self, device, expected, now, delta, *, status='', exclude_id=None):
        """One relative adjustment. Reject the whole request if any timer would expire."""
        return _rust.run('assistant_store.AssistantStore_shift_timers', globals(), locals())

    def _commit_timers(self, device, expected, changes):
        return _rust.run('assistant_store.AssistantStore__commit_timers', globals(), locals())

    def _apply_timer_changes(self, device, expected, changes):
        return _rust.run('assistant_store.AssistantStore__apply_timer_changes', globals(), locals())

    def retime(self, job, due, remaining):
        """Apply a correction only to the same unchanged, unclaimed job."""
        return _rust.run('assistant_store.AssistantStore_retime', globals(), locals())

    def claim_job(self, job_id, device) -> bool:
        """Атомарно перевести ожидающее задание в executing; False — его уже отменили или изменили."""
        return _rust.run('assistant_store.AssistantStore_claim_job', globals(), locals())

    def enqueue(self, device, text, job_id=None, now=None):
        return _rust.run('assistant_store.AssistantStore_enqueue', globals(), locals())

    def fire_due(self, now, tz, render):
        """При рестарте одно оповещение о пропущенном сроке, без пачки старых повторов."""
        return _rust.run('assistant_store.AssistantStore_fire_due', globals(), locals())

    def pending(self, now):
        return _rust.run('assistant_store.AssistantStore_pending', globals(), locals())

    def defer(self, token, until):
        return _rust.run('assistant_store.AssistantStore_defer', globals(), locals())

    def delivery(self, token, device):
        return _rust.run('assistant_store.AssistantStore_delivery', globals(), locals())

    def attempted(self, token, now):
        return _rust.run('assistant_store.AssistantStore_attempted', globals(), locals())

    def confirm_delivery(self, token, device, now):
        """Commit the playback receipt and any reminder completion together."""
        return _rust.run('assistant_store.AssistantStore_confirm_delivery', globals(), locals())

    def spoken(self, token, now):
        return _rust.run('assistant_store.AssistantStore_spoken', globals(), locals())

    def dismiss(self, device, active_token=None, alert_ids=()):
        return _rust.run('assistant_store.AssistantStore_dismiss', globals(), locals())

    def recent_alerts(self):
        return _rust.run('assistant_store.AssistantStore_recent_alerts', globals(), locals())

    def spoken_alerts(self, device=None, seconds=86400, limit=5):
        """Прочитанные вслух объявления за период, свежие первыми."""
        return _rust.run('assistant_store.AssistantStore_spoken_alerts', globals(), locals())
    EVENT_KEEP = 400

    def add_event(self, device, kind, title=''):
        return _rust.run('assistant_store.AssistantStore_add_event', globals(), locals())

    def events(self, device, kinds=None, since=0, limit=50):
        return _rust.run('assistant_store.AssistantStore_events', globals(), locals())

    def count_events(self, device, kind=None, since=0):
        return _rust.run('assistant_store.AssistantStore_count_events', globals(), locals())

    def record_pet_day(self, device, day, visits, cleanings, cat=''):
        """Счётчики лотка за день: устройства сбрасывают их в полночь, поэтому берём максимум."""
        return _rust.run('assistant_store.AssistantStore_record_pet_day', globals(), locals())

    def pet_days(self, device, days=7):
        return _rust.run('assistant_store.AssistantStore_pet_days', globals(), locals())

    def add_item(self, device, kind, title, value=''):
        return _rust.run('assistant_store.AssistantStore_add_item', globals(), locals())

    def items(self, device, kind=None, include_done=False):
        return _rust.run('assistant_store.AssistantStore_items', globals(), locals())

    def item_owner(self, device, item_id):
        return _rust.run('assistant_store.AssistantStore_item_owner', globals(), locals())

    def update_shopping(self, device, expected, *, add=(), complete=(), rename=None, clear=False):
        """Validate all sources together under one SQLite write lock."""
        return _rust.run('assistant_store.AssistantStore_update_shopping', globals(), locals())

    def change_item(self, device, item_id, done=False, delete=False):
        return _rust.run('assistant_store.AssistantStore_change_item', globals(), locals())

    def remember_turn(self, device, user, answer, keep=32):
        return _rust.run('assistant_store.AssistantStore_remember_turn', globals(), locals())

    def history(self, device, ttl=3600, *, local_tz=None):
        return _rust.run('assistant_store.AssistantStore_history', globals(), locals())

    def forget_history(self, device):
        return _rust.run('assistant_store.AssistantStore_forget_history', globals(), locals())

    def add_plan(self, device, label, due, source='voice'):
        return _rust.run('assistant_store.AssistantStore_add_plan', globals(), locals())

    def plan(self, plan_id, device):
        return _rust.run('assistant_store.AssistantStore_plan', globals(), locals())

    def plans(self, device, statuses=('planned', 'running', 'failed')):
        return _rust.run('assistant_store.AssistantStore_plans', globals(), locals())

    def plans_active(self):
        return _rust.run('assistant_store.AssistantStore_plans_active', globals(), locals())

    def update_plan(self, plan_id, device, **values):
        return _rust.run('assistant_store.AssistantStore_update_plan', globals(), locals())

    def add_step(self, plan_id, order, kind, params=None, due=0.0, wait_after=False, deps=None):
        return _rust.run('assistant_store.AssistantStore_add_step', globals(), locals())

    def step(self, step_id):
        return _rust.run('assistant_store.AssistantStore_step', globals(), locals())

    def steps(self, plan_id):
        return _rust.run('assistant_store.AssistantStore_steps', globals(), locals())

    def update_step(self, step_id, **values):
        return _rust.run('assistant_store.AssistantStore_update_step', globals(), locals())

    def recover_plans(self):
        """Шаг, отправленный устройствам до перезапуска, не повторяется вслепую: результат неизвестен."""
        return _rust.run('assistant_store.AssistantStore_recover_plans', globals(), locals())

    def add_memory(self, device, kind, title, body='', source='explicit', provenance='explicit', meta=None):
        return _rust.run('assistant_store.AssistantStore_add_memory', globals(), locals())

    def memories(self, device, kinds=None, statuses=('active',), limit=None):
        return _rust.run('assistant_store.AssistantStore_memories', globals(), locals())

    def memory(self, mem_id, device):
        return _rust.run('assistant_store.AssistantStore_memory', globals(), locals())

    def memory_row(self, mem_id):
        return _rust.run('assistant_store.AssistantStore_memory_row', globals(), locals())

    def update_memory(self, mem_id, device, **values):
        return _rust.run('assistant_store.AssistantStore_update_memory', globals(), locals())

    def replace_memory(self, device, old, kind, title, body, source=None, meta=None):
        """Create one successor of a still-visible, unchanged active row, or do nothing."""
        return _rust.run('assistant_store.AssistantStore_replace_memory', globals(), locals())

    def delete_memory(self, mem_id, device, *, expected=None):
        return _rust.run('assistant_store.AssistantStore_delete_memory', globals(), locals())

    def clear_memory(self, device, rows):
        """Clear the exact household snapshot reviewed by the user, including old versions."""
        return _rust.run('assistant_store.AssistantStore_clear_memory', globals(), locals())

    def set_memory_vec(self, mem_id, model, dim, vec):
        return _rust.run('assistant_store.AssistantStore_set_memory_vec', globals(), locals())

    def memory_vecs(self, model):
        return _rust.run('assistant_store.AssistantStore_memory_vecs', globals(), locals())

    def memory_vec_count(self, model):
        return _rust.run('assistant_store.AssistantStore_memory_vec_count', globals(), locals())
