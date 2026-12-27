# CPython signatures, imports and data for rust/memory/src/memory_edits.rs.
"""Explicit memory writes. Selection is limited to records shown in this conversation."""
import hashlib  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import re
import time  # noqa: F401 - exported to Rust
from .assistant_time import normal  # noqa: F401 - exported to Rust
from .emby_commands import spoken_numbers  # noqa: F401 - exported to Rust
from .memory import KIND_LABELS, VAGUE_OBJECTS, _CORRECTION_DECLINE_RE, normalize  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
CHOICE_TTL = 60
_MEMORY_PENDING = {'memory_fresh', 'memory_fix', 'memory_forget', 'memory_clear'}
_SHOW = {'покажи память', 'покажи мою память', 'моя память', 'что ты помнишь обо мне', 'что ты помнишь про меня', 'что ты обо мне знаешь', 'что ты знаешь обо мне', 'что ты знаешь про меня', 'что ты обо мне помнишь'}
_CLEAR = {'очисти память', 'очисти всю память', 'удали всю память', 'очисти всю память обо мне', 'удали всю память обо мне', 'забудь все', 'забудь все обо мне'}
_CONFIRM = {'подтверждаю очистку памяти', 'подтверждаю удаление всей памяти'}
_FRESH = re.compile('(?:нет|наоборот|лучше|точнее|извини|вернее)\\b(?:[, ]+(.+))?')
_CORRECT = re.compile('(?:исправь|обнови|замени)(?: (?:память|запись|факт)| *:| в памяти)[: ,]*(.+?) (?:на|теперь) (.+)')
_FORGET = re.compile('(забудь|удали из памяти)(?:[, ]+(?:(?:то,? )?что я говорил[а]? |наш разговор |что )?(?:(?:про|о|об) )?(.+))?')
_PUT = re.compile('(?:я )?(?:оставил|положил|убрал|спрятал|поставил|занес)[а]? (.+)')
_WHERE = '(?:в|во|на|под|за|у|около|возле|рядом с|над|между) .+'
_LOCATION = re.compile('(.+?)(?: (?:лежит|лежат|стоит|стоят|хранится|хранятся|находится|находятся|теперь|—))? (' + _WHERE + ')')
_EXPLICIT = re.compile('(?:запомни(?: факт)?|запиши в память|сохрани в памяти)(?:[,:\\s]+что)?[,:\\s]+(.+)')
_DECISION = re.compile('(?:мы )?(?:решили|договорились)(?:[,:\\s]+что)?[,:\\s]+(.+)')
_IDEA = re.compile('(?:(?:моя )?идея|идею|добавь идею|сохрани в память идею)[:, ]+(.+)')
_MOVIE_BAD = re.compile('(?:я )?(?:забраковал|вычеркнул|отменил)а? фильм (.+)|фильм (.+?) не (?:понравился|зашел)')
_MOVIE_GOOD = re.compile('(?:мне )?понравился фильм (.+)')
_NEGATIVE = re.compile('(?:больше )?не (?:предлагай|упоминай|советуй|рекомендуй) (.+)')
_CANCEL = {'нет', 'не надо', 'отмена', 'не нужно', 'не удаляй', 'не исправляй', 'отбой'}
_ORDINAL = ('перв', 'втор', 'трет', 'четверт', 'пят', 'шест', 'седьм', 'восьм', 'девят', 'десят', 'одиннадцат', 'двенадцат')
_MULTI = re.compile('\\b(?:или|либо|если|потом|затем|кроме|не надо|не нужно|возможно|наверное|может быть|а также)\\b|\\b(?:удали|очисти|включи|выключи|напомни|забудь|поставь|убери|добавь|запиши|запомни|запусти)\\b')

def _number(text):
    return _rust.run('memory_edits._number', globals(), locals())

def _number_word(text):
    return _rust.run('memory_edits._number_word', globals(), locals())

def _stamp(rows):
    return _rust.run('memory_edits._stamp', globals(), locals())

def _snapshot(rows):
    return _rust.run('memory_edits._snapshot', globals(), locals())

def bind_rows(store, device, dialog, rows, **extras):
    """Bind only the displayed, ordered subset. Other recall metadata remains top-level."""
    return _rust.run('memory_edits.bind_rows', globals(), locals())

def _fresh(ctx, dialog):
    return _rust.run('memory_edits._fresh', globals(), locals())

def _listed(store, device, snapshot):
    return _rust.run('memory_edits._listed', globals(), locals())

def _followup(t, ctx):
    return _rust.run('memory_edits._followup', globals(), locals())

def is_memory_write(text, ctx=None):
    """Recognize the complete memory turn before general voice normalization."""
    return _rust.run('memory_edits.is_memory_write', globals(), locals())

def release_unrelated(store, device, text, dialog, ctx=None):
    """Disarm a pending answer before an unrelated utterance leaves the voice router."""
    return _rust.run('memory_edits.release_unrelated', globals(), locals())

def _location(row):
    """Split the stored subject from its destination, including pre-upgrade records."""
    return _rust.run('memory_edits._location', globals(), locals())

def _entry(kind, body, meta=None, title=None):
    return _rust.run('memory_edits._entry', globals(), locals())

def _parse(t):
    return _rust.run('memory_edits._parse', globals(), locals())

def _replace(row, new, *, fresh=False):
    """A location fragment replaces only the destination, never the whole subject."""
    return _rust.run('memory_edits._replace', globals(), locals())

def _same(row, entry):
    return _rust.run('memory_edits._same', globals(), locals())

def _source(device, dialog):
    return _rust.run('memory_edits._source', globals(), locals())

def _remember(assistant, device, dialog, row_id):
    return _rust.run('memory_edits._remember', globals(), locals())

def _save(assistant, device, dialog, entry):
    return _rust.run('memory_edits._save', globals(), locals())

def _rewrite(assistant, device, dialog, row, new, *, fresh=False):
    return _rust.run('memory_edits._rewrite', globals(), locals())

def _apply(assistant, device, dialog, row, new):
    return _rust.run('memory_edits._apply', globals(), locals())

def _safe_dialog(device, dialog):
    return _rust.run('memory_edits._safe_dialog', globals(), locals())

def _target(assistant, device, dialog, ctx, query, new):
    return _rust.run('memory_edits._target', globals(), locals())

def handle(assistant, device, t, ctx, dialog, raw=None):
    return _rust.run('memory_edits.handle', globals(), locals())
