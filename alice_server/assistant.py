# CPython signatures, imports and data for rust/dialogue/src/assistant.rs.
"""Детерминированные функции помощника и доставка сохранённых уведомлений."""
from __future__ import annotations
import asyncio  # noqa: F401 - exported to Rust
import hashlib  # noqa: F401 - exported to Rust
import json  # noqa: F401 - exported to Rust
import logging
import re
import time  # noqa: F401 - exported to Rust
from collections import deque  # noqa: F401 - exported to Rust
from dataclasses import dataclass, replace  # noqa: F401 - exported to Rust
from datetime import datetime, timedelta  # noqa: F401 - exported to Rust
from zoneinfo import ZoneInfo  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
from . import agenda, maintenance, media_choices, schedule_followup, shopping, timer_controls, todos  # noqa: F401 - exported to Rust
from .assistant_plans import PlanEngine, handle_voice as plans_handle_voice  # noqa: F401 - exported to Rust
from .assistant_store import AssistantStore  # noqa: F401 - exported to Rust
from .native import core
from .auto_store import AutoStore  # noqa: F401 - exported to Rust
from .assistant_time import duration, interval_from, normal, say_due, say_duration, time_answer, when  # noqa: F401 - exported to Rust
from .emby_commands import DENY_RE, Command, GENRES, request as emby_request, spoken_numbers  # noqa: F401 - exported to Rust
from .memory import Embedder, Memory, handle_voice as memory_handle_voice  # noqa: F401 - exported to Rust
from . import memory_edits, memory_recall  # noqa: F401 - exported to Rust
from .phrases import DICTATED_REMINDER  # noqa: F401 - exported to Rust
from .scenario_parse import RULES as SCENARIO_RULES, parse as parse_scenario  # noqa: F401 - exported to Rust
from .vacuum import CLEANING_STATES, MOPPING_STATES
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_Assistant___init___callback(_env):

    def callback():
        return _rust.run('assistant.Assistant___init___callback', globals(), locals(), _env)
    return callback

def _make_Assistant_background_task_finished(_env):

    def finished(t):
        return _rust.run('assistant.Assistant_background_task_finished', globals(), locals(), _env)
    return finished

def _make_Assistant_tick_callback_2(_env):

    def callback_2():
        return _rust.run('assistant.Assistant_tick_callback_2', globals(), locals(), _env)
    return callback_2

def _make_Assistant_handle_selected(_env):

    def selected(response):
        return _rust.run('assistant.Assistant_handle_selected', globals(), locals(), _env)
    return selected

def _make_Assistant_event_digest_callback_3(_env):

    def callback_3(pair):
        return _rust.run('assistant.Assistant_event_digest_callback_3', globals(), locals(), _env)
    return callback_3

def _make_Assistant_remember_background_repair(_env):

    async def repair():
        return await _rust_wait(_rust.run('assistant.Assistant_remember_background_repair', globals(), locals(), _env))
    return repair

def _make_Assistant_remember_background__embed(_env):

    async def _embed():
        return await _rust_wait(_rust.run('assistant.Assistant_remember_background__embed', globals(), locals(), _env))
    return _embed
log = logging.getLogger('assistant')
MARKER = '__kolonka_notify__:'
NOTES_NEG_RE = re.compile('(?:не|нельзя|забудь|отмени|не надо|не нужно|не стоит)\\b')
NOTES_DEL_RE = re.compile('(?:удали|удалить|убери|убрать|стёр|стер|очисти)\\b')
TASK_REPLY_TTL = 60.0
_TASK_CANCEL = re.compile('^(?:(?:да|ну|ой|хотя|лучше|пожалуй|все|нет|я|мне|ничего|уже)[, .]+)*(?:не (?:надо|нужно|стоит|ставь|напоминай|записывай|сохраняй|создавай)|передумала?|отбой|отмена|отмени|стоп|хватит|нет)\\b')
_NEW_REQUEST = re.compile('^(?:а )?(?:таймер|будильник|напомни|разбуди|засеки|поставь|установи|заведи|создай|запусти|запиши|запомни|сохрани|добавь|найди|покажи|прочитай|скажи|расскажи|удали|забудь|включи|выключи|останови|продолжи|убери|почисти|сколько|что|как|когда|где|какие|почему|список покупок|мои (?:дела|заметки))\\b')
NOTES_CHOICE_TTL = 60.0
NOTE_APPEND_TTL = 60.0
NOTE_APPEND_DEDUP_S = 600.0
NOTE_ORDINALS = {'первую': 0, 'первая': 0, 'вторую': 1, 'вторая': 1, 'третью': 2, 'третья': 2, 'четвертую': 3, 'пятую': 4}
SCENARIO_CHOICE_TTL = 60.0
SCENARIO_CHOICE_FILLERS = {'который', 'которая', 'которое', 'для', 'этот', 'эта', 'это', 'тот', 'та', 'ну', 'из', 'них', 'мне', 'нужный', 'нужная', 'нужное', 'подходящий', 'подходящая', 'вариант', 'сценарий', 'сценарию', 'сценария', 'сценарии', 'просто', 'там', 'эту', 'ту', 'можно'}

