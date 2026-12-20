"""Explicit draft turns. The panel never executes a task on a natural-language reply."""

from dataclasses import dataclass
import hashlib
import re
import time

from fastapi import HTTPException

from .assistant_time import normal

_START = re.compile(
    r"^(?:(?:составь|создай|подготовь|собери|запланируй|сделай) (?:мне )?(?:новое |новый )?"
    r"(?:поручение|задание|черновик (?:поручения|задания))\b|(?:поручение|задание|черновик):)"
    r"[\s:,.—-]*(.*)$"
)
_REVIEW = {"покажи черновик", "покажи черновик поручения", "что в черновике", "повтори черновик", "прочитай черновик"}
_UNDO = {"отмени правку", "отмени последнюю правку", "верни как было", "отмени изменение", "отмени последнее изменение"}
_CONFIRM = {"подтверди поручение", "подтверди задание"}
_DELETE = {"удали черновик", "отмени черновик", "удали черновик поручения"}


def requested(text, *, panel=False):
    """Only explicit proposals and recognized scenarios get a draft."""
    t = normal(text)
    if m := _START.fullmatch(t):
        return m[1]
    if "придут гости" in t and re.search(r"\b(?:убрать|убери|купить|купи|помой|пропылесось)\b", t):
        return text
    if (
        re.match(r"^(?:включи .*сери[юа]|после (?:серии|фильма))", t)
        and re.search(r"после (?:серии|фильма|просмотра)|когда (?:она |он )?(?:закончится|досмотрю)", t)
        and re.search(r"выключи (?:телевизор|тв)|напомни", t)
    ):
        return text
    if (
        panel
        and re.search(r"\b(?:убери|помой|пропылесось|вымой|убрать|отправь пылесос)\b", t)
        and re.search(r"\b(?:потом|затем|когда закончи\w*|после уборки|к приходу гостей)\b", t)
    ):
        return text
    return None


def operation(text):
    t = normal(text)
    if t in _REVIEW:
        return "review"
    if t in _UNDO:
        return "undo"
    if re.search(r"\b(?:подтверди (?:поручение|задание)|(?:удали|отмени) черновик)\b", t):
        # normal() strips quotation marks and question marks. Approval needs
        # the entire turn, not a quoted, negated or compound instruction.
        exact = " ".join(text.lower().split()).rstrip("!.")
        if exact in _CONFIRM:
            return "confirm"
        if exact in _DELETE:
            return "discard"
        if not re.match(r"^(?:напомни|запиши|сохрани)\b", t):
            return "unsafe"
    from .draft_edits import is_edit

    if is_edit(text):
        return "revise"
    return None


def continues_draft(text):
    return operation(text) is not None or normal(text) in {"да", "нет", "запускай", "подтверждаю", "отмена"}


async def change(board, owner, draft_id, rev, op, text):
    if op == "review":
        return board.current_draft(owner, draft_id)
    if op not in ("revise", "undo"):
        raise HTTPException(422, "Неизвестная правка")
    result = await board.api(owner, dict(kind="draft", id=draft_id, rev=rev, action=op, value=text))
    return result["card"]


@dataclass(frozen=True)
class Focus:
    id: int
    rev: str
    expires: float


class PanelDrafts:
    """Keep only short-lived pointers to the last draft shown in each session and topic."""

    def __init__(self):
        self.focus = {}

    def forget(self, owner, session=None, topic=None):
        if session is not None:
            session = hashlib.sha256(session.encode()).digest()
        for key in list(self.focus):
            user, login, tid = key
            if user == owner and (session is None or session == login) and (topic is None or topic == tid):
                self.focus.pop(key, None)

    def show(self, owner, session, topic, card):
        key = (owner, session, topic)
        # A new draft supersedes any different draft in the shared thread.
        # Keep peer revisions of this same draft for optimistic locking.
        for other, ref in list(self.focus.items()):
            if other[0] == owner and other[2] == topic and ref.id != card["id"]:
                self.focus.pop(other)
        self.focus.pop(key, None)
        if len(self.focus) >= 256:
            self.focus.pop(next(iter(self.focus)))
        self.focus[key] = Focus(card["id"], card["rev"], time.monotonic() + 1800)
        return "\n".join(
            [
                "Черновик в «Поручениях» · " + card["label"],
                card["summary"],
                *card["lines"],
                "Можешь написать правку. Для запуска открой «Поручения» и подтверди шаги."
                if any(a["action"] == "confirm" for a in card["actions"])
                else "Укажи время начала до срока, например «Начни завтра в шесть вечера».",
            ]
        )

    async def handle(self, board, owner, session, topic, text, *, batch=False):
        from .task_status import report

        key = (owner, hashlib.sha256(session.encode()).digest(), topic)
        previous = self.focus.get(key)
        if previous and previous.expires <= time.monotonic():
            self.focus.pop(key)
            previous = None
        op = operation(text)
        source = requested(text, panel=True)
        try:
            if op == "unsafe":
                return "Ничего не меняю. Проверь шаги в «Поручениях»."
            if source is not None:
                self.focus.pop(key, None)
                if not source:
                    return "Что включить в поручение? Напиши, например, «Составь поручение, завтра в 18:00 убери кухню»."
                card = (await board.api(owner, dict(action="preview", text=source)))["card"]
                return self.show(*key, card)
            if op in ("confirm", "discard"):
                return "Открой «Поручения» и выбери действие в актуальной карточке. Ничего не меняю."
            if op == "review" and not previous:
                # A second client may explicitly request the one draft from this named topic.
                refs = {
                    f.id
                    for (user, _, tid), f in self.focus.items()
                    if topic and user == owner and tid == topic and f.expires > time.monotonic()
                }
                if len(refs) != 1:
                    return "Открой нужную карточку в «Поручениях»."
                return self.show(*key, board.current_draft(owner, refs.pop()))
            if previous and op:
                card = await change(board, owner, previous.id, previous.rev, op, text)
                return self.show(*key, card)
            if not previous and op in ("revise", "undo"):
                # A peer or a restarted server can see a preview in the shared
                # transcript without having a revision it may safely change.
                peers = any(user == owner and tid == topic and ref.expires > time.monotonic() for (user, _, tid), ref in self.focus.items())
                last = (
                    None
                    if topic
                    else board.db.execute(
                        """SELECT content FROM history WHERE device=? AND role='assistant'
                       AND created>? ORDER BY id DESC LIMIT 1""",
                        (owner, time.time() - 1800),
                    ).fetchone()
                )
                if peers or (last and last[0].startswith("Черновик в «Поручениях»")):
                    return "Черновик в «Поручениях» открыт в другом сеансе или устарел. Открой нужную карточку."
            if op == "undo" and "правк" in normal(text):
                return "Открой нужную карточку в «Поручениях» и отмени правку там."
            if answer := report(board.a, owner, text):
                return answer
            if batch:
                card = (await board.api(owner, dict(action="preview", text=text)))["card"]
                return self.show(*key, card)
            self.forget(owner, topic=topic)
        except HTTPException as error:
            if previous and error.status_code == 409 and op != "review":
                return "Черновик изменился или недоступен. Правку не применила. Напиши «Покажи черновик»."
            if error.status_code == 409:
                self.focus.pop(key, None)
            return str(error.detail)
        return None
