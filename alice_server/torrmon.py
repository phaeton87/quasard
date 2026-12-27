# CPython signatures, imports and data for rust/media/src/torrmon.rs.
"""Station shortcuts for a single local tv profile. Never forward a transcript."""
import json  # noqa: F401 - exported to Rust
import re  # noqa: F401 - exported to Rust
import time  # noqa: F401 - exported to Rust
from pathlib import Path  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
from .native import core
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait
SOCKET = '/run/torrmon-tv/emby.sock'
HELP = 'TorrMon ищет, скачивает и включает серии и озвучки. Спроси: «Что у меня сегодня вышло и уже можно смотреть?», «Какие сериалы я начал и не досмотрел?», «Какие озвучки есть у этой серии?», «Включи эту серию в TVShows», «Скачай три серии вперёд», «Скачай третью серию второго сезона Клиники в озвучке Лостфильм и сообщи, когда будет готова», «Что я смотрел вчера?», «Какие сериалы я жду?», «Почему эта серия ещё не скачалась?», «Сколько осталось ждать LostFilm?». «Что у меня зависло?» или «Найди другую раздачу».'

def _title(value):
    return _rust.run('torrmon._title', globals(), locals())

def _number(words):
    return _rust.run('torrmon._number', globals(), locals())
_VERSION_COMMANDS = {'stuck': 'что (?:у меня )?(?:зависло|застряло)(?: в загрузках)?', 'download-reason': 'почему не скачивается (?:сериал |фильм )?(.{1,90})', 'retry-downloads': 'повтори (?:все )?(?:неудачные|зависшие) загрузки', 'replacement': '(?:найди|поищи) другую раздачу', 'downloaded-today': 'что (?:нового )?скачалось сегодня', 'watched-size': 'сколько места занимают просмотренные фильмы', 'weekend': '(?:покажи,? )?что можно досмотреть за выходные', 'studio-date': 'когда появится следующая серия', 'download-next-same': '(?:скачай|загрузи) следующую серию в той же озвучке', 'hide-resume': 'убери (?:этот сериал|этот фильм|это) из продолжения просмотра', 'next-unseen': '(?:включи|поставь) (?:мне )?следующую (?:непросмотренную|не просмотренную) серию', 'refill-three': '(?:скачай|загрузи|докачай) (?:мне )?(?:три|3) серии вперед', 'finishable': 'какие сериалы (?:уже )?можно досмотреть (?:полностью|до конца)', 'wait-audio': 'сколько (?:еще )?осталось ждать (?:озвучку )?([а-яa-z0-9 .-]{1,45})', 'why-pending': 'почему эта серия (?:еще )?не скачалась', 'season-size': 'сколько места (?:займет|занимает) (?:весь|этот) сезон', 'ad-free': '(?:покажи|найди) (?:только )?(?:версии|раздачи|озвучки) без рекламы', 'audio-back': '(?:верни|включи) (?:мне )?(?:предыдущую|прошлую) озвучку', 'yesterday': 'что я (?:смотрел[а]? вчера|вчера смотрел[а]?)', 'stop-auto': '(?:больше не скачивай|не скачивай больше) этот сериал автоматически'}
_commands = core.Commands(list(_VERSION_COMMANDS.items())) if core else None

def _cinema(text):
    return _rust.run('torrmon._cinema', globals(), locals())
_PARTICLE_WORD = '(?:скачай|загрузи|докачай|включи|поставь|покажи|найди|выключи|убери|отправь|проверь|поменяй|верни|напомни|спроси|расскажи|подскажи|скажи|что|как|какие|какой|какая|какое|кто|где|когда|почему|сколько|чего)'

def _particles(text):
    """Частицы «-ка»/«же» и «пожалуйста» не часть запроса TorrMon.

    «же» снимается только после глагола или вопросительного слова, чтобы не
    ломать смысловые «той же озвучкой», «так же».
    """
    return _rust.run('torrmon._particles', globals(), locals())

def parse(text):
    return _rust.run('torrmon.parse', globals(), locals())

class Answer(str):
    ticket = ''
    mode = ''

async def request(intent, term='', socket_path=SOCKET):
    return await _rust_wait(_rust.run('torrmon.request', globals(), locals()))
_subjects = {}
_offers = {}

def _reply(offer, text):
    return _rust.run('torrmon._reply', globals(), locals())

async def dialogue(device, text, dialog=None):
    return await _rust_wait(_rust.run('torrmon.dialogue', globals(), locals()))

async def shared(action, account):
    return await _rust_wait(_rust.run('torrmon.shared', globals(), locals()))