def _scenario_name_match(spoken, label):
    """Разговорное имя совпадает с меткой сценария: у каких-то слов общий префикс от 4 букв."""
    return _rust.run('assistant._scenario_name_match', globals(), locals())
SCENARIO_CREATE_RE = re.compile('(?:собери|составь|сделай|подготовь|придумай)\\s+сценарий\\s+(?:под\\s+(?:названием|именем)\\s+|с\\s+именем\\s+)?([^:]+?)\\s*:\\s*(.+)')
SCENARIO_LOOSE_RE = re.compile('(?:собери|составь|сделай|подготовь|придумай)\\s+сценарий\\b')
SCENARIO_NO_TAIL_RE = re.compile('[. ]+(?:пока\\s+)?не\\s+(?:сохраня\\w+|запуска\\w+|выполня\\w+|показыв\\w+|включай)(?:\\s*[,.]?\\s*и\\s+не\\s+(?:сохраня\\w+|запуска\\w+|выполня\\w+|показыв\\w+|включай))*[. ]*$')
SCENARIO_SAVE_RE = re.compile('(?:сохрани|сохранить|запиши)\\s+(?:без\\s+задержки\\s+)?сценарий(?:\\s+без\\s+задержки)?(?:\\s+.+)?')
SCENARIO_CANCEL_RE = re.compile('(?:отмени|убери|удали|очисти)\\s+(?:этот\\s+)?черновик|отмена\\s+черновика')
SCENARIO_DELAY_RE = re.compile('(?:нет|наоборот|лучше|точнее|извини|вернее)?[, ]*через\\s+(.+)')
SCENARIO_LABELS = {action: label for action, label, _ in SCENARIO_RULES}
_VACUUM_STATES = {**dict.fromkeys(CLEANING_STATES, 'убирается'), **dict.fromkeys(MOPPING_STATES, 'моет пол'), 'charging': 'заряжается на базе', 'charging_complete': 'заряжен на базе', 'paused': 'на паузе', 'charging_problem': 'сообщает об ошибке зарядки', 'charger_disconnected': 'отключён от зарядки', 'washing_the_mop': 'промывает насадку', 'device_offline': 'не в сети', 'returning_home': 'возвращается на базу', 'docking': 'стыкуется с базой', 'idle': 'ожидает задания', 'error': 'сообщает об ошибке'}
_LOTOK_STATES = {'cleaning': 'Сейчас лоток очищается.', 'idle': 'Лоток ожидает команды.', 'ready': 'Лоток готов к работе.', 'error': 'Лотку нужна помощь. Проверь приложение.'}

def notes_plural(n):
    """Склонение слова «заметка» для счётчика найденного."""
    return _rust.run('assistant.notes_plural', globals(), locals())
_FRESH_WORD = re.compile('\\b(?:нов\\w+|свеж\\w+|новинк\\w*|новеньк\\w*)\\b|(?:только что|недавно) (?:добав\\w*|появил\\w*)')
_FRESH_MEDIA = re.compile('фильм\\w*|сериал\\w*|кино|библиотек\\w*|эмби')
_FRESH_APPEARED = re.compile('\\b(?:появил\\w*|добав\\w*)\\b')
_FRESH_NOT = re.compile('новост\\w*|погод\\w*|курс\\w*|прокат\\w*|кинотеатр\\w*|афиш\\w*|релиз\\w*|выход\\w*|выйд\\w*|покупк\\w*|заметк\\w*|напомин\\w*|таймер\\w*|будильник\\w*')

def fresh_request(t):
    """«Что нового в библиотеке?», «какие новинки?», «что недавно добавили?» → свежие поступления Эмби.

    Без медиа-контекста не перехватывает «что нового дома» и «что у тебя нового?».
    """
    return _rust.run('assistant.fresh_request', globals(), locals())
