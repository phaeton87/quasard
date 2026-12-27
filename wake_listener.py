# CPython signatures, imports and data for rust/bridge-compat/src/wake_listener.rs.
"""Прерывание ответа через Vosk. Активацией «Алиса» управляет сама станция."""
from __future__ import annotations
import asyncio
import json  # noqa: F401 - exported to Rust
import logging
import os
import socket  # noqa: F401 - exported to Rust
import sys
import time  # noqa: F401 - exported to Rust
import urllib.request  # noqa: F401 - exported to Rust
from alice_server.intents import is_end_dialog  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_main_process__run_cancel(_env):

    async def _run_cancel():
        return await _rust_wait(_rust.run('wake_listener.main_process__run_cancel', globals(), locals(), _env))
    return _run_cancel

def _make_main_process(_env):

    async def process(text: str) -> None:
        return await _rust_wait(_rust.run('wake_listener.main_process', globals(), locals(), _env))
    return process

def _make_main_endpoint(_env):

    async def endpoint(text: str) -> None:
        return await _rust_wait(_rust.run('wake_listener.main_endpoint', globals(), locals(), _env))
    return endpoint
logging.basicConfig(level=logging.INFO, format='%(asctime)s %(levelname)s %(name)s: %(message)s')
log = logging.getLogger('wake')
if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8')
MODEL_DIR = os.environ.get('VOSK_MODEL', '/opt/kolonka/models/vosk-model-small-ru-0.22')
BRIDGE = os.environ.get('BRIDGE_URL', 'http://127.0.0.1:9080')

def _safe_int(name: str, default: int, lo: int, hi: int) -> int:
    return _rust.run('wake_listener._safe_int', globals(), locals())
PORT = _safe_int('WAKE_PORT', 5999, 1, 65535)
CANCEL_COOLDOWN_S = 1.0
_LATIN = str.maketrans('aceoxpkmthy', 'асеохркмтну')
_LATIN['o'] = 'о'

def fix_hypothesis(text: str) -> str:
    return _rust.run('wake_listener.fix_hypothesis', globals(), locals())
WAKE_WORDS = [w.strip().lower() for w in os.environ.get('WAKE_WORDS', 'говно,гавно,говна,говне,гoвно').split(',') if w.strip()]
MAX_WAKE_WORDS = _safe_int('MAX_WAKE_WORDS', 5, 0, 1000)
WAKE_SENDER_PREFIX = os.environ.get('WAKE_SENDER_PREFIX', '')
SPEAKER_STATE = os.environ.get('SPEAKER_STATE', '/opt/kolonka/data/speaker_state.json')

def _token(word: str) -> str:
    return _rust.run('wake_listener._token', globals(), locals())

def wake_allowed(text: str) -> bool:
    """Короткая речь с wake-словом — активация; длинная (фон) — нет."""
    return _rust.run('wake_listener.wake_allowed', globals(), locals())

def speaker_active() -> bool:
    """Колонка говорит: состояние из файла (until/reason), сломанное = свободна."""
    return _rust.run('wake_listener.speaker_active', globals(), locals())

def control_for(text: str, *, final: bool=True) -> str | None:
    return _rust.run('wake_listener.control_for', globals(), locals())

def foreground(pcm: bytes, text: str) -> bytes | None:
    """Retry a masked short command only if quieter speech surrounds it."""
    return _rust.run('wake_listener.foreground', globals(), locals())

def recover_interruption(pcm: bytes, text: str, model) -> str:
    """Only a second complete recognition can turn mixed speech into a stop."""
    return _rust.run('wake_listener.recover_interruption', globals(), locals())

def send_cancel(device_id: str, text: str='') -> bool:
    return _rust.run('wake_listener.send_cancel', globals(), locals())

def device_id() -> str:
    return _rust.run('wake_listener.device_id', globals(), locals())

def _heap_trim():
    """Return unused glibc pages without resetting the decoder or changing its history."""
    return _rust.run('wake_listener._heap_trim', globals(), locals())

async def main() -> None:
    return await _rust_wait(_rust.run('wake_listener.main', globals(), locals()))
if __name__ == '__main__':
    try:
        asyncio.run(main())
    except KeyboardInterrupt:
        pass
