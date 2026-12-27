# CPython signatures, imports and data for rust/media/src/music.rs.
"""Музыка из Яндекс Музыки (библиотека yandex-music) в формате, который понимает станция.

Как это устроено у Яндекса (по трафику станции):
  - сервер присылает директиву audio_play со stream.url (прямая ссылка на mp3), metadata и callbacks;
  - вместе с ней — server_action «@@mm_stack_engine_get_next»: станция хранит его и присылает обратно,
    когда трек закончился или пользователь сказал «дальше», — сервер отвечает следующим audio_play;
  - callbacks on_started/on_finished — только для статистики (ignore_answer: true).
Здесь то же самое: очередь треков на станцию, «Моя волна» через rotor API, поиск по каталогу.
"""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import time  # noqa: F401 - exported to Rust
from dataclasses import dataclass, field
from pathlib import Path
from .config import MusicCfg
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_Music_stream_url_callback(_env):

    def callback(i):
        return _rust.run('music.Music_stream_url_callback', globals(), locals(), _env)
    return callback

def _make_Music_play_directives_cb(_env, _default_1):

    def cb(name: str, ignore: bool=_default_1) -> dict:
        return _rust.run('music.Music_play_directives_cb', globals(), locals(), _env)
    return cb
log = logging.getLogger('music')
WAVE = 'user:onyourwave'
GET_NEXT = '@@mm_stack_engine_get_next'
CB_PREFIX = 'aqw_music_'

@dataclass
class TrackInfo:
    id: str
    title: str
    artists: str
    duration_ms: int
    cover: str
    album_id: str = ''

@dataclass
class Session:
    kind: str
    title: str
    station: str = ''
    batch_id: str = ''
    queue: list[TrackInfo] = field(default_factory=list)
    pos: int = -1
    started_at: float = 0.0
    fail_streak: int = 0

    @property
    def current(self) -> TrackInfo | None:
        return _rust.run('music.Session_current', globals(), locals())

def _track_info(t) -> TrackInfo:
    return _rust.run('music._track_info', globals(), locals())

class Music:

    def __init__(self, cfg: MusicCfg, data_dir: Path) -> None:
        return _rust.run('music.Music___init__', globals(), locals())

    def _token(self) -> str:
        return _rust.run('music.Music__token', globals(), locals())

    @property
    def enabled(self) -> bool:
        return _rust.run('music.Music_enabled', globals(), locals())

    async def client(self):
        return await _rust_wait(_rust.run('music.Music_client', globals(), locals()))

    async def start_wave(self, device: str) -> Session:
        return await _rust_wait(_rust.run('music.Music_start_wave', globals(), locals()))

    async def _radio_more(self, c, s: Session) -> None:
        return await _rust_wait(_rust.run('music.Music__radio_more', globals(), locals()))

    async def start_search(self, device: str, query: str) -> Session | None:
        return await _rust_wait(_rust.run('music.Music_start_search', globals(), locals()))

    async def step(self, device: str, delta: int, skipped: bool=False) -> TrackInfo | None:
        return await _rust_wait(_rust.run('music.Music_step', globals(), locals()))

    async def stream_url(self, track: TrackInfo) -> tuple[str, int]:
        return await _rust_wait(_rust.run('music.Music_stream_url', globals(), locals()))

    async def rate(self, device: str, like: bool) -> TrackInfo | None:
        """Лайк / дизлайк текущего трека в аккаунте Яндекс Музыки (влияет на «Мою волну»)."""
        return await _rust_wait(_rust.run('music.Music_rate', globals(), locals()))

    async def track_started(self, device: str) -> None:
        return await _rust_wait(_rust.run('music.Music_track_started', globals(), locals()))

    async def play_directives(self, device: str, request_id: str, track: TrackInfo) -> list[dict]:
        """audio_play + @@mm_stack_engine_get_next (как у Яндекса)."""
        return await _rust_wait(_rust.run('music.Music_play_directives', globals(), locals()))

async def _final_url(url: str) -> str:
    """api.music.yandex.net/get-mp3/... отвечает 308 на strm-*.strm.yandex.net. Старый плеер станции
    (GStreamer 2022 г.) 308 не проходит — отдаём ему конечную ссылку, как это делает сервер Яндекса."""
    return await _rust_wait(_rust.run('music._final_url', globals(), locals()))

def say_track(t: TrackInfo) -> str:
    return _rust.run('music.say_track', globals(), locals())
