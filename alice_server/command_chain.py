"""Compile complete, immediate requests before dispatching any of their actions."""
from __future__ import annotations

import re
import time
from dataclasses import dataclass, replace

from . import assistant_plans, emby_commands as tv, intents, lotok, shopping, vacuum
from .assistant_time import when
from .phrases import normal
from .spoken_requests import next_room
from .spoken_time import media_move, seconds, timer_request
from .voice_intent import interpret_voice
from .voice_repairs import timer_reply


@dataclass(frozen=True)
class Schedule:
    label: str
    seconds: int = 0
    due: float = 0


@dataclass(frozen=True)
class Step:
    kind: str
    value: str | Schedule | vacuum.VacuumCommand | tv.Command | tuple = ""


@dataclass(frozen=True)
class Chain:
    steps: tuple[Step, ...] = ()
    error: str = ""

    @property
    def local(self):
        return all(s.kind in ("clock", "read", "timer", "alarm", "reminder", "shopping") for s in self.steps)


_UNCLEAR = Chain(error="Я услышала несколько действий. Какое выполнить первым?")
_CANCEL = Chain(error="Хорошо, ничего не меняю.")
# Only connectors outside data fields are candidates. Numeric punctuation is not a boundary.
_JOIN = re.compile(r"\b(?:(?:а |и )?(?:потом|затем|заодно|после этого)|(?:а|и) (?:еще|дальше|сразу)|и|плюс)\b"
                   r"|[,;!?](?!\d)|\.(?!\d)|\s[—–]\s")
_DATA = re.compile(r"^(?:(?:а |ты |можешь |слушай |пожалуйста |давай |мне |хочу |я |сначала )+)?"
                   r"(?:запиш\w*|запом\w*|сохран\w*|напом\w*|добав\w*|внес\w*|купи\w*|запланир\w*|"
                   r"состав\w*|собери сценарий|создай сценарий|поставь напоминание|скачай|загрузи|"
                   r"(?:включи|поставь|найди|покажи|запусти) (?:мне )?(?:песню|трек|плейлист|альбом|группу)|"
                   r"сценарий|найди в заметках|поищи|переведи|повтори за мной)\b")
_START = re.compile(r"^(?:сначала|сперва|одновременно|а теперь|пожалуйста|давай|слушай|заодно|еще|ну|и|а) +")
# Составной вопрос о дате («какое сегодня число и день недели?») — не два действия.
_DATE_QUESTION = re.compile(
    r"^(?:а |ну |скажи |подскажи |пожалуйста )*(?:какое|какой|какая)\b[^?]*"
    r"\b(?:число|дата|день)\b[^?]*\b(?:недели|день)\b[^?]*\?$")
_CUE = re.compile(r"^(?:включи|выключи|вруби|выруби|поставь|поставить|запусти|заведи|установи|"
                  r"засеки|отсчитай|таймер|будильник|разбуди|убери|уберись|помой|пропылесось|почисти|"
                  r"отправь|пылесос|робота?|сделай|очисти|останови|верни|перемотай|отмотай|"
                  r"прибавь|убавь|продолжи|приглуши|напомни|маякни|подай сигнал|дай знать)\b")
_UNSAFE = re.compile(r"\b(?:не|нет|отмена|отбой|передумала?|если|либо|или|вместо|кроме|минус|"
                     r"точнее|вернее|без|нельзя|представь|допустим|отмени все)\b|"
                     r"[+−–-]\s*\d|\d\s*[-–—/.,+]\s*\d|\.{2,}|…")
# Time-led plans, dependencies and season workflows have their own handlers.
_DELAYED = re.compile(r"^(?:завтра|сегодня|послезавтра|после|через|когда|кажд\w+|в \d+)\b|"
                      r"\b(?:когда закончи\w*|как закончи\w*|когда он закончит|по окончании|после уборки|"
                      r"после нее|после серии|после просмотра|когда пылесос)\b")
