# CPython signatures, imports and data for rust/memory/src/auto_dialogue.rs.
"""Station-only automatic memory. No transcript mining, network calls or action routing."""
from __future__ import annotations
import json  # noqa: F401 - exported to Rust
import logging
import re
import sqlite3  # noqa: F401 - exported to Rust
import time
from dataclasses import dataclass, field
from datetime import datetime  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
from . import auto_extract, auto_relevance  # noqa: F401 - exported to Rust
from .assistant_time import MONTHS  # noqa: F401 - exported to Rust
from .intents import _day_words, _year_words  # noqa: F401 - exported to Rust
from .memory_edits import _number  # noqa: F401 - exported to Rust
from .phrases import normal  # noqa: F401 - exported to Rust
from .webtools import _search_plan  # noqa: F401 - exported to Rust
from functools import partial
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
log = logging.getLogger('auto_memory')
_TTL = 60
_PAGE = 3
_AUTO = '(?:авто ?память|автоматическую память|автоматическое запоминание|запоминание разговоров)'
_ON = re.compile(f'(?:включи|верни) {_AUTO}|(?:снова )?запоминай (?:важное|разговоры|важные моменты)(?: из разговоров)? автоматически')
_OFF = re.compile(f'(?:выключи|отключи) {_AUTO}|(?:больше )?не запоминай (?:ничего |разговоры |важное )?автоматически')
_STATUS = {'автопамять', 'авто память', 'автопамять включена', 'включена ли автопамять', 'ты запоминаешь разговоры', 'как работает автопамять'}
_SHOW = re.compile(f'(?:покажи|прочитай|открой) {_AUTO}|что (?:у тебя )?в (?:авто ?памяти|автоматической памяти)|что (?:ты )?(?:сама )?запомнила(?: сама| автоматически| из (?:наших )?разговоров| обо мне| про меня)?|что (?:ты )?(?:знаешь|помнишь) (?:обо мне|про меня)')
_TOPIC = re.compile('(?:а )?что (?:ты )?(?:сама )?(?:помнишь|запомнила|знаешь)(?: сама)? (?:про |о |об )(.+)')
_PREFERENCES = {'что я люблю', 'что мне нравится', 'что я предпочитаю', 'какие у меня предпочтения', 'мои предпочтения'}
_SOURCE = {'откуда ты это знаешь', 'откуда ты знаешь', 'откуда ты это взяла', 'почему ты так решила', 'когда я это говорил', 'когда я это говорила'}
_NEXT = {'что еще', 'дальше', 'читай дальше', 'покажи еще', 'следующие'}
_CLEAR = re.compile(f'(?:очисти|сотри|удали) (?:всю )?{_AUTO}|забудь все что (?:ты )?запомнила (?:сама|автоматически)')
_CONFIRM_CLEAR = {'подтверждаю очистку автопамяти', 'подтверждаю очистку авто памяти', 'подтверждаю очистку автоматической памяти'}
_CONFIRM_FORGET = {'подтверждаю удаление записи', 'подтверждаю удаление из автопамяти'}
_UNDO = {'не запоминай это', 'это не запоминай', 'не надо это запоминать', 'забудь это', 'удали это из автопамяти', 'забудь последнюю запись'}
_FORGET = re.compile('(?:забудь (?:про |о |об )|(?:удали|забудь) из авто ?памяти (?:про |о |об )?)(.+)')
_NUMBER = re.compile('(?:удали|забудь)(?: из авто ?памяти)? (.+)')
_UNSAFE = re.compile('[?«»"“”]|\\.{2}|…')
_HINT = 'Скажи «покажи автопамять».'
_STALE = 'Список устарел. Ничего не меняла. ' + _HINT
_QUESTIONS = {'какой твой любимый цвет': 'Мой любимый цвет', 'какой у тебя любимый цвет': 'Мой любимый цвет', 'какое твое любимое блюдо': 'Моё любимое блюдо', 'какое у тебя любимое блюдо': 'Моё любимое блюдо', 'какой твой любимый напиток': 'Мой любимый напиток', 'какой у тебя любимый напиток': 'Мой любимый напиток', 'какой твой любимый жанр кино': 'Мой любимый жанр кино', 'какой у тебя любимый жанр кино': 'Мой любимый жанр кино', 'какой твой любимый жанр музыки': 'Мой любимый жанр музыки', 'как ты пьешь кофе': 'Я пью кофе', 'как ты обычно пьешь кофе': 'Я обычно пью кофе', 'как ты пьешь чай': 'Я пью чай', 'чем ты увлекаешься': 'Я увлекаюсь'}

def personal_drink_question(assistant, device, text):
    return _rust.run('auto_dialogue.personal_drink_question', globals(), locals())

def observations(thread, text):
    """An answer may fill a known field. Never copy any model-generated value."""
    return _rust.run('auto_dialogue.observations', globals(), locals())

@dataclass
class AutomaticTurn:
    entries: list[dict]
    supplied: tuple[int, ...] = ()

    @classmethod
    def prepare(cls, assistant, device, original, text, entries):
        """Use only a real, unmodified voice input that made it to free conversation."""
        return _rust.run('auto_dialogue.AutomaticTurn_prepare', globals(), locals())

    def context(self, assistant, device, text):
        """Re-read on fallback, in case a fact was removed during generation."""
        return _rust.run('auto_dialogue.AutomaticTurn_context', globals(), locals())

@dataclass
class Focus:
    ids: tuple[int, ...]
    mode: str
    offset: int = 0
    revision: tuple[int, ...] = ()
    until: float = field(default_factory=partial(_rust.focus_deadline, time, _TTL))

def _ids(rows):
    return _rust.run('auto_dialogue._ids', globals(), locals())

def _source(row, tz):
    return _rust.run('auto_dialogue._source', globals(), locals())

def _topic(t):
    return _rust.run('auto_dialogue._topic', globals(), locals())

class AutomaticDialogue:
    """One short-lived selection on one connection, never a global pending command."""

    def __init__(self):
        return _rust.run('auto_dialogue.AutomaticDialogue___init__', globals(), locals())

    def finish(self, assistant, device, turn):
        return _rust.run('auto_dialogue.AutomaticDialogue_finish', globals(), locals())

    def _show(self, rows, revision, start=0):
        return _rust.run('auto_dialogue.AutomaticDialogue__show', globals(), locals())

    def correction(self, assistant, device, text):
        return _rust.run('auto_dialogue.AutomaticDialogue_correction', globals(), locals())

    def route(self, assistant, device, text):
        return _rust.run('auto_dialogue.AutomaticDialogue_route', globals(), locals())
