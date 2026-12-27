# CPython signatures, imports and data for rust/bridge-compat/src/protocol.rs.
"""Сборка JSON-сообщений протокола uniproxy (wss://uniproxy.alice.yandex.net/uni.ws).

Форматы сняты с реального трафика Яндекс Станции 2 (прошивка 1.56, HAR).

Клиент -> сервер:  {"event": {"header": {namespace, name, messageId[, streamId]}, "payload": {...}}}
Сервер -> клиент:  {"directive": {"header": {namespace, name, messageId, refMessageId[, streamId]}, "payload": {...}}}
Управление потоками: {"streamcontrol": {"action": 0, "reason": 0, "streamId": N, "messageId": ...}}
Бинарные фреймы: 4 байта streamId (big-endian) + Ogg/Opus. Клиентские потоки нечётные, серверные — чётные.
"""
from __future__ import annotations
import time  # noqa: F401 - exported to Rust
import uuid  # noqa: F401 - exported to Rust
import kolonka_native as _rust

def mid() -> str:
    """messageId в стиле uniproxy: 4 группы hex через дефис."""
    return _rust.run('protocol.mid', globals(), locals())

def directive(namespace: str, name: str, payload: dict, ref: str | None=None, stream_id: int | None=None, **header_extra) -> dict:
    return _rust.run('protocol.directive', globals(), locals())

def stream_control(stream_id: int, action: int=0, reason: int=0) -> dict:
    return _rust.run('protocol.stream_control', globals(), locals())

def sync_state_response(ref: str, session_id: str) -> dict:
    return _rust.run('protocol.sync_state_response', globals(), locals())

def push_notify(ref: str) -> dict:
    return _rust.run('protocol.push_notify', globals(), locals())

def input_start_ack(ref: str) -> dict:
    return _rust.run('protocol.input_start_ack', globals(), locals())

def asr_result(ref: str, text: str, partial_number: int, end_of_utt: bool, duration_ms: int) -> dict:
    return _rust.run('protocol.asr_result', globals(), locals())

def spotter_validation(ref: str, device_id: str, valid: bool=True) -> dict:
    return _rust.run('protocol.spotter_validation', globals(), locals())

def vins_response(ref: str, request_id: str, session_id: str, sequence_number: int, text: str, speech: str | None=None, directives: list[dict] | None=None, should_listen: bool=False) -> dict:
    """Vins.VinsResponse. text — карточка (отображение), speech — что озвучиваем."""
    return _rust.run('protocol.vins_response', globals(), locals())

def tts_speak(ref: str, stream_id: int) -> dict:
    return _rust.run('protocol.tts_speak', globals(), locals())

def client_action(name: str, payload: dict | None=None, sub_name: str | None=None) -> dict:
    return _rust.run('protocol.client_action', globals(), locals())
