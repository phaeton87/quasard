# CPython signatures, imports and data for rust/dialogue/src/assistant_plans.rs.
"""Составные задания: многошаговые поручения с зависимостями и ожиданием устройств.

Поручение вида «завтра после восьми убери кухню, потом коридор, а когда закончишь —
напомни вынести мусор» разбирается детерминированно; при сложной формулировке
подключается модель, но только как парсер намерения в строгом JSON-формате.
Выполнение идёт через уже существующие адаптеры (пылесос, лоток, Emby, музыка,
напоминания) и никогда не даёт модели произвольного кода, SQL или shell.
"""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import re
import time  # noqa: F401 - exported to Rust
from typing import TYPE_CHECKING
import httpx  # noqa: F401 - exported to Rust
from datetime import datetime, timedelta  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust
if TYPE_CHECKING:
    from .assistant import Reply
from . import taskboard  # noqa: F401 - exported to Rust
from .assistant_time import interval_from, normal, when  # noqa: F401 - exported to Rust
from .emby_commands import Command  # noqa: F401 - exported to Rust
from .vacuum import ROOM_ALIASES, WORKING_STATES, VacuumCommand  # noqa: F401 - exported to Rust
log = logging.getLogger('plans')
STEP_KINDS = ('vacuum', 'vacuum_dock', 'lotok', 'tv', 'music_pause', 'remind', 'notify', 'wait_vacuum')
PHYSICAL = ('vacuum', 'vacuum_dock', 'lotok', 'tv', 'music_pause', 'wait_vacuum')
ROOMS = set(ROOM_ALIASES.values()) | {'все'}
_AFTER_HOUR = {'после обеда': 14, 'после ужина': 19, 'после завтрака': 9, 'после полудня': 13, 'после полдника': 16, 'после двух': 14, 'после трех': 15, 'после четырёх': 16, 'после четырех': 16, 'после пяти': 17, 'после шести': 18, 'после семи': 19, 'после восьми': 20, 'после девяти': 21, 'после десяти': 22, 'после одиннадцати': 23, 'после полуночи': 0}
_ACTION_START = re.compile('(?:убери|уберись|убирай|прибери|пропылесось|пропылесоси|помой|помыть|вымой|отправь|верни|выключи|включи|поставь|останови|напомни|скажи|сообщи|объяви|жд[уе]|почисти|очисти|запусти|начни|мой)')
_COMPLETION = re.compile('\\b(?:а\\s+)?(?:когда\\s+(?:закончишь|закончит|закончится|он\\s+закончит|ты\\s+закончишь)|как\\s+(?:закончишь|закончит)|по\\s+окончании|после\\s+уборки)\\b')
_SEQ = re.compile('\\b(?:и\\s+потом|потом|затем|после\\s+этого|а\\s+потом|и\\s+затем)\\b')
_PARALLEL = re.compile('^(?:одновременно|параллельно|пока)\\s+')

def _rewrite_after_hour(text: str) -> str:
    return _rust.run('assistant_plans._rewrite_after_hour', globals(), locals())

def _room_of(clause: str) -> str | None:
    return _rust.run('assistant_plans._room_of', globals(), locals())

def parse_clause(clause: str, prev_mode: str | None=None) -> dict | None:
    """Один кусочек фразы -> шаг {"kind","params"} или None, если не разобран."""
    return _rust.run('assistant_plans.parse_clause', globals(), locals())

def _looks_like_clause(rest: str) -> bool:
    return _rust.run('assistant_plans._looks_like_clause', globals(), locals())

def _split_clauses(text: str) -> list[tuple[str, bool, bool]]:
    """Фраза -> [(кусочек, «ждём завершения», «sequencing connector»)]. «и» делит только перед действием."""
    return _rust.run('assistant_plans._split_clauses', globals(), locals())

def parse_plan(text: str, now: float | None=None, tz: str='Europe/Moscow') -> dict | None:
    """Естественная фраза -> план шагов или None (не составное / не разобрано детерминированно)."""
    return _rust.run('assistant_plans.parse_plan', globals(), locals())

def make_label(steps: list[dict]) -> str:
    return _rust.run('assistant_plans.make_label', globals(), locals())
_PLAN_SYSTEM = 'Ты разбираешь домашнее поручение на шаги. Верни ТОЛЬКО JSON: {"start": null или фразы времени вроде "завтра в 20:00", "steps": [...]}. Каждый шаг — объект с полем kind и параметрами. Допустимые kind: vacuum {room: "кухня"|"спальня"|"коридор"|"кабинет"|"прихожая"|"гостиная"|"все"|null, mode: "vacuum"|"mop"}, vacuum_dock {}, lotok {}, tv {on: true|false}, music_pause {}, remind {text: строка, delay_sec: число или null}, notify {text: строка}, wait_vacuum {}. Не больше 10 шагов. Никакого кода, SQL, команд и пояснений — только JSON. Если это не многошаговое домашнее задание, верни {"steps": []}.'

async def llm_parse(assistant, text: str) -> dict | None:
    """Модель как парсер намерения: строгий JSON, whitelist действий, без выполнения."""
    return await _rust_wait(_rust.run('assistant_plans.llm_parse', globals(), locals()))

