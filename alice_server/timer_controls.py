# CPython signatures, imports and data for rust/language/src/timer_controls.rs.
"""Resolve one timer command against a snapshot. Never replay a user's sentence as a new command."""
from dataclasses import dataclass
from datetime import datetime  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
import hashlib  # noqa: F401 - exported to Rust
import re
from . import schedule_followup  # noqa: F401 - exported to Rust
from .assistant_time import interval_from, normal, say_due, say_duration  # noqa: F401 - exported to Rust
from .intents import _number, _plural  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
_TIMER = re.compile('\\bтаймер(?:а|у|е|ом|ы|ов|ам|ами|ах)?\\b')
_LIST = re.compile('(?:(?:покажи|какие|перечисли|назови|прочитай|мои|список)(?: у меня| активные| все| сейчас)? таймер(?:ы|ов)(?: у меня| сейчас)?|сколько(?: еще| времени)? осталось на таймерах)')
_NEXT = re.compile('(?:какой таймер (?:сработает|прозвенит|закончится) (?:первым|раньше(?: всех)?)|сколько(?: еще| времени)? осталось до (?:ближайшего|следующего) таймера|(?:(?:когда|во сколько|через сколько)(?: сработает| прозвенит| закончится)? |какой |назови )?(?:ближайший|следующий) таймер)')
_STATUS = re.compile('(?:что|как) (?:сейчас |там )?(?:с|со) (?:моим |нашим )?таймер(?:ом|ами)|как (?:там )?(?:мой|наш) таймер(?:ы)?|статус таймер(?:а|ов)|(?:мои |наши )?таймер(?:ы)? (?:еще |сейчас )?(?:идет|идут|работает|работают|активен|активны)')
_PAUSED = re.compile('(?:(?:покажи|какие|назови|перечисли)(?: у меня)? )?таймеры(?: сейчас)? на паузе|покажи приостановленные таймеры')
_RUNNING = re.compile('какие таймеры(?: сейчас)? (?:идут|работают|запущены|активны)|(?:покажи|перечисли|какие) (?:работающие|активные|запущенные) таймеры')
_RUNNING_GROUP = 'все (?:(?:работающие|активные|запущенные) )?таймеры'
_PAUSE_ALL = re.compile('(?:приостанови|поставь на паузу) ' + _RUNNING_GROUP + '|(?:поставь )?' + _RUNNING_GROUP + ' на паузу')
_RESUME_ALL = re.compile('(?:продолжи|продолжай|возобнови|сними с паузы) все таймеры|сними все таймеры с паузы|(?:продолжи|продолжай|возобнови|запусти) все (?:приостановленные таймеры|таймеры на паузе)')
_GROUPS = (('active', '(?:все (?:работающие|активные|запущенные) таймеры|каждый (?:работающий|активный|запущенный) таймер)', '(?:всем (?:работающим|активным|запущенным) таймерам|каждому (?:работающему|активному|запущенному) таймеру)', 'всех (?:работающих|активных|запущенных) таймер{}'), ('paused', '(?:все приостановленные таймеры|каждый приостановленный таймер)', '(?:всем приостановленным таймерам|каждому приостановленному таймеру)', 'всех приостановленных таймер{}'), ('paused', '(?:все таймеры|каждый таймер) на паузе', '(?:всем таймерам|каждому таймеру) на паузе', 'всех таймер{} на паузе'), ('', '(?:все таймеры|каждый таймер)', '(?:всем таймерам|каждому таймеру)', 'всех таймер{}'))
_FILTERS = ('next', 'last', 'running', 'paused')
_ALARM = re.compile('(?:(?:когда|во сколько|на сколько|через сколько|на когда)(?: у меня)?(?: сработает| зазвонит| прозвенит| стоит| установлен| заведен| поставлен)?(?: мой| ближайший| следующий)? будильник|какой(?: у меня| сейчас)?(?: ближайший| следующий)? будильник(?: у меня)?(?: стоит| установлен| заведен| поставлен| сработает| прозвенит)?|сколько(?: еще| времени)? осталось до(?: ближайшего| следующего)? будильника|(?:(?:назови|покажи) )?(?:ближайший|следующий) будильник)')
_REMINDER = re.compile('(?:(?:когда|какое|во сколько|через сколько)(?: у меня)? |назови |покажи )?(?:ближайшее|следующее) напоминание|сколько(?: еще| времени)? осталось до (?:ближайшего|следующего) напоминания')
_COUNT = re.compile('сколько(?: сейчас| у меня| активных| всего){0,3} таймеров(?: осталось| работает| запущено)?')
_READ = re.compile('(?:сколько(?: еще| там| времени){0,2} осталось|осталось сколько(?: времени)?|что осталось)(?: (?:до конца|у|по|на|для))?(?: (.+))?')
_DUE = re.compile('(?:(?:когда|во сколько) (?:закончится|сработает|прозвенит|истечет)|(?:на|в) какое время (?:поставлен|установлен|заведен)) (.+)')
_CANCEL = re.compile('(?:отмени|удали|выключи|останови) (.+)')
_PAUSE = re.compile('(?:(?:приостанови|пауза|поставь на паузу) (.+)|поставь (.+) на паузу|(таймер(?: .+)?) на паузу)')
_RESUME = re.compile('(?:продолжи|возобнови|сними с паузы) (.+)|сними (.+) с паузы')
_CHANGE = re.compile('(добавь|прибавь|продли|увеличь|сократи|уменьши|убавь|убери) (.+)')
_UNCERTAIN = re.compile('[?«»"“”„…]|\\.{2,}|\\b(?:либо|или|если|не|нет|передумала?|отбой|стоп|кроме|хотя)\\b', re.I)
_REFUSE = 'Таймеры не меняла. Назови действие и один таймер.'
_CHANGED = 'Список таймеров изменился. Повтори команду целиком.'
_ORDINALS = ('перв', 'втор', 'трет', 'четверт', 'пят', 'шест', 'седьм', 'восьм', 'девят', 'десят')
_NUMBERS = {stem + suffix: i for i, stem in enumerate(_ORDINALS, 1) for suffix in (('ий', 'ьем', 'ьему', 'ьего') if i == 3 else ('ый', 'ой', 'ом', 'ому', 'ого'))}
_NUMBERS.update({_number(i): i for i in range(1, 11)})

