"""Долговременная память: явные записи, смысловой поиск, исправления и очистка.

Записи появляются только от явных команд пользователя (голос/панель) — разговор
сам по себе в память не пишется, поэтому приватный режим не нарушается по построению.
Смысловой поиск: локальные эмбеддинги через Ollama (/api/embed); если модель
недоступна, поиск переходит на совпадение по словам, без выдуманных совпадений.
"""
from __future__ import annotations

import asyncio
import logging
import re
import time

import httpx
import numpy as np

log = logging.getLogger("memory")

KINDS = ("fact", "decision", "preference", "movie", "place", "idea", "rejected", "other")
KIND_LABELS = {"fact": "факт", "decision": "решение", "preference": "предпочтение",
               "movie": "кино", "place": "место", "idea": "идея", "rejected": "не показывать",
               "other": "запись"}
SOURCE_LABELS = {"voice": "голос", "panel": "панель", "note": "заметка", "explicit": "голос"}
# «Свежесть» записи для голосового уточнения («нет, в нижнем ящике») и местоименные
# объекты, по которым ничего не удаляется без явного названия.
FRESH_NOTE_TTL_S = 300.0
VAGUE_OBJECTS = frozenset({"", "это", "то", "их", "там", "все", "всё",
                           "это самое", "всё это", "то самое", "наше"})
# «нет, не надо» — отказ, а не коррекция свежей записи.
_CORRECTION_DECLINE_RE = re.compile(r"^(?:не\s+(?:надо|нужно|важно)|ничего|спасибо|потом)$")

# Ignore conversational scaffolding, not the subject of the question.
_STOP = frozenset("""
    и а в во что чтобы он она оно они на с со по к ко от из за у вы то бы был была было были будут
    ему ей ее мы вас нас мой моя мое мои мне меня ты тебя тебе ваш наша наш наши его их там тут сюда
    так как если но или же лишь просто есть о об обо про насчет для до ли еще какой какая какое какие
    каком какую каких где куда когда сколько кто почему зачем это этот эта все того чего сам я да нет
    помнишь помним помню вспомни напомни знаешь записано записал записала запомнила запомнил
    говорили говорил говорила решили договорились обсуждали лежит лежат находится находятся положил
    положила оставил оставила спрятал спрятала расскажи скажи подскажи покажи найди пожалуйста
    привет здравствуй здравствуйте спасибо пока ладно хорошо ок окей алло давай дальше продолжи продолжай
    подробнее поподробнее повтори понятно понял поняла верно правильно ага угу ну тогда теперь можно можешь
    вернемся продолжим идею ничего нужно надо будет моей моего моих нашему нашей нашего этого этим этом
""".split())
_WORD = re.compile(r"[а-яa-z0-9]+")
_SMALL_TALK = re.compile(
    r"(?:(?:ну|а|да|тогда|пожалуйста|давай|алиса) )*"
    r"(?:привет|здравствуй|доброе утро|добрый (?:вечер|день)|спокойной ночи|(?:большое |огромное )?спасибо(?: большое| огромное)?|"
    r"(?:повтори )?еще раз|до свидания|как дела|что нового|как ты|почему бы и нет)"
    r"(?: (?:алиса|пожалуйста))?"
)
# Only complete case endings, never an arbitrary common prefix. Do not strip
# a short root («кот»), digits, or a Latin model name.
_ENDING = re.compile(
    r"([а-я]{3,}?)(?:иями|ями|ами|его|ого|ему|ому|ыми|ими|ах|ях|ам|ям|ой|ей|ов|ев|"
    r"ом|ем|ым|им|ый|ий|ая|яя|ую|юю|ые|ие|ое|ее|ых|их|а|я|у|ю|е|и|ы|о|ь)"
)
LEXICAL_MIN = 0.55
SEMANTIC_MIN = 0.65
SUPPORTED_MIN = 0.55
SEARCH_EMBED_TIMEOUT = 0.18


