# CPython signatures, imports and data for rust/memory/src/memory.rs.
"""Долговременная память: явные записи, смысловой поиск, исправления и очистка.

Записи появляются только от явных команд пользователя (голос/панель) — разговор
сам по себе в память не пишется, поэтому приватный режим не нарушается по построению.
Смысловой поиск: локальные эмбеддинги через Ollama (/api/embed); если модель
недоступна, поиск переходит на совпадение по словам, без выдуманных совпадений.
"""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import logging
import re
import time  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
import numpy as np
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make__rank_callback(_env):

    def callback(item):
        return _rust.run('memory._rank_callback', globals(), locals(), _env)
    return callback
log = logging.getLogger('memory')
KINDS = ('fact', 'decision', 'preference', 'movie', 'place', 'idea', 'rejected', 'other')
KIND_LABELS = {'fact': 'факт', 'decision': 'решение', 'preference': 'предпочтение', 'movie': 'кино', 'place': 'место', 'idea': 'идея', 'rejected': 'не показывать', 'other': 'запись'}
SOURCE_LABELS = {'voice': 'голос', 'panel': 'панель', 'note': 'заметка', 'explicit': 'голос'}
FRESH_NOTE_TTL_S = 300.0
VAGUE_OBJECTS = frozenset({'', 'это', 'то', 'их', 'там', 'все', 'всё', 'это самое', 'всё это', 'то самое', 'наше'})
_CORRECTION_DECLINE_RE = re.compile('^(?:не\\s+(?:надо|нужно|важно)|ничего|спасибо|потом)$')
_STOP = frozenset('\n    и а в во что чтобы он она оно они на с со по к ко от из за у вы то бы был была было были будут\n    ему ей ее мы вас нас мой моя мое мои мне меня ты тебя тебе ваш наша наш наши его их там тут сюда\n    так как если но или же лишь просто есть о об обо про насчет для до ли еще какой какая какое какие\n    каком какую каких где куда когда сколько кто почему зачем это этот эта все того чего сам я да нет\n    помнишь помним помню вспомни напомни знаешь записано записал записала запомнила запомнил\n    говорили говорил говорила решили договорились обсуждали лежит лежат находится находятся положил\n    положила оставил оставила спрятал спрятала расскажи скажи подскажи покажи найди пожалуйста\n    привет здравствуй здравствуйте спасибо пока ладно хорошо ок окей алло давай дальше продолжи продолжай\n    подробнее поподробнее повтори понятно понял поняла верно правильно ага угу ну тогда теперь можно можешь\n    вернемся продолжим идею ничего нужно надо будет моей моего моих нашему нашей нашего этого этим этом\n'.split())
_WORD = re.compile('[а-яa-z0-9]+')
_SMALL_TALK = re.compile('(?:(?:ну|а|да|тогда|пожалуйста|давай|алиса) )*(?:привет|здравствуй|доброе утро|добрый (?:вечер|день)|спокойной ночи|(?:большое |огромное )?спасибо(?: большое| огромное)?|(?:повтори )?еще раз|до свидания|как дела|что нового|как ты|почему бы и нет)(?: (?:алиса|пожалуйста))?')
_ENDING = re.compile('([а-я]{3,}?)(?:иями|ями|ами|его|ого|ему|ому|ыми|ими|ах|ях|ам|ям|ой|ей|ов|ев|ом|ем|ым|им|ый|ий|ая|яя|ую|юю|ые|ие|ое|ее|ых|их|а|я|у|ю|е|и|ы|о|ь)')
LEXICAL_MIN = 0.55
SEMANTIC_MIN = 0.65
SUPPORTED_MIN = 0.55
SEARCH_EMBED_TIMEOUT = 0.18

def normalize(text: str) -> str:
    return _rust.run('memory.normalize', globals(), locals())

def tokens(text: str) -> list[str]:
    return _rust.run('memory.tokens', globals(), locals())

def _stem(word):
    return _rust.run('memory._stem', globals(), locals())
_ALIASES = {_stem(word): _stem(group[0]) for group in (('отпуск', 'каникулы', 'отдых', 'отдохнуть'), ('поездка', 'путешествие', 'поехать', 'поедем', 'поездок'), ('машина', 'автомобиль', 'авто', 'автомобильный'), ('смартфон', 'телефон', 'мобильник'), ('ноутбук', 'ноут'), ('телевизор', 'тв', 'телик', 'телек'), ('фильм', 'кино', 'кинофильм'), ('гостиница', 'отель'), ('холодильник', 'холодос'), ('ремонт', 'починка', 'починить', 'отремонтировать'), ('покупка', 'купить', 'приобрести', 'покупать'), ('оплата', 'оплатить', 'заплатить'), ('стоматолог', 'дантист'), ('пароль', 'пароли', 'паролей'), ('полка', 'полок', 'полочка'), ('ключи', 'ключей'), ('отвертка', 'отверток')) for word in group}

