# CPython signatures, imports and data for rust/media/src/emby_plan.rs.
"""Типизированный план от локальной модели (Ollama на том же сервере) для фраз
подбора в Emby, которые правила не типизировали.

Модель только предлагает: ответ строго проверяется по закрытому списку действий
PLAN_ACTIONS и диапазонам значений. Выдуманные названия (не дословные из фразы),
действие вне схемы и любая ошибка — None; тогда помощник честно говорит, что не
понял, и не делает никаких вызовов управления."""
from __future__ import annotations
import json  # noqa: F401 - exported to Rust
import logging
import re  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
from .emby_commands import GENRES, PLAN_ACTIONS, EmbyRequest  # noqa: F401 - exported to Rust
from .phrases import normal  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait
log = logging.getLogger('emby_plan')
SYSTEM_PROMPT = 'Ты разбираешь одну голосовую фразу про Emby (домашнее видеохранилище) в типизированный план. Отвечай ровно одним JSON-объектом без пояснений. Поля: action — один из "suggest", "find", "clarify", "refuse": suggest — человека просят подобрать что-нибудь для просмотра без конкретного названия; find — названо конкретное название; clarify — данных не хватает и нужен один короткий уточняющий вопрос; refuse — фраза вообще не про подбор в Emby. kind — "movie", "series" или "". genre — один из: "комедия", "боевик", "фантастика", "триллер", "ужасы", "драма", "мультфильм" или "". title — название дословно из фразы, только если оно там есть, иначе "". season и episode — целые числа, 0 если не названы. no_play — true, если человек просит не включать, не запускать или просто предложить. Ничего не выдумывай: title и genre — только из фразы; сомневаешься — clarify или refuse.'

async def typed_plan(text: str, cfg) -> EmbyRequest | None:
    """Одна попытка в пределах таймаута; любая ошибка или неверная схема — None."""
    return await _rust_wait(_rust.run('emby_plan.typed_plan', globals(), locals()))
_GENRE_STEMS = {'комедия': 'комед', 'боевик': 'боевик', 'фантастика': 'фантаст', 'триллер': 'триллер', 'ужасы': 'ужа', 'драма': 'драм', 'мультфильм': 'мульт'}

def validate(payload, phrase: str) -> EmbyRequest | None:
    """Жёсткая проверка по закрытому списку; всё сомнительное — None."""
    return _rust.run('emby_plan.validate', globals(), locals())
