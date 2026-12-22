"""Explicit memory writes. Selection is limited to records shown in this conversation."""

import hashlib
import json
import re
import time

from .assistant_time import normal
from .emby_commands import spoken_numbers
from .memory import KIND_LABELS, VAGUE_OBJECTS, _CORRECTION_DECLINE_RE, normalize

CHOICE_TTL = 60
_MEMORY_PENDING = {"memory_fresh", "memory_fix", "memory_forget", "memory_clear"}
_SHOW = {"покажи память", "покажи мою память", "моя память", "что ты помнишь обо мне", "что ты помнишь про меня",
         "что ты обо мне знаешь", "что ты знаешь обо мне", "что ты знаешь про меня", "что ты обо мне помнишь"}
_CLEAR = {
    "очисти память",
    "очисти всю память",
    "удали всю память",
    "очисти всю память обо мне",
    "удали всю память обо мне",
    "забудь все",
    "забудь все обо мне",
}
_CONFIRM = {"подтверждаю очистку памяти", "подтверждаю удаление всей памяти"}
_FRESH = re.compile(r"(?:нет|наоборот|лучше|точнее|извини|вернее)\b(?:[, ]+(.+))?")
_CORRECT = re.compile(r"(?:исправь|обнови|замени)(?: (?:память|запись|факт)| *:| в памяти)[: ,]*(.+?) (?:на|теперь) (.+)")
_FORGET = re.compile(r"(забудь|удали из памяти)(?:[, ]+(?:(?:то,? )?что я говорил[а]? |наш разговор |что )?(?:(?:про|о|об) )?(.+))?")
_PUT = re.compile(r"(?:я )?(?:оставил|положил|убрал|спрятал|поставил|занес)[а]? (.+)")
_WHERE = r"(?:в|во|на|под|за|у|около|возле|рядом с|над|между) .+"
_LOCATION = re.compile(r"(.+?)(?: (?:лежит|лежат|стоит|стоят|хранится|хранятся|находится|находятся|теперь|—))? (" + _WHERE + r")")
_EXPLICIT = re.compile(r"(?:запомни(?: факт)?|запиши в память|сохрани в памяти)(?:[,:\s]+что)?[,:\s]+(.+)")
_DECISION = re.compile(r"(?:мы )?(?:решили|договорились)(?:[,:\s]+что)?[,:\s]+(.+)")
_IDEA = re.compile(r"(?:(?:моя )?идея|идею|добавь идею|сохрани в память идею)[:, ]+(.+)")
_MOVIE_BAD = re.compile(r"(?:я )?(?:забраковал|вычеркнул|отменил)а? фильм (.+)|фильм (.+?) не (?:понравился|зашел)")
_MOVIE_GOOD = re.compile(r"(?:мне )?понравился фильм (.+)")
_NEGATIVE = re.compile(r"(?:больше )?не (?:предлагай|упоминай|советуй|рекомендуй) (.+)")
_CANCEL = {"нет", "не надо", "отмена", "не нужно", "не удаляй", "не исправляй", "отбой"}
_ORDINAL = ("перв", "втор", "трет", "четверт", "пят", "шест", "седьм", "восьм", "девят", "десят", "одиннадцат", "двенадцат")
_MULTI = re.compile(
    r"\b(?:или|либо|если|потом|затем|кроме|не надо|не нужно|возможно|наверное|может быть|а также)\b|"
    r"\b(?:удали|очисти|включи|выключи|напомни|забудь|поставь|убери|добавь|запиши|запомни|запусти)\b"
)


def _number(text):
    text = re.sub(r"^(?:(?:запись|вариант|номер) )+", "", text)
    # A choice is one cardinal or ordinal. General speech normalization
    # adds adjacent numerals, so «один два» would otherwise delete item 3.
    words = normalize(text).split()
    if len(words) != 1:
        return 0 if words and all(_number_word(word) is not None for word in words) else None
    return _number_word(text)


def _number_word(text):
    number = spoken_numbers(text)
    if number.isdecimal():
        return int(number) if len(number) <= 4 else 0
    for i, stem in enumerate(_ORDINAL, 1):
        if re.fullmatch(stem + r"(?:ый|ой|ий|ая|яя|ую|ью|ое|ье)", text):
            return i
    return None


def _stamp(rows):
    return hashlib.sha256(json.dumps(rows, ensure_ascii=False, sort_keys=True).encode()).hexdigest()


