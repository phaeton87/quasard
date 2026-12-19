"""Compare compact and ordinary GigaAM on synthetic audio, without a running bridge."""

import argparse
from pathlib import Path
from statistics import median
import sys
import time

import numpy as np
import torch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from alice_server.asr import Recognizer
from alice_server.audio import ASR_RATE
from alice_server.config import AsrCfg


def fixtures():
    hub = Path(torch.hub.get_dir()) / "snakers4_silero-models_master"
    if not (hub / "src/silero/model/v5_6_ru.pt").is_file():
        raise RuntimeError("Local Silero v5_6_ru required")
    model, _ = torch.hub.load(str(hub), "silero_tts", source="local", language="ru", speaker="v5_6_ru")
    for sentence in (
        "Да.", "Добрый вечер.", "Почему птицы летают?", "Сегодня хорошая погода.",
        "Быстрая коричневая лиса перепрыгивает через ленивую собаку.",
        "Сегодня хорошая погода, но вечером прогнозируют сильный дождь и порывистый ветер.",
        "Пожалуйста, подождите.", "Нет.", "Который сейчас час?", "Понедельник.",
    ):
        yield model.apply_tts(text=sentence, speaker="kseniya", sample_rate=48000).cpu().numpy()[::3].copy()


def read(rec, pcm):
    m = rec._model
    with torch.inference_mode():
        wav = torch.from_numpy(pcm).unsqueeze(0)
        length = torch.tensor([wav.shape[-1]])
        start = time.perf_counter()
        encoded, lengths = m.forward(wav, length)
        text = m._decode(encoded, lengths, length)[0][0]
        elapsed = (time.perf_counter() - start) * 1000
        return encoded.contiguous().view(torch.uint8), lengths, text, elapsed


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--direct", action="store_true", help="Compare compact loading with the verified mmap path")
    args = parser.parse_args()
    cache = Path.home() / ".cache/gigaam"
    if not all((cache / f"v3_e2e_rnnt{s}").is_file() for s in (".ckpt", "_tokenizer.model")):
        raise RuntimeError("Local GigaAM v3_e2e_rnnt required")
    samples = list(fixtures())
    samples += [np.zeros(ASR_RATE // 2, dtype=np.float32),
                np.random.default_rng(730).normal(0, .01, 24000).astype(np.float32),
                np.resize(np.concatenate(samples), 24 * ASR_RATE)]
    models = [Recognizer(AsrCfg(device="cpu", compact_weights=args.direct or value,
                                direct_weights=args.direct and value)) for value in (False, True)]
    sizes = []
    for rec in models:
        rec.load()
        sizes.append(sum(t.numel() * t.element_size() for t in rec._model.state_dict().values()))
    if args.direct:
        from alice_server.asr_weights import _LoadedWeights
        if sizes[0] != sizes[1] or not any(isinstance(m, _LoadedWeights) for m in models[1]._model.encoder.modules()):
            raise RuntimeError("Direct weight loading missing or incomplete")
        first, second = (r._model.state_dict() for r in models)
        if first.keys() != second.keys() or any(not torch.equal(first[k].contiguous().view(torch.uint8),
                                                               second[k].contiguous().view(torch.uint8)) for k in first):
            raise RuntimeError("Direct weight values changed")
    elif sizes[0] <= sizes[1]:
        raise RuntimeError("Compact model did not reduce weight storage")
    timings = []
    for i, pcm in enumerate(samples):
        results = [read(rec, pcm) for rec in (models[::-1] if i % 2 else models)]
        a, b = results[::-1] if i % 2 else results
        if not torch.equal(a[0], b[0]) or not torch.equal(a[1], b[1]) or a[2] != b[2]:
            raise RuntimeError(f"ASR mismatch on sample {i}")
        timings.append(b[3] - a[3])
    print(f"identical={len(samples)} saved_mib={(sizes[0]-sizes[1])/2**20:.1f} median_delta_ms={median(timings):.1f}")


if __name__ == "__main__":
    main()
