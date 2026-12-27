# CPython signatures, imports and data for rust/bridge-compat/src/uniproxy.rs.
"""Эмуляция uniproxy: WebSocket /uni.ws (JSON-протокол SpeechKit, как в прошивке 1.56).

Сценарий голосового запроса (по HAR):
  -> System.SynchronizeState            <- System.SynchronizeStateResponse {SessionId}, System.Push(notify)
  -> System.Ack
  -> Vins.VoiceInput (streamId=1)       <- System.InputStartAck
  -> бинарные фреймы [streamId][Ogg/Opus 16k]
  -> streamcontrol action=2 (конец фразы-активации), не закрывает поток
                                        <- ASR.Result (партиалы), ASR.Result endOfUtt=true
                                        <- streamcontrol close stream 1
  -> streamcontrol close stream 1       <- Spotter.Validation, Vins.VinsResponse,
                                           TTS.Speak (streamId=чётный), [streamId][Ogg/Opus 48k], streamcontrol close
"""
from __future__ import annotations
import array  # noqa: F401 - exported to Rust
import asyncio
import json  # noqa: F401 - exported to Rust
import logging
import re
import time
import uuid  # noqa: F401 - exported to Rust
from collections import deque  # noqa: F401 - exported to Rust
from dataclasses import dataclass, field, asdict  # noqa: F401 - exported to Rust
import httpx  # noqa: F401 - exported to Rust
import numpy as np
from fastapi import WebSocket, WebSocketDisconnect  # noqa: F401 - exported to Rust
from . import aliceapi, command_chain, command_plan, emby, intents, lotok, media_choices, music, overlap, protocol as P, timer_speech, vacuum, webtools  # noqa: F401 - exported to Rust
from .emby_commands import DENY_RE  # noqa: F401 - exported to Rust
from .phrases import tts_list_parts  # noqa: F401 - exported to Rust
from .spoken_dialogue import SpokenDialogue  # noqa: F401 - exported to Rust
from .auto_dialogue import AutomaticTurn, observations, personal_drink_question  # noqa: F401 - exported to Rust
from .memory_edits import is_memory_write, release_unrelated  # noqa: F401 - exported to Rust
from .asr import ASR_RATE, EndpointDetector, Recognizer, _is_russian  # noqa: F401 - exported to Rust
from .audio import OggOpusStreamEncoder, OpusStreamDecoder, frame_stream, parse_stream_frame, split_ogg_pages  # noqa: F401 - exported to Rust
from .config import Config
from .llm import Dialog  # noqa: F401 - exported to Rust
from .music_zgpd import Music, TrackInfo, say_track  # noqa: F401 - exported to Rust
from .tts import Synthesizer  # noqa: F401 - exported to Rust
from .voice_repairs import local_transcript, media_reply, timer_reply  # noqa: F401 - exported to Rust
from .native import core  # noqa: F401 - exported to Rust
from .voice_intent import interpret_voice, media_cancel, unhandled_device_request  # noqa: F401 - exported to Rust
from .phrases import strip_wake_word  # noqa: F401 - exported to Rust
from .spoken_requests import next_room  # noqa: F401 - exported to Rust
from .spoken_time import media_move  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import wait as _rust_wait, iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make_UniproxySession__on_log_spotter_callback(_env):

    def callback(x):
        return _rust.run('uniproxy.UniproxySession__on_log_spotter_callback', globals(), locals(), _env)
    return callback

def _make_UniproxySession__track_time_snapshot(_env):

    def snapshot():
        return _rust.run('uniproxy.UniproxySession__track_time_snapshot', globals(), locals(), _env)
    return snapshot

def _make_UniproxySession__answer_take_offer(_env):

    def take_offer(name):
        return _rust.run('uniproxy.UniproxySession__answer_take_offer', globals(), locals(), _env)
    return take_offer

def _make_UniproxySession__dispatch_waiting(_env):

    async def waiting():
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__dispatch_waiting', globals(), locals(), _env))
    return waiting

def _make_UniproxySession__conversation_llm_sentences(_env):

    async def llm_sentences():
        _job = _rust.run('uniproxy.UniproxySession__conversation_llm_sentences', globals(), locals(), _env)
        _value = _failure = None
        while True:
            _kind, _item = _job.step(_value, _failure)
            if not _kind:
                return
            _failure = None
            try:
                if _kind == 1:
                    _value = await _item
                else:
                    _value = (yield _item)
            except BaseException as _error:
                _value, _failure = (None, _error)
    return llm_sentences