def _snapshot(rows):
    return {"ids": [r["id"] for r in rows], "version": _stamp(rows)}


def bind_rows(store, device, dialog, rows, **extras):
    """Bind only the displayed, ordered subset. Other recall metadata remains top-level."""
    if dialog and rows:
        store.set_context(device, **dict(extras, dialog=dialog, ts=time.time(), memory_list=_snapshot(rows)))


def _fresh(ctx, dialog):
    ts = ctx.get("ts")
    return bool(dialog and dialog == ctx.get("dialog") and isinstance(ts, (float, int)) and 0 <= time.time() - ts < CHOICE_TTL)


def _listed(store, device, snapshot):
    rows = [store.memory(i, device) for i in snapshot.get("ids", ())]
    if all(r and r["status"] == "active" for r in rows) and _stamp(rows) == snapshot.get("version"):
        return rows
    return []


def _followup(t, ctx):
    pending = ctx.get("pending")
    if pending == "memory_fresh":
        return bool(_FRESH.fullmatch(t))
    if pending in ("memory_fix", "memory_forget"):
        return t in _CANCEL or _number(re.sub(r"^(?:удали|исправь|забудь) ", "", t)) is not None
    if pending == "memory_clear":
        return t in _CANCEL | _CONFIRM | {"да", "подтверждаю"}
    return False


def is_memory_write(text, ctx=None):
    """Recognize the complete memory turn before general voice normalization."""
    t = normal(text)
    if t in ("забудь наш разговор", "забудь", "не предлагай это", "не предлагай мне это"):
        return False
    return bool(
        _followup(t, ctx or {})
        or t in _CLEAR | _CONFIRM | _SHOW
        or _CORRECT.fullmatch(t)
        or _FORGET.fullmatch(t)
        or _EXPLICIT.fullmatch(t)
        or _DECISION.fullmatch(t)
        or _PUT.fullmatch(t)
        or _IDEA.fullmatch(t)
        or _MOVIE_BAD.fullmatch(t)
        or _MOVIE_GOOD.fullmatch(t)
        or _NEGATIVE.fullmatch(t)
    )


def release_unrelated(store, device, text, dialog, ctx=None):
    """Disarm a pending answer before an unrelated utterance leaves the voice router."""
    ctx = store.context(device) if ctx is None else ctx
    if ctx.get("dialog") and ctx["dialog"] != dialog and (ctx.get("pending") in _MEMORY_PENDING or ctx.get("memory_list")):
        # Preserve the offer for its owner. An attempted answer must reach
        # the guard below, but other commands can route independently.
        return ctx if _followup(normal(text), ctx) else {}
    if ctx.get("memory_list") and not ctx.get("memory_focus") and not ctx.get("pending"):
        if not is_memory_write(text, ctx):
            store.set_context(device)
            return {}
    if ctx.get("pending") in _MEMORY_PENDING:
        t = normal(text)
        if not _followup(t, ctx) and not (t == "не записывай" and ctx["pending"] == "memory_fresh"):
            store.set_context(device)
            return {}
    return ctx


def _location(row):
    """Split the stored subject from its destination, including pre-upgrade records."""
    if row["kind"] in ("place", "fact"):
        for value in (row["body"] or "", row["title"]):
            match = _LOCATION.fullmatch(value.replace(" лежит/стоит ", " "))
            if match and normalize(match[1]) not in VAGUE_OBJECTS:
                return match[1].strip(" ,.—"), match[2]
    return None


def _entry(kind, body, meta=None, title=None):
    return dict(kind=kind, title=(title or body)[:300], body=body, meta=meta or {})


def _parse(t):
    match = _EXPLICIT.fullmatch(t)
    value = match[1].strip(" ,.") if match else t
    if (m := _IDEA.fullmatch(value)) and (match or value.startswith(("моя идея", "идея:", "добавь идею", "сохрани в память идею"))):
        return _entry("idea", m[1])
    if m := _DECISION.fullmatch(value):
        return _entry("decision", m[1])
    if m := _MOVIE_BAD.fullmatch(value):
        movie = m[1] or m[2]
        return _entry("movie", f"забракован: {movie}", {"rating": "bad"}, f"фильм «{movie}»")
    if m := _MOVIE_GOOD.fullmatch(value):
        return _entry("movie", f"понравился: {m[1]}", {"rating": "good"}, f"фильм «{m[1]}»")
    if m := _NEGATIVE.fullmatch(value):
        return _entry("preference", "не предлагать: " + m[1], {"negative": True})
    if (m := _PUT.fullmatch(value)) and not re.match(r"(?:таймер|будильник|музыку|фильм|сериал|видео)\b", m[1]):
        place = _LOCATION.fullmatch(m[1])
        if place and normalize(place[1]) not in VAGUE_OBJECTS:
            return _entry("place", f"{place[1]} — {place[2]}", {"subject": place[1]})
    if match:
        if m := re.fullmatch(r"(?:мое )?предпочтение[:, ]+(.+)", value):
            return _entry("preference", m[1])
        if re.match(r"(?:я (?:не )?(?:люблю|предпочитаю|терпеть не могу)|мне (?:не )?нравится|мой любимый|моя любимая)\b", value):
            return _entry("preference", value)
        return _entry("fact", value)


