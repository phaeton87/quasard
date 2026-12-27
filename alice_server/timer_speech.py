# CPython signatures, imports and data for rust/language/src/timer_speech.rs.
"""Conservative, local-only second opinion for short timer commands."""
import asyncio  # noqa: F401 - exported to Rust
import logging
import re
from .assistant_time import normal  # noqa: F401 - exported to Rust
from .asr import ASR_RATE, _is_russian  # noqa: F401 - exported to Rust
from .timer_controls import _ordinal, _UNCERTAIN, correct_dative, valid_label  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust
log = logging.getLogger('asr')
_EXISTING = re.compile('((?:приостанови|поставь на паузу) таймер |(?:добавь|прибавь) (?:еще )?(?:[а-я0-9]+ )?(?:минуту|минуты|минут|секунд|час) к таймеру )([а-яa-z]{3,24})')
_NEW = re.compile('(назови ([а-я0-9]+) таймер )([а-я]{4,24}а)')
_NEGATIVE = re.compile('нет меня ((?:все таймеры|таймер)(?: [а-яa-z0-9-]+){0,3})')

def _second_opinion(decode, pcm, phrase, names):
    return _rust.run('timer_speech._second_opinion', globals(), locals())

async def refine(recognizer, pcm, text, store, device):
    return await _rust_wait(_rust.run('timer_speech.refine', globals(), locals()))
