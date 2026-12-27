# CPython signatures, imports and data for rust/language/src/command_chain.rs.
"""Compile complete, immediate requests before dispatching any of their actions."""
from __future__ import annotations
import re
import time  # noqa: F401 - exported to Rust
from dataclasses import dataclass, replace  # noqa: F401 - exported to Rust
from . import assistant_plans, emby_commands as tv, intents, lotok, shopping, vacuum  # noqa: F401 - exported to Rust
from .assistant_time import when  # noqa: F401 - exported to Rust
from .phrases import normal  # noqa: F401 - exported to Rust
from .spoken_requests import next_room  # noqa: F401 - exported to Rust
from .spoken_time import media_move, seconds, timer_request  # noqa: F401 - exported to Rust
from .voice_intent import interpret_voice  # noqa: F401 - exported to Rust
from .voice_repairs import timer_reply  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

@dataclass(frozen=True)
class Schedule:
    label: str
    seconds: int = 0
    due: float = 0

@dataclass(frozen=True)
class Step:
    kind: str
    value: str | Schedule | vacuum.VacuumCommand | tv.Command | tuple = ''

@dataclass(frozen=True)
class Chain:
    steps: tuple[Step, ...] = ()
    error: str = ''

    @property
    def local(self):
        return _rust.run('command_chain.Chain_local', globals(), locals())
_UNCLEAR = Chain(error='Я услышала несколько действий. Какое выполнить первым?')
_CANCEL = Chain(error='Хорошо, ничего не меняю.')
_JOIN = re.compile('\\b(?:(?:а |и )?(?:потом|затем|заодно|после этого)|(?:а|и) (?:еще|дальше|сразу)|и|плюс)\\b|[,;!?](?!\\d)|\\.(?!\\d)|\\s[—–]\\s')
_DATA = re.compile('^(?:(?:а |ты |можешь |слушай |пожалуйста |давай |мне |хочу |я |сначала )+)?(?:запиш\\w*|запом\\w*|сохран\\w*|напом\\w*|добав\\w*|внес\\w*|купи\\w*|запланир\\w*|состав\\w*|собери сценарий|создай сценарий|поставь напоминание|скачай|загрузи|(?:включи|поставь|найди|покажи|запусти) (?:мне )?(?:песню|трек|плейлист|альбом|группу)|сценарий|найди в заметках|поищи|переведи|повтори за мной)\\b')
_START = re.compile('^(?:сначала|сперва|одновременно|а теперь|пожалуйста|давай|слушай|заодно|еще|ну|и|а) +')
_DATE_QUESTION = re.compile('^(?:а |ну |скажи |подскажи |пожалуйста )*(?:какое|какой|какая)\\b[^?]*\\b(?:число|дата|день)\\b[^?]*\\b(?:недели|день)\\b[^?]*\\?$')
_CUE = re.compile('^(?:включи|выключи|вруби|выруби|поставь|поставить|запусти|заведи|установи|засеки|отсчитай|таймер|будильник|разбуди|убери|уберись|помой|пропылесось|почисти|отправь|пылесос|робота?|сделай|очисти|останови|верни|перемотай|отмотай|прибавь|убавь|продолжи|приглуши|напомни|маякни|подай сигнал|дай знать)\\b')
_UNSAFE = re.compile('\\b(?:не|нет|отмена|отбой|передумала?|если|либо|или|вместо|кроме|минус|точнее|вернее|без|нельзя|представь|допустим|отмени все)\\b|[+−–-]\\s*\\d|\\d\\s*[-–—/.,+]\\s*\\d|\\.{2,}|…')
_DELAYED = re.compile('^(?:завтра|сегодня|послезавтра|после|через|когда|кажд\\w+|в \\d+)\\b|\\b(?:когда закончи\\w*|как закончи\\w*|когда он закончит|по окончании|после уборки|после нее|после серии|после просмотра|когда пылесос)\\b')
_READ = {'покажи таймеры', 'покажи будильники', 'покажи напоминания', 'мои дела', 'список покупок', 'мои заметки', 'что с пылесосом', 'состояние лотка', 'какая погода', 'погода на завтра', 'погода', 'какая погода завтра', 'сколько осталось на таймере'}
_NEWS = re.compile('^(?:(?:а |ну )?(?:включи|поставь|расскажи|дай|покажи|прочитай|скажи|подскажи|какие) )?(?:мне )?(?:(?:последние|свежие|сейчас|кратко|главные) )?(?:новости|новостей)(?: .{1,40})?$|^(?:что (?:сейчас )?(?:случилось|происходит)|что нового)(?: в мире| сегодня| за сегодня)?$')
_CURRENCY = re.compile('\\b(?:курс\\w*|доллар\\w*|евро|юан\\w*|валют\\w*)\\b', re.I)
_VIDEO = {'on', 'off', 'pause', 'resume', 'stop', 'start', 'seek', 'louder', 'quieter', 'mute', 'unmute', 'volume', 'sub_on', 'sub_off', 'sub_eng', 'audio', 'next', 'prev', 'what', 'remaining', 'volume_get', 'intro'}
_MUSIC = {'wave', 'pause', 'resume', 'next', 'prev', 'seek', 'what', 'queue', 'remaining', 'position'}
_TIMER = re.compile('(?:(?:поставь|запусти|включи|установи|заведи|создай) )?таймер(?: (.+?))? на (.+)')
_ALARM = re.compile('(?:(?:(?:поставь|заведи|установи) )?будильник|разбуди(?: меня)?) (.+)')

def _trim(text):
    return _rust.run('command_chain._trim', globals(), locals())

def _timers(text):
    """Expand a shared unit only for an explicitly counted pair."""
    return _rust.run('command_chain._timers', globals(), locals())

def _schedule(text, tz):
    return _rust.run('command_chain._schedule', globals(), locals())

def _step(raw, previous, tz):
    return _rust.run('command_chain._step', globals(), locals())

def _check(steps, question):
    return _rust.run('command_chain._check', globals(), locals())

def parse(text: str, tz: str) -> Chain | None:
    """None leaves a single utterance or an existing workflow entirely untouched."""
    return _rust.run('command_chain.parse', globals(), locals())

async def local_step(assistant, device, dialog, event, step, started):
    """The speaker and panel share the same schedule and read-only handlers."""
    return await _rust_wait(_rust.run('command_chain.local_step', globals(), locals()))