def _replace(row, new, *, fresh=False):
    """A location fragment replaces only the destination, never the whole subject."""
    old = _location(row)
    if old and re.fullmatch(_WHERE, new):
        subject = old[0]
        if row["kind"] == "place":
            return _entry("place", f"{subject} — {new}", {"subject": subject})
        return _entry("fact", f"{subject} {new}")
    if row["kind"] == "movie":
        title = new.removeprefix("фильм ")
        bad = json.loads(row["meta"]).get("rating") == "bad"
        return _entry("movie", ("забракован: " if bad else "понравился: ") + title, title=f"фильм «{title}»")
    if row["kind"] == "preference" and json.loads(row["meta"]).get("negative"):
        return _entry("preference", "не предлагать: " + new.removeprefix("не предлагать: "))
    if row["kind"] == "place":
        match = _LOCATION.fullmatch(new)
        if not match:
            return None
        return _entry("place", f"{match[1]} — {match[2]}", {"subject": match[1]})
    if fresh and row["kind"] == "fact":
        if old and not normalize(new).startswith(normalize(old[0]) + " "):
            return None
        if not old and not set(normalize(new).split()).intersection(normalize(row["title"]).split()):
            return None
    return _entry(row["kind"], new)


def _same(row, entry):
    return row["kind"] == entry["kind"] and all(
        " ".join(row[key].lower().replace("ё", "е").split()) == " ".join(entry[key].lower().replace("ё", "е").split())
        for key in ("title", "body")
    )


def _source(device, dialog):
    # The panel may also operate with the station identity. Use the session
    # marker in that case, without writing its identifier into the record.
    return "panel" if device.startswith("acc:") or (dialog or "").startswith("panel-") else "voice"


def _remember(assistant, device, dialog, row_id):
    if _safe_dialog(device, dialog):
        row = assistant.store.memory(row_id, device)
        assistant.store.set_context(device, pending="memory_fresh", dialog=dialog, ts=time.time(), id=row_id, version=_stamp([row]))


def _save(assistant, device, dialog, entry):
    from .assistant import Reply

    memory = assistant.memory
    if not entry["body"] or normalize(entry["body"]) in VAGUE_OBJECTS or len(entry["body"]) > 4000:
        return Reply("Назови, что именно запомнить.", True)
    rows = memory.active(device)
    for row in rows:
        if _same(row, entry):
            _remember(assistant, device, dialog, row["id"])
            return Reply("Это уже записано. " + row["title"] + ".")
    # Only move the very same named object. A related word, an embedding or
    # an unqualified fact ("отпуск в сентябре") is not a safe replacement key.
    previous = []
    target = _location(entry)
    if target:
        for row in rows:
            prior = _location(row)
            if not prior or normalize(prior[0]) != normalize(target[0]):
                continue
            physical = re.search(r"\b(?:ключи|кошелек|паспорт|документы|очки|пульт|телефон|зарядка|корм|лекарства|наушники)\b", target[0])
            if (
                physical
                or "place" in (entry["kind"], row["kind"])
                or re.search(r"\b(?:теперь|лежит|лежат|стоит|хранится|находится)\b", entry["body"])
            ):
                previous.append(row)
    elif entry["kind"] == "movie":
        previous = [r for r in rows if r["kind"] == "movie" and r["title"] == entry["title"]]
    if len(previous) > 1:
        return Reply("Есть несколько записей. Скажи «покажи память», затем уточни номер записи.", True)
    if previous:
        old = previous[0]
        if target and _location(old)[1] == target[1]:
            _remember(assistant, device, dialog, old["id"])
            return Reply("Это уже записано. " + old["title"] + ".")
        if old["kind"] == "place" and entry["kind"] != "place":
            entry = _replace(old, target[1])
        row_id = memory.supersede(old, device, source=_source(device, dialog), **entry)
        if not row_id:
            return Reply("Запись изменилась. Сначала проверь её.")
    else:
        row_id = memory.add(device, source=_source(device, dialog), **entry)
    assistant.remember_background(row_id)
    _remember(assistant, device, dialog, row_id)
    prefix = {
        "decision": "Записала решение",
        "idea": "Записала идею",
        "place": "Записала",
        "preference": "Записала предпочтение",
        "movie": "Записала",
    }.get(entry["kind"], "Запомнила")
    return Reply(f"{prefix}: {entry['body']}.")