def normalize(text: str) -> str:
    return " ".join(_WORD.findall(text.lower().replace("ё", "е")))


def tokens(text: str) -> list[str]:
    return [w for w in _WORD.findall(text.lower().replace("ё", "е")) if w not in _STOP and (len(w) > 1 or w.isdecimal())]


def _stem(word):
    match = _ENDING.fullmatch(word)
    return match[1] if match else word


# Small, explicit groups avoid assigning a meaning to every similar-looking
# word. No passage or query from a household is cached here.
_ALIASES = {
    _stem(word): _stem(group[0])
    for group in (
        ("отпуск", "каникулы", "отдых", "отдохнуть"),
        ("поездка", "путешествие", "поехать", "поедем", "поездок"),
        ("машина", "автомобиль", "авто", "автомобильный"),
        ("смартфон", "телефон", "мобильник"),
        ("ноутбук", "ноут"),
        ("телевизор", "тв", "телик", "телек"),
        ("фильм", "кино", "кинофильм"),
        ("гостиница", "отель"),
        ("холодильник", "холодос"),
        ("ремонт", "починка", "починить", "отремонтировать"),
        ("покупка", "купить", "приобрести", "покупать"),
        ("оплата", "оплатить", "заплатить"),
        ("стоматолог", "дантист"),
        ("пароль", "пароли", "паролей"),
        ("полка", "полок", "полочка"),
        ("ключи", "ключей"),
        ("отвертка", "отверток"),
    )
    for word in group
}


def _terms(query):
    # Repetition in an ASR transcript must not increase relevance.
    if _SMALL_TALK.fullmatch(normalize(query)):
        return {}
    terms = {word: _stem(word) for word in tokens(query)}
    return terms if terms.keys() - {"не", "без"} else {}


def _score(terms, row, *, exact=False):
    """Return a negative sentinel for a conflicting constraint, e.g. shelf size."""
    title = row["title"]
    body = row.get("body") or row.get("value") or ""
    text = body if body.startswith(title) else title if not body else title + " " + body
    words = set(tokens(text))
    if len(terms) > 1:
        # «Зелёный чай» can match «зелёный чай без сахара», but
        # «чай с сахаром» must not. Check the negated word, not the whole row.
        if any(word in terms and word not in words for word in ("без", "не")):
            return -1.0
        if "без" in words or "не" in words:
            for marker, noun in re.findall(r"\b(без|не) ([а-яa-z0-9]+)", normalize(text)):
                if marker not in terms and _stem(noun) in terms.values():
                    return -1.0
    if terms.keys() <= words:
        return 1.0
    if any(word.isdecimal() and word not in words for word in terms):
        return -1.0
    stems = {_stem(w) for w in words}
    if exact:
        return 0.94 if all(stem in stems for stem in terms.values()) else 0.0
    aliases = {_ALIASES[s] for s in stems if s in _ALIASES}
    weight = matches = 0
    for word, stem in terms.items():
        if word in words:
            weight += 1
        elif stem in stems:
            weight += 0.94
        elif stem in _ALIASES and _ALIASES[stem] in aliases:
            weight += 0.83
        else:
            continue
        matches += 1
    # A common noun alone must not match «ключи от машины» with «ключи
    # от квартиры», including in callers with a lower cutoff (panel search).
    if matches * 2 <= len(terms):
        return 0.25 if matches else 0.0
    return weight / len(terms)


def lexical_score(query: str, row: dict) -> float:
    """Word coverage in [0, 1], including Russian declensions and known synonyms."""
    terms = _terms(query)
    return max(0.0, _score(terms, row)) if terms else 0.0


def _rank(scored, limit):
    # Time breaks ties, but can never qualify a weak match.
    scored.sort(key=lambda item: (-item["score"], -item["row"]["created"], -item["row"]["id"]))
    return scored[:max(0, limit)]


