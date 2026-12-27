# CPython signatures, imports and data for rust/panel/src/taskboard.rs.
"""Shared household drafts. Only the existing PlanEngine may send a device command."""
import hashlib  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import re  # noqa: F401 - exported to Rust
import secrets  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from datetime import datetime  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
from fastapi import HTTPException  # noqa: F401 - exported to Rust
from .assistant_time import normal, when  # noqa: F401 - exported to Rust
from .chat import bounded, conflict, number, rows  # noqa: F401 - exported to Rust
from .vacuum import ROOM_ALIASES, ROOM_LABELS  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter

def _make_voice_offer(_env):

    def offer(card):
        return _rust.run('taskboard.voice_offer', globals(), locals(), _env)
    return offer

def schema(db):
    return _rust.run('taskboard.schema', globals(), locals())

def due_at(text, tz):
    return _rust.run('taskboard.due_at', globals(), locals())
_CLEAN_VERB = '(?:убери(?:сь)?|прибери|помой|вымой|пропылесось|пропылесоси)'
_CLEAN_INFINITIVE = '(?:убрать|помыть|вымыть|пропылесосить)'
_DRAFT_VERB = f'(?:{_CLEAN_VERB}|включи|выключи|поставь|почисти|очисти|напомни|добавь|запиши|купи|верни|отправь|скажи|сообщи|объяви|останови|запусти)\\b'
_DRAFT_ACTION = f'(?:{_DRAFT_VERB}|{_CLEAN_INFINITIVE}|напомнить|добавить|купить|после (?:серии|фильма|просмотра))\\b'
_CLEAN_END = '\\b(?:после уборки|по окончании уборки|(?:когда|как) (?:(?:он|пылесос|ты) )?закончи(?:шь|т)|когда уборка закончится)\\b'
_MOVIE_END = '\\b(?:после (?:серии|фильма|просмотра)|когда (?:она |он )?(?:закончится|досмотрю))\\b'

def _preview_reminder(body):
    return _rust.run('taskboard._preview_reminder', globals(), locals())

def _preview_cinema(content, reminder):
    return _rust.run('taskboard._preview_cinema', globals(), locals())

def _preview_parts(content):
    yield from _rust_iter(_rust.run('taskboard._preview_parts', globals(), locals()))

def _preview_actions(content):
    return _rust.run('taskboard._preview_actions', globals(), locals())

def preview(text, tz):
    return _rust.run('taskboard.preview', globals(), locals())

def spoken_room(params):
    return _rust.run('taskboard.spoken_room', globals(), locals())

def spoken_step(step):
    return _rust.run('taskboard.spoken_step', globals(), locals())

def spoken_due(ts, tz):
    return _rust.run('taskboard.spoken_due', globals(), locals())

def description(s):
    return _rust.run('taskboard.description', globals(), locals())

def version(plan, steps):
    return _rust.run('taskboard.version', globals(), locals())

def action(label, op, step=0, field='', confirm=False):
    return _rust.run('taskboard.action', globals(), locals())

def changed(steps, data):
    return _rust.run('taskboard.changed', globals(), locals())

def stamp(ts, tz):
    return _rust.run('taskboard.stamp', globals(), locals())

class Board:

    def __init__(self, assistant):
        return _rust.run('taskboard.Board___init__', globals(), locals())

    def draft(self, owner, home, payload, previous=None, *, undo=False):
        return _rust.run('taskboard.Board_draft', globals(), locals())

    def current_draft(self, owner, draft_id):
        return _rust.run('taskboard.Board_current_draft', globals(), locals())

    def view_draft(self, row):
        return _rust.run('taskboard.Board_view_draft', globals(), locals())

    def commit(self, row, home):
        return _rust.run('taskboard.Board_commit', globals(), locals())

    def card(self, p):
        return _rust.run('taskboard.Board_card', globals(), locals())

    async def api(self, owner, data):
        return await _rust_wait(_rust.run('taskboard.Board_api', globals(), locals()))

    def resolve(self, plan, step, retry):
        return _rust.run('taskboard.Board_resolve', globals(), locals())

def deliver(store, step, device, now):
    """Claim and enqueue the dependent reminder atomically, even across a reboot."""
    return _rust.run('taskboard.deliver', globals(), locals())

def mark(store, step, detail, binding=None):
    return _rust.run('taskboard.mark', globals(), locals())

def cancel(store, plan):
    return _rust.run('taskboard.cancel', globals(), locals())

def skip(store, plan, step):
    return _rust.run('taskboard.skip', globals(), locals())

def session_key(session):
    return _rust.run('taskboard.session_key', globals(), locals())

async def cinema(engine, plan, step, now, polling=False):
    """Emby /Sessions alone cannot prove a natural end. Request manual confirmation on disappearance."""
    return await _rust_wait(_rust.run('taskboard.cinema', globals(), locals()))

async def voice(assistant, device, text, dialog):
    """Resolve references to shared tasks only. A preview can never control a device."""
    return await _rust_wait(_rust.run('taskboard.voice', globals(), locals()))
