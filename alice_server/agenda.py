# CPython signatures, imports and data for rust/memory/src/agenda.rs.
"""Просмотр расписания в часовом поясе станции без изменения очереди."""
from __future__ import annotations
import json  # noqa: F401 - exported to Rust
import re
from dataclasses import dataclass
from datetime import datetime, timedelta  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
from .assistant_store import next_due  # noqa: F401 - exported to Rust
from .assistant_time import MONTHS  # noqa: F401 - exported to Rust
from .intents import _day_words, _number, _plural  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
_WEEK = 'понедельник вторник среду четверг пятницу субботу воскресенье'.split()
_DAYS = 'понедельник вторник среда четверг пятница суббота воскресенье'.split()
_NEAR = ('сегодня', 'завтра', 'послезавтра')
_PERIOD = re.compile('\\b(?:сегодня|завтра|послезавтра|' + '|'.join(_WEEK) + '|выходны[ех]|(?:ближайшие )?(?:семь|7) дней|(?:эту |этой |следующую |следующей )?недел[юе])\\b')
_REQUEST = re.compile('(?:какие|какое|какая|что|покажи|прочитай|расскажи|назови|скажи|планы|расписание|дела|события|напоминания|есть|ли)(?: (?:у|меня|тебя|мне|там|за|есть|еще|ли|планы|план|планов|планам|планах|планами|запланировано|напоминания|напоминаний|напоминаниям|напоминаниях|напоминаниями|дело|дела|делам|делах|делами|события|событие|событиям|событиях|событиями|событий|расписание|расписании|расписанию|расписания|программа|настроено|на|во?|вообще|по|плану|календарь|календаре|календарю|календаря|список|мое|мои|наши|нас|про|о|об|обо))*')

@dataclass(frozen=True)
class Period:
    offset: int
    days: int
    label: str
TOMORROW = Period(1, 1, 'завтра')
WEEK = Period(0, 7, 'ближайшие семь дней')
_NO_PERIOD = re.compile('(?:(?:расскажи|скажи|покажи|назови) )?(?:что|какие|какое)(?: у меня| у тебя| у нас)?(?: (?:за )?события?)?(?: (?:в|по) (?:расписании|расписанию|планам|планах|плану|календаре|календарю))|(?:(?:расскажи|скажи|покажи) )?что запланировано(?: у меня| у тебя)?|(?:покажи|открой|прочитай|расскажи) (?:мой |моё |мое )?(?:календарь|расписание)')

def request(text: str, now: datetime, *, followup=False) -> Period | None:
    return _rust.run('agenda.request', globals(), locals())

def project(jobs, plans, now: datetime, period: Period, tz: str) -> list[dict]:
    return _rust.run('agenda.project', globals(), locals())

def _clock(stamp):
    return _rust.run('agenda._clock', globals(), locals())

def spoken(days, limit):
    return _rust.run('agenda.spoken', globals(), locals())
