# CPython signatures, imports and data for rust/bridge-compat/src/store.rs.
"""Данные станций: захваченные из HAR ответы (data/captured) и состояние устройств (data/devices)."""
from __future__ import annotations
import copy  # noqa: F401 - exported to Rust
import datetime as dt  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
from pathlib import Path
from .config import Config
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
log = logging.getLogger('store')

class Store:

    def __init__(self, cfg: Config) -> None:
        return _rust.run('store.Store___init__', globals(), locals())

    def captured_json(self, name: str):
        return _rust.run('store.Store_captured_json', globals(), locals())

    def _device_file(self, device_id: str) -> Path:
        return _rust.run('store.Store__device_file', globals(), locals())

    def device(self, device_id: str) -> dict:
        return _rust.run('store.Store_device', globals(), locals())

    def save_device(self, device_id: str, data: dict) -> None:
        return _rust.run('store.Store_save_device', globals(), locals())

    def update_device(self, device_id: str, **fields) -> dict:
        return _rust.run('store.Store_update_device', globals(), locals())

    def known_devices(self) -> list[dict]:
        return _rust.run('store.Store_known_devices', globals(), locals())

    def glagol_security(self, device_id: str) -> dict:
        """Сертификат локального glagol-сервера станции (стабильный, хранится на диске)."""
        return _rust.run('store.Store_glagol_security', globals(), locals())

    def sync_info(self, device_id: str, platform: str) -> dict:
        return _rust.run('store.Store_sync_info', globals(), locals())

    def _default_sync_info(self) -> dict:
        return _rust.run('store.Store__default_sync_info', globals(), locals())

    def device_list(self, device_id: str) -> dict:
        return _rust.run('store.Store_device_list', globals(), locals())

    def _device_entry(self, device_id: str, dev: dict) -> dict:
        return _rust.run('store.Store__device_entry', globals(), locals())

def _self_signed_localhost() -> dict:
    return _rust.run('store._self_signed_localhost', globals(), locals())