def _lexical(terms, rows, limit, *, exact=False):
    if not terms or limit <= 0:
        return []
    return _rank([{"row": row, "score": score, "method": "lexical"}
                  for row in rows if (score := _score(terms, row, exact=exact)) >= LEXICAL_MIN], limit)


def _vectors(data, count):
    if data is None:
        return None
    try:
        array = np.asarray(data, dtype=np.float32)
    except (TypeError, ValueError, OverflowError):
        return None
    if array.ndim != 2 or array.shape[0] != count or not array.shape[1] or not np.isfinite(array).all():
        return None
    return array


def _cosine(query, blob):
    try:
        stored = np.frombuffer(blob, dtype=np.float32)
    except (TypeError, ValueError, BufferError):
        return None
    if stored.size != query.size:
        return None
    # The query is already normalised. Upcast before squaring large float32 values.
    values = stored.astype(np.float64)
    norm = float(np.linalg.norm(values))
    if not norm or not np.isfinite(norm):
        return None
    return min(1.0, float(np.dot(query, values)) / norm)

class Embedder:
    """Локальные эмбеддинги через Ollama /api/embed. Отказ -> None (поиск по словам)."""

    def __init__(self, base_url: str, model: str, timeout: float = 10.0):
        self.base_url = base_url.rstrip("/")
        self.model = model
        self.timeout = timeout
        self._fail_until = 0.0

    @property
    def local(self):
        return self.base_url in {"http://127.0.0.1:11434", "http://localhost:11434", "http://[::1]:11434"}

    async def embed(self, texts: list[str], *, background=False) -> np.ndarray | None:
        if not texts:
            return None
        if time.monotonic() < self._fail_until:
            return None
        try:
            # Loading the local model can take longer than a normal query.
            # This allowance only applies to the single background writer.
            timeout = max(self.timeout, 45) if background and self.local else self.timeout
            async with httpx.AsyncClient(timeout=timeout, trust_env=not self.local) as client:
                r = await client.post(self.base_url + "/api/embed",
                                      json={"model": self.model, "input": texts})
                r.raise_for_status()
                data = r.json().get("embeddings")
                if not isinstance(data, list) or len(data) != len(texts):
                    raise ValueError("unexpected embeddings response")
                return np.asarray(data, dtype=np.float32)
        except Exception:
            self._fail_until = time.monotonic() + 60
            log.warning("эмбеддинги недоступны, поиск по словам", exc_info=True)
            return None


