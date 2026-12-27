# CPython signatures, imports and data for rust/bridge-compat/src/audio.rs.
"""Работа с аудио: разбор/сборка Ogg, декодирование Opus, кодирование ответа TTS.

Станция шлёт микрофон как Ogg/Opus 16 кГц моно (по одной Ogg-странице в бинарном
WS-фрейме). Ответ TTS Яндекс отдаёт как Ogg/Opus 48 кГц моно — так же делаем и мы.
"""
from __future__ import annotations
import io
import struct  # noqa: F401 - exported to Rust
from dataclasses import dataclass, field
import av  # noqa: F401 - exported to Rust
import numpy as np
from .native import core
import kolonka_native as _rust
ASR_RATE = 16000

@dataclass
class OggDemuxer:
    """Инкрементальный разбор Ogg: кормим байтами, получаем готовые пакеты."""
    _buf: bytearray = field(default_factory=bytearray)
    _partial: bytearray = field(default_factory=bytearray)

    def feed(self, data: bytes) -> list[bytes]:
        return _rust.run('audio.OggDemuxer_feed', globals(), locals())

class OpusStreamDecoder:
    """Ogg/Opus (поток кусками) -> float32 PCM 16 кГц моно."""

    def __init__(self) -> None:
        return _rust.run('audio.OpusStreamDecoder___init__', globals(), locals())

    def feed(self, data: bytes) -> np.ndarray:
        return _rust.run('audio.OpusStreamDecoder_feed', globals(), locals())

    @property
    def pcm(self) -> np.ndarray:
        return _rust.run('audio.OpusStreamDecoder_pcm', globals(), locals())

def decode_any(data: bytes) -> np.ndarray:
    """Любой контейнер (wav/mp3/ogg) -> float32 PCM 16 кГц моно."""
    return _rust.run('audio.decode_any', globals(), locals())

def pcm_to_ogg_opus(pcm: np.ndarray, rate: int, bitrate: int=48000) -> bytes:
    """float32/int16 PCM моно -> Ogg/Opus 48 кГц моно (формат ответа TTS Яндекса)."""
    return _rust.run('audio.pcm_to_ogg_opus', globals(), locals())

def decode_to_pcm(data: bytes, rate: int=48000) -> np.ndarray:
    """mp3/wav/... -> float32 PCM моно с частотой rate."""
    return _rust.run('audio.decode_to_pcm', globals(), locals())

def any_to_ogg_opus(data: bytes) -> bytes:
    """mp3/wav/... -> Ogg/Opus 48 кГц."""
    return _rust.run('audio.any_to_ogg_opus', globals(), locals())

class _Sink(io.RawIOBase):

    def __init__(self) -> None:
        return _rust.run('audio._Sink___init__', globals(), locals())

    def writable(self) -> bool:
        return _rust.run('audio._Sink_writable', globals(), locals())

    def write(self, b) -> int:
        return _rust.run('audio._Sink_write', globals(), locals())

class OggOpusStreamEncoder:
    """Непрерывный Ogg/Opus 48 кГц, который пополняется кусками PCM (по предложениям).

    add() возвращает готовые Ogg-страницы, их сразу можно отправлять станции.
    """

    def __init__(self, bitrate: int=48000) -> None:
        return _rust.run('audio.OggOpusStreamEncoder___init__', globals(), locals())

    def _take(self) -> bytes:
        return _rust.run('audio.OggOpusStreamEncoder__take', globals(), locals())

    def _encode(self, frame) -> None:
        return _rust.run('audio.OggOpusStreamEncoder__encode', globals(), locals())

    def add(self, pcm: np.ndarray, rate: int) -> bytes:
        return _rust.run('audio.OggOpusStreamEncoder_add', globals(), locals())

    def silence(self, seconds: float) -> bytes:
        return _rust.run('audio.OggOpusStreamEncoder_silence', globals(), locals())

    def close(self) -> bytes:
        return _rust.run('audio.OggOpusStreamEncoder_close', globals(), locals())

def split_ogg_pages(data: bytes, max_chunk: int=32 * 1024) -> list[bytes]:
    """Режет Ogg по границам страниц на куски не больше max_chunk (для стриминга)."""
    return _rust.run('audio.split_ogg_pages', globals(), locals())

def frame_stream(stream_id: int, payload: bytes) -> bytes:
    """Бинарный WS-фрейм uniproxy: 4 байта streamId (big-endian) + данные."""
    return _rust.run('audio.frame_stream', globals(), locals())

def parse_stream_frame(data: bytes) -> tuple[int, bytes]:
    return _rust.run('audio.parse_stream_frame', globals(), locals())
if core:
    OggDemuxer = core.OggDemuxer
    frame_stream = core.frame_stream
    parse_stream_frame = core.parse_stream_frame
    split_ogg_pages = core.split_ogg_pages
