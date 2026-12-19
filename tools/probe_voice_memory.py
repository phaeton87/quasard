"""CPU voice benchmarks and a read-only local Qwen4 snapshot. No microphone or device commands."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import io
import json
import os
from pathlib import Path
import random
from statistics import median
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

SENTENCES = ("Да.", "Который час?", "Подожди минутку.", "Выключи свет.", "Всё.",
             "Добрый день.", "Сколько сейчас времени?", "Заткнись.", "До свидания.",
             "Быстрая коричневая лиса перепрыгивает через ленивую собаку.")


def memory():
    lines = Path("/proc/self/smaps_rollup").read_text().splitlines()
    return {k: round(int(v.split()[0]) / 1024, 1) for k, _, v in (l.partition(":") for l in lines)
            if k in ("Pss", "Pss_Anon", "SwapPss")}


def synthesizer():
    import numpy as np
    import torch
    import tts_silero_server as server

    if torch.cuda.is_available():
        raise RuntimeError("Use CUDA_VISIBLE_DEVICES='' for this CPU-only test")
    folder = Path(torch.hub.get_dir()) / "snakers4_silero-models_master"
    if not all((folder / name).is_file() for name in ("models.yml", "src/silero/model/v5_6_ru.pt")):
        raise RuntimeError("Local Silero v5_6_ru and models.yml required")
    torch.set_num_threads(4)
    torch.manual_seed(123)
    np.random.seed(123)
    random.seed(123)
    model, _ = torch.hub.load(str(folder), "silero_tts", source="local", language="ru", speaker="v5_6_ru")
    model.to(torch.device("cpu"))
    server._model = model
    return server, model


def synth(out):
    import soundfile as sf

    server, model = synthesizer()
    digest = sha256()
    times, cpus = [], []
    with ThreadPoolExecutor(max_workers=1) as pool:
        for speaker in model.speakers:
            for i, sentence in enumerate(SENTENCES):
                request = server.SpeechIn(input=sentence, voice=speaker)
                stamp = time.perf_counter()
                cpu = time.process_time()
                response = pool.submit(server.speech, request).result()
                cpus.append((time.process_time() - cpu) * 1000)
                times.append((time.perf_counter() - stamp) * 1000)
                digest.update(response.body)
                audio, rate = sf.read(io.BytesIO(response.body), dtype="int16")
                assert response.media_type == "audio/wav" and rate == 48000 and len(audio)
                if out and speaker == "kseniya":
                    with (out / f"{i}.raw").open("xb") as f:
                        f.write(audio[::3].tobytes())
        result = dict(count=len(times), wav_sha256=digest.hexdigest(), cold_ms=round(times[0], 2),
                      median_ms=round(median(times[1:]), 2), cpu_ms=round(median(cpus[1:]), 2),
                      total_ms=round(sum(times), 2), **memory())
    return result


def recognize(folder):
    from vosk import KaldiRecognizer, Model, SetLogLevel
    from wake_listener import MODEL_DIR, _heap_trim

    SetLogLevel(-1)
    model = Model(MODEL_DIR)
    rec = KaldiRecognizer(model, 16000)
    trim = _heap_trim()
    stream = b"".join((folder / f"{i}.raw").read_bytes() for i in range(len(SENTENCES)))
    digest = sha256()
    trims = []
    replies = 0
    size = 0
    next_trim = 300 * 32000
    start = time.process_time()
    with ThreadPoolExecutor(max_workers=1) as pool:
        for idx in range(105):
            payload = stream + (bytes(32000) if idx % 3 else b"")
            for i in range(0, len(payload), 1024):
                chunk = payload[i:i + 1024]
                size += len(chunk)
                if rec.AcceptWaveform(chunk):
                    digest.update(rec.Result().encode())
                    replies += 1
                    if trim and size >= next_trim:
                        next_trim = size + 300 * 32000
                        before = memory()["Pss_Anon"]
                        stamp = time.perf_counter()
                        pool.submit(trim, 0).result()
                        ms = (time.perf_counter() - stamp) * 1000
                        trims.append([round(before - memory()["Pss_Anon"], 1), round(ms, 2)])
        digest.update(rec.FinalResult().encode())
        return dict(results=replies, seconds=size / 32000, transcript_sha256=digest.hexdigest(),
                    trim_mib_ms=trims, cpu=round(time.process_time() - start, 2), **memory())


def qwen():
    """Only numeric counters and flags. No conversation, completion or configuration dump."""
    from http.client import HTTPConnection
    from alice_server.llm import _qwen_pids

    pids = _qwen_pids()
    if not pids:
        raise RuntimeError("Cannot identify the Qwen4 processes")
    values = {"Pss": 0, "Pss_Anon": 0, "Pss_File": 0, "Pss_Shmem": 0, "SwapPss": 0}
    flags = set()
    for pid in pids:
        root = Path("/proc") / pid
        for line in (root / "smaps_rollup").read_text().splitlines():
            name, _, value = line.partition(":")
            if name in values:
                values[name] += int(value.split()[0])
        flags.update((root / "cmdline").read_bytes().split(bytes(1)))
    result = {key: round(v / 1024, 1) for key, v in values.items()}
    result.update(mmap_experts=b"--mmap-experts" in flags, profile=b"--expert-profile" in flags)
    http = HTTPConnection("127.0.0.1", 19137, timeout=3)
    try:
        http.request("GET", "/metrics")
        response = http.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Qwen4 metrics unavailable ({response.status})")
        data = json.loads(response.read(2**20))
    finally:
        http.close()
    if _qwen_pids() != pids:
        raise RuntimeError("Qwen4 restarted while reading counters")
    for section, fields in {
        "engine": ("batch_slots", "expert_slots", "experts", "expert_cache_mib"),
        "conversation_cache": ("budget_mib", "bytes", "evictions", "prompt_tokens", "reused_tokens"),
    }.items():
        for field in fields:
            value = data[section].get(field)
            if type(value) is int:
                result[field] = value
    return result


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("mode", choices=("tts", "vosk", "qwen"))
    p.add_argument("--fixtures", type=Path)
    args = p.parse_args()
    if args.mode == "vosk" and not args.fixtures:
        p.error("Supply a directory created by the tts pass")
    if args.mode == "qwen":
        data = qwen()
    else:
        data = synth(args.fixtures) if args.mode == "tts" else recognize(args.fixtures)
    print(json.dumps(data, sort_keys=True))
