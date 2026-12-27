# CPython signatures, imports and data for rust/media/src/music_zgpd.rs.
"""Музыка из ЗГПД (свой сервис на 192.168.200.2) вместо Яндекс Музыки.

Интерфейс повторяет alice_server.music.Music: волна, поиск, шаг по очереди,
прямая ссылка на mp3, лайк, директивы audio_play.
"""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import logging
import re
import time  # noqa: F401 - exported to Rust
import urllib.parse  # noqa: F401 - exported to Rust
from pathlib import Path
import os
import httpx
from .music import CB_PREFIX, GET_NEXT, Session, TrackInfo  # noqa: F401 - exported to Rust
from .native import core  # noqa: F401 - exported to Rust
from .protocol import client_action  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_Music__radio_station_callback(_env):

    def callback(x):
        return _rust.run('music_zgpd.Music__radio_station_callback', globals(), locals(), _env)
    return callback

def _make_Music_start_search_make(_env):

    async def make(kind_title: str, tracks: list[TrackInfo]) -> Session | None:
        return await _rust_wait(_rust.run('music_zgpd.Music_start_search_make', globals(), locals(), _env))
    return make

def _make_Music__resolve_tracks_best_callback_2(_env):

    def callback_2(x):
        return _rust.run('music_zgpd.Music__resolve_tracks_best_callback_2', globals(), locals(), _env)
    return callback_2

def _make_Music__resolve_tracks_best(_env):

    def best(items: list[dict], key: str) -> dict | None:
        return _rust.run('music_zgpd.Music__resolve_tracks_best', globals(), locals(), _env)
    return best

def _make_Music_play_directives_cb(_env, _default_1):

    def cb(name: str, ignore: bool=_default_1) -> dict:
        return _rust.run('music_zgpd.Music_play_directives_cb', globals(), locals(), _env)
    return cb
log = logging.getLogger('music.zgpd')
BASE = os.environ.get('ZGPD_BASE', 'http://192.168.200.2')
_RADIO_DEADLINE_S = 25.0
PUBLIC_BASE = os.environ.get('ZGPD_PUBLIC_BASE', 'http://192.168.200.2:8085')
MUSIC_CONFIRM_TIMEOUT_S = 10.0
MUSIC_CONFIRM_POLL_S = 1.5

def _find_token(data_dir: Path) -> str:
    return _rust.run('music_zgpd._find_token', globals(), locals())

def _norm(s: str) -> str:
    return _rust.run('music_zgpd._norm', globals(), locals())

def _score(q: str, name: str) -> int:
    return _rust.run('music_zgpd._score', globals(), locals())

def _event_session_start_s(state: dict) -> float:
    """Исходная метка события: LastPlayTimestamp (начало сессии) в секундах эпохи.

    0.0 — метка отсутствует или нечитаема: снимок тогда неразличим и доказательством не служит.
    """
    return _rust.run('music_zgpd._event_session_start_s', globals(), locals())