_READ = {"покажи таймеры", "покажи будильники", "покажи напоминания", "мои дела", "список покупок",
         "мои заметки", "что с пылесосом", "состояние лотка", "какая погода", "погода на завтра",
         "погода", "какая погода завтра", "сколько осталось на таймере"}
# Новостные вопросы читаются через assistant.handle, как «какая погода».
_NEWS = re.compile(
    r"^(?:(?:а |ну )?(?:включи|поставь|расскажи|дай|покажи|прочитай|скажи|подскажи|какие) )?(?:мне )?"
    r"(?:(?:последние|свежие|сейчас|кратко|главные) )?(?:новости|новостей)(?: .{1,40})?$"
    r"|^(?:что (?:сейчас )?(?:случилось|происходит)|что нового)(?: в мире| сегодня| за сегодня)?$"
)
# Валютные вопросы: assistant.handle сам отвечает через webtools.context_for.
_CURRENCY = re.compile(r"\b(?:курс\w*|доллар\w*|евро|юан\w*|валют\w*)\b", re.I)
_VIDEO = {"on", "off", "pause", "resume", "stop", "start", "seek", "louder", "quieter",
          "mute", "unmute", "volume", "sub_on", "sub_off", "sub_eng", "audio", "next", "prev",
          "what", "remaining", "volume_get", "intro"}
_MUSIC = {"wave", "pause", "resume", "next", "prev", "seek", "what", "queue", "remaining", "position"}
_TIMER = re.compile(r"(?:(?:поставь|запусти|включи|установи|заведи|создай) )?таймер(?: (.+?))? на (.+)")
_ALARM = re.compile(r"(?:(?:(?:поставь|заведи|установи) )?будильник|разбуди(?: меня)?) (.+)")


def _trim(text):
    return _START.sub("", text.strip()).removesuffix(" пожалуйста")


def _timers(text):
    """Expand a shared unit only for an explicitly counted pair."""
    pair = re.fullmatch(r"(?:(?:поставь|запусти|заведи|установи) )?(?:мне )?(?:два|2) таймера"
                        r" (?:один )?на (.+?) и (?:(?:другой|второй) )?(?:на )?(.+)", text)
    if not pair:
        return None
    left, right = pair.groups()
    if not seconds(left) and (unit := re.search(r" (секунд\w*|минут\w*|час\w*|мин|сек)$", right)):
        left += unit[0]
    a, b = seconds(left), seconds(right)
    if not a or not b or a == b:
        return _UNCLEAR
    return Chain(tuple(Step("timer", Schedule("таймер", n)) for n in (a, b)))


def _schedule(text, tz):
    if match := _TIMER.fullmatch(text):
        label, amount = match.groups()
        if label:
            # Use the same validation as named spoken timers, including ambiguous labels.
            if not timer_request(f"засеки {amount} для {label}"):
                return None
        if n := seconds(amount):
            return Step("timer", Schedule(label or "таймер", n))
    if match := _ALARM.fullmatch(text):
        due, repeat, rest = when(match[1], tz=tz)
        if due and not repeat and not rest.strip():
            return Step("alarm", Schedule("Пора вставать", due=due))
    if re.fullmatch(r"напомни(?: мне)? через .+ .+", text):
        words = text.split("через ", 1)[1].split()
        for i in range(len(words)-1, 0, -1):
            if delay := seconds(" ".join(words[:i])):
                label = " ".join(words[i:])
                if not re.search(r"\b(?:секунд\w*|минут\w*|час\w*|через|завтра|сегодня)\b", label):
                    return Step("reminder", Schedule(label, delay))
    return None


