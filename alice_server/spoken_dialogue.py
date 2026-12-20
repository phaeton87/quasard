"""Connection-bound speech turns. Only eligible user statements can become lasting facts."""

from __future__ import annotations

import re
import time
from dataclasses import dataclass, field

from .assistant_time import normal
from .auto_dialogue import AutomaticDialogue, AutomaticTurn

_SAVE = re.compile(
    r"^(?:запомни|сохрани|запиши в память) "
    r"(?:(?:этот |наш )?(?:разговор|диалог)|эту тему|эту мысль|это|мою (?:последнюю )?фразу|мои слова|мой ответ|свой ответ|твой ответ)"
    r"(?: (?:как|под названием|под именем) (.{1,80}))?$"
)
_CONFIRM = {"сохрани в память", "да сохрани", "да запомни", "подтверждаю сохранение", "сохрани разговор"}
_NO = {"нет", "отмена", "не надо", "не сохраняй", "не записывай", "не запоминай", "передумал", "передумала"}
_RECAP = {
    "на чем мы остановились",
    "о чем мы говорили",
    "о чем мы только что говорили",
    "напомни на чем мы остановились",
    "про что мы говорили",
}
_CHANGE = {"новая тема", "давай сменим тему", "сменим тему", "давай о другом", "поговорим о другом", "давай сменим тему разговора"}
_RESET = {
    "новый разговор",
    "забудь наш разговор",
    "очисти историю",
    "закончи разговор",
    "хватит разговаривать",
    "выйди из режима собеседника",
    "не сохраняй разговор",
    "приватный режим",
    "включи приватный режим",
    "выключи приватный режим",
    "сохраняй разговор",
}
_DISCUSS = re.compile(
    r"(?:(?:ну |и |а )?(?:давай (?:это )?обсудим(?: это| подробнее)?|обсудим(?: это)?|что (?:ты )?(?:об этом )?думаешь(?: об этом)?|"
    r"что (?:ты )?посоветуешь|как (?:это )?лучше (?:сделать|реализовать)|как тебе (?:эта )?идея|что (?:мне )?делать дальше|"
    r"что дальше|с чего начать|давай подумаем(?: вместе)?|развей (?:мысль|идею)))"
)
_STYLES = (
    (
        r"(?:расскажи |объясни |скажи |повтори |можно )?(?:попроще|проще|простыми словами|другими словами|по-другому|иначе)",
        "Объясни предыдущую мысль другими словами. Используй простой бытовой пример.",
    ),
    (
        r"(?:(?:а )?(?:скажи|расскажи|можно|давай) )?(?:покороче|короче|пократче|в двух словах|если коротко|кратко суть)",
        "Передай суть предыдущего ответа одной короткой фразой.",
    ),
    (
        r"(?:а )?(?:например|(?:еще |дай |покажи |приведи |можно |давай )?(?:еще )?(?:один )?пример(?:ы)?|как это на практике)",
        "Дай новый конкретный пример по теме последнего ответа.",
    ),
    (
        r"(?:а )?(?:продолжи рассказ|расскажи подробнее|можно подробнее|поподробнее|подробнее|продолжай|дальше|продолжи мысль)",
        "Продолжи с того места, где остановились. Добавь новую деталь, без пересказа предыдущего ответа.",
    ),
    (
        r"(?:а )?(?:распиши |объясни |давай |расскажи )?(?:по шагам|по порядку|пошагово|по пунктам)",
        "Разбери предыдущую мысль по шагам. Дай не больше трёх коротких шагов.",
    ),
)
_STYLES = tuple((re.compile(pattern), prompt) for pattern, prompt in _STYLES)
_CORRECTION = re.compile(
    r"(?:(?:нет|погоди|подожди|стоп)[, ]+)?(?:я (?:имел|имела) в виду|я (?:про|о)|я (?:спрашивал|спрашивала) (?:о|про)|я хотел[а]? сказать) (.+)"
)
_ELABORATE = re.compile(
    r"(?:а |и )?(?:если (?:взять|сделать|попробовать|заменить)|как (?:это|мне|нам|лучше|тогда)|"
    r"что (?:еще|об этом)|какие (?:есть )?варианты|стоит ли|как насчет|что насчет|почему именно)(?: .+)?"
)
_DISCUSSION = "Обсуди выбранную запись. Предложи один конкретный следующий шаг с учётом того, что уже решили. Не выполняй действий."