class PlanEngine:
    """Планировщик шагов: зависимости, ожидание устройств, восстановление после аварии."""
    POLL_INTERVAL = 15

    def __init__(self, assistant):
        return _rust.run('assistant_plans.PlanEngine___init__', globals(), locals())

    async def tick(self, now: float) -> None:
        return await _rust_wait(_rust.run('assistant_plans.PlanEngine_tick', globals(), locals()))

    async def _tick_plan(self, plan: dict, now: float) -> None:
        return await _rust_wait(_rust.run('assistant_plans.PlanEngine__tick_plan', globals(), locals()))

    def _route_cancelled(self, plan):
        return _rust.run('assistant_plans.PlanEngine__route_cancelled', globals(), locals())

    async def _execute_step(self, plan: dict, step: dict, now: float) -> None:
        return await _rust_wait(_rust.run('assistant_plans.PlanEngine__execute_step', globals(), locals()))

    def _report_problem(self, device, plan, step, speech):
        return _rust.run('assistant_plans.PlanEngine__report_problem', globals(), locals())

    async def _vacuum_state(self) -> str:
        return await _rust_wait(_rust.run('assistant_plans.PlanEngine__vacuum_state', globals(), locals()))

    @staticmethod
    def _docked(state: str) -> bool:
        return _rust.run('assistant_plans.PlanEngine__docked', globals(), locals())

    async def _poll_step(self, plan: dict, step: dict, now: float) -> None:
        return await _rust_wait(_rust.run('assistant_plans.PlanEngine__poll_step', globals(), locals()))

    def _fail_wait(self, plan, step, now, message):
        return _rust.run('assistant_plans.PlanEngine__fail_wait', globals(), locals())

    def room_queues(self, device):
        return _rust.run('assistant_plans.PlanEngine_room_queues', globals(), locals())

    def current_cleaning(self, device):
        return _rust.run('assistant_plans.PlanEngine_current_cleaning', globals(), locals())

    def cancel_room_queues(self, device):
        """Stop the remaining route before awaiting the robot. Keep unrelated plans intact."""
        return _rust.run('assistant_plans.PlanEngine_cancel_room_queues', globals(), locals())

    def active_plans(self, device: str) -> list[dict]:
        return _rust.run('assistant_plans.PlanEngine_active_plans', globals(), locals())

    def status_text(self, device: str) -> str:
        return _rust.run('assistant_plans.PlanEngine_status_text', globals(), locals())

    def list_text(self, device: str) -> str:
        return _rust.run('assistant_plans.PlanEngine_list_text', globals(), locals())

    def step_progress(self, plan: dict) -> str:
        return _rust.run('assistant_plans.PlanEngine_step_progress', globals(), locals())

    @staticmethod
    def describe_step(step: dict) -> str:
        return _rust.run('assistant_plans.PlanEngine_describe_step', globals(), locals())

def date_only_due(phrase: str, current_due: float, tz: str) -> float | None:
    """«перенеси на завтра» без времени: дата из фразы, час — как у плана."""
    return _rust.run('assistant_plans.date_only_due', globals(), locals())
_ORDINALS = {'первый': 1, 'второй': 2, 'третий': 3, 'четвертый': 4, 'пятый': 5, 'шестой': 6, 'седьмой': 7, 'восьмой': 8, 'девятый': 9, 'десятый': 10}
_ACTION_WORD = re.compile('\\b(?:убери|уберись|убирай|прибери|пропылесось|пропылесоси|помой|помыть|вымой|отправь|верни|выключи|включи|поставь|останови|напомни|скажи|сообщи|объяви|почисти|очисти|запусти|начни)\\b')
_ROOM_WORD = re.compile('(коридор\\w*|кабинет\\w*|прихож\\w+|кухн\\w+|спальн\\w+|гостин\\w+|всю\\s+квартиру|все\\s+комнаты|везде)')
_COMPOUND_GATE = re.compile('(потом|затем|после этого|одновременно|параллельно|когда закончит|когда закончишь|а когда)')

def _canonical_room(word: str) -> str | None:
    return _rust.run('assistant_plans._canonical_room', globals(), locals())

def _ordinal(t: str) -> int | None:
    return _rust.run('assistant_plans._ordinal', globals(), locals())

def spoken_numbers_safe(text: str) -> str:
    return _rust.run('assistant_plans.spoken_numbers_safe', globals(), locals())

def _find_plan(assistant, device, t, ctx):
    """Целевой план: контекст -> единственный активный -> уточнение."""
    return _rust.run('assistant_plans._find_plan', globals(), locals())

def create_plan(assistant, device, parsed, *, source='voice') -> 'Reply':
    return _rust.run('assistant_plans.create_plan', globals(), locals())

async def handle_voice(assistant, device: str, t: str, original: str, ctx: dict):
    """Голосовое управление составными заданиями. None — фраза не про планы."""
    return await _rust_wait(_rust.run('assistant_plans.handle_voice', globals(), locals()))

async def _apply_action(assistant, device, plan, action, ctx) -> str:
    return await _rust_wait(_rust.run('assistant_plans._apply_action', globals(), locals()))

def engine_status(assistant, device) -> str:
    return _rust.run('assistant_plans.engine_status', globals(), locals())