_HELP_PHRASES = {'какие есть функции', 'что ты умеешь', 'помощь', 'голосовые команды', 'справка', 'твои возможности', 'список команд', 'список возможностей', 'что можно спросить', 'что можно спросить у тебя', 'что спросить'}

def help_request(t):
    """Общая голосовая справка: не только точные «что ты умеешь» / «помощь»."""
    return _rust.run('assistant.help_request', globals(), locals())
_REPEAT_RE = re.compile('(?:повтори(?: (?:ответ|это|еще раз|последн\\w+(?: ответ| сказанное)?|что сказала|что ты сказала))?|скажи еще раз|еще раз|что ты (?:сказала|ответила)(?: последн\\w+)?)')
_CONVERSATION_RE = re.compile('(?:давай |хочу |можно )?(?:поговорим|поболтаем|пообщаемся|поговорить|поболтать|пообщаться)(?: со мной| с тобой)?|поболтай со мной|поговори со мной|режим собеседника')

def repeat_request(t):
    """«Повтори ещё раз», «скажи ещё раз», «что ты говорила?» → повторить последний ответ."""
    return _rust.run('assistant.repeat_request', globals(), locals())

def conversation_request(t):
    """«Давай поболтаем», «хочу поговорить», «режим собеседника» → разговорный режим."""
    return _rust.run('assistant.conversation_request', globals(), locals())

@dataclass
class Reply:
    text: str
    listen: bool = False

def _timer_name(label):
    return _rust.run('assistant._timer_name', globals(), locals())

class _DeliveryPolicy:
    """Python fallback for the same station delivery rules."""
    critical_kinds = ('alarm', 'timer', 'pomodoro')

    def __init__(self, kind, age, attempts, overdue):
        return _rust.run('assistant._DeliveryPolicy___init__', globals(), locals())

    def interrupt(self, previous_kind, same):
        return _rust.run('assistant._DeliveryPolicy_interrupt', globals(), locals())

    def decide(self, quiet, online, busy, playing, defers):
        return _rust.run('assistant._DeliveryPolicy_decide', globals(), locals())
DeliveryPolicy = core.DeliveryPolicy if core else _DeliveryPolicy

