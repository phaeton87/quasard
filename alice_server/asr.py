# CPython signatures, imports and data for rust/bridge-compat/src/asr.rs.
"""Распознавание речи (локальный GigaAM или совместимый HTTP-сервер) и детектор конца фразы (Silero VAD).

Настоящий uniproxy сам решает, когда пользователь договорил: шлёт ASR.Result c
endOfUtt=true и закрывает входной поток. Станция до этого продолжает слать микрофон,
поэтому VAD на нашей стороне обязателен.
"""
from __future__ import annotations
import asyncio
import io  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import os  # noqa: F401 - exported to Rust
import re  # noqa: F401 - exported to Rust
import threading  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
import unicodedata  # noqa: F401 - exported to Rust
import wave  # noqa: F401 - exported to Rust
from collections import deque  # noqa: F401 - exported to Rust
from pathlib import Path
from statistics import median  # noqa: F401 - exported to Rust
import numpy as np
from .audio import ASR_RATE  # noqa: F401 - exported to Rust
from .config import AsrCfg
from .native import core  # noqa: F401 - exported to Rust
from .quiet_speech import QuietSpeech, continuous_tone  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust
log = logging.getLogger('asr')

class _SileroVad:
    """Silero VAD v6 (assets/silero_vad.onnx, MIT, github.com/snakers4/silero-vad) через onnxruntime,
    окна по 512 сэмплов.

    Модель рекуррентная: состояние (h, c) и 64 сэмпла контекста переносим между вызовами,
    иначе на коротких кусках она «не успевает разогреться» и пропускает речь.
    """
    WINDOW = 512
    CONTEXT = 64
    MODEL = Path(__file__).parent / 'assets' / 'silero_vad.onnx'

    def __init__(self) -> None:
        return _rust.run('asr._SileroVad___init__', globals(), locals())

    def new_state(self) -> dict:
        return _rust.run('asr._SileroVad_new_state', globals(), locals())

    def probs(self, pcm: np.ndarray, state: dict) -> np.ndarray:
        return _rust.run('asr._SileroVad_probs', globals(), locals())
_silero: _SileroVad | None = None
_silero_failed = False

def _get_silero() -> _SileroVad | None:
    return _rust.run('asr._get_silero', globals(), locals())

class EndpointDetector:
    """Решает, закончилась ли фраза, по накопленному PCM 16 кГц."""

    def __init__(self, cfg: AsrCfg) -> None:
        return _rust.run('asr.EndpointDetector___init__', globals(), locals())

    def feed(self, chunk: np.ndarray) -> None:
        return _rust.run('asr.EndpointDetector_feed', globals(), locals())
    _start_window = 0
    SPOTTER_TAIL = 10

    def mark_spotter_end(self) -> None:
        """Станция прислала streamcontrol action=2: до этого шёл 2-секундный буфер с «Алиса»."""
        return _rust.run('asr.EndpointDetector_mark_spotter_end', globals(), locals())

    def has_speech(self) -> bool:
        """Есть ли хоть какие-то окна речи — тихая речь ниже порога не потеряется."""
        return _rust.run('asr.EndpointDetector_has_speech', globals(), locals())

    @property
    def duration_ms(self) -> int:
        return _rust.run('asr.EndpointDetector_duration_ms', globals(), locals())

    def _last_voice(self) -> int | None:
        return _rust.run('asr.EndpointDetector__last_voice', globals(), locals())

    def trailing_quiet_ms(self) -> int | None:
        """Длительность тишины по разметке звука, без сетевой задержки."""
        return _rust.run('asr.EndpointDetector_trailing_quiet_ms', globals(), locals())

    def pause_marker(self) -> tuple[int, int] | None:
        """Граница уверенной речи с учётом тихих слогов. Не завершает запись."""
        return _rust.run('asr.EndpointDetector_pause_marker', globals(), locals())

    def is_end(self) -> bool:
        return _rust.run('asr.EndpointDetector_is_end', globals(), locals())

    def _recover_quiet_speech(self) -> None:
        """At finalization only, recheck weak evidence between 32 ms boundaries."""
        return _rust.run('asr.EndpointDetector__recover_quiet_speech', globals(), locals())
    PAD_MS = 480
    MAX_GAP_MS = 300

    def _windows(self, ms: int) -> int:
        return _rust.run('asr.EndpointDetector__windows', globals(), locals())

    def tail_complete(self, marker: tuple[int, int]) -> bool:
        """Further silence won't lengthen speech_only. Still compare all samples at the endpoint."""
        return _rust.run('asr.EndpointDetector_tail_complete', globals(), locals())

    def speech_only(self, pcm: np.ndarray, pad_ms: int=PAD_MS, max_gap_ms: int=MAX_GAP_MS) -> np.ndarray:
        """Вырезает тишину по разметке VAD: обрезает края и сжимает длинные паузы.

        Модели меньше работы, а в паузах не появляются «призрачные» слова."""
        return _rust.run('asr.EndpointDetector_speech_only', globals(), locals())

