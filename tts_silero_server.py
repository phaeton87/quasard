# CPython signatures, imports and data for rust/bridge-compat/src/tts_silero_server.rs.
"""OpenAI-совместимый /v1/audio/speech поверх Silero v5 (ru), локально.

Запуск:  .venv\\Scripts\\python.exe tts_silero_server.py  (порт 8778)
quasard использует его при [tts] engine = "openai", base_url = "http://127.0.0.1:8778/v1".
"""
from __future__ import annotations
from contextlib import nullcontext  # noqa: F401 - exported to Rust
import io  # noqa: F401 - exported to Rust
import os
import sys
import soundfile as sf  # noqa: F401 - exported to Rust
import torch  # noqa: F401 - exported to Rust
import uvicorn
from fastapi import FastAPI
from fastapi.responses import Response
from pydantic import BaseModel
import kolonka_native as _rust
if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8')
SPEAKER = os.environ.get('SILERO_SPEAKER', 'kseniya')
SAMPLE_RATE = 48000
_model = None
app = FastAPI()

class SpeechIn(BaseModel):
    model: str = 'silero'
    input: str = ''
    voice: str = SPEAKER
    response_format: str = 'wav'
    speed: float = 1.0

def _load():
    return _rust.run('tts_silero_server._load', globals(), locals())

@app.get('/health')
def health() -> dict:
    return _rust.run('tts_silero_server.health', globals(), locals())

@app.post('/v1/audio/speech')
def speech(body: SpeechIn) -> Response:
    return _rust.run('tts_silero_server.speech', globals(), locals())
if __name__ == '__main__':
    _load()
    uvicorn.run(app, host='127.0.0.1', port=8778, log_level='info')