def _make_UniproxySession__speak_sentences_producer(_env):

    async def producer():
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__speak_sentences_producer', globals(), locals(), _env))
    return producer
_CONVERSATION_NOTICE_S = 3.0
log = logging.getLogger('uniproxy')
STREAM_CLOSE = 0
STREAM_SPOTTER_END = 2
REASON_CANCEL = 7
REASON_NO_SPEECH = 8

async def _check_track_request(recognizer, pcm, text, store, device, *, music_filtered=False):
    """Retry only a short, ambiguous transport request with two local readings."""
    return await _rust_wait(_rust.run('uniproxy._check_track_request', globals(), locals()))

async def _check_pause_request(recognizer, pcm, text, store, device):
    """Distinguish a clipped «поставишь» from an uncertain imperative."""
    return await _rust_wait(_rust.run('uniproxy._check_pause_request', globals(), locals()))

def _speaker_female(pcm: bytes, threshold: float=165.0) -> bool:
    """Женский голос по основному тону речи (автокорреляция по самому громкому окну).

    Тихий шум или неустойчивый тон дают False — тогда остаётся обычный стиль обращений.
    """
    return _rust.run('uniproxy._speaker_female', globals(), locals())

@dataclass
class ReplyTiming:
    ref: str
    request_id: str
    started: float
    stats: dict

@dataclass
class SpeechPreview:
    marker: tuple[int, int]
    pcm: np.ndarray = field(repr=False)
    task: asyncio.Task[str] = field(repr=False)
    complete: bool = False

    def matches(self, pcm: np.ndarray, engine: str) -> bool:
        return _rust.run('uniproxy.SpeechPreview_matches', globals(), locals())

@dataclass
class VoiceRequest:
    ref: str
    stream_id: int
    request_id: str
    sequence_number: int
    spotter_validation: bool
    decoder: OpusStreamDecoder
    detector: EndpointDetector
    started: float = field(default_factory=time.monotonic)
    finalized: bool = False
    partial_no: int = 0
    wake_ack: bool = False
    interrupted: bool = False
    reference: np.ndarray | None = field(default=None, repr=False)
    preview: SpeechPreview | None = field(default=None, repr=False)
    preview_attempted: bool = False
    ended: float | None = None

    def discard_preview(self):
        return _rust.run('uniproxy.VoiceRequest_discard_preview', globals(), locals())
WHAT_STATE_FRESH_S = 180.0

class Services:
    """Общие для всех соединений тяжёлые объекты."""

    def __init__(self, cfg: Config) -> None:
        return _rust.run('uniproxy.Services___init__', globals(), locals())

    async def close_connections(self) -> None:
        """Закрывать соединения станций при остановке сервиса.

        Иначе graceful shutdown ждёт, пока станция сама оборвёт WebSocket,
        а systemd через несколько секунд добивает процесс SIGKILL-ом.
        """
        return await _rust_wait(_rust.run('uniproxy.Services_close_connections', globals(), locals()))

def _prune_traffic(d, keep_days=30.0, now=None):
    """Удаляет *.jsonl трафика старше keep_days; возвращает число удалённых."""
    return _rust.run('uniproxy._prune_traffic', globals(), locals())

def _traffic_day(ts=None):
    return _rust.run('uniproxy._traffic_day', globals(), locals())

def _traffic_path(d, device_id, ts=None):
    return _rust.run('uniproxy._traffic_path', globals(), locals())

