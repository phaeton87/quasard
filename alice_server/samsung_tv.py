# CPython signatures, imports and data for rust/media/src/samsung_tv.rs.
"""Включение Samsung по LAN и запуск установленного Emby."""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import base64  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import os  # noqa: F401 - exported to Rust
import socket  # noqa: F401 - exported to Rust
import ssl  # noqa: F401 - exported to Rust
import tempfile  # noqa: F401 - exported to Rust
import threading
from xml.etree import ElementTree as ET  # noqa: F401 - exported to Rust
from pathlib import Path
from urllib.parse import urlencode  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
import websockets  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait
log = logging.getLogger('samsung_tv')
_account_lock = threading.RLock()

def update_private(path: Path, changes: dict) -> None:
    return _rust.run('samsung_tv.update_private', globals(), locals())

class SamsungTV:

    def __init__(self, account: Path):
        return _rust.run('samsung_tv.SamsungTV___init__', globals(), locals())

    async def _render(self, action: str, argument: str='', value: int=0) -> dict:
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV__render', globals(), locals()))

    async def sound(self, action: str, value: float=0) -> int | bool:
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV_sound', globals(), locals()))

    async def power_state(self) -> str | None:
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV_power_state', globals(), locals()))

    async def power_on(self, *, awake: bool | None=None):
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV_power_on', globals(), locals()))

    async def wake(self):
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV_wake', globals(), locals()))

    async def remote(self, commands: list[dict]):
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV_remote', globals(), locals()))

    @staticmethod
    def key(key: str) -> dict:
        return _rust.run('samsung_tv.SamsungTV_key', globals(), locals())

    async def _app_visible(self, client, url) -> bool:
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV__app_visible', globals(), locals()))

    async def _wait_app_visible(self, client, url) -> bool:
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV__wait_app_visible', globals(), locals()))

    async def _launch_emby_remote(self, app_id: str, action_type: str):
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV__launch_emby_remote', globals(), locals()))

    async def ensure_emby(self) -> bool:
        """Return False if Emby was already open, True after requesting launch."""
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV_ensure_emby', globals(), locals()))

    async def power_off(self):
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV_power_off', globals(), locals()))

    async def restart_emby(self):
        return await _rust_wait(_rust.run('samsung_tv.SamsungTV_restart_emby', globals(), locals()))
