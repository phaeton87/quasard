# CPython signatures, imports and data for rust/memory/src/memory_recall.rs.
"""Voice recall of explicit, shared records. No chat history or command execution."""
from __future__ import annotations
import hashlib  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import re
import time  # noqa: F401 - exported to Rust
from datetime import datetime, timedelta  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
from .assistant_time import MONTHS  # noqa: F401 - exported to Rust
from .intents import _day_words, _year_words  # noqa: F401 - exported to Rust
from .memory import KIND_LABELS, LEXICAL_MIN, lexical_score, normalize  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter

def _make__find_callback(_env):

    def callback(r):
        return _rust.run('memory_recall._find_callback', globals(), locals(), _env)
    return callback
TTL = 90
PAGE = 2
MAX_RESULTS = 12
_PERIOD = re.compile('\\b(?:на (?:этой|прошлой|предыдущей) неделе|в (?:этом|прошлом|предыдущем) месяце|за (?:эту|прошлую) неделю|за (?:этот|прошлый) месяц|сегодня|вчера|позавчера|недавно)\\b')
_QUERY = (('decision', '(?:что (?:мы (?:с тобой )?(?:решили|постановили)|я решил[а]?)|о чем мы (?:с тобой )?договорились)'), ('idea', '(?:давай )?(?:продолжим идею|вернемся к идее|вернемся идею|разовьем идею)'), ('bookmark', '(?:давай )?(?:вернемся к (?:разговору|теме)|продолжим (?:разговор|тему)|на чем мы остановились)'), ('recall', 'что я (?:тебе )?(?:говорил[а]?|рассказывал[а]?|упоминал[а]?|думал[а]?|записывал[а]?)'), ('recall', 'что мы (?:с тобой )?(?:обсуждали|записали|сохранили)|о чем мы говорили|что (?:ты )?помнишь|помнишь'))
_PLACE = re.compile('(?:где|куда) (?:(?:лежат|лежит|стоят|стоит|мой|моя|мои|мое|я (?:положил|убрал|спрятал|оставил)[а]?) (.+)|((?:ключи?|корм|паспорт|кошелек|очки|телефон|наушники|зарядка|документы|пульт|рюкзак|сумка|права|зонт|карта)(?: .+)?))')
_MOVIE = re.compile('(?:какой фильм|какие фильмы|что) (?:я (?:забраковал[а]?|вычеркнул[а]?|отклонил[а]?|не понравился)|мне не (?:понрави(?:лся|лись)|заш(?:ел|ли)))')
_SOURCE = re.compile('(?:откуда (?:ты )?(?:это )?(?:знаешь|взяла)|какой источник|назови источник|откуда эта запись)')
_WHEN = re.compile('когда (?:я (?:тебе )?(?:это )?(?:говорил[а]?|сказал[а]?|записал[а]?)|это было|мы это решили|ты это записала)')
_CHOICE = re.compile('(?:(?:расскажи )?подробнее (?:про |о )?|про |прочитай |открой )?(?:запись |номер )?(1|один|перв(?:ое|ом|ой|ая|ый|ую)|2|два|втор(?:ое|ом|ой|ая|ую))(?: запись)?')
_NEXT = {'что еще', 'что еще есть', 'следующее', 'следующая', 'следующая запись', 'покажи еще', 'еще записи'}
_CONTINUE = {'читай дальше', 'прочитай дальше', 'продолжи чтение'}
_DETAIL = {'подробнее', 'расскажи подробнее', 'прочитай полностью', 'подробнее об этом'}
_OTHER_TOPIC = re.compile('\\b(?:телевизор\\w*|музык\\w*|пылесос\\w*|робот\\w*|лот(?:ок|к\\w*)|погод\\w*|таймер\\w*|будильник\\w*|напоминани\\w*|поручени\\w*|задани\\w*|кино|фильм\\w*|сериал\\w*|заметк\\w*|спис\\w*|покупк\\w*|дела(?:ми)?|ним|ней|этим|тем)\\b')
_SOURCE_NAMES = {'voice': 'голосом', 'panel': 'в панели', 'note': 'в заметках', 'explicit': 'в памяти'}
_LABELS = dict(KIND_LABELS, note='заметка', todo='дело')

def _period(text, tz):
    """Calendar intervals use local midnights, including across year boundaries."""
    return _rust.run('memory_recall._period', globals(), locals())

def _request(t, focused):
    return _rust.run('memory_recall._request', globals(), locals())

def _ref(row):
    return _rust.run('memory_recall._ref', globals(), locals())

def _visible(assistant, device):
    yield from _rust_iter(_rust.run('memory_recall._visible', globals(), locals()))

def _meta(row, key):
    return _rust.run('memory_recall._meta', globals(), locals())

async def _find(assistant, device, kind, topic, period):
    return await _rust_wait(_rust.run('memory_recall._find', globals(), locals()))

def _focus(assistant, device, dialog):
    return _rust.run('memory_recall._focus', globals(), locals())

def _resolve(assistant, device, focus):
    return _rust.run('memory_recall._resolve', globals(), locals())

def _body(row):
    return _rust.run('memory_recall._body', globals(), locals())

def _source(assistant, row, full=False):
    return _rust.run('memory_recall._source', globals(), locals())

def _clip(text, size):
    return _rust.run('memory_recall._clip', globals(), locals())

def selected_context(assistant, device, dialog):
    """Only an unambiguous, still-visible selection may ground a conversation."""
    return _rust.run('memory_recall.selected_context', globals(), locals())

def resolve_reference(assistant, device, reference):
    """Resolve a single version again on each related spoken follow-up."""
    return _rust.run('memory_recall.resolve_reference', globals(), locals())

def _show(assistant, device, dialog, focus, rows, *, detail=False, offer=False, offset=0):
    return _rust.run('memory_recall._show', globals(), locals())

def _navigate(assistant, device, t, dialog, focus):
    return _rust.run('memory_recall._navigate', globals(), locals())

async def handle(assistant, device, t, ctx, dialog):
    """Read-only voice route; pass all device, editing and unrelated turns through."""
    return await _rust_wait(_rust.run('memory_recall.handle', globals(), locals()))
