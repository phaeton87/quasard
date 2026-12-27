# CPython signatures, imports and data for rust/bridge-compat/src/transport.rs.
"""Two Rust HTTP/1 listeners, one ASGI application, model set and scheduler."""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import logging  # noqa: F401 - exported to Rust
import signal  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait

async def serve(app, settings, cert, key, *, stop=None):
    return await _rust_wait(_rust.run('transport.serve', globals(), locals()))
