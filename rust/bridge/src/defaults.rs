//! Built-in configuration. Environment overrides are applied after TOML.
pub const DEFAULTS: &str = r##"{
  "server": {
    "host": "0.0.0.0",
    "https_port": 443,
    "http_port": 80,
    "certfile": "certs/server.crt",
    "keyfile": "certs/server.key",
    "public_uniproxy_url": "",
    "data_dir": "data",
    "log_level": "INFO",
    "log_traffic": true
  },
  "asr": {
    "engine": "gigaam",
    "model": "v3_e2e_rnnt",
    "device": "auto",
    "language": "ru",
    "base_url": "http://127.0.0.1:8000/v1",
    "api_key": "none",
    "local_model": "v3_e2e_rnnt",
    "vad_silence_ms": 700,
    "vad_threshold": 0.5,
    "vad_energy_db": -68.0,
    "max_utterance_ms": 10000,
    "no_speech_timeout_ms": 5000,
    "partial_interval_ms": 300,
    "cloud_timeout_s": 10.0,
    "cloud_connect_timeout_s": 2.0,
    "quick_questions": false,
    "preview_questions": false,
    "preload_local": false,
    "direct_weights": false,
    "compact_weights": false
  },
  "llm": {
    "base_url": "https://api.groq.com/openai/v1",
    "api_key": "",
    "model": "qwen/qwen3.8-27b",
    "temperature": 0.6,
    "max_tokens": 400,
    "timeout_s": 60.0,
    "first_token_timeout": 8.0,
    "fallback_first_token_timeout": 15.0,
    "fallback_window_s": 60.0,
    "history_turns": 8,
    "history_ttl_s": 300,
    "extra_body": {
      "reasoning_effort": "none"
    },
    "listen_after_question": true,
    "fallback_base_url": "",
    "fallback_model": "",
    "fallback_api_key": "",
    "preload_fallback": false,
    "reuse_warmup": false,
    "local_race_ms": 0,
    "plan_base_url": "http://127.0.0.1:11434/v1",
    "plan_model": "",
    "plan_timeout_s": 10.0,
    "semantic_commands": false,
    "hold_response_ms": 250,
    "system_prompt_file": "system_prompt.txt",
    "system_prompt": "Ты — голосовой ассистент Алиса в умной колонке. Отвечай по-русски, коротко и по делу (1–3 предложения), разговорным языком. Никакой разметки, списков, эмодзи и ссылок — текст будет озвучен синтезатором речи. Числа и единицы пиши так, как их произносят."
  },
  "tts": {
    "engine": "f5",
    "voice": "ru-RU-SvetlanaNeural",
    "rate": "+0%",
    "f5_url": "http://127.0.0.1:8777/v1",
    "f5_voice_id": "ref_voice_1",
    "base_url": "http://127.0.0.1:8880/v1",
    "api_key": "none",
    "openai_model": "tts-1",
    "preload_local": false,
    "fallback_base_url": "",
    "cache": true
  },
  "music": {
    "enabled": true,
    "token": "",
    "quality": "high"
  },
  "memory": {
    "enabled": true,
    "embed_url": "http://127.0.0.1:11434",
    "embed_model": "bge-m3",
    "embed_timeout": 10.0
  },
  "device": {
    "name": "Яндекс Станция",
    "uid": 100000001,
    "display_name": "Пользователь",
    "latitude": 55.7558,
    "longitude": 37.6173,
    "timezone": "Europe/Moscow",
    "timezone_offset_sec": 10800
  }
}"##;