def _step(raw, previous, tz):
    text = _trim(raw)
    if not text:
        return None
    if match := re.fullmatch(r"(?:поставь|засеки) (.+) на таймер", text):
        if seconds(match[1]):
            text = "поставь таймер на " + match[1]
    if previous and previous.kind == "tv" and previous.value.action == "on" and re.match(r"(?:фильм|сериал) ", text):
        text = "включи " + text
    if text in ("музыку", "телевизор", "телек", "тв"):
        if previous and previous.kind == "tv" and text == "музыку" and previous.value.action in ("on", "off"):
            text = ("включи " if previous.value.action == "on" else "выключи ") + text
        elif previous and previous.kind == "music" and text != "музыку" and previous.value[0] in ("wave", "pause"):
            text = ("включи " if previous.value[0] == "wave" else "выключи ") + text
        else:
            return None
    if previous and previous.kind == "timer" and re.fullmatch(r"(?:(?:один|второй|другой) )?на .+", text):
        text = "таймер на " + text.split("на ", 1)[1]
    if previous and previous.kind == "robot" and previous.value.action == "clean":
        robot = previous.value
        if text == "лоток":
            return Step("tray")
        if re.fullmatch(r"(?:помой|вымой|протри|пропылесось)(?: там же| там)?(?: полы?)?", text):
            return Step("robot", replace(robot, mode="vacuum" if text.startswith("пропылесось") else "mop"))
        text = next_room("теперь " + text, robot.mode) or text
    intent = timer_reply(interpret_voice(text), False)
    if not intent or intent.multiple_actions or intent.declined:
        return None
    text = intent.text.lower().replace("ё", "е")
    if task := _schedule(text, tz):
        return task
    if previous and text.startswith(("добавь ", "запиши ")) and shopping.batch_addition(text):
        return Step("shopping", text)
    if previous and previous.kind == "read" and previous.value.startswith("покажи ") and text in (
            "таймеры", "будильники", "напоминания"):
        text = "покажи " + text
    if match := re.fullmatch(r"(?:какие(?: у меня)?|покажи|прочитай|мои) (?:активные )?(таймеры|будильники|напоминания)", text):
        text = "покажи " + match[1]
    if re.fullmatch(r"(?:(?:скажи|подскажи|расскажи) )?(?:(?:какая )?завтра (?:будет )?погода|"
                    r"(?:какая )?(?:будет )?погод[ау] (?:на )?завтра)", text):
        text = "погода на завтра"
    if text in ("погоду", "скажи погоду", "расскажи погоду", "какая сейчас погода", "какая погода сейчас", "какая сегодня погода", "какая погода сегодня"):
        text = "какая погода"
    if previous and previous.kind == "read" and previous.value in ("что с пылесосом", "состояние лотка"):
        if text in ("пылесосом", "с пылесосом"):
            text = "что с пылесосом"
        if text in ("лотком", "с лотком"):
            text = "состояние лотка"
    if text in ("что с лотком", "состояние лотка"):
        text = "состояние лотка"
    if text in ("где пылесос", "состояние пылесоса", "заряд пылесоса"):
        text = "что с пылесосом"
    try:
        from datetime import datetime as _datetime
        from zoneinfo import ZoneInfo as _ZoneInfo
        from .agenda import request as _agenda_request
        agenda_hit = bool(_agenda_request(text, _datetime.now(_ZoneInfo(tz))))
    except Exception:
        agenda_hit = False
    if agenda_hit or text in _READ or _NEWS.match(text) or _CURRENCY.search(text):
        return Step("read", text)
    if lotok.match(text):
        return Step("tray")
    if robot := vacuum.match(text):
        if robot.action != "clean" or robot.room:
            return Step("robot", robot)
    screen = bool(previous and previous.kind == "tv")
    if screen and re.fullmatch(r"(?:продолжи|продолжай|поставь на паузу|пауза|возобнови)", text):
        text = "продолжи фильм с этого места" if "пауз" not in text else "поставь фильм на паузу"
    if screen and (move := media_move(text)) and not move.target:
        return Step("tv", tv.Command("seek", kind="current", value=move.seconds))
    command = tv.match(text, active=screen)
    if command and command.action in _VIDEO:
        if command.action in ("pause", "resume", "stop", "start", "seek"):
            command = replace(command, kind="current")
        return Step("tv", command)
    if command and command.action in ("play", "episode", "season") and command.title and re.match(
            r"^(?:включи|поставь|запусти) (?:фильм|сериал|видео) ", text):
        return Step("play", command)
    local = intents.match(text, timezone=tz)
    if local and local.directives and all(d["name"] in ("sound_louder", "sound_quiter", "sound_set_level")
                                          for d in local.directives):
        return Step("volume", tuple(local.directives))
    if local and local.text and not local.directives and (
            local.text.startswith(("Сейчас ", "Сегодня ", "Завтра ", "Послезавтра ", "Вчера ", "Позавчера ",
                                   "Через неделю ", "Через месяц ", "Новый год ", "До "))
            or re.match(r"^В .+ сейчас ", local.text)
            or re.match(r"^[А-ЯЁ][а-яё]+ [а-яё]+ .+ года — (?:понедельник|вторник|среда|четверг|пятница|суббота|воскресенье)\.$", local.text)
            or re.match(r"^В [а-яё]+ \d{4} года — ", local.text)
            or re.match(r"^(?:Да|Нет), сегодня (?:понедельник|вторник|среда|четверг|пятница|суббота|воскресенье)\.$", local.text)
            or re.match(r"^[А-ЯЁ][а-яё]+(?: [а-яё]+)+ — (?:Международный женский день|День .+|Праздник .+|Новый год|Рождество Христово)\.$", local.text)
            or re.match(r"^(?:Международный женский день|День .+|Праздник .+|Новый год|Рождество Христово) — [а-яё]+ [а-яё]+\.$", local.text)):
        # Только часы/дата/календарь; отговорки вроде «Светильник не подключён» обязаны остаться fail-closed.
        return Step("clock", text)
    music = intents.match_music(text)
    if music and music[0] in _MUSIC and re.search(r"\b(?:музык\w*|трек\w*|песн\w*|волн\w*|очереди)\b", text):
        return Step("music", music)
    return None


