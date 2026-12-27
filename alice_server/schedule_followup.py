# CPython signatures, imports and data for rust/language/src/schedule_followup.rs.
"""Short replies about the last timer, alarm or reminder. No device actions."""
from __future__ import annotations
from dataclasses import dataclass
from datetime import datetime  # noqa: F401 - exported to Rust
import hashlib  # noqa: F401 - exported to Rust
import re
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
from .assistant_time import interval_from, interval_words, normal, say_due, say_duration, when  # noqa: F401 - exported to Rust
from .voice_repairs import corrected_interval  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
_READ = re.compile('(?:а )?сколько(?: еще| там| времени)?(?: еще)? осталось')
_WHEN = re.compile('(?:а )?(?:когда|во сколько) (?:он |она |оно )?(прозвенит|сработает|закончится|это|напомнишь|разбудишь)')
_ALARM_TIME = re.compile('(?:а )?на сколько (?:стоит|поставлен) будильник')
_SHIFT = re.compile('(?:(?:перенеси|сдвинь|передвинь|давай)(?: его| ее| это)? )?на (.+) (позже|попозже|позднее|раньше|пораньше)')
_ADJUST = re.compile('(еще|добавь(?: еще)?|плюс|прибавь|продли|увеличь|минус|убавь|сократи|уменьши)(?: на)? (.+)')
_CORRECT = re.compile('^(?:(?:ой|нет|тогда|лучше|поправка|вернее|точнее|давай|перенеси|сдвинь|я имел в виду|я имела в виду|исправь)(?: его| ее)? )+')
_UNIT = re.compile('\\b(час(?:а|ов)?|минут[уыа]?|секунд[уыа]?|мин|сек)\\b')
_DATE = re.compile('\\b(?:сегодня|завтра|послезавтра)\\b')
_MAX = 366 * 86400

def single_unit(source):
    """Only inherit a unit explicitly heard once in the preceding request."""
    return _rust.run('schedule_followup.single_unit', globals(), locals())

def _seconds(body, unit=''):
    return _rust.run('schedule_followup._seconds', globals(), locals())

@dataclass(frozen=True)
class Change:
    kind: str
    seconds: float = 0
    unit: str = ''

def _clock(body, due, now, zone):
    return _rust.run('schedule_followup._clock', globals(), locals())

def parse_change(raw, job, unit, now, zone):
    return _rust.run('schedule_followup.parse_change', globals(), locals())

def fingerprint(job):
    return _rust.run('schedule_followup.fingerprint', globals(), locals())

def remember(store, device, job_id, dialog, now, unit='', events=()):
    return _rust.run('schedule_followup.remember', globals(), locals())

def reply(store, device, raw, dialog, event, now, zone, ttl):
    return _rust.run('schedule_followup.reply', globals(), locals())
