# CPython signatures, imports and data for rust/panel/src/chat.rs.
"""Personal topics, source links and reconnectable chat streams. No device dispatch here."""
import asyncio  # noqa: F401 - exported to Rust
import hashlib  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import re  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from fastapi import HTTPException  # noqa: F401 - exported to Rust
from fastapi.responses import StreamingResponse  # noqa: F401 - exported to Rust
from .memory import lexical_score  # noqa: F401 - exported to Rust
from .native import core  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_Hub_relevant_callback(_env):

    def callback(r):
        return _rust.run('chat.Hub_relevant_callback', globals(), locals(), _env)
    return callback

def _make_Hub_recall_callback_2(_env):

    def callback_2(m):
        return _rust.run('chat.Hub_recall_callback_2', globals(), locals(), _env)
    return callback_2

def _make_Hub_search_callback_3(_env):

    def callback_3(r):
        return _rust.run('chat.Hub_search_callback_3', globals(), locals(), _env)
    return callback_3

def schema(db):
    return _rust.run('chat.schema', globals(), locals())

def number(value):
    return _rust.run('chat.number', globals(), locals())

def bounded(value, limit=160):
    return _rust.run('chat.bounded', globals(), locals())

def rows(db, sql, *args):
    return _rust.run('chat.rows', globals(), locals())

def conflict():
    return _rust.run('chat.conflict', globals(), locals())

def private(store, owner):
    return _rust.run('chat.private', globals(), locals())

class Transfer:
    """The network subscriber can detach. Only a single producer writes the final message."""

    def __init__(self, hub, key, session, topic, stamp, temporary):
        return _rust.run('chat.Transfer___init__', globals(), locals())

    def cancel(self):
        return _rust.run('chat.Transfer_cancel', globals(), locals())

    async def emit(self, event):
        return await _rust_wait(_rust.run('chat.Transfer_emit', globals(), locals()))

    async def produce(self, callback):
        return await _rust_wait(_rust.run('chat.Transfer_produce', globals(), locals()))

    async def events(self, after):
        _job = _rust.run('chat.Transfer_events', globals(), locals())
        _value = _failure = None
        while True:
            _kind, _item = _job.step(_value, _failure)
            if not _kind:
                return
            _failure = None
            try:
                if _kind == 1:
                    _value = await _item
                else:
                    _value = (yield _item)
            except BaseException as _error:
                _value, _failure = (None, _error)

    def response(self, after=0):
        return _rust.run('chat.Transfer_response', globals(), locals())

class Hub:

    def __init__(self, assistant):
        return _rust.run('chat.Hub___init__', globals(), locals())

    def invalidate(self, owner, *, session=None, topic=None):
        return _rust.run('chat.Hub_invalidate', globals(), locals())

    def purge(self, owner):
        return _rust.run('chat.Hub_purge', globals(), locals())

    def topic(self, owner, topic):
        return _rust.run('chat.Hub_topic', globals(), locals())

    def page(self, owner, topic, before=0, limit=32):
        return _rust.run('chat.Hub_page', globals(), locals())

    def history(self, owner, topic):
        return _rust.run('chat.Hub_history', globals(), locals())

    def message(self, owner, topic, mid):
        return _rust.run('chat.Hub_message', globals(), locals())

    def receipt(self, owner, rid):
        return _rust.run('chat.Hub_receipt', globals(), locals())

    def launch(self, owner, session, data, callback):
        return _rust.run('chat.Hub_launch', globals(), locals())

    def current(self, owner, data):
        return _rust.run('chat.Hub_current', globals(), locals())

    def save(self, owner, data, text, answer, meta):
        return _rust.run('chat.Hub_save', globals(), locals())

    async def action(self, owner, session, data):
        return await _rust_wait(_rust.run('chat.Hub_action', globals(), locals()))

    def decision(self, owner, tid, data):
        return _rust.run('chat.Hub_decision', globals(), locals())

    async def relevant(self, owner, query):
        return await _rust_wait(_rust.run('chat.Hub_relevant', globals(), locals()))

    async def index(self, owner, mid, text):
        return await _rust_wait(_rust.run('chat.Hub_index', globals(), locals()))

    async def recall(self, owner, topic, text):
        """Only correct a single, unambiguous value in the immediately preceding result."""
        return await _rust_wait(_rust.run('chat.Hub_recall', globals(), locals()))

    def sources(self, owner, topic, mid):
        return _rust.run('chat.Hub_sources', globals(), locals())

    async def search(self, owner, query):
        return await _rust_wait(_rust.run('chat.Hub_search', globals(), locals()))
