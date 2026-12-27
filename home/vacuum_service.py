# CPython signatures, imports and data for rust/bridge-compat/src/vacuum_service.rs.
"""Roborock на localhost:9086, в отдельном окружении от голосового моста."""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import os
import re  # noqa: F401 - exported to Rust
from contextlib import asynccontextmanager
from pathlib import Path
from typing import Literal
from fastapi import FastAPI, HTTPException  # noqa: F401 - exported to Rust
from pydantic import BaseModel
from roborock.data.containers import UserData  # noqa: F401 - exported to Rust
from roborock.devices.device_manager import UserParams, create_device_manager  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait
log = logging.getLogger('kolonka.vacuum')
ACCOUNT = Path(os.environ.get('ROBOROCK_ACCOUNT', '/opt/kolonka/home/roborock-account.json'))
MODEL = 'roborock.vacuum.a144'
ALIASES = {'коридор': 'коридор', 'кабинет': 'кабинет', 'прихожая': 'прихожая', 'прихожую': 'прихожая', 'кухня': 'кухня', 'кухню': 'кухня', 'спальня': 'спальня', 'спальню': 'спальня', 'гостиная': 'гостиная', 'гостиную': 'гостиная'}

def room_name(name: str) -> str | None:
    return _rust.run('vacuum_service.room_name', globals(), locals())

class CleanRequest(BaseModel):
    room: Literal['коридор', 'кабинет', 'прихожая', 'кухня', 'спальня', 'гостиная', 'все']
    mode: Literal['vacuum', 'mop']

class Controller:

    def __init__(self) -> None:
        return _rust.run('vacuum_service.Controller___init__', globals(), locals())

    async def connect(self) -> None:
        return await _rust_wait(_rust.run('vacuum_service.Controller_connect', globals(), locals()))

    async def refresh_rooms(self) -> None:
        return await _rust_wait(_rust.run('vacuum_service.Controller_refresh_rooms', globals(), locals()))

    async def status(self) -> dict:
        return await _rust_wait(_rust.run('vacuum_service.Controller_status', globals(), locals()))

    async def clean(self, request: CleanRequest) -> dict:
        return await _rust_wait(_rust.run('vacuum_service.Controller_clean', globals(), locals()))

    async def close(self) -> None:
        return await _rust_wait(_rust.run('vacuum_service.Controller_close', globals(), locals()))

    async def control(self, action: str) -> dict:
        return await _rust_wait(_rust.run('vacuum_service.Controller_control', globals(), locals()))
controller = Controller()

@asynccontextmanager
async def lifespan(app):
    _job = _rust.run('vacuum_service.lifespan', globals(), locals())
    _value = _failure = None
    while True:
        _kind, _item = _job.step(_value, _failure)
        if not _kind:
            return
        _failure = None
        try:
            if _kind == 1:
                _value = await _item
            else:
                _value = (yield _item)
        except BaseException as _error:
            _value, _failure = (None, _error)
app = FastAPI(lifespan=lifespan)

@app.get('/status')
async def status():
    return await _rust_wait(_rust.run('vacuum_service.status', globals(), locals()))

@app.post('/clean')
async def clean(request: CleanRequest):
    return await _rust_wait(_rust.run('vacuum_service.clean', globals(), locals()))

@app.post('/pause')
async def pause():
    return await _rust_wait(_rust.run('vacuum_service.pause', globals(), locals()))

async def control(action: str):
    return await _rust_wait(_rust.run('vacuum_service.control', globals(), locals()))

@app.post('/stop')
async def stop():
    return await _rust_wait(_rust.run('vacuum_service.stop', globals(), locals()))

@app.post('/resume')
async def resume():
    return await _rust_wait(_rust.run('vacuum_service.resume', globals(), locals()))

@app.post('/dock')
async def dock():
    return await _rust_wait(_rust.run('vacuum_service.dock', globals(), locals()))