class Memory:
    def __init__(self, store, embedder: Embedder | None = None):
        self.store = store
        self.embedder = embedder
        self._retry_query_at = 0.0
        self._repair_cursor = 0

    # ---------------------------------------------------------------- записи
    def add(self, device, kind, title, body="", source="voice", provenance="explicit", meta=None) -> int:
        if kind not in KINDS:
            kind = "other"
        return self.store.add_memory(device, kind, title, body, source, provenance, meta)

    def active(self, device, kinds=None) -> list[dict]:
        return self.store.memories(device, kinds)

    def explicit(self, device, kinds=None):
        """Only household records deliberately saved via a known input channel."""
        return (row for row in self.active(device, kinds)
                if row.get("provenance") == "explicit" and row.get("source") in SOURCE_LABELS)

    async def embed_row(self, row: dict) -> bool:
        if self.embedder is None or row["status"] != "active":
            return False
        text = f"{row['title']}. {row.get('body', '')}".strip()
        return bool(await self._embed_batch([text], [row]))

    @property
    def repair_enabled(self):
        # No automatic replay of stored text to any remote provider.
        return isinstance(self.embedder, Embedder) and self.embedder.local

    async def repair_one(self, preferred=None):
        """Use the absence of a matching vector as the durable work queue."""
        if not self.repair_enabled or self.embedder._fail_until > time.monotonic():
            return False
        row = self.store.db.execute(
            """SELECT m.* FROM memory m
               LEFT JOIN memory_vec v ON v.id=m.id AND v.model=? AND v.dim>0 AND length(v.vec)=4*v.dim
               WHERE m.status='active' AND v.id IS NULL
               ORDER BY (m.id=?) DESC, (m.id>?) DESC, m.id LIMIT 1""",
            (self.embedder.model, preferred or 0, self._repair_cursor),
        ).fetchone()
        if not row:
            return False
        row = dict(row)
        self._repair_cursor = row["id"]
        body = row["body"] or ""
        text = body if body.startswith(row["title"]) else f"{row['title']}. {body}".strip()
        return bool(await self._embed_batch([text], [row], background=True))

    async def rebuild(self, device=None) -> dict:
        """Перестроить индекс и сверить с исходными записями."""
        if self.embedder is None:
            return {"indexed": 0, "rows": 0, "mismatch": 0, "reason": "эмбеддинги выключены"}
        rows = self.store.memories(device) if device else [dict(r) for r in self.store.db.execute(
            "SELECT * FROM memory WHERE status='active'")]
        indexed = 0
        batch, batch_rows = [], []
        for row in rows:
            batch.append(f"{row['title']}. {row.get('body', '')}".strip())
            batch_rows.append(row)
            if len(batch) >= 32:
                indexed += await self._embed_batch(batch, batch_rows)
                batch, batch_rows = [], []
        if batch:
            indexed += await self._embed_batch(batch, batch_rows)
        total_active = self.store.db.execute("SELECT COUNT(*) FROM memory WHERE status='active'").fetchone()[0]
        vec_count = self.store.memory_vec_count(self.embedder.model)
        return {"indexed": indexed, "rows": total_active, "vec_count": vec_count,
                "mismatch": max(0, total_active - vec_count)}

    async def _embed_batch(self, texts: list[str], rows: list[dict], *, background=False) -> int:
        embedder = self.embedder
        model = embedder.model
        response = await embedder.embed(texts, background=True) if background else await embedder.embed(texts)
        vecs = _vectors(response, len(rows))
        if vecs is None or embedder is not self.embedder or embedder.model != model:
            return 0
        done = 0
        for row, vec in zip(rows, vecs):
            if row["status"] != "active" or self.store.memory_row(row["id"]) != row:
                continue
            self.store.set_memory_vec(row["id"], model, int(vec.shape[0]), vec.tobytes())
            done += 1
        return done

    # ---------------------------------------------------------------- поиск
    def lexical(self, device, query: str, kinds=None, limit: int = 5) -> list[dict]:
        """Immediate, local-only lookup for automatic conversation context."""
        terms = _terms(query)
        return _lexical(terms, self.explicit(device, kinds), limit) if terms else []

    def exact(self, device, query: str, kinds=None, limit: int = 10) -> list[dict]:
        """Require all content words, without synonyms or vector expansion."""
        terms = _terms(query)
        return _lexical(terms, self.active(device, kinds), limit, exact=True) if terms else []

    def search_items(self, device, query: str, kinds=("note", "todo"), limit: int = 5) -> list[dict]:
        """Read active household notes and tasks separately from the memory index."""
        terms = _terms(query)
        if not terms or limit <= 0:
            return []
        allowed = {"note", "todo"}.intersection((kinds,) if isinstance(kinds, str) else kinds or ("note", "todo"))
        rows = (row for kind in allowed for row in self.store.items(device, kind))
        return _lexical(terms, rows, limit)

    def _stored(self, candidates, model):
        # IDs have already passed household, active revision and kind checks.
        # Never read another household's vectors or issue a query per result.
        stored = {}
        for i in range(0, len(candidates), 500):
            ids = candidates[i:i + 500]
            params = ",".join("?" for _ in ids)
            for mid, dim, blob in self.store.db.execute(
                f"SELECT id,dim,vec FROM memory_vec WHERE model=? AND id IN ({params})", (model, *ids)
            ):
                if isinstance(blob, bytes) and isinstance(dim, int) and dim > 0 and len(blob) == dim * 4:
                    stored[mid] = blob
        return stored

    async def search(self, device, query: str, kinds=None, limit: int = 5) -> list[dict]:
        """Rank visible active records. A slow or unavailable model never loses lexical matches."""
        terms = _terms(query)
        if not terms or limit <= 0:
            return []
        rows = self.active(device, kinds)
        if not rows:
            return []
        scores = {row["id"]: _score(terms, row) for row in rows}
        vectors = {}
        vector = None
        embedder = self.embedder
        if embedder is not None and max(scores.values()) < 0.94 and time.monotonic() >= self._retry_query_at:
            model = embedder.model
            vectors = self._stored([mid for mid, score in scores.items() if score >= 0], model)
            if vectors:
                try:
                    async with asyncio.timeout(SEARCH_EMBED_TIMEOUT):
                        result = _vectors(await embedder.embed([query]), 1)
                except Exception:
                    # A timeout cancels the HTTP coroutine before Embedder's
                    # own backoff. Avoid repeating the same delay every turn.
                    self._retry_query_at = time.monotonic() + 5
                    result = None
                if result is not None and embedder is self.embedder and model == embedder.model:
                    values = result[0].astype(np.float64)
                    norm = float(np.linalg.norm(values))
                    if norm:
                        vector = values / norm
                # A delete, revision or household change can race even a
                # failed request. No awaits after this visibility check.
                current = {row["id"]: row for row in self.active(device, kinds)}
                rows = [row for row in rows if current.get(row["id"]) == row]
        matches = []
        for row in rows:
            mid = row["id"]
            score = scores[mid]
            method = "lexical"
            if vector is not None and mid in vectors:
                cos = _cosine(vector, vectors[mid])
                if cos is not None and cos >= (SUPPORTED_MIN if score >= LEXICAL_MIN else SEMANTIC_MIN):
                    # An absent, stale, or weak vector cannot demote a
                    # precise word hit. Semantic-only hits stay below it.
                    score = max(score, 0.8 * cos + 0.2 * score)
                    method = "semantic"
            if method == "semantic" or score >= LEXICAL_MIN:
                matches.append({"row": row, "score": score, "method": method})
        return _rank(matches, limit)

    # ---------------------------------------------------------------- исправление и очистка
    def supersede(self, old_row: dict, device, kind, title, body="", source=None, meta=None) -> int | None:
        """Replace the exact version selected by this household, retaining its provenance."""
        return self.store.replace_memory(device, old_row, kind if kind in KINDS else "other", title, body, source, meta)

    def forget(self, device, row_id: int, *, expected=None) -> bool:
        row = self.store.memory(row_id, device)
        if not row or row["status"] != "active" or (expected and row != expected):
            return False
        return self.store.delete_memory(row_id, device, expected=row)


# ------------------------------------------------------------------ голос

async def handle_voice(assistant, device: str, t: str, ctx: dict | None = None,
                       dialog: str | None = None, raw: str | None = None):
    """Голосовые команды памяти. t — нормализованная фраза; None — фраза не про память."""
    from .assistant import Reply
    from . import memory_edits

    result = memory_edits.handle(assistant, device, t, ctx or {}, dialog, raw)
    if result is not None:
        return result

    if re.fullmatch(r"(?:перестрой|проверь|обнови)\s+(?:индекс\s+)?памяти|перестрой память|проверь память", t):
        report = await assistant.memory.rebuild(device)
        if report.get("reason"):
            return Reply("Индекс памяти сейчас не перестроить: " + report["reason"] + ". Записи целы, поиск работает по словам.")
        if report["mismatch"]:
            return Reply(f"Перестроила индекс: {report['indexed']} записей, но {report['mismatch']} без эмбеддинга. Повтори команду позже.")
        return Reply(f"Индекс памяти проверен: {report['rows']} записей, расхождений нет.")
    return None
