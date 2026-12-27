# CPython signatures, imports and data for rust/media/src/media_followup.rs.
"""Short episode replies use catalogue-confirmed, process-local dialogue state only."""
from dataclasses import dataclass, replace  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import re  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from . import media_choices  # noqa: F401 - exported to Rust
from .emby_commands import Command, DENY_RE, current_video, match, normal, spoken_numbers  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust
TTL = 120

@dataclass(frozen=True)
class MediaReference:
    series_id: str
    title: str
    profile_id: str
    dialog: str
    intent: str
    deny_play: bool
    updated: float

@dataclass(frozen=True)
class PendingSeries:
    command: Command
    dialog: str
    play: bool
    deny_play: bool
    updated: float

@dataclass(frozen=True)
class PendingSeason:
    command: Command
    options: dict[int, str]
    profile_id: str
    dialog: str
    updated: float

def selectors(text):
    return _rust.run('media_followup.selectors', globals(), locals())

class MediaDialogue:

    def __init__(self):
        return _rust.run('media_followup.MediaDialogue___init__', globals(), locals())

    def remember(self, device, dialog, series, command, deny=False):
        return _rust.run('media_followup.MediaDialogue_remember', globals(), locals())

    async def handle(self, assistant, device, text, dialog):
        return await _rust_wait(_rust.run('media_followup.MediaDialogue_handle', globals(), locals()))

    async def execute(self, assistant, device, dialog, command, deny):
        return await _rust_wait(_rust.run('media_followup.MediaDialogue_execute', globals(), locals()))
