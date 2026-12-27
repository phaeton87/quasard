# CPython signatures, imports and data for rust/bridge-compat/src/qwen_warmup.rs.
"""Cross-bridge warmup reuse only for a live, unchanged local Strata generation."""
import contextlib  # noqa: F401 - exported to Rust
import hashlib  # noqa: F401 - exported to Rust
import http.client  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import os  # noqa: F401 - exported to Rust
from pathlib import Path
import tempfile  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
STAMP = Path('/run/kolonka-bridge/qwen.sha256')
LOCAL = 'http://127.0.0.1:19137/v1'

def identity(pids):
    """Include the Linux start tick, since process IDs can be reused."""
    return _rust.run('qwen_warmup.identity', globals(), locals())

def _metrics():
    return _rust.run('qwen_warmup._metrics', globals(), locals())

def snapshot(model):
    """Numeric counters only. An in-flight request, unknown slot or error invalidates reuse."""
    return _rust.run('qwen_warmup.snapshot', globals(), locals())

def _digest(key, snapshot):
    return _rust.run('qwen_warmup._digest', globals(), locals())

def _resident(state, count):
    return _rust.run('qwen_warmup._resident', globals(), locals())

def matches(key, state, count):
    return _rust.run('qwen_warmup.matches', globals(), locals())

def discard():
    return _rust.run('qwen_warmup.discard', globals(), locals())

def save(key, before, after, count):
    """Only after BOTH prompts succeeded, on the same engine without interleaved traffic."""
    return _rust.run('qwen_warmup.save', globals(), locals())
