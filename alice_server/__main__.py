# CPython signatures, imports and data for rust/bridge-compat/src/__main__.rs.
"""Запуск: python -m alice_server [--config config.toml]"""
from __future__ import annotations
import argparse  # noqa: F401 - exported to Rust
import asyncio  # noqa: F401 - exported to Rust
import logging  # noqa: F401 - exported to Rust
import logging.handlers  # noqa: F401 - exported to Rust
import os  # noqa: F401 - exported to Rust
import uvicorn  # noqa: F401 - exported to Rust
from .app import create_app  # noqa: F401 - exported to Rust
from .native import ENGINE  # noqa: F401 - exported to Rust
from .config import load_config  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

async def _serve(cfg) -> None:
    return await _rust_wait(_rust.run('__main__._serve', globals(), locals()))

def main() -> None:
    return _rust.run('__main__.main', globals(), locals())
if __name__ == '__main__':
    main()
