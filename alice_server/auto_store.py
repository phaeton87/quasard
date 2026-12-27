# CPython signatures, imports and data for rust/memory/src/auto_store.rs.
"""Local observations, scoped to one station rather than the shared household."""
import time  # noqa: F401 - exported to Rust
from contextlib import contextmanager
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter
LIMIT = 100
_SETTING = 'auto_memory_enabled'
_KINDS = ('preference', 'fact', 'decision', 'idea')

def _station(device):
    return _rust.run('auto_store._station', globals(), locals())

def _batch(entries):
    return _rust.run('auto_store._batch', globals(), locals())

class AutoStore:
    """Use only the station key. Never project through AssistantStore.household()."""

    def __init__(self, store):
        return _rust.run('auto_store.AutoStore___init__', globals(), locals())

    def enabled(self, device) -> bool:
        return _rust.run('auto_store.AutoStore_enabled', globals(), locals())

    def set_enabled(self, device, value: bool):
        return _rust.run('auto_store.AutoStore_set_enabled', globals(), locals())

    def rows(self, device) -> list[dict]:
        return _rust.run('auto_store.AutoStore_rows', globals(), locals())

    @contextmanager
    def _write(self):
        yield from _rust_iter(_rust.run('auto_store.AutoStore__write', globals(), locals()))

    def save(self, device, entries: list[dict]) -> list[dict]:
        return _rust.run('auto_store.AutoStore_save', globals(), locals())

    def forget(self, device, rows: list[dict]) -> bool:
        return _rust.run('auto_store.AutoStore_forget', globals(), locals())

    def clear(self, device, rows: list[dict]) -> bool:
        return _rust.run('auto_store.AutoStore_clear', globals(), locals())

    def _delete(self, device, rows, *, everything):
        return _rust.run('auto_store.AutoStore__delete', globals(), locals())
