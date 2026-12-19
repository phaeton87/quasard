"""Cross-bridge warmup reuse only for a live, unchanged local Strata generation."""

import contextlib
import hashlib
import http.client
import json
import os
from pathlib import Path
import tempfile


STAMP = Path("/run/kolonka-bridge/qwen.sha256")
LOCAL = "http://127.0.0.1:19137/v1"


def identity(pids):
    """Include the Linux start tick, since process IDs can be reused."""
    try:
        if not pids or not all(pid.isdecimal() for pid in pids):
            return ()
        starts = tuple(int(Path("/proc", pid, "stat").read_text().rsplit(")", 1)[1].split()[19]) for pid in pids)
        return (Path("/proc/sys/kernel/random/boot_id").read_text().strip(), starts)
    except (OSError, ValueError, IndexError):
        return ()


def _metrics():
    # Never follow redirects, attach credentials, or use HTTP_PROXY.
    client = http.client.HTTPConnection("127.0.0.1", 19137, timeout=0.5)
    try:
        client.request("GET", "/metrics")
        response = client.getresponse()
        if response.status != 200:
            return None
        return json.loads(response.read(1 << 20))
    finally:
        client.close()


def snapshot(model):
    """Numeric counters only. An in-flight request, unknown slot or error invalidates reuse."""
    try:
        data = _metrics()
        live, engine, totals = data["live"], data["engine"], data["totals"]
        if (
            engine["model"] != model
            or live["state"] != "idle"
            or not engine["slot_cache"]
            or any(live[field] != 0 for field in ("running", "queued", "waiting", "admitting"))
            or not live["slots"]
            or len(live["slots"]) != engine["batch_slots"]
        ):
            return None
        slots = []
        for i, slot in enumerate(live["slots"]):
            if slot["state"] != "idle" or slot["slot"] != i:
                return None
            slots.append(slot["held_tokens"])
        count = totals["requests"]
        epoch = (engine["gen"], totals["since"])
        if not all(type(n) is int and n >= 0 for n in [*slots, count, epoch[0]]) or type(epoch[1]) not in (float, int) or epoch[1] <= 0:
            return None
        prompts = []
        for req in data["requests"][:2]:
            if req["gen"] != epoch[0] or req["finish"] not in ("length", "stop") or req["output_tokens"] <= 0 or req["prompt_tokens"] <= 0:
                break
            prompts.append(req["prompt_tokens"])
        return epoch, count, slots, prompts
    except (OSError, http.client.HTTPException, ValueError, KeyError, TypeError, IndexError, RecursionError):
        return None


def _digest(key, snapshot):
    return hashlib.sha256(json.dumps([key, snapshot], ensure_ascii=False).encode()).hexdigest().encode()


def _resident(state, count):
    if not state or count < 1:
        return False
    _, _, held, prompts = state
    needs = sorted(prompts[:count], reverse=True)
    sizes = sorted(held, reverse=True)
    return len(needs) == count <= len(sizes) and all(sizes[i] >= n for i, n in enumerate(needs))


def matches(key, state, count):
    try:
        if _resident(state, count):
            with STAMP.open("rb") as f:
                return f.read(65) == _digest(key, state)
    except OSError:
        pass
    return False


def discard():
    # Once a refresh is attempted no older stamp can certify its outcome.
    with contextlib.suppress(OSError):
        STAMP.unlink()


def save(key, before, after, count):
    """Only after BOTH prompts succeeded, on the same engine without interleaved traffic."""
    if not before or not _resident(after, count) or before[0] != after[0] or after[1] != before[1] + count:
        return False
    try:
        with tempfile.NamedTemporaryFile(dir=STAMP.parent, delete=False) as tmp:
            try:
                tmp.write(_digest(key, after))
                tmp.close()
                os.replace(tmp.name, STAMP)
                return True
            finally:
                with contextlib.suppress(OSError):
                    os.unlink(tmp.name)
    except OSError:
        return False
