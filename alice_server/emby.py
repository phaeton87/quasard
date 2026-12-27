# CPython signatures, imports and data for rust/media/src/emby.rs.
"""Голосовое управление Emby на одном выбранном Samsung, с историей профиля tv."""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import inspect  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import os  # noqa: F401 - exported to Rust
import re  # noqa: F401 - exported to Rust
from .native import core  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from dataclasses import dataclass
from datetime import datetime  # noqa: F401 - exported to Rust
from pathlib import Path  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
from websockets.exceptions import WebSocketException  # noqa: F401 - exported to Rust
from .assistant_time import say_duration  # noqa: F401 - exported to Rust
from .phrases import spoken_list_label  # noqa: F401 - exported to Rust
from .samsung_tv import SamsungTV, update_private  # noqa: F401 - exported to Rust
from .emby_commands import Command, audio_name, match as match, normal, spoken_numbers as spoken_numbers  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_Emby__search_episode_collect(_env):

    def collect(rows):
        return _rust.run('emby.Emby__search_episode_collect', globals(), locals(), _env)
    return collect

def _make_Emby__apply_preferred_audio_callback(_env):

    def callback(current):
        return _rust.run('emby.Emby__apply_preferred_audio_callback', globals(), locals(), _env)
    return callback

def _make_Emby_play_callback_2(_env):

    def callback_2(x):
        return _rust.run('emby.Emby_play_callback_2', globals(), locals(), _env)
    return callback_2

def _make_Emby_play_callback_3(_env):

    def callback_3(s):
        return _rust.run('emby.Emby_play_callback_3', globals(), locals(), _env)
    return callback_3

def _make_Emby__execute_callback_4(_env):

    def callback_4(x):
        return _rust.run('emby.Emby__execute_callback_4', globals(), locals(), _env)
    return callback_4

def _make_Emby__execute_callback_5(_env):

    def callback_5(s):
        return _rust.run('emby.Emby__execute_callback_5', globals(), locals(), _env)
    return callback_5

def _make_Emby__execute_callback_6(_env):

    def callback_6(s):
        return _rust.run('emby.Emby__execute_callback_6', globals(), locals(), _env)
    return callback_6

def _make_Emby__execute_callback_7(_env):

    def callback_7(s):
        return _rust.run('emby.Emby__execute_callback_7', globals(), locals(), _env)
    return callback_7

def _make_Emby__execute_callback_8(_env):

    def callback_8(s):
        return _rust.run('emby.Emby__execute_callback_8', globals(), locals(), _env)
    return callback_8

def _make_Emby__execute_callback_9(_env):

    def callback_9(s):
        return _rust.run('emby.Emby__execute_callback_9', globals(), locals(), _env)
    return callback_9

def _make_Emby__execute_confirmed(_env):

    def confirmed(actual):
        return _rust.run('emby.Emby__execute_confirmed', globals(), locals(), _env)
    return confirmed

def _make_Emby__execute_reached(_env):

    def reached(actual):
        return _rust.run('emby.Emby__execute_reached', globals(), locals(), _env)
    return reached

def _make_Emby__execute_callback_10(_env):

    def callback_10(s):
        return _rust.run('emby.Emby__execute_callback_10', globals(), locals(), _env)
    return callback_10

def _make_Emby__execute_callback_11(_env):

    def callback_11(x):
        return _rust.run('emby.Emby__execute_callback_11', globals(), locals(), _env)
    return callback_11

def _make_Emby__execute_callback_12(_env):

    def callback_12(s):
        return _rust.run('emby.Emby__execute_callback_12', globals(), locals(), _env)
    return callback_12
log = logging.getLogger('emby')
TICKS = 10000000
PLAY_BUDGET_S = 10.0
PLAY_PROGRESS_S = 5.0
PLAY_VOICE_LIMIT_S = 22.0
SERIES_AUDIO_DEFAULTS = {'6358': 'Red Head Sound'}
TRACK_ORDINALS = ('Первая', 'Вторая', 'Третья', 'Четвёртая', 'Пятая', 'Шестая', 'Седьмая', 'Восьмая')
SPOKEN_TRACK_NAMES = {'redheadsound': 'Рэд Хэд Саунд', 'winmedia': 'Вин Медиа', 'tvshows': 'Ти Ви Шоус'}
SPOKEN_LANGUAGES = {'eng': 'английский', 'en': 'английский', 'rus': 'русский', 'ru': 'русский'}

def _spoken_track_name(stream):
    return _rust.run('emby._spoken_track_name', globals(), locals())

@dataclass
class AudioQueue:
    session_id: str
    profile_id: str
    items: frozenset[str]
    title: str
    current_id: str
    seen_at: float

def _named_audio(streams, title):
    return _rust.run('emby._named_audio', globals(), locals())

def _series_word(count: int) -> str:
    return _rust.run('emby._series_word', globals(), locals())

