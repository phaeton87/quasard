# CPython signatures, imports and data for rust/dialogue/src/assistant_math.rs.
"""Ограниченный числовой разбор: без eval, исполнения Python и угадывания LLM."""
from __future__ import annotations
import ast
import math  # noqa: F401 - exported to Rust
import operator
import re  # noqa: F401 - exported to Rust
from .emby_commands import spoken_numbers  # noqa: F401 - exported to Rust
from .intents import _plural  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_unit_callback(_env):

    def callback(p):
        return _rust.run('assistant_math.unit_callback', globals(), locals(), _env)
    return callback
OPS = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv, ast.Pow: operator.pow, ast.Mod: operator.mod}
UNITS = {'мм': ('length', 0.001), 'миллиметр': ('length', 0.001), 'см': ('length', 0.01), 'сантиметр': ('length', 0.01), 'м': ('length', 1), 'метр': ('length', 1), 'км': ('length', 1000), 'километр': ('length', 1000), 'дюйм': ('length', 0.0254), 'фут': ('length', 0.3048), 'миля': ('length', 1609.344), 'г': ('mass', 1), 'грамм': ('mass', 1), 'кг': ('mass', 1000), 'килограмм': ('mass', 1000), 'тонн': ('mass', 1000000.0), 'мл': ('volume', 1), 'миллилитр': ('volume', 1), 'л': ('volume', 1000), 'литр': ('volume', 1000), 'секунд': ('time', 1), 'минут': ('time', 60), 'час': ('time', 3600), 'суток': ('time', 86400), 'день': ('time', 86400), 'дня': ('time', 86400), 'дней': ('time', 86400), 'дни': ('time', 86400), 'сутки': ('time', 86400), 'сутках': ('time', 86400), 'неделя': ('time', 604800), 'неделе': ('time', 604800), 'неделю': ('time', 604800), 'недель': ('time', 604800), 'галлон': ('volume', 3785.411784), 'галлоне': ('volume', 3785.411784), 'галлона': ('volume', 3785.411784), 'фунт': ('mass', 453.59237), 'фунте': ('mass', 453.59237), 'фунта': ('mass', 453.59237), 'унция': ('mass', 28.349523125), 'унции': ('mass', 28.349523125), 'унций': ('mass', 28.349523125), 'ярд': ('length', 0.9144), 'ярде': ('length', 0.9144), 'ярда': ('length', 0.9144), 'миле': ('length', 1609.344), 'мили': ('length', 1609.344), 'милю': ('length', 1609.344), 'миль': ('length', 1609.344)}
_FORMS = {('length', 1): ('метр', 'метра', 'метров'), ('length', 1000): ('километр', 'километра', 'километров'), ('length', 0.01): ('сантиметр', 'сантиметра', 'сантиметров'), ('mass', 1): ('грамм', 'грамма', 'граммов'), ('mass', 1000): ('килограмм', 'килограмма', 'килограммов'), ('volume', 1000): ('литр', 'литра', 'литров'), ('time', 60): ('минута', 'минуты', 'минут'), ('time', 3600): ('час', 'часа', 'часов'), ('length', 1609.344): ('миля', 'мили', 'миль'), ('mass', 453.59237): ('фунт', 'фунта', 'фунтов'), ('volume', 3785.411784): ('галлон', 'галлона', 'галлонов')}

def unit(s):
    return _rust.run('assistant_math.unit', globals(), locals())

def show(value):
    return _rust.run('assistant_math.show', globals(), locals())

def numeric(node):
    return _rust.run('assistant_math.numeric', globals(), locals())

def _calculate(text):
    return _rust.run('assistant_math._calculate', globals(), locals())

def calculate(text):
    return _rust.run('assistant_math.calculate', globals(), locals())