@dataclass(frozen=True)
class Request:
    action: str
    target: str = ''
    delta: float = 0
    label: str = ''
_RENAME = re.compile('переименуй (таймер .+?|[^ ]+ таймер) (?:в|на) (.+)|назови ([^ ]+ таймер|таймер номер [^ ]+) (.+)')
_RESERVED = re.compile('\\b(?:таймер\\w*|номер|вариант|все\\w*|стоп|отмена|пауз[аыуе]|назад|дальше|еще|да|нет|только|который|новое|название|на|в|под|для|до|или|и|а|но|тогда|потом|скажи|покажи|включи|выключи|удали|отмени|продли|поставь|переименуй|назови|добавь|останови|напомни|продолжи|приостанови|возобнови|запусти|сними|лучше|пожалуйста)\\b')

def valid_label(label):
    return _rust.run('timer_controls.valid_label', globals(), locals())

def _name_options(label):
    return _rust.run('timer_controls._name_options', globals(), locals())

def _ask_name(store, device, dialog, now, jobs, target, options):
    return _rust.run('timer_controls._ask_name', globals(), locals())

def _seconds(body):
    return _rust.run('timer_controls._seconds', globals(), locals())

def _group_shift(verb, body):
    return _rust.run('timer_controls._group_shift', globals(), locals())

def correct_dative(text):
    """Only recover «таймерам» when both quantifiers and a complete interval agree."""
    return _rust.run('timer_controls.correct_dative', globals(), locals())

def _change(verb, body):
    return _rust.run('timer_controls._change', globals(), locals())

def _parse(t, offered):
    return _rust.run('timer_controls._parse', globals(), locals())

def _target(text):
    return _rust.run('timer_controls._target', globals(), locals())

def _ordinal(target):
    return _rust.run('timer_controls._ordinal', globals(), locals())

def _matches(jobs, target):
    return _rust.run('timer_controls._matches', globals(), locals())

def _name_stems(word):
    return _rust.run('timer_controls._name_stems', globals(), locals())

def _for_name(jobs, target):
    """Match «для чая» only in a question. Exact names take priority."""
    return _rust.run('timer_controls._for_name', globals(), locals())

def _remaining(job, now):
    return _rust.run('timer_controls._remaining', globals(), locals())

def _name(job):
    return _rust.run('timer_controls._name', globals(), locals())

def _description(job, now):
    return _rust.run('timer_controls._description', globals(), locals())

def _select(jobs, action, now):
    return _rust.run('timer_controls._select', globals(), locals())

def _filtered(jobs, action, now, tz, clock):
    return _rust.run('timer_controls._filtered', globals(), locals())

def _next_event(store, device, kind, now, tz, relative):
    return _rust.run('timer_controls._next_event', globals(), locals())

def _signature(jobs):
    return _rust.run('timer_controls._signature', globals(), locals())

def _affected(jobs, req, now):
    return _rust.run('timer_controls._affected', globals(), locals())

def _except_prompt(store, device, jobs, text, t, dialog, now):
    return _rust.run('timer_controls._except_prompt', globals(), locals())

def receipt(device, dialog, event, text):
    return _rust.run('timer_controls.receipt', globals(), locals())

def respond(assistant, device, text, t, dialog, prior, now, ttl):
    return _rust.run('timer_controls.respond', globals(), locals())
