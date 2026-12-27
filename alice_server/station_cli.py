# CPython signatures, imports and data for rust/bridge-compat/src/station_cli.rs.
"""Управление колонкой через её собственный CLI (`q cli`) по SSH.

В прошивке 1.324 есть два плеера: наш audio_play уходит в новый AudioPlayerCapability,
а директива player_pause маршрутизируется в легаси-плеер и ничего не делает. Зато
локальный CLI maind умеет управлять тем самым плеером:
  o — пауза, p — плей/пауза, n — следующий, l — предыдущий, s — начать диалог.
"""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust
log = logging.getLogger('station_cli')
SSH_KEY = '/opt/kolonka/station_ed25519'
HOST = 'root@192.168.200.57'
PORT = '2222'
CLI = '/system/vendor/quasar/q'
_CMD = {'pause': 'o', 'toggle': 'p', 'next': 'n', 'prev': 'l', 'listen': 's', 'cancel': 'c'}

async def send_text(text: str) -> bool:
    """Создать настоящий TextInput с refMessageId; пустой ref прошивка игнорирует."""
    return await _rust_wait(_rust.run('station_cli.send_text', globals(), locals()))

async def send(name: str) -> bool:
    return await _rust_wait(_rust.run('station_cli.send', globals(), locals()))
