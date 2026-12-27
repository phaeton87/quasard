# CPython signatures, imports and data for rust/media/src/maintenance.rs.
"""Обслуживание дома: расходники лотка, счётчики и напоминания о них.

Лоток сам отдаёт заполненность контейнера, остаток дезодоранта, посещения и
последние уборки — здесь только читаем это, формулируем по-человечески и
напоминаем. Никаких действий без явной просьбы пользователя.
"""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import re  # noqa: F401 - exported to Rust
from dataclasses import dataclass
from .assistant_time import say_due  # noqa: F401 - exported to Rust
from .intents import _number  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust
DEODORANT_WARN_DAYS = 5
WASTE_WARN_RATIO = 0.8
READ_TIMEOUT = 4.0

@dataclass
class Consumables:
    ok: bool = False
    error: str = ''
    state: str = ''
    waste_percent: int | None = None
    waste_uses: int | None = None
    waste_max: int | None = None
    waste_attention: bool = False
    deodorant_days: int | None = None
    visits_today: int | None = None
    cleanings_today: int | None = None
    cat_name: str = ''
    last_cleaning: float | None = None

def _int(value):
    return _rust.run('maintenance._int', globals(), locals())

def parse(device: dict) -> Consumables:
    """Состояние лотка -> расходники. Неполные или битые поля не ломают отчёт."""
    return _rust.run('maintenance.parse', globals(), locals())

async def read(lotok, timeout: float=READ_TIMEOUT) -> Consumables:
    """Один запрос к лотку; любая неисправность превращается в ok=False, а не в исключение."""
    return await _rust_wait(_rust.run('maintenance.read', globals(), locals()))

def waste_phrase(c: Consumables) -> str:
    return _rust.run('maintenance.waste_phrase', globals(), locals())

def issues(c: Consumables) -> list[str]:
    """Что стоит озвучить непрошено: только то, что требует внимания."""
    return _rust.run('maintenance.issues', globals(), locals())

def kinds(c: Consumables) -> list[str]:
    """Короткие метки проблем — чтобы одно и то же не напоминали дважды."""
    return _rust.run('maintenance.kinds', globals(), locals())

def short_line(c: Consumables) -> str:
    """Одна строка для отчёта о доме и для карточки «Сегодня»; пустая — если всё в порядке."""
    return _rust.run('maintenance.short_line', globals(), locals())

def report(c: Consumables, tz: str='Europe/Moscow') -> str:
    """Подробный ответ на «что с расходниками»."""
    return _rust.run('maintenance.report', globals(), locals())

async def run_action(lotok, action_id: str, success: str, failure: str) -> str:
    """Запускает штатное действие лотка; результат проверяем по ответу устройства."""
    return await _rust_wait(_rust.run('maintenance.run_action', globals(), locals()))

async def handle_voice(assistant, t: str) -> object:
    """Голосовые команды обслуживания. Возвращает Reply или None (фраза не про нас)."""
    return await _rust_wait(_rust.run('maintenance.handle_voice', globals(), locals()))

def _plural_days(n: int) -> str:
    return _rust.run('maintenance._plural_days', globals(), locals())

def plural_times(n: int) -> str:
    return _rust.run('maintenance.plural_times', globals(), locals())