class Music:
    """Провайдер музыки ЗГПД."""

    def __init__(self, cfg, data_dir: Path) -> None:
        return _rust.run('music_zgpd.Music___init__', globals(), locals())

    def _http(self) -> httpx.AsyncClient:
        return _rust.run('music_zgpd.Music__http', globals(), locals())

    @property
    def enabled(self) -> bool:
        return _rust.run('music_zgpd.Music_enabled', globals(), locals())

    async def _get(self, path: str) -> dict:
        return await _rust_wait(_rust.run('music_zgpd.Music__get', globals(), locals()))

    async def media_token(self) -> str:
        return await _rust_wait(_rust.run('music_zgpd.Music_media_token', globals(), locals()))

    async def _wave_batch(self) -> list[TrackInfo]:
        return await _rust_wait(_rust.run('music_zgpd.Music__wave_batch', globals(), locals()))

    @staticmethod
    def _info(t: dict) -> TrackInfo:
        return _rust.run('music_zgpd.Music__info', globals(), locals())

    async def start_wave(self, device: str) -> Session:
        return await _rust_wait(_rust.run('music_zgpd.Music_start_wave', globals(), locals()))

    async def _search_all(self, q: str) -> dict:
        return await _rust_wait(_rust.run('music_zgpd.Music__search_all', globals(), locals()))

    async def song_candidates(self, query: str) -> list[TrackInfo]:
        """Resolve a named song without replacing the current queue or starting a player."""
        return await _rust_wait(_rust.run('music_zgpd.Music_song_candidates', globals(), locals()))

    async def has_exact_catalog_title(self, title: str) -> bool:
        return await _rust_wait(_rust.run('music_zgpd.Music_has_exact_catalog_title', globals(), locals()))

    async def _playlist_by_name(self, query: str) -> tuple[str, list[TrackInfo]] | None:
        return await _rust_wait(_rust.run('music_zgpd.Music__playlist_by_name', globals(), locals()))

    async def _radio_station(self, query: str) -> tuple[str, list[TrackInfo]] | None:
        """Радио: станция по названию или по жанру. Возвращает один «трек»-поток."""
        return await _rust_wait(_rust.run('music_zgpd.Music__radio_station', globals(), locals()))

    @staticmethod
    def _radio_track(station: dict) -> TrackInfo:
        return _rust.run('music_zgpd.Music__radio_track', globals(), locals())

    async def start_search(self, device: str, query: str) -> Session | None:
        return await _rust_wait(_rust.run('music_zgpd.Music_start_search', globals(), locals()))

    async def _resolve_tracks(self, q: str, query: str) -> tuple[str, list[TrackInfo]]:
        return await _rust_wait(_rust.run('music_zgpd.Music__resolve_tracks', globals(), locals()))
    _KIND_PREFIX = re.compile('^(мне\\s+)?(группу|группа|артиста|артист|исполнителя|песню|песня|трек|композицию|альбом|плейлист|сборник|радио|жанр|музыку|музыка|волну|подборку)(\\s+|$)')
    _CURRENT_TRACK = re.compile('^(?:этот|эта|эту|текущий|текущая|текущую)\\s+(?:трек|песню|песня|композицию|музыку)?|^сейчас играющ\\w*(?:\\s+(?:трек|песня|песню))?$')

    async def enqueue(self, device: str, query: str) -> str:
        """Ставит найденный трек следующим в очереди. Ничего не запускает."""
        return await _rust_wait(_rust.run('music_zgpd.Music_enqueue', globals(), locals()))

    async def step(self, device: str, delta: int, skipped: bool=False) -> TrackInfo | None:
        return await _rust_wait(_rust.run('music_zgpd.Music_step', globals(), locals()))

    async def stream_url(self, track: TrackInfo) -> tuple[str, int]:
        return await _rust_wait(_rust.run('music_zgpd.Music_stream_url', globals(), locals()))

    async def pause_directives(self, device: str, request_id: str) -> list[dict]:
        """Настоящая пауза нового AudioPlayerCapability."""
        return await _rust_wait(_rust.run('music_zgpd.Music_pause_directives', globals(), locals()))

    def observe_player_state(self, device: str, state: dict) -> None:
        return _rust.run('music_zgpd.Music_observe_player_state', globals(), locals())

    async def resume_directives(self, device: str, request_id: str) -> list[dict]:
        return await _rust_wait(_rust.run('music_zgpd.Music_resume_directives', globals(), locals()))

    async def rate(self, device: str, like: bool) -> TrackInfo | None:
        return await _rust_wait(_rust.run('music_zgpd.Music_rate', globals(), locals()))

    async def track_started(self, device: str) -> None:
        return await _rust_wait(_rust.run('music_zgpd.Music_track_started', globals(), locals()))

    def note_playback_started(self, device: str, request_id: str, track_id: str) -> None:
        return _rust.run('music_zgpd.Music_note_playback_started', globals(), locals())

    async def wait_playback_started(self, device: str, request_id: str, track_id: str, since: float, timeout: float=MUSIC_CONFIRM_TIMEOUT_S, poll: float=MUSIC_CONFIRM_POLL_S) -> bool:
        """Ждёт доказательства, что именно этот трек начал играть на device в этой попытке.

        Только наблюдает — Play повторно не отправляется. Доказательства: on_started-колбэк
        с этим request_id и треком; либо свежее состояние целевого плеера: пришло после
        команды, Playing, точный StreamId и исходная метка события (LastPlayTimestamp)
        не раньше команды. Старый снимок, повтор прежней позиции/метки, продолжение старой
        попытки и поздние события отменённой попытки несут старую метку и не подтверждают;
        без метки снимок неразличим — тоже не подтверждает.
        """
        return await _rust_wait(_rust.run('music_zgpd.Music_wait_playback_started', globals(), locals()))

    async def play_directives(self, device: str, request_id: str, track: TrackInfo, *, offset_ms: int=0) -> list[dict]:
        return await _rust_wait(_rust.run('music_zgpd.Music_play_directives', globals(), locals()))

def say_track(t: TrackInfo) -> str:
    return _rust.run('music_zgpd.say_track', globals(), locals())