def _terms(query):
    return _rust.run('memory._terms', globals(), locals())

def _score(terms, row, *, exact=False):
    """Return a negative sentinel for a conflicting constraint, e.g. shelf size."""
    return _rust.run('memory._score', globals(), locals())

def lexical_score(query: str, row: dict) -> float:
    """Word coverage in [0, 1], including Russian declensions and known synonyms."""
    return _rust.run('memory.lexical_score', globals(), locals())

def _rank(scored, limit):
    return _rust.run('memory._rank', globals(), locals())

def _lexical(terms, rows, limit, *, exact=False):
    return _rust.run('memory._lexical', globals(), locals())

def _vectors(data, count):
    return _rust.run('memory._vectors', globals(), locals())

def _cosine(query, blob):
    return _rust.run('memory._cosine', globals(), locals())

class Embedder:
    """Локальные эмбеддинги через Ollama /api/embed. Отказ -> None (поиск по словам)."""

    def __init__(self, base_url: str, model: str, timeout: float=10.0):
        return _rust.run('memory.Embedder___init__', globals(), locals())

    @property
    def local(self):
        return _rust.run('memory.Embedder_local', globals(), locals())

    async def embed(self, texts: list[str], *, background=False) -> np.ndarray | None:
        return await _rust_wait(_rust.run('memory.Embedder_embed', globals(), locals()))

class Memory:

    def __init__(self, store, embedder: Embedder | None=None):
        return _rust.run('memory.Memory___init__', globals(), locals())

    def add(self, device, kind, title, body='', source='voice', provenance='explicit', meta=None) -> int:
        return _rust.run('memory.Memory_add', globals(), locals())

    def active(self, device, kinds=None) -> list[dict]:
        return _rust.run('memory.Memory_active', globals(), locals())

    def explicit(self, device, kinds=None):
        """Only household records deliberately saved via a known input channel."""
        return _rust.run('memory.Memory_explicit', globals(), locals())

    async def embed_row(self, row: dict) -> bool:
        return await _rust_wait(_rust.run('memory.Memory_embed_row', globals(), locals()))

    @property
    def repair_enabled(self):
        return _rust.run('memory.Memory_repair_enabled', globals(), locals())

    async def repair_one(self, preferred=None):
        """Use the absence of a matching vector as the durable work queue."""
        return await _rust_wait(_rust.run('memory.Memory_repair_one', globals(), locals()))

    async def rebuild(self, device=None) -> dict:
        """Перестроить индекс и сверить с исходными записями."""
        return await _rust_wait(_rust.run('memory.Memory_rebuild', globals(), locals()))

    async def _embed_batch(self, texts: list[str], rows: list[dict], *, background=False) -> int:
        return await _rust_wait(_rust.run('memory.Memory__embed_batch', globals(), locals()))

    def lexical(self, device, query: str, kinds=None, limit: int=5) -> list[dict]:
        """Immediate, local-only lookup for automatic conversation context."""
        return _rust.run('memory.Memory_lexical', globals(), locals())

    def exact(self, device, query: str, kinds=None, limit: int=10) -> list[dict]:
        """Require all content words, without synonyms or vector expansion."""
        return _rust.run('memory.Memory_exact', globals(), locals())

    def search_items(self, device, query: str, kinds=('note', 'todo'), limit: int=5) -> list[dict]:
        """Read active household notes and tasks separately from the memory index."""
        return _rust.run('memory.Memory_search_items', globals(), locals())

    def _stored(self, candidates, model):
        return _rust.run('memory.Memory__stored', globals(), locals())

    async def search(self, device, query: str, kinds=None, limit: int=5) -> list[dict]:
        """Rank visible active records. A slow or unavailable model never loses lexical matches."""
        return await _rust_wait(_rust.run('memory.Memory_search', globals(), locals()))

    def supersede(self, old_row: dict, device, kind, title, body='', source=None, meta=None) -> int | None:
        """Replace the exact version selected by this household, retaining its provenance."""
        return _rust.run('memory.Memory_supersede', globals(), locals())

    def forget(self, device, row_id: int, *, expected=None) -> bool:
        return _rust.run('memory.Memory_forget', globals(), locals())

async def handle_voice(assistant, device: str, t: str, ctx: dict | None=None, dialog: str | None=None, raw: str | None=None):
    """Голосовые команды памяти. t — нормализованная фраза; None — фраза не про память."""
    return await _rust_wait(_rust.run('memory.handle_voice', globals(), locals()))
