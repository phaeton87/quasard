# CPython signatures, imports and data for rust/media/src/vacuum.rs.
"""Голосовые команды Roborock; управление выполняет локальная служба пылесоса."""
from __future__ import annotations
import os  # noqa: F401 - exported to Rust
import re  # noqa: F401 - exported to Rust
from dataclasses import dataclass
import httpx  # noqa: F401 - exported to Rust
from .native import core
from .phrases import strip_wake_word  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust
CLEANING_STATES = frozenset({'cleaning', 'spot_cleaning', 'segment_cleaning', 'zoned_cleaning', 'clean_mop_cleaning', 'segment_clean_mop_cleaning', 'zoned_clean_mop_cleaning'})
MOPPING_STATES = frozenset({'robot_status_mopping', 'segment_mopping', 'zoned_mopping', 'clean_mop_mopping', 'segment_clean_mop_mopping', 'zoned_clean_mop_mopping'})
WORKING_STATES = CLEANING_STATES | MOPPING_STATES
ROOM_ALIASES = {'коридор': 'коридор', 'коридоре': 'коридор', 'кабинет': 'кабинет', 'кабинете': 'кабинет', 'прихожая': 'прихожая', 'прихожую': 'прихожая', 'прихожей': 'прихожая', 'кухня': 'кухня', 'кухню': 'кухня', 'кухне': 'кухня', 'спальня': 'спальня', 'спальню': 'спальня', 'спальне': 'спальня', 'гостиная': 'гостиная', 'гостиную': 'гостиная', 'гостиной': 'гостиная'}
ROOM_LABELS = {'коридор': 'в коридор', 'кабинет': 'в кабинет', 'прихожая': 'в прихожую', 'кухня': 'на кухню', 'спальня': 'в спальню', 'гостиная': 'в гостиную', 'все': 'во все комнаты'}

@dataclass(frozen=True)
class VacuumCommand:
    room: str | None
    mode: str
    action: str = 'clean'
    reuse_last: bool = False
_CONTROLS = {'pause': '(?:останови|приостанови|поставь на паузу|выключи) (?:робот )?пылесос|(?:останови|приостанови|прекрати) уборку|(?:пылесос стоп|стоп пылесос)', 'stop': '(?:отмени|заверши) (?:уборку|задание пылесоса|задание пылесосу)', 'resume': '(?:продолжи|продолжай|возобнови) уборку|(?:продолжи|возобнови) работу пылесоса', 'dock': '(?:отправь|верни) (?:робот )?(?:пылесос|его) (?:на базу|на зарядку)|пылесос (?:на базу|домой)|(?:вернись|езжай) на базу'}
_vacuum = core.Vacuum(ROOM_ALIASES, list(_CONTROLS.items())) if core else None

def match(text: str) -> VacuumCommand | None:
    return _rust.run('vacuum.match', globals(), locals())

class Vacuum:

    def __init__(self) -> None:
        return _rust.run('vacuum.Vacuum___init__', globals(), locals())

    async def execute(self, command: VacuumCommand) -> str:
        return await _rust_wait(_rust.run('vacuum.Vacuum_execute', globals(), locals()))