class Emby:

    def __init__(self):
        return _rust.run('emby.Emby___init__', globals(), locals())

    def active_for(self, device: str) -> bool:
        return _rust.run('emby.Emby_active_for', globals(), locals())

    def target(self, device: str, enabled: bool):
        return _rust.run('emby.Emby_target', globals(), locals())

    async def _request(self, method: str, path: str, *, params=None, body=None):
        return await _rust_wait(_rust.run('emby.Emby__request', globals(), locals()))

    async def _within_budget(self, coro, deadline: float | None):
        """Ограничить вызов остатком общего дедлайна запуска; без дедлайна — как раньше.
        Отмена прерывает ожидание, но уже отправленные пакеты не отзываются — это
        ограничение зафиксировано в STATUS и в ответе голоса (результат неизвестен)."""
        return await _rust_wait(_rust.run('emby.Emby__within_budget', globals(), locals()))

    def select_session(self, sessions: list[dict]) -> dict | None:
        return _rust.run('emby.Emby_select_session', globals(), locals())

    async def session(self, wake=False, deadline: float | None=None) -> dict:
        return await _rust_wait(_rust.run('emby.Emby_session', globals(), locals()))

    @staticmethod
    def _title_stems(title: str) -> list[str]:
        """Основы названия без падежного окончания у одного из слов.

        Эмби не склоняет названия: «Включи Гарри Поттера и философский камень»
        не находит фильм, пока не отсечь «-а» у слова в середине фразы.
        Пробуем только типичные окончания и слова не короче трёх букв основы.
        """
        return _rust.run('emby.Emby__title_stems', globals(), locals())

    async def _title_fallback(self, items, uid, title, kind):
        return await _rust_wait(_rust.run('emby.Emby__title_fallback', globals(), locals()))

    async def _play_candidates(self, title: str, kind: str, *, exact_only: bool=False) -> list[dict]:
        return await _rust_wait(_rust.run('emby.Emby__play_candidates', globals(), locals()))

    async def exact_playback_titles(self, title: str) -> list[dict]:
        """Resolve bare playback titles without using partial matches to select a domain."""
        return await _rust_wait(_rust.run('emby.Emby_exact_playback_titles', globals(), locals()))

    async def _split_series(self, title, series, uid):
        """Recognize one show stored as separate Emby entries, one owner per season."""
        return await _rust_wait(_rust.run('emby.Emby__split_series', globals(), locals()))

    def _ask_season(self, name, uid, episode, options):
        return _rust.run('emby.Emby__ask_season', globals(), locals())

    async def find(self, title: str, kind: str, selector: Command | None=None) -> dict | str:
        return await _rust_wait(_rust.run('emby.Emby_find', globals(), locals()))

    async def search(self, command: Command) -> str:
        """Поиск каталога только для чтения: ничего не включает и не меняет."""
        return await _rust_wait(_rust.run('emby.Emby_search', globals(), locals()))
    SEASON_EPISODES_BUDGET = 6.0

    async def inspect_episode(self, command: Command) -> str:
        """Проверка каталога без смены сессии, включения или нового выбора."""
        return await _rust_wait(_rust.run('emby.Emby_inspect_episode', globals(), locals()))

    @staticmethod
    def _numbered_season_episodes(name: str, season: int, rows: list[dict]) -> str:
        return _rust.run('emby.Emby__numbered_season_episodes', globals(), locals())

    async def _search_episode(self, command: Command, availability_only: bool=False) -> str:
        """Точная пара сезон/серия по локальному каталогу: только чтение, без запуска.

        Нумерация берётся из ParentIndexNumber/IndexNumber, а не из цифр в названии:
        внешняя нумерация дубляжа может не совпадать с каталогом Emby.
        """
        return await _rust_wait(_rust.run('emby.Emby__search_episode', globals(), locals()))

    async def _media_streams(self, item, state=None):
        return await _rust_wait(_rust.run('emby.Emby__media_streams', globals(), locals()))

    async def _preferred_audio_index(self, item, title, state=None):
        return await _rust_wait(_rust.run('emby.Emby__preferred_audio_index', globals(), locals()))

    async def _apply_preferred_audio(self, session, item_id, title, deadline=None):
        """Apply after playback only if this exact episode is still playing."""
        return await _rust_wait(_rust.run('emby.Emby__apply_preferred_audio', globals(), locals()))

    def audio_poll_due(self):
        return _rust.run('emby.Emby_audio_poll_due', globals(), locals())

    async def poll_audio_queue(self):
        return await _rust_wait(_rust.run('emby.Emby_poll_audio_queue', globals(), locals()))

    async def _prepare_playback(self, on_wait):
        """Keep one cancellable launch. Only a spoken progress update buys extra time."""
        return await _rust_wait(_rust.run('emby.Emby__prepare_playback', globals(), locals()))

    async def play(self, command: Command, *, on_wait=None) -> str:
        return await _rust_wait(_rust.run('emby.Emby_play', globals(), locals()))

    @staticmethod
    def _activity(session: dict) -> float:
        return _rust.run('emby.Emby__activity', globals(), locals())

    @classmethod
    def _position(cls, session: dict) -> int:
        return _rust.run('emby.Emby__position', globals(), locals())

    async def _confirm(self, predicate, timeout: float=4, deadline: float | None=None) -> bool:
        return await _rust_wait(_rust.run('emby.Emby__confirm', globals(), locals()))

    async def _full_item(self, item: dict) -> dict:
        return await _rust_wait(_rust.run('emby.Emby__full_item', globals(), locals()))

    async def execute(self, command: Command, device: str, *, on_wait=None) -> str:
        return await _rust_wait(_rust.run('emby.Emby_execute', globals(), locals()))

    async def _execute(self, command: Command, device: str, *, on_wait=None) -> str:
        return await _rust_wait(_rust.run('emby.Emby__execute', globals(), locals()))