def _rewrite(assistant, device, dialog, row, new, *, fresh=False):
    from .assistant import Reply

    if not new or normalize(new) in VAGUE_OBJECTS or len(new) > 3800 or _MULTI.search(new):
        return Reply("Скажи одну поправку без других команд. Запись не меняла.")
    entry = _replace(row, new, fresh=fresh)
    if not entry:
        return Reply("Скажи целиком, что исправить. Запись не меняла.")
    if _same(row, entry):
        return Reply("Так уже записано.")
    row_id = assistant.memory.supersede(row, device, source=_source(device, dialog), **entry)
    if not row_id:
        return Reply("Запись изменилась. Покажи список заново.")
    assistant.remember_background(row_id)
    _remember(assistant, device, dialog, row_id)
    return Reply(f"Исправила: было «{row['title']}», теперь «{entry['body']}».")


def _apply(assistant, device, dialog, row, new):
    from .assistant import Reply

    if new is not None:
        return _rewrite(assistant, device, dialog, row, new)
    if not assistant.memory.forget(device, row["id"], expected=row):
        return Reply("Запись уже изменилась. Ничего не удалила.")
    return Reply("Забыла запись «" + row["title"] + "».")


def _safe_dialog(device, dialog):
    # An account name alone may be shared by several browser sessions.
    return bool(dialog and not (device.startswith("acc:") and dialog == device))


def _target(assistant, device, dialog, ctx, query, new):
    from .assistant import Reply

    store, memory = assistant.store, assistant.memory
    query = query.strip(" ,.")
    if normalize(query) in VAGUE_OBJECTS or _MULTI.search(query) or re.search(r"\b(?:и|не|все|всю)\b", query):
        return Reply("Назови одну запись или её номер. Ничего не меняла.", True)
    number = _number(query)
    if number is not None:
        rows = _listed(store, device, ctx.get("memory_list", {})) if _fresh(ctx, dialog) and _safe_dialog(device, dialog) else []
        # Legacy single-turn callers can name the sole record explicitly,
        # but cannot delete by an unbound number.
        if not dialog and not ctx and number == 1 and new is not None:
            active = memory.active(device)
            if len(active) == 1 and _location(active[0]) and normalize(new).startswith(normalize(_location(active[0])[0]) + " "):
                rows = active
        if not 1 <= number <= len(rows):
            return Reply("Сначала скажи «покажи память» и назови номер из свежего списка.")
        return _apply(assistant, device, dialog, rows[number - 1], new)
    if re.match(r"^(?:номер|вариант|запись номер)\b", query):
        return Reply("Назови один номер из свежего списка.")
    # Mutations never use semantic or fuzzy ranking. A declined action cannot
    # silently become a newly saved fact.
    rows = [result["row"] for result in memory.exact(device, query, limit=6)]
    if not rows:
        return Reply("Такой записи не нашла. Ничего не меняла.")
    if len(rows) == 1:
        return _apply(assistant, device, dialog, rows[0], new)
    if len(rows) > 5 or not _safe_dialog(device, dialog):
        return Reply("Подходят несколько записей. Уточни название или выбери запись в панели.")
    pending = "memory_forget" if new is None else "memory_fix"
    store.set_context(device, pending=pending, dialog=dialog, ts=time.time(), memory_list=_snapshot(rows), new=new)
    options = "; ".join(f"{i}: {r['title']}" for i, r in enumerate(rows, 1))
    return Reply(("Какую запись забыть? " if new is None else "Какую запись исправить? ") + options + ". Назови номер.", True)


