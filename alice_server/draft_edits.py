# CPython signatures, imports and data for rust/memory/src/draft_edits.rs.
"""Single-turn, side-effect-free edits of a taskboard preview, before confirmation."""
import re
import time  # noqa: F401 - exported to Rust
from copy import deepcopy  # noqa: F401 - exported to Rust
from datetime import datetime  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
from fastapi import HTTPException  # noqa: F401 - exported to Rust
from .assistant_time import MONTHS, normal  # noqa: F401 - exported to Rust
from .vacuum import ROOM_ALIASES
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
_ROOMS = {**ROOM_ALIASES, 'коридора': 'коридор', 'коридору': 'коридор', 'коридором': 'коридор', 'кабинета': 'кабинет', 'кабинету': 'кабинет', 'кабинетом': 'кабинет', 'кухни': 'кухня', 'кухней': 'кухня', 'спальни': 'спальня', 'спальней': 'спальня'}
_ORDINALS = {form: n for n, variants in enumerate(('первый первое первую', 'второй второе вторую', 'третий третье третью', 'четвертый четвертое четвертую', 'пятый пятое пятую', 'шестой шестое шестую', 'седьмой седьмое седьмую', 'восьмой восьмое восьмую', 'девятый девятое девятую', 'десятый десятое десятую', 'одиннадцатый одиннадцатое одиннадцатую', 'двенадцатый двенадцатое двенадцатую'), 1) for form in variants.split()}
_REMINDERS = {'remind', 'notify'}
_LISTS = {'shopping', 'todo'}
_DRAFT = '(?:задания|поручения|плана|черновика)'
_WEEKDAY = '(?:понедельник|вторник|сред[ау]|четверг|пятниц[ау]|суббот[ау]|воскресенье)'
_DATE = f"(?:сегодня|завтра|послезавтра|{_WEEKDAY}|\\d{{1,2}} (?:{'|'.join(MONTHS)})(?: 20\\d\\d)?|\\d{{1,2}}[./]\\d{{1,2}}(?:[./]20\\d\\d)?)"
_EDIT = re.compile(f'\\b(?:замени|поменяй|переставь местами|вместо|оставь только|пропусти|исключи|из {_DRAFT}|(?:убери|удали) (?:шаг|\\S+ шаг|напоминание)|добавь (?:еще|в покупки|в список покупок|в дела|уборку|мытье|мойку)|(?:начни|перенеси|сдвинь) (?:задание|поручение|черновик|начало|срок|на|в|к|через|после|сейчас|{_DATE}|20\\d\\d-\\d\\d-\\d\\d)|(?:назначь|измени) (?:начало|срок))\\b')
_UNSAFE = re.compile('\\b(?:да|давай|подтвер[дж]\\w*|соглас\\w*|одобри|одобряю|выполни|выполняй|запусти|запускай|приступай|отмени|не|нет|если|или|либо|кроме|никогда|затем|потом|далее|когда|после этого|кажд\\w*|ежедневно)\\b')
_SHOP_ACTION = re.compile('\\b(?:включи|выключи|отключи|почисти|очисти|помой|вымой|постирай|убери|уберись|пропылесось|поставь|скажи|напомни|сообщи|останови|отправь|верни|заведи|купи|добавь|начни|перенеси|сдвинь|удали|разблокируй|уничтожь|включить|выключить|остановить|удалить|запустить|замени|поменяй|пропусти|оставь|исключи|открой|закрой|сделай|запиши|покажи|прочитай)\\b')

def _reject(message):
    return _rust.run('draft_edits._reject', globals(), locals())

def _room(text):
    return _rust.run('draft_edits._room', globals(), locals())

def _position(steps, text):
    return _rust.run('draft_edits._position', globals(), locals())

def _unused_room(steps, text):
    return _rust.run('draft_edits._unused_room', globals(), locals())

def _add_room(steps, title):
    return _rust.run('draft_edits._add_room', globals(), locals())

def _add_items(steps, target, titles):
    """Append only validated list data to the caller's working copy."""
    return _rust.run('draft_edits._add_items', globals(), locals())

def _remove(steps, pos, only):
    return _rust.run('draft_edits._remove', globals(), locals())

def _edit_steps(steps, text):
    return _rust.run('draft_edits._edit_steps', globals(), locals())

def _schedule(p, action, subject, phrase, tz):
    return _rust.run('draft_edits._schedule', globals(), locals())

def _timing(p, tz):
    return _rust.run('draft_edits._timing', globals(), locals())

def _edit_text(text):
    return _rust.run('draft_edits._edit_text', globals(), locals())

def is_edit(text):
    """Recognize a proposed edit, including ambiguous ones that need a 422."""
    return _rust.run('draft_edits.is_edit', globals(), locals())

def revise(payload, text, tz):
    """Return a detached preview, None for unrelated speech, or 422 for unsafe edits."""
    return _rust.run('draft_edits.revise', globals(), locals())