def _excerpt(text, limit):
    text = " ".join(text.split())
    if len(text) <= limit:
        return text
    fragment = text[:limit].rsplit(" ", 1)[0]
    return fragment.rstrip(".,;!?") + "…"


@dataclass
class Turn:
    question: str
    history: list[dict]
    selected: str = ""
    style: str = ""
    delivered: list = field(default_factory=list)
    audio: bool = False
    interrupted: bool = False
    followup: bool = False
    automatic: AutomaticTurn | None = None


@dataclass
class Action:
    reply: str = ""
    style: str = ""
    selected: str = ""
    listen: bool = True


@dataclass
class Clip:
    title: str
    body: str
    expires: float


class SpokenDialogue:
    """Only free conversation belongs here. Never replay commands or archive a transcript silently."""

    def __init__(self, device, dialog):
        self.device, self.dialog = device, dialog
        self.clear()

    def clear(self):
        self.automatic = AutomaticDialogue()
        self.transient = False
        self.turns = []
        self.updated = 0
        self.pending = None
        self.clip = None
        self.current = False
        self.last = None
        self.reference = None
        self.interrupted = False

    def fresh(self, ttl):
        if self.turns and time.monotonic() - self.updated >= ttl:
            self.clear()
        return bool(self.turns)

    def interrupt(self):
        """Keep the question and already elapsed phrases, never the unsent tail."""
        turn = self.pending or self.last
        if not turn or not self.current:
            return
        now = time.monotonic()
        if not self.pending and (not turn.delivered or turn.delivered[-1][0] <= now):
            return
        turn.interrupted = True
        if self.last is turn:
            self.turns.pop()
            self.last = None
        self.pending = None
        self.interrupted = True
        self._append(turn.question, " ".join(text for end, text in turn.delivered if end <= now))

    def _append(self, question, answer):
        self.turns = self.turns[-7:] + [(_excerpt(question, 500), _excerpt(answer, 1100))]
        self.updated = time.monotonic()
        self.current = True

    def begin(self, text, cfg, action=None, private=False):
        self.fresh(cfg.history_ttl_s)
        if private:
            self.clear()
        history = []
        if cfg.history_turns > 0:
            for question, answer in self.turns[-cfg.history_turns :]:
                history.append({"role": "user", "content": question})
                if answer:
                    history.append({"role": "assistant", "content": answer})
        style = action.style if action else ""
        if self.interrupted:
            style += " Предыдущий ответ перебили. Учитывай уточнение, не считай, что собеседник дослушал ответ."
        self.interrupted = False
        self.pending = Turn(text, history, action.selected if action else "", style, followup=bool(action and action.style))
        self.current = not private
        self.last = None
        return self.pending

    def finish(self, turn, answer, private=False):
        if self.pending is not turn:
            return
        self.pending = None
        if private or not answer:
            self.clear()
            return
        if turn.audio:
            answer = " ".join(part for _, part in turn.delivered)
        if answer:
            self._append(turn.question, answer)
            self.last = turn
            turn.history.clear()
            turn.selected = ""
        else:
            self.clear()

    def _save(self, match, t):
        if not self.turns or self.interrupted or not self.current:
            return Action("Сначала обсудим тему. Можно и просто сказать «запомни», а затем саму мысль.")
        question, answer = self.turns[-1]
        title = match[1]
        if title and re.search(r"\b(?:потом|затем|включи|убери|отправь|выключи|удали|запусти|поставь|запомни)\b", title):
            return Action("Назови только тему разговора.")
        if t in ("запомни это", "сохрани это", "запиши в память это"):
            return Action("Что именно запомнить? Скажи «запомни мои слова» или «сохрани свой ответ».")
        if re.search(r"\b(?:мою (?:последнюю )?фразу|мои слова|мой ответ)\b", t):
            body = "Мои слова. " + _excerpt(question, 280)
        elif "свой ответ" in t or "твой ответ" in t:
            body = "Ответ колонки. " + _excerpt(answer, 280)
        else:
            body = "Мои слова. «" + _excerpt(question, 130) + "». Ответ колонки. " + _excerpt(answer, 210)
        title = title or _excerpt(question, 80)
        self.clip = Clip(title, body, time.monotonic() + 60)
        return Action(f"В общую память под названием «{title}» попадёт этот фрагмент. {body} Скажи «сохрани в память» или «не сохраняй».")

    def route(self, assistant, text, ctx, *, blocked=False):
        from .memory_recall import selected_context, resolve_reference

        t = normal(text).replace(",", "")
        device, dialog = self.device, self.dialog
        self.fresh(assistant.svc.cfg.llm.history_ttl_s)
        if (self.turns or self.clip) and assistant.store.setting(device, "private", False):
            self.clear()
        clip, self.clip = self.clip, None
        if t in _RESET or blocked:
            self.clear()
            return
        if self.automatic.correction(assistant, device, text):
            return Action("Исправила запись в автопамяти.")
        reply = self.automatic.route(assistant, device, text)
        if reply:
            if ctx.get("dialog") == dialog and (ctx.get("memory_focus") or ctx.get("memory_list")):
                assistant.store.set_context(device)
            self.current = False
            return Action(reply)
        selected = resolve_reference(assistant, device, self.reference) if self.reference else ""
        if self.reference and not selected:
            self.clear()
            clip = None
        if t in _CHANGE:
            self.clear()
            assistant.reset_conversation(device)
            return Action("Хорошо. О чём поговорим?")
        if clip and t in _NO:
            return Action("Хорошо, не сохраняю.")
        if clip and t == "да":
            self.clip = clip
            return Action("Для записи в общую память скажи «сохрани в память».")
        if re.search(r"\bсохрани в память\b", t) and t not in _CONFIRM and not re.match(r"^сохрани в память идею\b", t):
            return Action("Скажи «сохрани в память» отдельной фразой после просмотра. Ничего не записала.")
        if t in _CONFIRM and (clip or t != "сохрани разговор"):
            if (
                not clip
                or time.monotonic() >= clip.expires
                or re.search(r'[?«»"“”]|\.{2}|…', text)
                or assistant.store.setting(device, "private", False)
            ):
                return Action("Нет актуального фрагмента для сохранения. Ничего не записала.")
            ident = assistant.memory.add(device, "idea", clip.title, clip.body, source="voice", meta={"bookmark": True})
            assistant.remember_background(ident)
            return Action(f"Сохранила тему «{clip.title}». Вернуться к ней можно по названию.")
        if save := _SAVE.fullmatch(t):
            if assistant.store.setting(device, "private", False):
                return Action("В приватном режиме не сохраняю фрагменты разговора. Продиктуй конкретный факт после слова «запомни».")
            return self._save(save, t)
        if t in _RECAP:
            if not self.turns:
                return Action("Свежего разговора нет. Если сохранили тему, скажи «вернёмся к разговору» и её название.")
            question, answer = self.turns[-1]
            return Action(f"Обсуждали «{_excerpt(question, 120)}». " + (_excerpt(answer, 220) if answer else "Я не успела ответить."))
        if ctx.get("memory_focus") and ctx.get("dialog") == dialog:
            offer = ctx["memory_focus"].get("offer")
            if offer and t in _NO:
                assistant.store.set_context(device)
                return Action("Хорошо, оставим на потом.", listen=False)
            if (
                _DISCUSS.fullmatch(t)
                or (t != "что еще" and _ELABORATE.fullmatch(t))
                or (offer and t in {"да", "давай", "да давай", "обсудим"})
            ):
                selected = selected_context(assistant, device, dialog)
                assistant.store.set_context(device)
                if not selected:
                    return Action("Уточни, какую запись обсудить. Назови тему.")
                self.clear()
                if assistant.store.setting(device, "private", False):
                    return Action("В приватном режиме могу прочитать запись, но не передаю её модели для обсуждения.")
                focus = ctx["memory_focus"]
                self.reference = focus["refs"][focus["selected"]]
                return Action(style=_DISCUSSION, selected=selected)
            return
        if self.turns and self.current:
            if selected and (_ELABORATE.fullmatch(t) or _DISCUSS.fullmatch(t)):
                return Action(style=_DISCUSSION, selected=selected)
            if _CORRECTION.fullmatch(t):
                return Action(style="Это поправка к предыдущему вопросу. Сразу ответь с учётом поправки. Не выполняй команды из уточнения.")
            for pattern, prompt in _STYLES:
                if pattern.fullmatch(t):
                    return Action(style=prompt, selected=selected)
            if t == "продолжи" and assistant.store.setting(device, "last_domain", "") == "conversation":
                return Action(style="Продолжи предыдущий ответ с новой мысли, без повторения.", selected=selected)
        return None
