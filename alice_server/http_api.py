# CPython signatures, imports and data for rust/bridge-compat/src/http_api.rs.
"""HTTP-эндпоинты Яндекса, к которым ходит станция при старте.

Маршрутизация по пути; хост берётся из заголовка Host или из префикса пути
(/quasar.yandex.net/register — так проксирует nginx из v3rt3p/https-proxy).
"""
from __future__ import annotations
import base64  # noqa: F401 - exported to Rust
import hashlib  # noqa: F401 - exported to Rust
import hmac  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import secrets  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from urllib.parse import parse_qs  # noqa: F401 - exported to Rust
from fastapi import APIRouter, Request
from fastapi.responses import JSONResponse, Response  # noqa: F401 - exported to Rust
from .config import Config
from .native import core  # noqa: F401 - exported to Rust
from .store import Store
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait

def _make__jwt_hs256_b64(_env):

    def b64(b: bytes) -> str:
        return _rust.run('http_api._jwt_hs256_b64', globals(), locals(), _env)
    return b64

def _make_build_router_form(_env):

    async def form(request: Request) -> dict[str, str]:
        return await _rust_wait(_rust.run('http_api.build_router_form', globals(), locals(), _env))
    return form

def _make_build_router_generate_204(_env):

    async def generate_204():
        return await _rust_wait(_rust.run('http_api.build_router_generate_204', globals(), locals(), _env))
    return generate_204

def _make_build_router_oauth_token(_env):

    async def oauth_token(request: Request):
        return await _rust_wait(_rust.run('http_api.build_router_oauth_token', globals(), locals(), _env))
    return oauth_token

def _make_build_router_startup(_env):

    async def startup(request: Request):
        return await _rust_wait(_rust.run('http_api.build_router_startup', globals(), locals(), _env))
    return startup

def _make_build_router_appmetrica_report(_env):

    async def appmetrica_report():
        return await _rust_wait(_rust.run('http_api.build_router_appmetrica_report', globals(), locals(), _env))
    return appmetrica_report

def _make_build_router_clck_batch(_env):

    async def clck_batch():
        return await _rust_wait(_rust.run('http_api.build_router_clck_batch', globals(), locals(), _env))
    return clck_batch

def _make_build_router_register(_env):

    async def register(request: Request):
        return await _rust_wait(_rust.run('http_api.build_router_register', globals(), locals(), _env))
    return register

def _make_build_router_check_updates(_env):

    async def check_updates():
        return await _rust_wait(_rust.run('http_api.build_router_check_updates', globals(), locals(), _env))
    return check_updates

def _make_build_router_push_subscribe(_env):

    async def push_subscribe():
        return await _rust_wait(_rust.run('http_api.build_router_push_subscribe', globals(), locals(), _env))
    return push_subscribe

def _make_build_router_device_list(_env):

    async def device_list(request: Request):
        return await _rust_wait(_rust.run('http_api.build_router_device_list', globals(), locals(), _env))
    return device_list

def _make_build_router_tv_updates(_env):

    async def tv_updates():
        return await _rust_wait(_rust.run('http_api.build_router_tv_updates', globals(), locals(), _env))
    return tv_updates

def _make_build_router_allow_update(_env):

    async def allow_update():
        return await _rust_wait(_rust.run('http_api.build_router_allow_update', globals(), locals(), _env))
    return allow_update

def _make_build_router_get_sync_info(_env):

    async def get_sync_info(request: Request):
        return await _rust_wait(_rust.run('http_api.build_router_get_sync_info', globals(), locals(), _env))
    return get_sync_info

def _make_build_router_get_timezone(_env):

    async def get_timezone():
        return await _rust_wait(_rust.run('http_api.build_router_get_timezone', globals(), locals(), _env))
    return get_timezone

def _make_build_router_get_user_details(_env):

    async def get_user_details():
        return await _rust_wait(_rust.run('http_api.build_router_get_user_details', globals(), locals(), _env))
    return get_user_details

def _make_build_router_update_device_state(_env):

    async def update_device_state(request: Request):
        return await _rust_wait(_rust.run('http_api.build_router_update_device_state', globals(), locals(), _env))
    return update_device_state

def _make_build_router_glagol_token(_env):

    async def glagol_token(request: Request):
        return await _rust_wait(_rust.run('http_api.build_router_glagol_token', globals(), locals(), _env))
    return glagol_token

def _make_build_router__check_jwt(_env):

    def _check_jwt(token: str) -> bool:
        return _rust.run('http_api.build_router__check_jwt', globals(), locals(), _env)
    return _check_jwt

def _make_build_router_glagol_check_token(_env):

    async def glagol_check_token(request: Request):
        return await _rust_wait(_rust.run('http_api.build_router_glagol_check_token', globals(), locals(), _env))
    return glagol_check_token

def _make_build_router_glagol_check_token_v2(_env):

    async def glagol_check_token_v2(request: Request):
        return await _rust_wait(_rust.run('http_api.build_router_glagol_check_token_v2', globals(), locals(), _env))
    return glagol_check_token_v2
log = logging.getLogger('http')
KNOWN_HOSTS = ('quasar.yandex.net', 'quasar.yandex.ru', 'oauth.yandex.ru', 'login.yandex.ru', 'mobileproxy.passport.yandex.net', 'startup.mobile.yandex.net', 'report.appmetrica.yandex.net', 'clck.yandex.net', 'uniproxy.alice.yandex.net', 'uniproxy-quic.alice.yandex.net', 'push.yandex.ru', 'scbh.yandex.net', 'rpc.alice.yandex.net', 'analytics.mobile.yandex.net', 'updater.mobile.yandex.net')

class HostPrefixMiddleware:
    """ASGI: /<host>/path -> /path, запоминает хост в scope['alice_host']."""

    def __init__(self, app) -> None:
        return _rust.run('http_api.HostPrefixMiddleware___init__', globals(), locals())

    async def __call__(self, scope, receive, send):
        return await _rust_wait(_rust.run('http_api.HostPrefixMiddleware___call__', globals(), locals()))

def _jwt_hs256(claims: dict, key: bytes) -> str:
    return _rust.run('http_api._jwt_hs256', globals(), locals())

def build_router(cfg: Config, store: Store) -> APIRouter:
    return _rust.run('http_api.build_router', globals(), locals())

async def fallback(request: Request) -> Response:
    """Всё неизвестное логируем и отвечаем «ок», чтобы станция не зависала на ретраях."""
    return await _rust_wait(_rust.run('http_api.fallback', globals(), locals()))
