# CPython signatures, imports and data for rust/memory/src/shopping.rs.
"""Shopping commands and short replies about an unchanged list in one voice session."""
from __future__ import annotations
import hashlib  # noqa: F401 - exported to Rust
import re
from dataclasses import dataclass
from .assistant_time import normal  # noqa: F401 - exported to Rust
from .emby_commands import spoken_numbers  # noqa: F401 - exported to Rust
from .intents import _number, _plural  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_respond_remember(_env, _default_1, _default_2):

    def remember(last=_default_1, prompt=_default_2):
        return _rust.run('shopping.respond_remember', globals(), locals(), _env)
    return remember
_IN = 'в (?:списке покупок|покупках)'
_TO = 'в (?:список покупок|покупки)'
_FROM = 'из (?:списка )?покупок'
_DONE = '(?:купил[аи]?|взял[аи]?)'
_REMOVE = '(?:вычеркни|убери|удали)'
_OTHER_TOPIC = re.compile('\\b(?:заметк\\w*|дело|дела|список дел|к заметке|таймер\\w*|будильник\\w*|напоминани\\w*|секунд\\w*|минут\\w*|час(?:а|ов)?|музык\\w*|фильм\\w*|песн\\w*|сценари\\w*|пылесос\\w*|телевизор\\w*)\\b')
_GENITIVE = {'молока': 'молоко', 'хлеба': 'хлеб', 'батона': 'батон', 'чая': 'чай', 'кефира': 'кефир', 'сыра': 'сыр', 'масла': 'масло', 'сахара': 'сахар', 'яиц': 'яйца', 'творога': 'творог', 'риса': 'рис', 'сока': 'сок'}
_FORBIDDEN = re.compile('\\b(?:или|либо|если|ли|может|не|нет|ой|хотя|лучше|передумал[аи]?|отмена|отбой|а|но|тогда|потом|затем|убери|вычеркни|добавь|запиши|удали|замени|исправь|напомни|запомни|поставь|включи|выключи|почисти|помой|вымой|пропылесось|прибавь|убавь|отправь|приглуши|перемотай|отмотай|очисти|запусти|останови|купил[аи]?|купить|скажи|покажи|прочитай|отмени|сделай|засеки|давай|сейчас|завтра|через|пожалуйста|надо|нужно|когда|сколько|что|еще)\\b|[?«»;]|\\.{2}|…')
_FOOD = re.compile('(?:(?:два|две|три|четыре|пять|десяток|пачку|бутылку|литр|\\d+)(?: литра| пачки| бутылки)? )?(?:(?:белый|черный|ржаной|цельнозерновой|красный|зеленый|сливочное|растительное|оливковое|твердый|свежий|питьевую|минеральную|куриные|куриную|овсяное|безлактозное) )?(?:хлеб[а]?|батон[а]?|молок[оа]|кефир[а]?|йогурт[аы]?|сыр[а]?|творог[а]?|сметан[уаы]|масл[оа]|чай|чая|кофе|яйца|яиц|сок[а]?|вод[ауые]|соль|сахар[а]?|мук[ауи]|рис[а]?|гречк[ауи]|макароны|овсянк[ауи]|картошк[ауи]|картофель|морков[ьи]|лук[а]?|капуст[ауы]|огурцы|помидоры|яблок[аи]|груши|лимоны?|бананы|апельсины|мандарины|мяс[оа]|куриц[ауые]|грудк[ауи]|колбас[ауые]|рыб[ауые]|печенье|шоколад|конфеты|мед|хлопья|сливки|чеснок|зелень|перец|салат|пельмени|хлебцы|туалетную бумагу|мыло|шампунь|салфетки|корм(?: для кота| для кошки)?)')
_SPLIT = re.compile('(?<!\\d),|,(?!\\d)|\\s+(?:(?:и|а) еще|и)\\s+')
_REFUSE = 'Список не меняла. Назови точные покупки.'

@dataclass(frozen=True)
class Request:
    action: str
    item: str = ''
    replacement: str = ''
    implicit: bool = False

def _parse(t, active, asked=False):
    return _rust.run('shopping._parse', globals(), locals())

def _parts(body):
    return _rust.run('shopping._parts', globals(), locals())

def _addition(body):
    return _rust.run('shopping._addition', globals(), locals())

def batch_addition(text):
    """Recognize only a complete addition. Never let a list item become another action."""
    return _rust.run('shopping.batch_addition', globals(), locals())

def _signature(rows):
    return _rust.run('shopping._signature', globals(), locals())

def respond(store, device, t, raw, dialog, now, prior):
    return _rust.run('shopping.respond', globals(), locals())
