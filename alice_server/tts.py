# CPython signatures, imports and data for rust/bridge-compat/src/tts.rs.
"""Синтез речи. Каждый движок отдаёт PCM (float32 моно + частота) для одного предложения;
uniproxy склеивает предложения в непрерывный Ogg/Opus 48 кГц и стримит станции.

Движки:
  f5     — F5-TTS ESpeech с клоном голоса по эталону: отдельный процесс tools/f5_server.py (env_f5)
  edge   — Microsoft Edge TTS (онлайн, без ключа) — запасной
  openai — любой OpenAI-совместимый /audio/speech
"""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import hashlib  # noqa: F401 - exported to Rust
import logging
import re  # noqa: F401 - exported to Rust
import threading  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from pathlib import Path
from urllib.parse import urlsplit  # noqa: F401 - exported to Rust
import numpy as np
from .audio import decode_to_pcm, pcm_to_ogg_opus  # noqa: F401 - exported to Rust
from .config import TtsCfg
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait
log = logging.getLogger('tts')

def _prune_tts_cache(cache_dir, keep_days=30.0, now=None):
    """Удаляет *.npz кэша синтеза старше keep_days; возвращает число удалённых."""
    return _rust.run('tts._prune_tts_cache', globals(), locals())

def _cache_prune_due(writes, every=100):
    """Пора ли чистить кэш: каждые every записей (0 - не пора)."""
    return _rust.run('tts._cache_prune_due', globals(), locals())

class Synthesizer:

    def __init__(self, cfg: TtsCfg, cache_dir: Path) -> None:
        return _rust.run('tts.Synthesizer___init__', globals(), locals())

    def load(self) -> None:
        """Движки сетевые (f5/edge/openai), грузить при старте нечего."""
        return _rust.run('tts.Synthesizer_load', globals(), locals())

    async def warm_local(self) -> tuple[np.ndarray, int] | None:
        """После простоя загружаем голос без проигрывания, кэша фраз и облачного резерва."""
        return await _rust_wait(_rust.run('tts.Synthesizer_warm_local', globals(), locals()))

    async def synth_pcm(self, text: str) -> tuple[np.ndarray, int]:
        return await _rust_wait(_rust.run('tts.Synthesizer_synth_pcm', globals(), locals()))

    async def synth(self, text: str) -> bytes:
        """Целиком в Ogg/Opus (для TTS.Generate и /_say)."""
        return await _rust_wait(_rust.run('tts.Synthesizer_synth', globals(), locals()))

    def _voice_id(self) -> str:
        return _rust.run('tts.Synthesizer__voice_id', globals(), locals())

    async def _edge(self, text: str) -> tuple[np.ndarray, int]:
        return await _rust_wait(_rust.run('tts.Synthesizer__edge', globals(), locals()))

    async def _openai(self, text: str, base_url: str) -> tuple[np.ndarray, int]:
        return await _rust_wait(_rust.run('tts.Synthesizer__openai', globals(), locals()))
_UNITS = {'%': ' процентов', '°C': ' градусов', '°': ' градусов', 'км/ч': ' километров в час', '&': ' и '}

def _prepare(text: str) -> str:
    return _rust.run('tts._prepare', globals(), locals())