class UniproxySession:

    def __init__(self, ws: WebSocket, svc: Services) -> None:
        return _rust.run('uniproxy.UniproxySession___init__', globals(), locals())

    def _log_traffic(self, direction: str, msg) -> None:
        return _rust.run('uniproxy.UniproxySession__log_traffic', globals(), locals())

    async def send_json(self, msg: dict) -> None:
        """Отправка сообщения сервера. Внутри всё в JSON-формате 1.56; для прошивок 3.x — в proto."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession_send_json', globals(), locals()))

    async def send_bytes(self, data: bytes) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession_send_bytes', globals(), locals()))

    def _spawn(self, coro) -> asyncio.Task:
        return _rust.run('uniproxy.UniproxySession__spawn', globals(), locals())

    async def run(self) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession_run', globals(), locals()))

    async def close(self) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession_close', globals(), locals()))

    async def _on_text(self, text: str) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_text', globals(), locals()))

    def _playing_now(self) -> bool:
        return _rust.run('uniproxy.UniproxySession__playing_now', globals(), locals())

    def _note_player_state(self, player_state: dict) -> None:
        return _rust.run('uniproxy.UniproxySession__note_player_state', globals(), locals())

    async def _on_message(self, msg: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_message', globals(), locals()))

    async def _on_binary(self, data: bytes) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_binary', globals(), locals()))

    def _prepare_question(self, req: VoiceRequest) -> None:
        return _rust.run('uniproxy.UniproxySession__prepare_question', globals(), locals())

    def _speaker_busy(self, until: float, reason: str) -> None:
        """Состояние «колонка говорит/играет» для kolonka-wake: не ловить собственное эхо."""
        return _rust.run('uniproxy.UniproxySession__speaker_busy', globals(), locals())

    async def _on_sync_state(self, header: dict, payload: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_sync_state', globals(), locals()))

    async def _on_log_spotter(self, header: dict, payload: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_log_spotter', globals(), locals()))

    async def _on_cancel(self, header: dict, payload: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_cancel', globals(), locals()))

    def _thread(self):
        return _rust.run('uniproxy.UniproxySession__thread', globals(), locals())

    def _clear_offers(self, cancel=False) -> None:
        return _rust.run('uniproxy.UniproxySession__clear_offers', globals(), locals())

    async def cancel_dialog(self) -> None:
        """Прервать ASR/LLM/TTS и не открывать продолжение диалога."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession_cancel_dialog', globals(), locals()))

    def _forget_reference(self) -> None:
        return _rust.run('uniproxy.UniproxySession__forget_reference', globals(), locals())

    def _close_interrupted_output(self) -> None:
        """Закрыть оборванный на перебое output-поток, чтобы станция не играла хвост."""
        return _rust.run('uniproxy.UniproxySession__close_interrupted_output', globals(), locals())

    async def _send_stream_close(self, sid: int) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__send_stream_close', globals(), locals()))

    async def _on_echo(self, header: dict, payload: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_echo', globals(), locals()))

    async def _on_voice_input(self, header: dict, payload: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_voice_input', globals(), locals()))

    async def _partials_loop(self, req: VoiceRequest) -> None:
        """Пустые промежуточные ASR.Result + страховка по времени (как делает uniproxy)."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__partials_loop', globals(), locals()))

    def mark_wake(self, req: VoiceRequest) -> None:
        """Keep the original input open until the normal voice endpoint, even after a pause."""
        return _rust.run('uniproxy.UniproxySession_mark_wake', globals(), locals())

    async def _on_stream_control(self, sc: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_stream_control', globals(), locals()))

    async def _finalize_voice(self, req: VoiceRequest, reason: str) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__finalize_voice', globals(), locals()))

    async def _process_voice(self, req: VoiceRequest, reason: str='') -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__process_voice', globals(), locals()))

    async def _on_text_input(self, header: dict, payload: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_text_input', globals(), locals()))

    async def _track_time(self, request_id, action, query):
        """Use the current stream only. Preserve the list and position in the queue."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__track_time', globals(), locals()))

    async def _music_command(self, request_id: str, action: str, query: str | TrackInfo) -> tuple[str, list[dict], tuple | None]:
        """Голосовая музыкальная команда -> (что сказать, директивы, данные подтверждения запуска)."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__music_command', globals(), locals()))

    def _queue_preview(self) -> str:
        """Read-only вопрос об очереди: реальный порядок и позиция текущей сессии.

        Без POST, без воспроизведения и без переключения: читаем queue/pos сессии
        и свежую телеметрию плеера этой же станции; без свежего контекста не угадываем.
        """
        return _rust.run('uniproxy.UniproxySession__queue_preview', globals(), locals())

    async def _confirm_playback(self, ref: str, request_id: str, seq: int, directives: list[dict], attempt: tuple, prefix=()) -> None:
        """Директивы уходят сразу; «Включила» — только по доказанному запуску этого трека."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__confirm_playback', globals(), locals()))

    async def _on_server_action(self, header: dict, payload: dict, event: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_server_action', globals(), locals()))

    async def _respond_empty(self, ref: str, payload: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__respond_empty', globals(), locals()))

    async def _answer_music(self, ref, request_id, seq, music_cmd):
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__answer_music', globals(), locals()))

    async def _ask_song(self, ref, request_id, seq, tracks, explicit=False):
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__ask_song', globals(), locals()))

    @staticmethod
    def _song_selection(text, tracks, explicit):
        return _rust.run('uniproxy.UniproxySession__song_selection', globals(), locals())

    async def _end_speech(self) -> None:
        """End this exchange without speaking, resuming listening or pausing a player."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__end_speech', globals(), locals()))

    def _remember_command(self, *events):
        return _rust.run('uniproxy.UniproxySession__remember_command', globals(), locals())

    async def _answer(self, ref: str, request_id: str, seq: int, text: str) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__answer', globals(), locals()))

    async def _answer_chain(self, ref, request_id, seq, batch, turn):
        """One station response for the batch. Never feed an individual step back into chat."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__answer_chain', globals(), locals()))

    async def _run_robot(self, command, assistant, turn):
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__run_robot', globals(), locals()))

    async def _dispatch(self, ref, request_id, seq, text, track_command, source=None, turn=None, resolved=False, topic=False, prefix=()):
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__dispatch', globals(), locals()))

    async def _conversation(self, ref, request_id, seq, text, action=None, entries=None):
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__conversation', globals(), locals()))

    async def _speak_sentences(self, ref: str, request_id: str, seq: int, sentences, directives: list[dict], listen_on_question: bool, force_listen: bool=False, wait_for_complete: bool=False, notice_after: float | None=None) -> None:
        """Конвейер: фразы (из LLM) -> TTS -> один непрерывный Ogg/Opus поток к станции.

        Vins.VinsResponse уходит, когда готов звук первой фразы; если LLM к этому моменту
        ещё пишет, ждём её не дольше hold_response_ms, чтобы в ответе был полный текст
        и правильный should_listen. В беседе решение слушать уже принято."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__speak_sentences', globals(), locals()))

    async def _send_audio(self, sid: int, data: bytes) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__send_audio', globals(), locals()))

    async def _on_tts_generate(self, header: dict, payload: dict) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession__on_tts_generate', globals(), locals()))

    async def speak_directives(self, directives: list[dict], text: str='') -> None:
        """Отправить станции директивы штатным путём (VinsResponse + TTS при наличии текста)."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession_speak_directives', globals(), locals()))

    async def say_unsolicited(self, text: str) -> None:
        """Озвучить текст без запроса станции: VinsResponse + TTS (для /_say и своего wake-word)."""
        return await _rust_wait(_rust.run('uniproxy.UniproxySession_say_unsolicited', globals(), locals()))

    async def stream_tts(self, ref: str, ogg: bytes) -> None:
        return await _rust_wait(_rust.run('uniproxy.UniproxySession_stream_tts', globals(), locals()))

async def _aiter(items):
    _job = _rust.run('uniproxy._aiter', globals(), locals())
    _value = _failure = None
    while True:
        _kind, _item = _job.step(_value, _failure)
        if not _kind:
            return
        _failure = None
        try:
            if _kind == 1:
                _value = await _item
            else:
                _value = (yield _item)
        except BaseException as _error:
            _value, _failure = (None, _error)

def _strip_wake_word(text: str) -> str:
    """Яндекс не включает фразу активации в результат ASR — убираем, если ASR её услышал."""
    return _rust.run('uniproxy._strip_wake_word', globals(), locals())
_LEADING_MAT = re.compile('^\\s*(?:ну\\s+)?(?:бля(?:дь)?|блин|нахуй|твою\\s+мать|ёб\\s+твою\\s+мать|ёпта|эх\\s+ты)\\s*[,.\\-—!?]*\\s*', re.I)

def _strip_leading_mat(text: str) -> str:
    return _rust.run('uniproxy._strip_leading_mat', globals(), locals())

def _log_task_error(t: asyncio.Task) -> None:
    return _rust.run('uniproxy._log_task_error', globals(), locals())
