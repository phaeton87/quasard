# CPython signatures, imports and data for rust/bridge-compat/src/app.rs.
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import uuid  # noqa: F401 - exported to Rust
import logging
from fastapi import FastAPI, Request, WebSocket  # noqa: F401 - exported to Rust
from fastapi.responses import JSONResponse  # noqa: F401 - exported to Rust
from .config import Config
from .http_api import HostPrefixMiddleware, build_router, fallback  # noqa: F401 - exported to Rust
from .store import Store  # noqa: F401 - exported to Rust
from .uniproxy import Services, UniproxySession  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_create_app_loopback_only(_env):

    async def loopback_only(request: Request, call_next):
        return await _rust_wait(_rust.run('app.create_app_loopback_only', globals(), locals(), _env))
    return loopback_only

def _make_create_app__warmup_callback(_env, _default_1):

    def callback(f, n=_default_1):
        return _rust.run('app.create_app__warmup_callback', globals(), locals(), _env)
    return callback

def _make_create_app__warmup(_env):

    async def _warmup() -> None:
        return await _rust_wait(_rust.run('app.create_app__warmup', globals(), locals(), _env))
    return _warmup

def _make_create_app__shutdown(_env):

    async def _shutdown() -> None:
        return await _rust_wait(_rust.run('app.create_app__shutdown', globals(), locals(), _env))
    return _shutdown

def _make_create_app_uni_ws(_env):

    async def uni_ws(ws: WebSocket) -> None:
        return await _rust_wait(_rust.run('app.create_app_uni_ws', globals(), locals(), _env))
    return uni_ws

def _make_create_app_status(_env):

    async def status():
        return await _rust_wait(_rust.run('app.create_app_status', globals(), locals(), _env))
    return status

def _make_create_app_say(_env):

    async def say(device_id: str, body: dict):
        """Поставить объявление в очередь с подтверждением воспроизведения от станции."""
        return await _rust_wait(_rust.run('app.create_app_say', globals(), locals(), _env))
    return say

def _make_create_app_directive(_env):

    async def directive(device_id: str, body: dict):
        """Отправить станции произвольную client_action-директиву (отладка плеера)."""
        return await _rust_wait(_rust.run('app.create_app_directive', globals(), locals(), _env))
    return directive

def _make_create_app_start_listening(_env):

    async def start_listening(device_id: str):
        """Открыть диалог на станции без «Алисы» (для своего wake-word)."""
        return await _rust_wait(_rust.run('app.create_app_start_listening', globals(), locals(), _env))
    return start_listening

def _make_create_app_cancel_listening(_env):

    async def cancel_listening(device_id: str):
        """Остановить ответ и закрыть микрофон до следующей активации."""
        return await _rust_wait(_rust.run('app.create_app_cancel_listening', globals(), locals(), _env))
    return cancel_listening

def _make_create_app_music_now(_env):

    async def music_now(device_id: str, body: dict):
        """Запустить музыку на станции без голоса (отладка)."""
        return await _rust_wait(_rust.run('app.create_app_music_now', globals(), locals(), _env))
    return music_now

class _QuietSubscribe(logging.Filter):
    """Станция каждые ~25 с повторяет /v2/subscribe/websocket — не топим журнал.
        Печатают uvicorn.error (отказ handshake), uvicorn.access и websockets.server
        («connection rejected (403 ...)» — без пути, только отказные строки глушим)."""

    def filter(self, record: logging.LogRecord) -> bool:
        return _rust.run('app._QuietSubscribe_filter', globals(), locals())
log = logging.getLogger('app')

def create_app(cfg: Config) -> HostPrefixMiddleware:
    return _rust.run('app.create_app', globals(), locals())
