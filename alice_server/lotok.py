# CPython signatures, imports and data for rust/media/src/lotok.rs.
"""Очистка лотка через его штатный API и отдельную сервисную учётную запись."""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import os  # noqa: F401 - exported to Rust
import re  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from pathlib import Path  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
from .native import core  # noqa: F401 - exported to Rust
from .phrases import strip_wake_word  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def match(text: str) -> bool:
    return _rust.run('lotok.match', globals(), locals())

class Lotok:

    def __init__(self) -> None:
        return _rust.run('lotok.Lotok___init__', globals(), locals())

    async def _request(self, method: str, path: str, body=None) -> dict:
        return await _rust_wait(_rust.run('lotok.Lotok__request', globals(), locals()))

    async def clean(self) -> str:
        return await _rust_wait(_rust.run('lotok.Lotok_clean', globals(), locals()))
