# CPython signatures, imports and data for rust/memory/src/task_status.rs.
"""Read-only progress reports for confirmed household tasks. No polling or dispatch."""
from __future__ import annotations
import json  # noqa: F401 - exported to Rust
import re
import time  # noqa: F401 - exported to Rust
from datetime import datetime, timedelta  # noqa: F401 - exported to Rust
from itertools import groupby  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
from .intents import _number, _plural  # noqa: F401 - exported to Rust
from .taskboard import description, spoken_due, spoken_room, stamp  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter

def _make__tasks_callback(_env):

    def callback(row):
        return _rust.run('task_status._tasks_callback', globals(), locals(), _env)
    return callback
_QUESTIONS = {'list': re.compile('что (?:у тебя |у нас )?(?:сейчас )?в работе|(?:какие|покажи|перечисли) (?:сейчас |есть |у нас )?(?:активные |общие )?(?:поручения|задания)(?: (?:в работе|активны|выполняются))?|(?:какой |покажи )?статус (?:общих |активных )?(?:поручений|заданий)|что (?:у нас )?с (?:заданиями|поручениями)|как продвигаются (?:поручения|задания)|что осталось из (?:поручений|заданий)'), 'guests': re.compile('что осталось (?:к приходу гостей|до прихода гостей|к гостям)'), 'day': re.compile('(?:(?:какие|покажи|перечисли) )?(?:у нас )?(?:поручения|задания) (?:на )?(сегодня|завтра)'), 'attention': re.compile('что (?:сейчас |из поручений )?требует внимания|какие (?:поручения|задания) требуют внимания'), 'why': re.compile('почему (?:поручение|задание) (?:остановилось|ждет|не выполняется|не началось|на паузе|зависло)|почему (?:остановилось|не выполняется|не началось|зависло) (?:поручение|задание)'), 'count': re.compile('сколько (?:еще )?(?:шагов осталось|осталось шагов)(?: в (?:поручении|задании))?'), 'vacuum': re.compile('что (?:сейчас делает|делает сейчас|делает) (?:робот[- ])?пылесос(?: сейчас)?')}
_ERROR = {'failed', 'unknown'}
_DONE = {'done', 'cancelled'}
_ROBOT = {'vacuum', 'vacuum_dock'}

def _query(text):
    return _rust.run('task_status._query', globals(), locals())

def _tasks(store, home):
    yield from _rust_iter(_rust.run('task_status._tasks', globals(), locals()))

def _name(step, spoken=False):
    return _rust.run('task_status._name', globals(), locals())

def _state(step):
    return _rust.run('task_status._state', globals(), locals())

def _remaining(n, spoken):
    return _rust.run('task_status._remaining', globals(), locals())

def _summary(steps, pending, query, tz, spoken):
    return _rust.run('task_status._summary', globals(), locals())

def _active_robot(step):
    return _rust.run('task_status._active_robot', globals(), locals())

def report(assistant, device, text, *, spoken=False) -> str | None:
    """Answer from the scheduler's stored evidence, or defer to the ordinary router."""
    return _rust.run('task_status.report', globals(), locals())
