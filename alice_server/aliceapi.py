# CPython signatures, imports and data for rust/bridge-compat/src/aliceapi.rs.
"""Бинарный protobuf-протокол uniproxy («proto Alice API») — им говорят прошивки 3.x.

Кадр: бинарный WS-фрейм "AAPI" + сериализованный NAlice.NAliceApi.TClientMessage / TServerMessage.
Аудио по-прежнему идёт кадрами [streamId BE32][данные].

Схемы (aliceapi.desc) восстановлены из встроенных дескрипторов libquasar_daemons.so прошивки
3.367.1.28. Сервер внутри работает с JSON-сообщениями (protocol.py), а здесь они переводятся в proto
и обратно — так один конвейер обслуживает обе версии прошивки.
"""
from __future__ import annotations
import base64  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
from .native import core  # noqa: F401 - exported to Rust
from functools import lru_cache
from pathlib import Path  # noqa: F401 - exported to Rust
from google.protobuf import descriptor_pb2, descriptor_pool, json_format, message_factory  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make__classes_callback(_env):

    def callback(n):
        return _rust.run('aliceapi._classes_callback', globals(), locals(), _env)
    return callback
MAGIC = b'AAPI'
_REASON_TO_JSON = {'OK': 0, 'INTERNAL_ERROR': 2, 'STOP_RECORDING': 5, 'AUDIO_SOURCE_STOPPED': 6, 'CANCEL': 7, 'NO_SPEECH': 8}
_JSON_TO_REASON = {v: k for k, v in _REASON_TO_JSON.items()}

@lru_cache(maxsize=1)
def _classes():
    return _rust.run('aliceapi._classes', globals(), locals())

def decode_client(frame: bytes) -> dict:
    return _rust.run('aliceapi.decode_client', globals(), locals())

def encode_server(msg: dict) -> bytes:
    return _rust.run('aliceapi.encode_server', globals(), locals())

def encode_client(msg: dict) -> bytes:
    return _rust.run('aliceapi.encode_client', globals(), locals())

def decode_server(frame: bytes) -> dict:
    return _rust.run('aliceapi.decode_server', globals(), locals())

def from_station(frame: bytes) -> dict | None:
    return _rust.run('aliceapi.from_station', globals(), locals())

def to_station(msg: dict) -> bytes | None:
    return _rust.run('aliceapi.to_station', globals(), locals())

def client_to_json(m: dict) -> dict | None:
    """TClientMessage (dict) -> JSON-сообщение в формате прошивки 1.56 (event / streamcontrol)."""
    return _rust.run('aliceapi.client_to_json', globals(), locals())

def _directive(d: dict) -> dict:
    return _rust.run('aliceapi._directive', globals(), locals())

def server_to_proto(msg: dict) -> dict | None:
    """JSON-сообщение сервера -> TServerMessage (dict). None — у этого сообщения нет proto-аналога."""
    return _rust.run('aliceapi.server_to_proto', globals(), locals())