def _check(steps, question):
    if len(steps) > 6:
        return Chain(error="Назови до шести команд за раз. Пока ничего не меняю.")
    if question and not all(s.kind in ("clock", "read") or
                            (s.kind == "music" and s.value[0] in ("what", "queue", "remaining", "position")) or
                            (s.kind == "tv" and s.value.action in ("remaining", "what", "volume_get"))
                            for s in steps):
        return _UNCLEAR
    # A track switch needs the station's playback receipt. Do not mix two
    # player transports, or silently apply two mutually exclusive settings.
    occupied = set()
    for i, step in enumerate(steps):
        if step in steps[:i] or (step.kind in ("shopping", "reminder", "play") and i != len(steps)-1):
            return _UNCLEAR
        slot = step.kind
        if slot in ("clock", "read", "timer", "alarm", "reminder", "shopping"):
            continue
        if slot == "robot" and step.value.action == "clean":
            if "robot" in occupied or any(s.kind == "robot" and
                                          "все" in (s.value.room, step.value.room) for s in steps[:i]):
                return _UNCLEAR
            occupied.add("clean")
            continue
        if slot == "robot" and "clean" in occupied:
            return _UNCLEAR
        if slot == "play":
            if occupied & {"music", "volume", "power_off", "playback"}:
                return _UNCLEAR
        if slot == "music" and step.value[0] in ("what", "queue", "remaining", "position"):
            continue
        if slot == "tv":
            action = step.value.action
            if "power_off" in occupied or (action == "off" and any(s.kind == "tv" for s in steps[:i])):
                return _UNCLEAR
            slot = {"off": "power_off", "on": "power_on", "louder": "tv_volume", "quieter": "tv_volume",
                    "volume": "tv_volume", "mute": "tv_mute", "unmute": "tv_mute", "sub_on": "subs",
                    "sub_eng": "subs", "sub_off": "subs", "start": "seek", "pause": "playback",
                    "resume": "playback", "stop": "playback", "next": "playback", "prev": "playback"}.get(action, action)
        if slot in occupied:
            return _UNCLEAR
        occupied.add(slot)
    # A single robot cannot run two independent jobs. Keep the requested
    # order in the existing persistent scheduler and gate on actual completion.
    robots = [i for i, step in enumerate(steps) if step.kind == "robot"]
    if len(robots) > 1:
        if robots[-1] - robots[0] + 1 != len(robots):
            return _UNCLEAR
        rooms = tuple(steps[i].value for i in robots)
        steps[robots[0]:robots[-1]+1] = [Step("rooms", rooms)]
    if steps[-1].kind == "play" and len(steps) >= 2 and steps[-2] == Step("tv", tv.Command("on")):
        del steps[-2]  # The movie handler already wakes the TV and opens Emby.
    return Chain(tuple(steps))


