# CPython signatures, imports and data for rust/language/src/spoken_time.rs.
"""Time slots for colloquial timers and media controls. Consume every word of an interval."""
from __future__ import annotations
import re
from dataclasses import dataclass
from .phrases import normal  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
_SMALL = '(?:один|одна|одну|два|две|три|четыре|пять|шесть|семь|восемь|девять)'
_COUNT = f'(?:[1-9]\\d{{0,4}}|{_SMALL}|десять|одиннадцать|двенадцать|тринадцать|четырнадцать|пятнадцать|шестнадцать|семнадцать|восемнадцать|девятнадцать|(?:двадцать|тридцать|сорок|пятьдесят|шестьдесят|семьдесят|восемьдесят|девяносто)(?: {_SMALL})?)'
_UNITS = ('час(?:а|ов)?', 'минут[ыуа]?|мин', 'секунд[ыуа]?|сек')
_PART = re.compile(f'({_COUNT}|пару|пара)( с половиной)? ?(' + '|'.join(_UNITS) + ')\\b')
_SIMPLE = {'полминуты': 30, 'пол минуты': 30, 'полчаса': 1800, 'пол часа': 1800, 'четверть часа': 900, 'полторы минуты': 90, 'полтора часа': 5400, 'час с четвертью': 4500, 'минуту с половиной': 90, 'час с половиной': 5400}
_UNSAFE = re.compile('[«»"“””…]|\\.{2,}|[-−–+]\\s*\\d|\\d\\s*[-−–:.,/]\\s*\\d')
_LEAD = re.compile('^(?:(?:а|ну|теперь|слушай|давай|пожалуйста|можешь|будь добра) )+')

def seconds(value: str) -> int | None:
    return _rust.run('spoken_time.seconds', globals(), locals())
_ADJECTIVE = {'одно': 1, 'двух': 2, 'трех': 3, 'четырех': 4, 'пяти': 5, 'шести': 6, 'семи': 7, 'восьми': 8, 'девяти': 9, 'десяти': 10, 'пятнадцати': 15, 'двадцати': 20, 'тридцати': 30, 'сорока': 40, 'сорокапяти': 45}
_SET = '(?:(?:включи|поставь|поставить|запусти|заведи|установи)(?: мне)? )?'
_TIMER_LENGTH = re.compile(_SET + '([1-9]\\d{0,2}|[а-я]+) ?(минутный|секундный|часовой) таймер(?: для (.+))?')
_TIMER_LIKE = re.compile(_SET + '(?:[0-9]+ ){0,3}[а-я]*(?:минутный|секундный|часовой) таймер\\b')

def length_timer(text: str) -> bool:
    """An incomplete or cancelled timer must never turn into a title search."""
    return _rust.run('spoken_time.length_timer', globals(), locals())
_SIGNAL = '(?:маякни(?: мне)?|подай сигнал|дай (?:мне )?знать|пикни|сообщи мне)'

def timer_request(text: str) -> str | None:
    return _rust.run('spoken_time.timer_request', globals(), locals())

@dataclass(frozen=True)
class Move:
    target: str
    seconds: int
_MEDIA = {'трек': 'music', 'трека': 'music', 'песню': 'music', 'песни': 'music', 'музыку': 'music', 'фильм': 'video', 'фильма': 'video', 'видео': 'video', 'сериал': 'video', 'сериала': 'video', 'серию': 'video', 'серии': 'video'}
_ITEM = re.compile('\\b(?:(?:эту|этот|этой|этого|текущую|текущий) )?(' + '|'.join(_MEDIA) + ')\\b')
_DIRECTION = {'отмотай': -1, 'верни': -1, 'откати': -1, 'промотай': 1, 'пропусти': 1, 'пролистай': 1}

def media_move(text: str) -> Move | None:
    return _rust.run('spoken_time.media_move', globals(), locals())
