# CPython signatures, imports and data for rust/dialogue/src/spoken_dialogue.rs.
"""Connection-bound speech turns. Only eligible user statements can become lasting facts."""
from __future__ import annotations
import re
import time  # noqa: F401 - exported to Rust
from dataclasses import dataclass, field
from .assistant_time import normal  # noqa: F401 - exported to Rust
from .auto_dialogue import AutomaticDialogue, AutomaticTurn  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
_SAVE = re.compile('^(?:запомни|сохрани|запиши в память) (?:(?:этот |наш )?(?:разговор|диалог)|эту тему|эту мысль|это|мою (?:последнюю )?фразу|мои слова|мой ответ|свой ответ|твой ответ)(?: (?:как|под названием|под именем) (.{1,80}))?$')
_CONFIRM = {'сохрани в память', 'да сохрани', 'да запомни', 'подтверждаю сохранение', 'сохрани разговор'}
_NO = {'нет', 'отмена', 'не надо', 'не сохраняй', 'не записывай', 'не запоминай', 'передумал', 'передумала'}
_RECAP = {'на чем мы остановились', 'о чем мы говорили', 'о чем мы только что говорили', 'напомни на чем мы остановились', 'про что мы говорили'}
_CHANGE = {'новая тема', 'давай сменим тему', 'сменим тему', 'давай о другом', 'поговорим о другом', 'давай сменим тему разговора'}
_RESET = {'новый разговор', 'забудь наш разговор', 'очисти историю', 'закончи разговор', 'хватит разговаривать', 'выйди из режима собеседника', 'не сохраняй разговор', 'приватный режим', 'включи приватный режим', 'выключи приватный режим', 'сохраняй разговор'}
_DISCUSS = re.compile('(?:(?:ну |и |а )?(?:давай (?:это )?обсудим(?: это| подробнее)?|обсудим(?: это)?|что (?:ты )?(?:об этом )?думаешь(?: об этом)?|что (?:ты )?посоветуешь|как (?:это )?лучше (?:сделать|реализовать)|как тебе (?:эта )?идея|что (?:мне )?делать дальше|что дальше|с чего начать|давай подумаем(?: вместе)?|развей (?:мысль|идею)))')
_STYLES = (('(?:расскажи |объясни |скажи |повтори |можно )?(?:попроще|проще|простыми словами|другими словами|по-другому|иначе)', 'Объясни предыдущую мысль другими словами. Используй простой бытовой пример.'), ('(?:(?:а )?(?:скажи|расскажи|можно|давай) )?(?:покороче|короче|пократче|в двух словах|если коротко|кратко суть)', 'Передай суть предыдущего ответа одной короткой фразой.'), ('(?:а )?(?:например|(?:еще |дай |покажи |приведи |можно |давай )?(?:еще )?(?:один )?пример(?:ы)?|как это на практике)', 'Дай новый конкретный пример по теме последнего ответа.'), ('(?:а )?(?:продолжи рассказ|расскажи подробнее|можно подробнее|поподробнее|подробнее|продолжай|дальше|продолжи мысль)', 'Продолжи с того места, где остановились. Добавь новую деталь, без пересказа предыдущего ответа.'), ('(?:а )?(?:распиши |объясни |давай |расскажи )?(?:по шагам|по порядку|пошагово|по пунктам)', 'Разбери предыдущую мысль по шагам. Дай не больше трёх коротких шагов.'))
_STYLES = tuple(((re.compile(pattern), prompt) for pattern, prompt in _STYLES))
_CORRECTION = re.compile('(?:(?:нет|погоди|подожди|стоп)[, ]+)?(?:я (?:имел|имела) в виду|я (?:про|о)|я (?:спрашивал|спрашивала) (?:о|про)|я хотел[а]? сказать) (.+)')
_ELABORATE = re.compile('(?:а |и )?(?:если (?:взять|сделать|попробовать|заменить)|как (?:это|мне|нам|лучше|тогда)|что (?:еще|об этом)|какие (?:есть )?варианты|стоит ли|как насчет|что насчет|почему именно)(?: .+)?')
_DISCUSSION = 'Обсуди выбранную запись. Предложи один конкретный следующий шаг с учётом того, что уже решили. Не выполняй действий.'

def _excerpt(text, limit):
    return _rust.run('spoken_dialogue._excerpt', globals(), locals())

@dataclass
class Turn:
    question: str
    history: list[dict]
    selected: str = ''
    style: str = ''
    delivered: list = field(default_factory=list)
    audio: bool = False
    interrupted: bool = False
    followup: bool = False
    automatic: AutomaticTurn | None = None

@dataclass
class Action:
    reply: str = ''
    style: str = ''
    selected: str = ''
    listen: bool = True

@dataclass
class Clip:
    title: str
    body: str
    expires: float

class SpokenDialogue:
    """Only free conversation belongs here. Never replay commands or archive a transcript silently."""

    def __init__(self, device, dialog):
        return _rust.run('spoken_dialogue.SpokenDialogue___init__', globals(), locals())

    def clear(self):
        return _rust.run('spoken_dialogue.SpokenDialogue_clear', globals(), locals())

    def fresh(self, ttl):
        return _rust.run('spoken_dialogue.SpokenDialogue_fresh', globals(), locals())

    def interrupt(self):
        """Keep the question and already elapsed phrases, never the unsent tail."""
        return _rust.run('spoken_dialogue.SpokenDialogue_interrupt', globals(), locals())

    def _append(self, question, answer):
        return _rust.run('spoken_dialogue.SpokenDialogue__append', globals(), locals())

    def begin(self, text, cfg, action=None, private=False):
        return _rust.run('spoken_dialogue.SpokenDialogue_begin', globals(), locals())

    def finish(self, turn, answer, private=False):
        return _rust.run('spoken_dialogue.SpokenDialogue_finish', globals(), locals())

    def _save(self, match, t):
        return _rust.run('spoken_dialogue.SpokenDialogue__save', globals(), locals())

    def route(self, assistant, text, ctx, *, blocked=False):
        return _rust.run('spoken_dialogue.SpokenDialogue_route', globals(), locals())
