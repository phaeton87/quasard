# CPython signatures, imports and data for rust/dialogue/src/phrases.rs.
"""Общая обработка фразы активации перед голосовой командой."""
from __future__ import annotations
import os  # noqa: F401 - exported to Rust
import re
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_spoken_list_label_say(_env):

    def say(match):
        return _rust.run('phrases.spoken_list_label_say', globals(), locals(), _env)
    return say

def _make_tts_list_parts_number(_env):

    def number(match):
        return _rust.run('phrases.tts_list_parts_number', globals(), locals(), _env)
    return number

def _mini_wake_words() -> list[str]:
    return _rust.run('phrases._mini_wake_words', globals(), locals())
_WAKE = re.compile('^\\s*(?:(?:слушай|эй)[\\s,]+)?(?:алиса|алис|олиса|малиса|яндекс)(?=$|[^\\w])[\\s,.!?;:—-]*', re.I)

def _mini_wake_pattern() -> re.Pattern:
    return _rust.run('phrases._mini_wake_pattern', globals(), locals())
_WAKE_MID = re.compile('(?<![\\w])(?:алиса|алис|олиса|малиса|яндекс)(?=$|[^\\w])[\\s,.!?;:—-]*(?=\\s*\\S)', re.I)
DICTATED_REMINDER = re.compile('(?:(?:пожалуйста|можешь|можно|могла бы ты|будь добра)[, ]+)*запомни(?:ть)?[\\s:;,.\\-—–]+(?:пожалуйста[\\s:;,.\\-—–]+)?(?P<body>(?:[«„“"]\\s*)?напомни\\b.*)', re.I | re.S)

def _numbered_reply(text: str) -> bool:
    return _rust.run('phrases._numbered_reply', globals(), locals())

def strip_wake_word(text: str) -> str:
    return _rust.run('phrases.strip_wake_word', globals(), locals())

def normal(text: str) -> str:
    return _rust.run('phrases.normal', globals(), locals())
_LATIN_TO_RUSSIAN = str.maketrans(dict(zip('abcdefghijklmnopqrstuvwxyz', ('а', 'б', 'к', 'д', 'е', 'ф', 'г', 'х', 'и', 'дж', 'к', 'л', 'м', 'н', 'о', 'п', 'к', 'р', 'с', 'т', 'у', 'в', 'в', 'кс', 'й', 'з'))))
_SPOKEN_LATIN = {'red head sound': 'Рэд Хэд Саунд', 'redheadsound': 'Рэд Хэд Саунд', 'winmedia': 'Вин Медиа', 'tvshows': 'Ти Ви Шоус', 'english': 'английский', 'russian': 'русский'}
_SPOKEN_NUMBERS = ('ноль', 'один', 'два', 'три', 'четыре', 'пять', 'шесть', 'семь', 'восемь', 'девять', 'десять')

def spoken_list_label(text: str) -> str:
    """Keep Latin titles intelligible in the Russian voice used for lists."""
    return _rust.run('phrases.spoken_list_label', globals(), locals())

def tts_list_parts(text: str) -> list[str]:
    """Read compact semicolon lists as separate phrases; preserve the display text."""
    return _rust.run('phrases.tts_list_parts', globals(), locals())