def handle(assistant, device, t, ctx, dialog, raw=None):
    from .assistant import Reply

    store = assistant.store
    pending = ctx.get("pending")
    if re.search(r'[?«»"“”]|\.{2}|…', raw or "") and (
        _followup(t, ctx) or t in _CONFIRM | _CLEAR or _FORGET.fullmatch(t) or _CORRECT.fullmatch(t)
    ):
        if pending in _MEMORY_PENDING:
            store.set_context(device)
        return Reply("Для изменения памяти нужна однозначная команда. Ничего не меняла.")
    if _followup(t, ctx):
        if pending == "memory_fresh":
            correction = (_FRESH.fullmatch(t)[1] or "").strip(" ,.")
            if not correction or _CORRECTION_DECLINE_RE.fullmatch(correction):
                store.set_context(device)
                return None
            if not _safe_dialog(device, dialog) or ctx.get("dialog") != dialog:
                return Reply("Запись из другого разговора. Скажи целиком, что исправить.")
            store.set_context(device)
            if not _fresh(ctx, dialog):
                return Reply("Запись устарела. Скажи целиком, что исправить.")
            row = store.memory(ctx.get("id"), device)
            if not row or row["status"] != "active" or _stamp([row]) != ctx.get("version"):
                return Reply("Свежая запись уже изменилась. Ничего не меняла.")
            return _rewrite(assistant, device, dialog, row, correction, fresh=True)
        if not _fresh(ctx, dialog) or not _safe_dialog(device, dialog):
            if dialog == ctx.get("dialog"):
                store.set_context(device)
            return Reply("Выбор устарел или сделан в другом разговоре. Повтори запрос.")
        store.set_context(device)
        if t in _CANCEL:
            return Reply("Ничего не меняла.")
        if pending == "memory_clear":
            if t not in _CONFIRM:
                return Reply("Очистку не подтверждали. Память сохранена.")
            rows = store.memories(device, statuses=("active", "superseded"))
            if _stamp(rows) != ctx.get("version") or not store.clear_memory(device, rows):
                return Reply("Список изменился. Ничего не удалила.")
            return Reply("Общая память очищена.")
        rows = _listed(store, device, ctx.get("memory_list", {}))
        verbs = r"^(?:удали|забудь) " if pending == "memory_forget" else r"^исправь "
        n = _number(re.sub(verbs, "", t))
        if not rows or not n or n > len(rows) or (pending == "memory_fix") != (ctx.get("new") is not None):
            return Reply("Номер не подходит или список изменился. Повтори запрос.")
        return _apply(assistant, device, dialog, rows[n - 1], ctx.get("new"))
    if pending in _MEMORY_PENDING and t != "не записывай":
        if ctx.get("dialog") == dialog:
            store.set_context(device)
        ctx = {}
    if t in _CONFIRM:
        return Reply("Нет актуального запроса на очистку памяти.")
    if t in _CLEAR:
        rows = store.memories(device, statuses=("active", "superseded"))
        if not rows:
            return Reply("В долговременной памяти нет записей.")
        if not _safe_dialog(device, dialog):
            return Reply("Общую память можно очистить только с подтверждением в одном разговоре.")
        store.set_context(device, pending="memory_clear", dialog=dialog, ts=time.time(), version=_stamp(rows))
        return Reply("Это удалит все записи общей памяти и их прошлые версии. Для подтверждения скажи «подтверждаю очистку памяти».", True)
    if t in _SHOW:
        rows = assistant.memory.active(device)[-12:]
        if not rows:
            return Reply("В долговременной памяти пока ничего нет.")
        bind_rows(store, device, dialog, rows)
        return Reply(
            "Я помню: " + "; ".join(f"{i}: [{KIND_LABELS.get(r['kind'], r['kind'])}] {r['title']}" for i, r in enumerate(rows, 1)) + "."
        )
    if m := _CORRECT.fullmatch(t):
        return _target(assistant, device, dialog, ctx, m[1], m[2].strip(" ,."))
    if (m := _FORGET.fullmatch(t)) and t not in ("забудь наш разговор", "забудь"):
        topic = (m[2] or "").strip(" ,.")
        if topic in VAGUE_OBJECTS:
            return Reply("Что именно забыть? Назови запись." if m[1] == "забудь" else "Что именно удалить? Назови запись.", True)
        return _target(assistant, device, dialog, ctx, topic, None)
    if not ctx.get("pending") or ctx.get("pending") == "memory_fresh":
        entry = _parse(t)
        if entry:
            if (raw or "").rstrip().endswith("?"):
                return Reply("Это вопрос или просьба запомнить? Ничего не записала.")
            return _save(assistant, device, dialog, entry)
    return None
