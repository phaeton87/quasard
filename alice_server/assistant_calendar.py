# CPython signatures, imports and data for rust/dialogue/src/assistant_calendar.rs.
"""Чтение личного календаря по явно добавленной пользователем ICS-ссылке."""
from __future__ import annotations
from datetime import datetime, timedelta  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
from .agenda import _clock  # noqa: F401 - exported to Rust
from .assistant_time import MONTHS  # noqa: F401 - exported to Rust
from .intents import _day_words  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

async def today_events(url, tz, now=None, offset_days=0, *, span_days=1, label=None, spoken=False):
    return await _rust_wait(_rust.run('assistant_calendar.today_events', globals(), locals()))
