# CPython signatures, imports and data for rust/panel/src/assistant_panel.rs.
"""Панель телефона. Вход по логину и паролю; данные только после входа."""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import hashlib  # noqa: F401 - exported to Rust
import hmac  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import re
import smtplib  # noqa: F401 - exported to Rust
from contextlib import aclosing  # noqa: F401 - exported to Rust
from datetime import datetime  # noqa: F401 - exported to Rust
from email.message import EmailMessage  # noqa: F401 - exported to Rust
import secrets  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from pathlib import Path  # noqa: F401 - exported to Rust
from urllib.parse import urlparse  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
from fastapi import APIRouter, HTTPException, Request, Response  # noqa: F401 - exported to Rust
from fastapi.responses import FileResponse, HTMLResponse, StreamingResponse  # noqa: F401 - exported to Rust
from . import agenda, assistant_calendar, chat, command_plan, intents, maintenance, phrases, voice_intent, webtools  # noqa: F401 - exported to Rust
from .llm import FLASH_EFFORTS, FLASH_FIRST_PHRASE_S, PanelTurn, clean_for_speech, supports_flash_reasoning  # noqa: F401 - exported to Rust
from .scenario_parse import parse as parse_scenario  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make__cache_bust_callback(_env):

    def callback(m):
        return _rust.run('assistant_panel._cache_bust_callback', globals(), locals(), _env)
    return callback

def _make__today_local_callback_2(_env):

    def callback_2(t):
        return _rust.run('assistant_panel._today_local_callback_2', globals(), locals(), _env)
    return callback_2

def _make__chat_events_run(_env):

    async def run():
        return await _rust_wait(_rust.run('assistant_panel._chat_events_run', globals(), locals(), _env))
    return run

def _make_router_role_of(_env):

    def role_of(device):
        return _rust.run('assistant_panel.router_role_of', globals(), locals(), _env)
    return role_of

def _make_router_identity(_env):

    def identity(request):
        return _rust.run('assistant_panel.router_identity', globals(), locals(), _env)
    return identity

def _make_router_chat_effort(_env):

    def chat_effort(account):
        return _rust.run('assistant_panel.router_chat_effort', globals(), locals(), _env)
    return chat_effort

def _make_router_settings_device(_env):

    def settings_device(device):
        """Колонка и панель должны читать одни и те же настройки дома: ключ — станция,
            а не псевдо-аккаунт панели; иначе галочка в панели не действует на announcements."""
        return _rust.run('assistant_panel.router_settings_device', globals(), locals(), _env)
    return settings_device

def _make_router_index(_env):

    async def index():
        return await _rust_wait(_rust.run('assistant_panel.router_index', globals(), locals(), _env))
    return index

def _make_router_static(_env):

    async def static(name: str):
        return await _rust_wait(_rust.run('assistant_panel.router_static', globals(), locals(), _env))
    return static

def _make_router_login(_env):

    async def login(request: Request, response: Response):
        return await _rust_wait(_rust.run('assistant_panel.router_login', globals(), locals(), _env))
    return login

