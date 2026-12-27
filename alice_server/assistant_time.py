# CPython signatures, imports and data for rust/language/src/assistant_time.rs.
"""Русские интервалы и местное календарное время без участия языковой модели."""
from __future__ import annotations
import re
from datetime import datetime, timedelta  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
from .native import core
from .emby_commands import spoken_numbers  # noqa: F401 - exported to Rust
from .intents import _number, _plural, _day_words  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make__clock_words_past(_env):

    def past(m):
        return _rust.run('assistant_time._clock_words_past', globals(), locals(), _env)
    return past

def _make__clock_words_before(_env):

    def before(m):
        return _rust.run('assistant_time._clock_words_before', globals(), locals(), _env)
    return before

def _make__clock_words_callback(_env):

    def callback(m):
        return _rust.run('assistant_time._clock_words_callback', globals(), locals(), _env)
    return callback

def _make__clock_words_callback_2(_env):

    def callback_2(m):
        return _rust.run('assistant_time._clock_words_callback_2', globals(), locals(), _env)
    return callback_2

def _make_interval_words_invert(_env):

    def invert(m):
        return _rust.run('assistant_time.interval_words_invert', globals(), locals(), _env)
    return invert

def _make_duration_callback_3(_env):

    def callback_3(m):
        return _rust.run('assistant_time.duration_callback_3', globals(), locals(), _env)
    return callback_3

def _make_when_callback_4(_env):

    def callback_4(m):
        return _rust.run('assistant_time.when_callback_4', globals(), locals(), _env)
    return callback_4
UNITS = '(?:дн(?:ей|я|и)?|день|час\\w*|минут\\w*|мин|секунд\\w*|сек)'
DURATION = re.compile('(?P<n>\\d+(?:[.,]\\d+)?)\\s*(?P<u>' + UNITS + ')\\b')
_HOUR_WORDS = {_number(i): i for i in range(24)}
_MINUTE_WORDS = {_number(i): i for i in range(10, 60)}
_ZERO_MINUTES = {_number(i): i for i in range(10)}
_CLOCK_SPOKEN = re.compile('\\b(в|на) (' + '|'.join((re.escape(w) for w in sorted(_HOUR_WORDS, key=len, reverse=True))) + ') (' + '|'.join((re.escape(w) for w in sorted(_MINUTE_WORDS, key=len, reverse=True))) + ')\\b')
_CLOCK_ZERO = re.compile('\\b(в|на) (' + '|'.join((re.escape(w) for w in sorted(_HOUR_WORDS, key=len, reverse=True))) + ') ноль (' + '|'.join(_ZERO_MINUTES) + ')\\b')
MONTHS = 'января февраля марта апреля мая июня июля августа сентября октября ноября декабря'.split()
WEEKDAYS = ('понедельник(?:ам)?', 'вторник(?:ам)?', 'сред[ау]|средам', 'четверг(?:ам)?', 'пятниц[ау]|пятницам', 'суббот[ау]|субботам', 'воскресенье|воскресеньям')
_calendar = core.Calendar(MONTHS, WEEKDAYS) if core else None

def normal(text):
    return _rust.run('assistant_time.normal', globals(), locals())
_HALF_PAST = {word: hour or 12 for hour, word in enumerate('первого второго третьего четвертого пятого шестого седьмого восьмого девятого десятого одиннадцатого двенадцатого'.split())}
_TO_HOUR = {word: i for i, word in enumerate('нуля одной двух трех четырех пяти шести семи восьми девяти десяти одиннадцати двенадцати тринадцати четырнадцати пятнадцати шестнадцати семнадцати восемнадцати девятнадцати двадцати'.split())}
_TO_HOUR['четверти'] = 15
_HOURS = {k: v for k, v in _HOUR_WORDS.items() if 1 <= v <= 12}
_HOURS['час'] = 1
_PAST = {**{_number(i, True): i for i in range(1, 31)}, 'одну': 1}
_PAST_CLOCK = re.compile('\\b(?:(?:в|на|к) )?(?:(?:половин[еу]|пол ?|четверть) ?|(' + '|'.join(_PAST) + '|[1-9]|[12]\\d|30) минут[уы]? )(' + '|'.join(_HALF_PAST) + ')\\b')
_BEFORE_CLOCK = re.compile('\\b(?:(?:в|на|к) )?без (' + '|'.join(_TO_HOUR) + '|[1-9]|[12]\\d|30)(?: минут[ы]?)? (' + '|'.join(_HOURS) + '|1[0-2]|[1-9])\\b')
_DAY_PART = {'утром': 'утра', 'вечером': 'вечера', 'днем': 'дня', 'ночью': 'ночи'}
_LEADING_PART = re.compile('\\b(' + '|'.join(_DAY_PART) + ') (?:в|на|к) (\\d{1,2}(?::\\d\\d)?)\\b')

def _clock_words(n):
    """Recognize the reference hour before looking for a duration or adding number words."""
    return _rust.run('assistant_time._clock_words', globals(), locals())
_SMALL = '(?:одну|одна|один|две|два|три|четыре|пять|шесть|семь|восемь|девять|[1-9])'
_RANGE = re.compile('\\b' + _SMALL + '(?: +| *[-–] *)' + _SMALL + ' ' + UNITS + '\\b')
_INVERTED = re.compile('\\b(минут|секунд|часа|часов) (через|на) (\\d+|двадцать|тридцать|сорок|пятьдесят|шестьдесят|' + '|'.join(_HOUR_WORDS) + '|две)(?: (' + _SMALL + '))?\\b')

def ambiguous_duration(text):
    return _rust.run('assistant_time.ambiguous_duration', globals(), locals())

def interval_words(text):
    """Keep the original subject and punctuation around a spoken interval."""
    return _rust.run('assistant_time.interval_words', globals(), locals())

def time_answer(text):
    """Conversational lead-ins only on an expected time or a complete new timer."""
    return _rust.run('assistant_time.time_answer', globals(), locals())

def _duration_words(text):
    return _rust.run('assistant_time._duration_words', globals(), locals())

def duration(text):
    return _rust.run('assistant_time.duration', globals(), locals())

def interval_from(text):
    """Только непрерывный интервал после «через/на», не числа из названия задания."""
    return _rust.run('assistant_time.interval_from', globals(), locals())

def when(text, now=None, tz='Europe/Moscow'):
    """Возвращает due, recurrence, текст без времени. None требует уточнения."""
    return _rust.run('assistant_time.when', globals(), locals())

def say_duration(seconds, *, accusative=False):
    return _rust.run('assistant_time.say_duration', globals(), locals())

def say_due(due, tz='Europe/Moscow'):
    return _rust.run('assistant_time.say_due', globals(), locals())