def parse(text: str, tz: str) -> Chain | None:
    """None leaves a single utterance or an existing workflow entirely untouched."""
    raw = " ".join(text.lower().replace("ё", "е").split()).strip()
    # «Поставь, пожалуйста, таймер…»: вежливое слово в середине не должно
    # превращать одну просьбу в несколько действий из-за запятых вокруг него.
    raw = " ".join(re.sub(r"\s*[,;]?\s*(?:пожалуйста|будь добр[а]?|будь любезн[а]?)\b[,;]?\s*", " ", raw).split())
    raw = re.sub(r"\b([а-яё]{2,})-ка\b", r"\1", raw)
    raw = re.sub(r"\bже\b\s*", "", raw).strip()
    if not _JOIN.search(raw.rstrip(".!?")):
        return None
    if _DATE_QUESTION.match(raw.strip()):
        return None
    t = normal(raw)
    if _DATA.match(t) or _DELAYED.search(t) or re.search(r"\b(?:сценарий|сценария|из задания)\b", t):
        return None
    quoted = ""
    if re.search(r'[«»"“”„]', raw):
        # A quoted movie title may contain connectors. Accept a complete, final title only.
        title = re.fullmatch(r'([^«»"“”„]+?\b(?:и|затем|потом) (?:включи |поставь )?(?:фильм|сериал) )'
                             r'(?:«([^«»"“”]+)»|"([^«»"“”]+)"|„([^«»"“”]+)“|“([^«»"“”]+)”)[.!]?', raw)
        if not title:
            return None
        quoted = normal(next(v for v in title.groups()[1:] if v))
        if not quoted:
            return _UNCLEAR
        raw = title[1] + "название"
    # Remove only fillers and punctuation between complete clauses. A decimal
    # or a minus sign above must never become a positive timer.
    words = re.sub(r"\s*[,;.!?]+\s*(?=(?:и|а|потом|затем|заодно|после этого|плюс)\b)", " ", raw)
    words = re.sub(r"\b(?:слушай|пожалуйста|сперва|сначала|давай),\s+", "", words)
    words = re.sub(r",\s*пожалуйста\b,?", "", words).strip(" .!?")
    if pair := _timers(_trim(words)):
        if not pair.error:
            return _UNCLEAR if "?" in raw or _UNSAFE.search(raw) else pair
        if not re.search(r"\b(?:и|затем|потом) (?:скажи|поставь|включи|выключи|почисти|убери|сделай) ", words):
            return _UNCLEAR
    words = re.sub(r"\b(скажи|подскажи),\s+(?=(?:сколько|который|како[ей]|какая|что)\b)", r"\1 ", words)
    words = re.sub(r"\b(мин|сек)\.", r"\1", words)
    words = re.sub(r"\b(час(?:а|ов)?|минут[ыуа]?|мин) и (?=(?:\d+|[а-я]+)(?: [а-я]+)? (?:минут\w*|секунд\w*|сек)\b)",
                   r"\1 ", words)
    parts = []
    pos = 0
    for boundary in _JOIN.finditer(words):
        parts.append(words[pos:boundary.start()].strip())
        pos = boundary.end()
        tail = words[pos:].lstrip()
        # A free-text field can end the chain, never introduce another command.
        if (tail.startswith(("добавь ", "запиши ", "напомни "))
                or re.match(r"(?:(?:включи|поставь|запусти) )?(?:фильм|сериал) ", tail)):
            if not any(_CUE.match(_trim(p)) for p in _JOIN.split(tail)[1:]):
                break
            if tail.startswith(("добавь ", "запиши ", "напомни ")):
                return _UNCLEAR
    parts.append(words[pos:].strip())
    if len(parts) < 2:
        return None
    first = _trim(parts[0])
    # Commas in a correction, a title or a single request are not separate actions.
    other = any(_CUE.match(_trim(p)) for p in parts[1:])
    if not other and not re.search(r"\b(?:и|затем|потом|заодно|плюс|после этого|а еще)\b", words):
        if not all(next_room("теперь " + part, "vacuum") for part in parts[1:]):
            return None
    if len(text) > 400 or len(parts) > 10:
        return _UNCLEAR if _CUE.match(first) else None
    if not first or _DATA.match(first):
        return None
    pair = _timers(first + " и " + parts[1]) if len(parts) > 2 else None
    # A shared room can also follow both verbs: «пропылесось и помой кухню».
    if first in ("пропылесось", "пропылесоси", "помой", "вымой", "убери"):
        second = _step(parts[1], None, tz)
        if second and second.kind == "robot" and second.value.room in vacuum.ROOM_LABELS and second.value.room != "все":
            first += " " + second.value.room
    one = pair.steps[0] if pair and pair.steps else _step(first, None, tz)
    if one is None or one.kind == "play":
        # A question mark between unrelated sentences or after a short
        # confirmation does not make the utterance a batch.
        if other and (_CUE.match(first)
                      or re.search(r"\b(?:ли|скажу|попрошу|объясни|почему|представь|допустим|если)\b", first)
                      or re.search(r"\b(?:покупки|покупок)\b", first)
                      or re.match(r"(?:не |если |хочу посмотреть |скажи |подскажи )", first)):
            return _UNCLEAR
        return None
    if _UNSAFE.search(raw):
        return _CANCEL if re.search(r"\b(?:отбой|отмена|передумала?|не надо|не нужно)$", t) else _UNCLEAR
    steps = list(pair.steps) if pair and pair.steps else [one]
    for part in parts[len(steps):]:
        step = _step(part, steps[-1], tz)
        if step is None:
            return _UNCLEAR
        steps.append(step)
    if quoted:
        if steps[-1].kind != "play":
            return _UNCLEAR
        steps[-1] = Step("play", replace(steps[-1].value, title=quoted))
    return _check(steps, "?" in raw)


