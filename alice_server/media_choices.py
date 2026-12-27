# CPython signatures, imports and data for rust/media/src/media_choices.rs.
"""Short voice replies about an already presented list. No catalogue or player access."""
from dataclasses import dataclass
import re
from .emby_commands import spoken_numbers  # noqa: F401 - exported to Rust
from .intents import _year_words  # noqa: F401 - exported to Rust
from .phrases import normal  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
TTL = 60
_PLAY = re.compile('^(?:включи|поставь|запусти) ')
_REPEAT = re.compile('(?:(?:еще раз )?(?:повтори|перечисли|назови|прочитай)(?: еще раз)?(?: все)?(?: варианты| список вариантов| список| фильмы)?(?: еще раз)?|какие (?:там |есть |были )?(?:варианты|годы|версии)|какой год выпуска|каких годов(?: фильмы| варианты)?|что за варианты|еще раз)')
_POSITION = '(?:(?:номер|вариант|фильм) )?(\\d{1,2})(?: вариант| фильм)?'
_DETAIL = re.compile(f'(?:(?:какого года(?: выпуска)?|что за|как называется|напомни|повтори) {_POSITION}|{_POSITION} (?:какого года(?: выпуска)?|это какой фильм|как называется))')
_NEW = '(?:по)?новее|(?:более |самую )?новую версию|(?:более |самый )?новый вариант'
_OLD = '(?:по)?старше|(?:более |самую )?старую версию|(?:более |самый )?старый вариант'
_VERSION = re.compile('^(?:(?:тот|ту) (?:что|который|которая) |(?:вариант|версию|версия) )')
_YEAR = re.compile('(?:\\d{4}|(?:тысяча|две тысячи)(?: \\w+){0,6}|двухтысячного)')
_UNCERTAIN = re.compile('[?«»"“”„\'…]|\\.{2,}')
_ASK = 'Для запуска скажи «включи» и номер варианта.'

@dataclass(frozen=True)
class Choice:
    answer: str = ''
    number: int | None = None

def uncertain(text):
    return _rust.run('media_choices.uncertain', globals(), locals())

def stop_reply(text):
    return _rust.run('media_choices.stop_reply', globals(), locals())

def _year(item):
    return _rust.run('media_choices._year', globals(), locals())

def describe(choices, number):
    return _rust.run('media_choices.describe', globals(), locals())

def repeat(text):
    return _rust.run('media_choices.repeat', globals(), locals())

def _selector(phrase):
    """Recognize only a version or year, never an arbitrary title containing a number."""
    return _rust.run('media_choices._selector', globals(), locals())

def _version_request(phrase):
    return _rust.run('media_choices._version_request', globals(), locals())

def selection_request(text):
    """An orphaned selection is not a request to search music for «второй»."""
    return _rust.run('media_choices.selection_request', globals(), locals())

def resolve(text, ctx):
    """Return a local description or one existing choice number, never invent a new search."""
    return _rust.run('media_choices.resolve', globals(), locals())
