# CPython signatures, imports and data for rust/language/src/voice_repairs.rs.
"""Resolve short Russian corrections within one utterance or an active offer only."""
import re
from .assistant_time import ambiguous_duration, duration, interval_from, interval_words, time_answer, when  # noqa: F401 - exported to Rust
from .emby_commands import spoken_numbers  # noqa: F401 - exported to Rust
from .phrases import normal  # noqa: F401 - exported to Rust
from .voice_intent import VoiceIntent
import kolonka_native as _rust

def local_transcript(text: str) -> str:
    """Narrow GigaAM confusions, before command parsing. Never edit a title or a longer sentence."""
    return _rust.run('voice_repairs.local_transcript', globals(), locals())

def media_reply(text: str, *, players: bool=False) -> str:
    """Resolve one explicit choice. Player controls list music first, title choices video first."""
    return _rust.run('voice_repairs.media_reply', globals(), locals())
_TIMER = re.compile('(?:(?:поставь|установи|запусти|заведи|создай|можно|можно мне) )?таймер (.+)')
_UNITS = 'секунд(?:у|ы)?|сек|минут(?:у|ы)?|мин|час(?:а|ов)?'
_UNIT = re.compile('\\b(' + _UNITS + ')$')
_BACKWARDS = re.compile('(' + _UNITS + ') на (.+)')
_REPAIR = re.compile(' (?:хотя нет|ой нет|ой|нет|точнее|вернее|лучше|или|либо)(?: давай)?(?: лучше)?(?: |$)')
_CANCEL = re.compile(' (?:не надо|не нужно|не ставь|(?:я )?передумала?|отбой|отмена)$')
_ONE = 'один|одну|одна|два|две|три|четыре|пять|шесть|семь|восемь|девять'
_NUMBER = re.compile('(?:[0-9]{1,6}|' + _ONE + '|десять|одиннадцать|двенадцать|тринадцать|четырнадцать|пятнадцать|шестнадцать|семнадцать|восемнадцать|девятнадцать|(?:двадцать|тридцать|сорок|пятьдесят|шестьдесят|семьдесят|восемьдесят|девяносто)(?: (?:' + _ONE + '))?)')

def corrected_interval(words: str, previous: str='') -> str | None:
    return _rust.run('voice_repairs.corrected_interval', globals(), locals())

def _only_interval(phrase: str) -> bool:
    return _rust.run('voice_repairs._only_interval', globals(), locals())

def _reminder_reply(intent: VoiceIntent, text: str) -> VoiceIntent:
    """Replace the time when the new value is explicit. Keep a single dictated subject."""
    return _rust.run('voice_repairs._reminder_reply', globals(), locals())

def timer_reply(intent: VoiceIntent, awaiting: bool) -> VoiceIntent | None:
    """A missing interval requests clarification. Never keep a retracted first value."""
    return _rust.run('voice_repairs.timer_reply', globals(), locals())