class Assistant:

    def __init__(self, svc):
        return _rust.run('assistant.Assistant___init__', globals(), locals())

    def start(self):
        return _rust.run('assistant.Assistant_start', globals(), locals())

    async def close(self):
        return await _rust_wait(_rust.run('assistant.Assistant_close', globals(), locals()))

    def background_task(self, key, coro):
        return _rust.run('assistant.Assistant_background_task', globals(), locals())

    def speak_on_station(self, text):
        """Поставить ответ в очередь объявлений колонки; False — колонка не подключена."""
        return _rust.run('assistant.Assistant_speak_on_station', globals(), locals())

    def record(self, device, user, answer, *, transient=False):
        return _rust.run('assistant.Assistant_record', globals(), locals())

    def reset_conversation(self, device):
        """Invalidate all station connections, including an answer still in flight."""
        return _rust.run('assistant.Assistant_reset_conversation', globals(), locals())

    def conversational(self, device):
        return _rust.run('assistant.Assistant_conversational', globals(), locals())

    def continue_conversation(self, device, *, update_domain=False):
        return _rust.run('assistant.Assistant_continue_conversation', globals(), locals())

    def conversation_silence(self, device):
        return _rust.run('assistant.Assistant_conversation_silence', globals(), locals())

    def dismiss(self, device):
        return _rust.run('assistant.Assistant_dismiss', globals(), locals())

    def stop(self, device):
        return _rust.run('assistant.Assistant_stop', globals(), locals())

    def receipt(self, device, ref, timestamps):
        return _rust.run('assistant.Assistant_receipt', globals(), locals())

    async def notification(self, device, text, ref, request_id):
        return await _rust_wait(_rust.run('assistant.Assistant_notification', globals(), locals()))

    def render(self, job, now):
        return _rust.run('assistant.Assistant_render', globals(), locals())

    def quiet(self, device, now):
        return _rust.run('assistant.Assistant_quiet', globals(), locals())

    async def tick(self, now=None):
        return await _rust_wait(_rust.run('assistant.Assistant_tick', globals(), locals()))

    async def _warm_voice(self):
        return await _rust_wait(_rust.run('assistant.Assistant__warm_voice', globals(), locals()))

    def _music_playing(self, device) -> bool:
        return _rust.run('assistant.Assistant__music_playing', globals(), locals())

    async def probe_model(self):
        return await _rust_wait(_rust.run('assistant.Assistant_probe_model', globals(), locals()))

    async def dispatch(self, out, interrupt=False):
        return await _rust_wait(_rust.run('assistant.Assistant_dispatch', globals(), locals()))

    def devices(self):
        return _rust.run('assistant.Assistant_devices', globals(), locals())
    PANEL_SETTINGS = ('notifications', 'private', 'verbosity', 'dnd', 'calendar_ics', 'scene_away', 'scene_sleep', 'scene_cinema', 'custom_scenarios')

    def migrate_panel_settings(self):
        """Раньше настройки панели жили по псевдо-аккаунту, а колонка читала ключ станции.
        Дом один, поэтому переносим значения к станции один раз — переключатели начинают действовать."""
        return _rust.run('assistant.Assistant_migrate_panel_settings', globals(), locals())

    async def run(self):
        return await _rust_wait(_rust.run('assistant.Assistant_run', globals(), locals()))

    async def perform_job(self, job, now):
        return await _rust_wait(_rust.run('assistant.Assistant_perform_job', globals(), locals()))

    async def action(self, device, action, params=None):
        return await _rust_wait(_rust.run('assistant.Assistant_action', globals(), locals()))

    async def run_scenario(self, device, scen):
        """Единый путь исполнения сценария: голос, панель и API вызывают его одинаково.
        Отложенные шаги (scen["delays"]) планируются задачей, а не выполняются сразу."""
        return await _rust_wait(_rust.run('assistant.Assistant_run_scenario', globals(), locals()))

    def _pending_delayed_job(self, device, name, action):
        return _rust.run('assistant.Assistant__pending_delayed_job', globals(), locals())

    def _scenario_create(self, device, raw_name, raw_steps, dialog):
        return _rust.run('assistant.Assistant__scenario_create', globals(), locals())

    @staticmethod
    def _scenario_view(name, steps):
        return _rust.run('assistant.Assistant__scenario_view', globals(), locals())

    def _scenario_draft_command(self, device, t, ctx, dialog):
        return _rust.run('assistant.Assistant__scenario_draft_command', globals(), locals())

    def _update_draft_delay(self, device, ctx, sec):
        return _rust.run('assistant.Assistant__update_draft_delay', globals(), locals())

    def _save_scenario_draft(self, device, ctx, drop_delay=False):
        return _rust.run('assistant.Assistant__save_scenario_draft', globals(), locals())

    async def check_condition(self, job, now):
        return await _rust_wait(_rust.run('assistant.Assistant_check_condition', globals(), locals()))

    def log_event(self, device, kind, title=''):
        """Журнал дома. Сбой записи не должен ломать ни озвучивание, ни опрос устройств."""
        return _rust.run('assistant.Assistant_log_event', globals(), locals())

    def notice_connection(self, device, kind, now, failed):
        return _rust.run('assistant.Assistant_notice_connection', globals(), locals())

    async def poll_devices(self, now):
        return await _rust_wait(_rust.run('assistant.Assistant_poll_devices', globals(), locals()))

    async def poll_vacuum(self, device, now):
        return await _rust_wait(_rust.run('assistant.Assistant_poll_vacuum', globals(), locals()))

    async def poll_lotok(self, device, now):
        return await _rust_wait(_rust.run('assistant.Assistant_poll_lotok', globals(), locals()))

    def record_pet_day(self, device, lotok):
        """Счётчики посещений за сегодня — в дневник; сбой записи не должен мешать опросу."""
        return _rust.run('assistant.Assistant_record_pet_day', globals(), locals())

    async def announce_consumables(self, device, state, now):
        """Напоминаем о расходниках один раз, пока их набор не изменился."""
        return await _rust_wait(_rust.run('assistant.Assistant_announce_consumables', globals(), locals()))

    def select_job(self, device, text, kinds=None, dialog=None):
        return _rust.run('assistant.Assistant_select_job', globals(), locals())

    async def _episode_choice_trigger(self, device, t, dialog):
        return await _rust_wait(_rust.run('assistant.Assistant__episode_choice_trigger', globals(), locals()))

    def _episode_pair(self, n):
        return _rust.run('assistant.Assistant__episode_pair', globals(), locals())

    def stop_pending_choice(self, device, dialog, local_offer=False):
        """Consume a stop addressed to our pending question. A ringing alert takes priority."""
        return _rust.run('assistant.Assistant_stop_pending_choice', globals(), locals())

    async def _episode_choice_reply(self, device, t, n, ctx, dialog):
        return await _rust_wait(_rust.run('assistant.Assistant__episode_choice_reply', globals(), locals()))

    def _dictated_reminder(self, device, match, dialog, event):
        return _rust.run('assistant.Assistant__dictated_reminder', globals(), locals())

    async def memory_turn(self, device, text, ctx, dialog):
        """Resolve explicit memory turns before media, generic follow-ups or the language model."""
        return await _rust_wait(_rust.run('assistant.Assistant_memory_turn', globals(), locals()))

    async def handle(self, device, text, dialog=None, event=None):
        return await _rust_wait(_rust.run('assistant.Assistant_handle', globals(), locals()))

    def pet_reply(self, device, t):
        """Голос про питомца: дневник посещений и счётчики за период."""
        return _rust.run('assistant.Assistant_pet_reply', globals(), locals())
    WEEKDAY_NAMES = ['понедельник', 'вторник', 'среда', 'четверг', 'пятница', 'суббота', 'воскресенье']
    WEEKDAY_PLURAL = ['понедельникам', 'вторникам', 'средам', 'четвергам', 'пятницам', 'субботам', 'воскресеньям']
    WEEKDAY_WORDS = {'понедельник': 0, 'понедельника': 0, 'вторник': 1, 'вторника': 1, 'среду': 2, 'среды': 2, 'четверг': 3, 'четверга': 3, 'пятницу': 4, 'пятницы': 4, 'субботу': 5, 'субботы': 5, 'воскресенье': 6, 'воскресенья': 6}

    def cleaning_target(self, t):
        """Что убирать по расписанию: лоток, комната или вся квартира; режим — сухой или влажный."""
        return _rust.run('assistant.Assistant_cleaning_target', globals(), locals())

    @staticmethod
    def cleaning_target_of(payload):
        return _rust.run('assistant.Assistant_cleaning_target_of', globals(), locals())

    def days_phrase(self, days):
        return _rust.run('assistant.Assistant_days_phrase', globals(), locals())

    def create_cleaning(self, device, target, mode, due, recurrence):
        return _rust.run('assistant.Assistant_create_cleaning', globals(), locals())

    def cleaning_jobs(self, device):
        """Повторяющиеся задания уборки: (задание, payload, дни)."""
        return _rust.run('assistant.Assistant_cleaning_jobs', globals(), locals())

    def cleaning_list(self, device):
        return _rust.run('assistant.Assistant_cleaning_list', globals(), locals())

    async def cancel_cleaning(self, device, t):
        return await _rust_wait(_rust.run('assistant.Assistant_cancel_cleaning', globals(), locals()))

    def dictated_chain(self, device, raw, ctx, dialog):
        """A whole batch can be the body of an active note or reminder, never its execution."""
        return _rust.run('assistant.Assistant_dictated_chain', globals(), locals())

    def _task_reply(self, device, t, raw, ctx, dialog, *, literal=False):
        """One question, one answer in the same conversation. New commands route normally."""
        return _rust.run('assistant.Assistant__task_reply', globals(), locals())

    def create_schedule(self, device, kind, label, due, recurrence, *, dialog=None, source='', requested_seconds=0):
        return _rust.run('assistant.Assistant_create_schedule', globals(), locals())

    def _note_selection(self, t):
        """Фраза выбора: ('ordinal', n), ('read', None) или None — это другая команда."""
        return _rust.run('assistant.Assistant__note_selection', globals(), locals())

    def _note_choice(self, device, t, ctx, dialog=None):
        return _rust.run('assistant.Assistant__note_choice', globals(), locals())

    async def _scenario_choice(self, device, t, n, ctx, dialog):
        """Разрешение выбора сценария. Reply — на любой ответ выбора; None — новая
        независимая команда или чужой разговор (тот выбор не трогаем и ничего не исполняем)."""
        return await _rust_wait(_rust.run('assistant.Assistant__scenario_choice', globals(), locals()))

    def _replace_note_fragment(self, device, topic, frag, new):
        return _rust.run('assistant.Assistant__replace_note_fragment', globals(), locals())

    def _append_note(self, device, topic, text, dialog, event=None):
        """Дополнение существующей заметки: привязка к ID единственной цели,
        без угадывания и без создания новой заметки."""
        return _rust.run('assistant.Assistant__append_note', globals(), locals())

    def _append_note_row(self, device, row, text, dialog, event=None):
        """Дописать текст в конец заметки, сохранив исходный текст. Дедупликация —
        только повтор доставки того же идентификатора события (event) на той же
        станции и в том же диалоге; без идентификатора каждое событие независимо,
        одинаковый текст не тождествует событию."""
        return _rust.run('assistant.Assistant__append_note_row', globals(), locals())

    def _note_append_more(self, device, text, dialog, event=None):
        """«И ещё добавь: ...» — продолжение только свежего дополнения того же
        диалога и той же станции; после отмены или истечения ничего не пишем."""
        return _rust.run('assistant.Assistant__note_append_more', globals(), locals())

    def personal(self, device, t, dialog=None, event=None, *, raw=None):
        return _rust.run('assistant.Assistant_personal', globals(), locals())

    async def briefing(self, device):
        return await _rust_wait(_rust.run('assistant.Assistant_briefing', globals(), locals()))

    def _agenda(self, device, period, now):
        return _rust.run('assistant.Assistant__agenda', globals(), locals())

    async def tomorrow_briefing(self, device, now=None):
        return await _rust_wait(_rust.run('assistant.Assistant_tomorrow_briefing', globals(), locals()))

    async def _agenda_briefing(self, device, period, now):
        return await _rust_wait(_rust.run('assistant.Assistant__agenda_briefing', globals(), locals()))

    async def device_lines(self):
        """Строки о пылесосе и лотке; сбой одного устройства не ломает весь отчёт."""
        return await _rust_wait(_rust.run('assistant.Assistant_device_lines', globals(), locals()))
    EVENT_LABELS = {'lotok_cleaned': 'лоток убирался', 'lotok_error': 'лотку нужна была помощь', 'vacuum': 'пылесос менял состояние', 'consumables': 'расходники лотка', 'job_done': 'сработало задание', 'job_failed': 'задание не выполнилось', 'todo_done': 'закрыто дело', 'device_offline': 'устройство отключалось', 'device_online': 'устройство ожило'}

    def event_digest(self, device, seconds=86400, limit=200):
        return _rust.run('assistant.Assistant_event_digest', globals(), locals())

    async def weekly_report(self, device):
        """Итог недели по журналу дома плюс текущее состояние расходников."""
        return await _rust_wait(_rust.run('assistant.Assistant_weekly_report', globals(), locals()))

    async def home_status(self, device):
        return await _rust_wait(_rust.run('assistant.Assistant_home_status', globals(), locals()))

    async def homecoming(self, device):
        return await _rust_wait(_rust.run('assistant.Assistant_homecoming', globals(), locals()))

    async def evening(self, device):
        return await _rust_wait(_rust.run('assistant.Assistant_evening', globals(), locals()))

    def _recommendable(self, device, items, default_kind, *, dialog=None, requested=''):
        """Title vetoes apply to suggestions. Only this speaker may also use its own automatic preferences."""
        return _rust.run('assistant.Assistant__recommendable', globals(), locals())

    async def suggest(self, device, t, text, dialog=None):
        """Подбор в Emby без запуска: до трёх вариантов из каталога или один уточняющий вопрос.

        Всё только для чтения: ничего не включается и телевизор не трогается; запуск
        происходит лишь по явной новой просьбе (номер или название после списка)."""
        return await _rust_wait(_rust.run('assistant.Assistant_suggest', globals(), locals()))

    async def recommend(self, device, text, dialog=None):
        return await _rust_wait(_rust.run('assistant.Assistant_recommend', globals(), locals()))

    async def fresh(self, device, text, dialog=None):
        """Свежие поступления библиотеки Эмби по дате добавления; ничего не запускает."""
        return await _rust_wait(_rust.run('assistant.Assistant_fresh', globals(), locals()))

    async def unwatched(self, device, dialog=None):
        """Начатое, но не досмотренное: список и выбор номера как в рекомендациях."""
        return await _rust_wait(_rust.run('assistant.Assistant_unwatched', globals(), locals()))

    def remember_background(self, mem_id):
        return _rust.run('assistant.Assistant_remember_background', globals(), locals())

    async def relevant_memories(self, device, text):
        """Only explicitly saved, relevant information may accompany a general question."""
        return await _rust_wait(_rust.run('assistant.Assistant_relevant_memories', globals(), locals()))

    def llm_metadata(self, device):
        return _rust.run('assistant.Assistant_llm_metadata', globals(), locals())

    def llm_context(self, device):
        return _rust.run('assistant.Assistant_llm_context', globals(), locals())