class Recognizer:
    """GigaAM локально либо совместимый /audio/transcriptions с локальным резервом."""

    def __init__(self, cfg: AsrCfg, state_dir: str | None=None) -> None:
        return _rust.run('asr.Recognizer___init__', globals(), locals())

    def _load_cloud_state(self) -> None:
        """Пауза облачного ASR переживает рестарт: иначе после каждого деплоя
        первая же фраза снова долбит выключенный облачный тариф."""
        return _rust.run('asr.Recognizer__load_cloud_state', globals(), locals())

    def _save_cloud_state(self) -> None:
        return _rust.run('asr.Recognizer__save_cloud_state', globals(), locals())

    def load(self) -> None:
        return _rust.run('asr.Recognizer_load', globals(), locals())

    def _ensure_gigaam(self) -> None:
        return _rust.run('asr.Recognizer__ensure_gigaam', globals(), locals())

    def _transcribe_gigaam(self, pcm: np.ndarray) -> str:
        return _rust.run('asr.Recognizer__transcribe_gigaam', globals(), locals())

    def _transcribe_local(self, pcm: np.ndarray) -> str:
        return _rust.run('asr.Recognizer__transcribe_local', globals(), locals())

    def _transcribe_openai(self, pcm: np.ndarray) -> str:
        return _rust.run('asr.Recognizer__transcribe_openai', globals(), locals())

    @staticmethod
    def _normalize(pcm: np.ndarray) -> np.ndarray:
        return _rust.run('asr.Recognizer__normalize', globals(), locals())

    def local_variant(self, pcm: np.ndarray, *, pad: int=0, speed: float=1.0) -> str:
        """One local decode of the same recording. No cloud requests or shared state changes."""
        return _rust.run('asr.Recognizer_local_variant', globals(), locals())

    def note_reply(self, reply_ms: int, quiet_ms: int | None) -> None:
        return _rust.run('asr.Recognizer_note_reply', globals(), locals())

    def _recent_replies(self) -> dict:
        return _rust.run('asr.Recognizer__recent_replies', globals(), locals())

    def diagnostics(self) -> dict:
        return _rust.run('asr.Recognizer_diagnostics', globals(), locals())

    def _result(self, start, backend, text, *, prepared=False, stats=None):
        return _rust.run('asr.Recognizer__result', globals(), locals())

    def _remote_text(self, pcm):
        return _rust.run('asr.Recognizer__remote_text', globals(), locals())

    def transcribe_sync(self, pcm: np.ndarray, *, stats=None, start=None) -> str:
        return _rust.run('asr.Recognizer_transcribe_sync', globals(), locals())

    def _note_cloud_failure(self, exc: Exception) -> None:
        return _rust.run('asr.Recognizer__note_cloud_failure', globals(), locals())

    def can_prepare(self) -> bool:
        return _rust.run('asr.Recognizer_can_prepare', globals(), locals())

    async def prepare_local(self, pcm: np.ndarray) -> str:
        """Одно локальное чтение в паузе, без облака, действий и изменений диагностики."""
        return await _rust_wait(_rust.run('asr.Recognizer_prepare_local', globals(), locals()))

    async def prepare_question(self, pcm: np.ndarray) -> str:
        return await _rust_wait(_rust.run('asr.Recognizer_prepare_question', globals(), locals()))

    async def transcribe(self, pcm: np.ndarray, *, prepared: asyncio.Task[str] | None=None, stats: dict | None=None) -> str:
        return await _rust_wait(_rust.run('asr.Recognizer_transcribe', globals(), locals()))

def _quick_question(text: str) -> bool:
    """Узкие формы справочных вопросов. Не ускоряем диктовку, действия и составные фразы."""
    return _rust.run('asr._quick_question', globals(), locals())
_HALLUCINATIONS = ('продолжение следует', 'редактор субтитров', 'спасибо за просмотр', 'подписывайтесь на канал')

def _clean_hallucinations(text: str) -> str:
    return _rust.run('asr._clean_hallucinations', globals(), locals())

def _is_russian(language: str) -> bool:
    return _rust.run('asr._is_russian', globals(), locals())

def _usable_transcript(text: str, language: str) -> str:
    return _rust.run('asr._usable_transcript', globals(), locals())
