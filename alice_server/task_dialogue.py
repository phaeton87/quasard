# CPython signatures, imports and data for rust/memory/src/task_dialogue.rs.
"""Explicit draft turns. The panel never executes a task on a natural-language reply."""
from dataclasses import dataclass
import hashlib  # noqa: F401 - exported to Rust
import re
import time  # noqa: F401 - exported to Rust
from fastapi import HTTPException  # noqa: F401 - exported to Rust
from .assistant_time import normal  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust
_START = re.compile('^(?:(?:составь|создай|подготовь|собери|запланируй|сделай) (?:мне )?(?:новое |новый )?(?:поручение|задание|черновик (?:поручения|задания))\\b|(?:поручение|задание|черновик):)[\\s:,.—-]*(.*)$')
_REVIEW = {'покажи черновик', 'покажи черновик поручения', 'что в черновике', 'повтори черновик', 'прочитай черновик'}
_UNDO = {'отмени правку', 'отмени последнюю правку', 'верни как было', 'отмени изменение', 'отмени последнее изменение'}
_CONFIRM = {'подтверди поручение', 'подтверди задание'}
_DELETE = {'удали черновик', 'отмени черновик', 'удали черновик поручения'}

def requested(text, *, panel=False):
    """Only explicit proposals and recognized scenarios get a draft."""
    return _rust.run('task_dialogue.requested', globals(), locals())

def operation(text):
    return _rust.run('task_dialogue.operation', globals(), locals())

def continues_draft(text):
    return _rust.run('task_dialogue.continues_draft', globals(), locals())

async def change(board, owner, draft_id, rev, op, text):
    return await _rust_wait(_rust.run('task_dialogue.change', globals(), locals()))

@dataclass(frozen=True)
class Focus:
    id: int
    rev: str
    expires: float

class PanelDrafts:
    """Keep only short-lived pointers to the last draft shown in each session and topic."""

    def __init__(self):
        return _rust.run('task_dialogue.PanelDrafts___init__', globals(), locals())

    def forget(self, owner, session=None, topic=None):
        return _rust.run('task_dialogue.PanelDrafts_forget', globals(), locals())

    def show(self, owner, session, topic, card):
        return _rust.run('task_dialogue.PanelDrafts_show', globals(), locals())

    async def handle(self, board, owner, session, topic, text, *, batch=False):
        return await _rust_wait(_rust.run('task_dialogue.PanelDrafts_handle', globals(), locals()))