def _make_router_users_list(_env):

    async def users_list(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_users_list', globals(), locals(), _env))
    return users_list

def _make_router_users_manage(_env):

    async def users_manage(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_users_manage', globals(), locals(), _env))
    return users_manage

def _make_router__set_password(_env):

    def _set_password(username: str, password: str) -> None:
        return _rust.run('assistant_panel.router__set_password', globals(), locals(), _env)
    return _set_password

def _make_router_profile(_env):

    async def profile(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_profile', globals(), locals(), _env))
    return profile

def _make_router_profile_update(_env):

    async def profile_update(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_profile_update', globals(), locals(), _env))
    return profile_update

def _make_router_profile_password(_env):

    async def profile_password(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_profile_password', globals(), locals(), _env))
    return profile_password

def _make_router_recover_send(_env):

    async def recover_send(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_recover_send', globals(), locals(), _env))
    return recover_send

def _make_router_recover_page(_env):

    async def recover_page(token: str):
        return await _rust_wait(_rust.run('assistant_panel.router_recover_page', globals(), locals(), _env))
    return recover_page

def _make_router_recover_reset(_env):

    async def recover_reset(token: str, request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_recover_reset', globals(), locals(), _env))
    return recover_reset

def _make_router_pair_gone(_env):

    async def pair_gone():
        return await _rust_wait(_rust.run('assistant_panel.router_pair_gone', globals(), locals(), _env))
    return pair_gone

def _make_router_data(_env):

    async def data(request: Request, response: Response):
        return await _rust_wait(_rust.run('assistant_panel.router_data', globals(), locals(), _env))
    return data

def _make_router_today(_env):

    async def today(request: Request, response: Response):
        return await _rust_wait(_rust.run('assistant_panel.router_today', globals(), locals(), _env))
    return today

def _make_router_events(_env, _default_1, _default_2):

    async def events(request: Request, kind: str=_default_1, limit: int=_default_2):
        return await _rust_wait(_rust.run('assistant_panel.router_events', globals(), locals(), _env))
    return events

def _make_router_pet(_env):

    async def pet(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_pet', globals(), locals(), _env))
    return pet

def _make_router_weekly(_env):

    async def weekly(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_weekly', globals(), locals(), _env))
    return weekly

def _make_router_diag__vacuum_probe(_env):

    async def _vacuum_probe():
        return await _rust_wait(_rust.run('assistant_panel.router_diag__vacuum_probe', globals(), locals(), _env))
    return _vacuum_probe

def _make_router_diag__lotok_probe(_env):

    async def _lotok_probe():
        return await _rust_wait(_rust.run('assistant_panel.router_diag__lotok_probe', globals(), locals(), _env))
    return _lotok_probe

def _make_router_diag__emby_probe(_env):

    async def _emby_probe():
        return await _rust_wait(_rust.run('assistant_panel.router_diag__emby_probe', globals(), locals(), _env))
    return _emby_probe

def _make_router_diag__tv_probe(_env):

    async def _tv_probe():
        return await _rust_wait(_rust.run('assistant_panel.router_diag__tv_probe', globals(), locals(), _env))
    return _tv_probe

def _make_router_diag(_env):

    async def diag(request: Request, response: Response):
        return await _rust_wait(_rust.run('assistant_panel.router_diag', globals(), locals(), _env))
    return diag

def _make_router_item(_env):

    async def item(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_item', globals(), locals(), _env))
    return item

def _make_router_undo_item(_env):

    async def undo_item(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_undo_item', globals(), locals(), _env))
    return undo_item

def _make_router_edit_note(_env):

    async def edit_note(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_edit_note', globals(), locals(), _env))
    return edit_note

def _make_router_job(_env):

    async def job(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_job', globals(), locals(), _env))
    return job

def _make_router_settings(_env):

    async def settings(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_settings', globals(), locals(), _env))
    return settings

def _make_router_scenario_parse(_env):

    async def scenario_parse(request: Request):
        """Разбор свободной фразы. Ничего не исполняет и не сохраняет."""
        return await _rust_wait(_rust.run('assistant_panel.router_scenario_parse', globals(), locals(), _env))
    return scenario_parse

def _make_router_scenario_run(_env):

    async def scenario_run(request: Request):
        """Явный запуск сохранённого сценария; отдельно от разбора и сохранения."""
        return await _rust_wait(_rust.run('assistant_panel.router_scenario_run', globals(), locals(), _env))
    return scenario_run

def _make_router_scenario_runs(_env):

    async def scenario_runs(request: Request):
        """Отложенные запуски сценария: что сервер реально знает о каждом задании.

            Состояния берутся из журнала заданий: ожидает/выполняется/выполнено/отменено/
            ошибка/пропущено при простое (пометка mark_missed). Ничего не выполняется.
            """
        return await _rust_wait(_rust.run('assistant_panel.router_scenario_runs', globals(), locals(), _env))
    return scenario_runs

def _make_router_scenario_cancel(_env):

    async def scenario_cancel(request: Request):
        """Отменить конкретный ожидающий отложенный шаг. Сценарий и другие запуски не трогает."""
        return await _rust_wait(_rust.run('assistant_panel.router_scenario_cancel', globals(), locals(), _env))
    return scenario_cancel

def _make_router_workspace_tasks(_env):

    async def workspace_tasks(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_workspace_tasks', globals(), locals(), _env))
    return workspace_tasks

def _make_router_plan_action(_env):

    async def plan_action(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_plan_action', globals(), locals(), _env))
    return plan_action

def _make_router_memory_action(_env):

    async def memory_action(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_memory_action', globals(), locals(), _env))
    return memory_action

def _make_router_history_action(_env):

    async def history_action(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_history_action', globals(), locals(), _env))
    return history_action

def _make_router_chat_action(_env):

    async def chat_action(request: Request):
        return await _rust_wait(_rust.run('assistant_panel.router_chat_action', globals(), locals(), _env))
    return chat_action

def _make_router_ask_produce(_env):

    async def produce(emit):
        return await _rust_wait(_rust.run('assistant_panel.router_ask_produce', globals(), locals(), _env))
    return produce

def _make_router_ask(_env):

    async def ask(request: Request):
        """Чат с помощником из панели: те же интенты и диалог, что у колонки."""
        return await _rust_wait(_rust.run('assistant_panel.router_ask', globals(), locals(), _env))
    return ask

def _make_router_route_ask_respond(_env):

    async def respond():
        return await _rust_wait(_rust.run('assistant_panel.router_route_ask_respond', globals(), locals(), _env))
    return respond

def _make_router_route_ask(_env):

    async def route_ask(request, device, data, text, effort):
        return await _rust_wait(_rust.run('assistant_panel.router_route_ask', globals(), locals(), _env))
    return route_ask

def _make_router_stream_response_respond(_env):

    async def respond(emit):
        return await _rust_wait(_rust.run('assistant_panel.router_stream_response_respond', globals(), locals(), _env))
    return respond

def _make_router_stream_response(_env, _default_1):

    def stream_response(request, data, device, text, effort, prompt=_default_1):
        return _rust.run('assistant_panel.router_stream_response', globals(), locals(), _env)
    return stream_response

def _make_router_chat_reply(_env, _default_1, _default_2):

    async def chat_reply(request, data, device, text, effort, *, emit=_default_1, prompt=_default_2):
        return await _rust_wait(_rust.run('assistant_panel.router_chat_reply', globals(), locals(), _env))
    return chat_reply

def _make_router_finish_ask(_env, _default_1, _default_2):

    async def finish_ask(request, data, device, text, answer, degraded, *, formatted=_default_1, meta=_default_2):
        return await _rust_wait(_rust.run('assistant_panel.router_finish_ask', globals(), locals(), _env))
    return finish_ask

def _make_router_logout(_env):

    async def logout(request: Request, response: Response):
        return await _rust_wait(_rust.run('assistant_panel.router_logout', globals(), locals(), _env))
    return logout
_URL_RE = re.compile('https?://\\S+')
SCENE_ACTIONS = ('tv_off', 'tv_on', 'music_off', 'music_on', 'vacuum_all', 'vacuum_mop_all', 'vacuum_dock', 'lotok_clean', 'lotok_flatten')
_SECRET_RE = re.compile('\\b[A-Za-z0-9_\\-]{24,}\\b')
_PANEL_VERSION_RE = re.compile('PANEL_VERSION = "([^"]+)"')
_NOTE_REVISION_RE = re.compile('[0-9a-f]{64}')
_ITEM_UNDO_TOKEN = re.compile('[A-Za-z0-9_-]{32}')
_ITEM_UNDO_TTL = 90

def _note_revision(title, value):
    """Stable revision for both note fields, including notes edited by voice."""
    return _rust.run('assistant_panel._note_revision', globals(), locals())

def _cache_bust(html: str) -> str:
    """?v= для panel_app.js берём из самого asset: релиз меняет URL, тёплый кэш не стареет."""
    return _rust.run('assistant_panel._cache_bust', globals(), locals())
_TODAY_CACHE: dict[str, tuple[float, dict]] = {}
_TODAY_TTL = 60.0

def preserve_scenario_delays(old_list, clean_list):
    """Клиенты пересобирают сценарии без неизвестных полей — задержки сохраняем по названию.
    Явно переданные задержки (поле delays от нового клиента) не переносим и не трогаем.
    Старый клиент переименовал сценарий (имя исчезло, шаги те же) — задержку переносим;
    при нескольких одинаковых совпадениях — ValueError: явный отказ без записи."""
    return _rust.run('assistant_panel.preserve_scenario_delays', globals(), locals())

async def _today_payload(assistant, device: str) -> dict:
    """Карточка «Сегодня»: расписание заданий, счётчики записей, погода и календарь.

    Внешние источники (погода, ICS) деградируют молча: карточка остаётся полезной без них.
    """
    return await _rust_wait(_rust.run('assistant_panel._today_payload', globals(), locals()))

def _station_status(assistant, device):
    """Report one live household connection without exposing station IDs."""
    return _rust.run('assistant_panel._station_status', globals(), locals())

def _today_local(assistant, device):
    return _rust.run('assistant_panel._today_local', globals(), locals())

def _plural(n, one, few, many):
    return _rust.run('assistant_panel._plural', globals(), locals())

def _scrub(text: str) -> str:
    """Прятать ссылки и длинные токены в диагностических строках."""
    return _rust.run('assistant_panel._scrub', globals(), locals())

async def _capture(*args: str) -> str:
    return await _rust_wait(_rust.run('assistant_panel._capture', globals(), locals()))

async def _services() -> dict:
    return await _rust_wait(_rust.run('assistant_panel._services', globals(), locals()))

async def _recent_errors() -> list:
    return await _rust_wait(_rust.run('assistant_panel._recent_errors', globals(), locals()))
log = logging.getLogger(__name__)
MAIL_FROM = 'no-reply@ssh24.ru'
SMTP_HOST = '127.0.0.1'
SMTP_PORT = 25
DECOY_SALT = 'ab' * 16

def _hash(password: str, salt: str) -> str:
    return _rust.run('assistant_panel._hash', globals(), locals())

def _send_mail(to: str, subject: str, body: str) -> bool:
    return _rust.run('assistant_panel._send_mail', globals(), locals())
_RECOVER_PAGE = '<!doctype html>\n<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">\n<title>Новый пароль — Колонка</title>\n<style>\nbody{margin:0;background:#efece6;color:#191714;font:16px/1.45 system-ui,sans-serif;\n display:flex;align-items:center;justify-content:center;min-height:100vh;padding:16px}\n.card{background:#f7f5f0;border:1px solid #d8d3c9;border-radius:14px;padding:28px;max-width:420px;width:100%}\nh1{font-size:20px;margin:0 0 8px}p{color:#57534b;margin:8px 0}\ninput{width:100%;box-sizing:border-box;padding:10px 12px;margin:10px 0;border:1px solid #d8d3c9;\n border-radius:8px;font:inherit;background:#fff;color:#191714}\nbutton{width:100%;padding:11px;border:0;border-radius:8px;background:#191714;color:#efece6;font:inherit;cursor:pointer}\n.err{color:#a03b3b}\n</style></head><body><div class="card">\n<h1>Новый пароль</h1>\n__BODY__\n</div></body></html>'
_RECOVER_OK = '<p>Ссылка действительна. Задай новый пароль.</p>\n<input id="p1" type="password" placeholder="Новый пароль">\n<button onclick="reset()">Сохранить пароль</button>\n<p id="msg" class="err"></p>\n<script>\nasync function reset() {\n  const r = await fetch(location.pathname, {method: "POST", headers: {"Content-Type": "application/json"},\n    body: JSON.stringify({password: document.getElementById("p1").value})});\n  const d = await r.json();\n  document.getElementById("msg").textContent = r.ok ? "" : (d.detail || "Ошибка");\n  if (r.ok) { document.getElementById("msg").textContent = ""; document.querySelector(".card").innerHTML =\n    "<h1>Готово</h1><p>Пароль изменён. Входи по новому паролю.</p>"; }\n}\n</script>'
_RECOVER_BAD = '<p class="err">Ссылка истекла или неверна. Запроси новую на странице входа.</p>'

def _recover_html(token: str, valid: bool) -> str:
    return _rust.run('assistant_panel._recover_html', globals(), locals())

def _ensure_admin(assistant) -> None:
    """Первый пуск заводит админа; пароль живёт в файле рядом с базой, не в журнале."""
    return _rust.run('assistant_panel._ensure_admin', globals(), locals())

def _station_queue(assistant, device):
    """Read the same live session as the voice command. Never predict a queue."""
    return _rust.run('assistant_panel._station_queue', globals(), locals())

async def _waiting_json(produce, interval=15):
    """Keep the proxy connection alive without streaming private reasoning.

    Leading whitespace is legal JSON. Stop the upstream task when the browser
    aborts the response, including clients that leave while Flash is thinking.
    """
    _job = _rust.run('assistant_panel._waiting_json', globals(), locals())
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

async def _chat_events(produce, interval=15):
    """One HTTP response per question. A bounded queue lets slow browsers exert backpressure."""
    _job = _rust.run('assistant_panel._chat_events', globals(), locals())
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

def _responder(turn):
    return _rust.run('assistant_panel._responder', globals(), locals())

def router(assistant):
    return _rust.run('assistant_panel.router', globals(), locals())
