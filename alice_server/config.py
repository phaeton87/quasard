# CPython signatures, imports and data for rust/bridge-compat/src/config.rs.
"""Конфигурация: config.toml в корне проекта + переопределение через переменные окружения.

Переменная окружения ALICE_<СЕКЦИЯ>_<КЛЮЧ> перекрывает значение из файла,
например ALICE_LLM_BASE_URL=http://127.0.0.1:11434/v1.
"""
from __future__ import annotations
import os
import tomllib  # noqa: F401 - exported to Rust
from dataclasses import dataclass, field, fields  # noqa: F401 - exported to Rust
from pathlib import Path
from functools import partial
import kolonka_native as _rust
ROOT = Path(__file__).resolve().parent.parent

@dataclass
class ServerCfg:
    host: str = '0.0.0.0'
    https_port: int = 443
    http_port: int = 80
    certfile: str = 'certs/server.crt'
    keyfile: str = 'certs/server.key'
    public_uniproxy_url: str = ''
    data_dir: str = 'data'
    log_level: str = 'INFO'
    log_traffic: bool = True

@dataclass
class AsrCfg:
    engine: str = 'gigaam'
    model: str = 'v3_e2e_rnnt'
    device: str = 'auto'
    language: str = 'ru'
    base_url: str = 'http://127.0.0.1:8000/v1'
    api_key: str = 'none'
    local_model: str = 'v3_e2e_rnnt'
    vad_silence_ms: int = 700
    vad_threshold: float = 0.5
    vad_energy_db: float = -68.0
    max_utterance_ms: int = 10000
    no_speech_timeout_ms: int = 5000
    partial_interval_ms: int = 300
    cloud_timeout_s: float = 10.0
    cloud_connect_timeout_s: float = 2.0
    quick_questions: bool = False
    preview_questions: bool = False
    preload_local: bool = False
    direct_weights: bool = False
    compact_weights: bool = False

@dataclass
class LlmCfg:
    base_url: str = 'https://api.groq.com/openai/v1'
    api_key: str = ''
    model: str = 'qwen/qwen3.8-27b'
    temperature: float = 0.6
    max_tokens: int = 400
    timeout_s: float = 60.0
    first_token_timeout: float = 8.0
    fallback_first_token_timeout: float = 15.0
    fallback_window_s: float = 60.0
    history_turns: int = 8
    history_ttl_s: int = 300
    extra_body: dict = field(default_factory=partial(dict, reasoning_effort='none'))
    listen_after_question: bool = True
    fallback_base_url: str = ''
    fallback_model: str = ''
    fallback_api_key: str = ''
    preload_fallback: bool = False
    reuse_warmup: bool = False
    local_race_ms: int = 0
    plan_base_url: str = 'http://127.0.0.1:11434/v1'
    plan_model: str = ''
    plan_timeout_s: float = 10.0
    semantic_commands: bool = False
    hold_response_ms: int = 250
    system_prompt_file: str = 'system_prompt.txt'
    system_prompt: str = 'Ты — голосовой ассистент Алиса в умной колонке. Отвечай по-русски, коротко и по делу (1–3 предложения), разговорным языком. Никакой разметки, списков, эмодзи и ссылок — текст будет озвучен синтезатором речи. Числа и единицы пиши так, как их произносят.'

@dataclass
class TtsCfg:
    engine: str = 'f5'
    voice: str = 'ru-RU-SvetlanaNeural'
    rate: str = '+0%'
    f5_url: str = 'http://127.0.0.1:8777/v1'
    f5_voice_id: str = 'ref_voice_1'
    base_url: str = 'http://127.0.0.1:8880/v1'
    api_key: str = 'none'
    openai_model: str = 'tts-1'
    preload_local: bool = False
    fallback_base_url: str = ''
    cache: bool = True

@dataclass
class MusicCfg:
    enabled: bool = True
    token: str = ''
    quality: str = 'high'

@dataclass
class MemoryCfg:
    """Долговременная память: локальные эмбеддинги через Ollama /api/embed."""
    enabled: bool = True
    embed_url: str = 'http://127.0.0.1:11434'
    embed_model: str = 'bge-m3'
    embed_timeout: float = 10.0

@dataclass
class DeviceCfg:
    """Что отвечаем станции в ответах quasar/oauth, если нет захваченных из HAR данных."""
    name: str = 'Яндекс Станция'
    uid: int = 100000001
    display_name: str = 'Пользователь'
    latitude: float = 55.7558
    longitude: float = 37.6173
    timezone: str = 'Europe/Moscow'
    timezone_offset_sec: int = 10800

@dataclass
class Config:
    server: ServerCfg = field(default_factory=ServerCfg)
    asr: AsrCfg = field(default_factory=AsrCfg)
    llm: LlmCfg = field(default_factory=LlmCfg)
    tts: TtsCfg = field(default_factory=TtsCfg)
    music: MusicCfg = field(default_factory=MusicCfg)
    memory: MemoryCfg = field(default_factory=MemoryCfg)
    device: DeviceCfg = field(default_factory=DeviceCfg)

    @property
    def data_path(self) -> Path:
        return _rust.run('config.Config_data_path', globals(), locals())

    def resolve(self, path: str) -> Path:
        return _rust.run('config.Config_resolve', globals(), locals())

def _coerce(value: str, typ):
    return _rust.run('config._coerce', globals(), locals())

def load_config(path: str | os.PathLike | None=None) -> Config:
    return _rust.run('config.load_config', globals(), locals())