async def local_step(assistant, device, dialog, event, step, started):
    """The speaker and panel share the same schedule and read-only handlers."""
    kind, value = step.kind, step.value
    if kind == "clock":
        return intents.match(value, timezone=assistant.tz).text
    if kind == "shopping":
        return shopping.respond(assistant.store, device, value, value, dialog, time.time(), {}) or "Список не меняла."
    if kind == "read":
        reply = await assistant.handle(device, value, dialog=dialog, event=event)
        return reply.text if reply else "Не удалось получить ответ."
    if kind == "rooms":
        if assistant.plans.room_queues(device):
            return "Уже есть очередь уборки. Чтобы заменить её, скажи «отмени уборку»."
        queue = [{"kind": "vacuum", "params": {"room": c.room, "mode": c.mode}, "wait": True}
                 for c in value]
        plan = {"steps": queue, "label": assistant_plans.make_label(queue)}
        assistant_plans.create_plan(assistant, device, plan, source="voice_rooms")
        return "Записала уборку. Сначала " + ". Затем ".join(
            ("помыть " if c.mode == "mop" else "пропылесосить ") + {
                "кухня": "кухню", "гостиная": "гостиную", "спальня": "спальню",
                "прихожая": "прихожую"}.get(c.room, c.room) for c in value) + "."
    if kind in ("timer", "alarm", "reminder"):
        due = value.due or started + value.seconds
        if due <= time.time():
            return "Время уже прошло."
        result = assistant.create_schedule(device, kind, value.label, due, {}, dialog=dialog,
                                           source=f"на {value.seconds} секунд" if value.seconds else "",
                                           requested_seconds=value.seconds)
        return result.text
    raise ValueError("unknown local step")
