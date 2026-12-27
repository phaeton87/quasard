#!/usr/bin/env python3
"""Exercise both proxies on loopback with a synthetic ZGPD and disposable cache."""
import argparse
import asyncio
import os
import socket
import sys
import tempfile
import time
from collections import Counter
from contextlib import asynccontextmanager
from pathlib import Path
from statistics import median

import httpx
import uvicorn
from fastapi import FastAPI, Request, Response
from fastapi.responses import StreamingResponse

ROOT = Path(__file__).resolve().parents[1]
TRACK = bytes(range(256)) * 512


def listener():
    sock = socket.socket()
    sock.bind(("127.0.0.1", 0))
    return sock


@asynccontextmanager
async def launch(args, env):
    proc = await asyncio.create_subprocess_exec(*args, cwd=ROOT, env=env,
                                                 stdout=asyncio.subprocess.DEVNULL)
    try:
        yield proc
    finally:
        if proc.returncode is None:
            proc.terminate()
            try:
                await asyncio.wait_for(proc.wait(), 5)
            except TimeoutError:
                proc.kill()
                await proc.wait()


async def exercise(binary, api, counts, closed, directory):
    counts.clear()
    closed.clear()
    with listener() as sock:
        port = sock.getsockname()[1]
    cache = directory / "cache"
    token = directory / "token"
    token.write_text("not-a-credential")
    addr = f"127.0.0.1:{port}"
    env = dict(os.environ, KOLONKA_PROXY_BIND=addr, ZGPD_BASE=api, ZGPD_TOKEN_FILE=str(token),
               KOLONKA_MUSIC_CACHE=str(cache), NO_PROXY="127.0.0.1")
    args = [str(binary)] if binary else [
        sys.executable, "-B", "-m", "uvicorn", "zgpd_stream_proxy:app", "--host", "127.0.0.1",
        "--port", str(port), "--log-level", "error", "--no-access-log"]
    start = time.perf_counter()
    async with launch(args, env) as proc, httpx.AsyncClient(base_url=f"http://{addr}", trust_env=False) as client:
        for _ in range(250):
            try:
                if (await client.get("/health")).json() == {"status": "ok"}:
                    break
            except httpx.ConnectError:
                if proc.returncode is not None:
                    raise RuntimeError("proxy exited before health check")
                await asyncio.sleep(.025)
        else:
            raise TimeoutError("proxy startup")
        startup = (time.perf_counter() - start) * 1000
        tracks = await asyncio.gather(*(client.get("/t/1") for _ in range(8)))
        assert counts["auth"] == counts["1"] == 1, counts
        for r in tracks:
            assert r.status_code == 200 and r.content == TRACK
            assert r.headers["content-type"] == "audio/mpeg"
            assert r.headers["accept-ranges"] == "bytes"
            assert int(r.headers["content-length"]) == len(TRACK)
        for header, span in [("200-299", (200, 300)), ("120000-", (120000, len(TRACK))),
                             ("-256", (len(TRACK) - 256, len(TRACK))), ("0-2,2-4", (0, 5))]:
            a, b = span
            r = await client.get("/t/1?bitrate=320", headers={"Range": "bytes=" + header})
            assert r.status_code == 206 and r.content == TRACK[a:b]
            assert int(r.headers["content-length"]) == b - a
            assert r.headers["content-range"] == f"bytes {a}-{b - 1}/{len(TRACK)}"
        r = await client.get("/t/1", headers={"Range": "bytes=150000-"})
        assert r.status_code == 416 and r.headers["content-range"] == f"bytes */{len(TRACK)}"
        r = await client.get("/t/1", headers={"Range": "bytes=invalid"})
        assert r.status_code == 400
        r = await client.get("/t/1", headers={"Range": "bytes=0-1", "If-Range": '"stale"'})
        assert r.status_code == 200 and r.content == TRACK
        for url, code in [("/t/0", 400), ("/t/x", 422), ("/t/1?bitrate=63", 400),
                          ("/t/1?bitrate=321", 400), ("/t/2", 502), ("/t/3", 403), ("/r/no", 404)]:
            r = await client.get(url)
            assert r.status_code == code, (url, r.status_code)
        if binary:
            r = await client.get("/t/1", headers={"Range": "bytes=0-1", "If-Range": tracks[0].headers["etag"]})
            assert r.status_code == 206 and r.content == TRACK[:2]
        assert counts["1"] == 1 and counts["auth"] == 1
        assert [p.name for p in cache.iterdir()] == ["1-320.mp3"]
        async with client.stream("GET", "/r/news") as r:
            assert r.status_code == 200
            assert await anext(r.aiter_bytes(100)) == TRACK[:100]
        await asyncio.wait_for(closed.wait(), 4)
        durations = []
        for _ in range(30):
            start = time.perf_counter()
            r = await client.get("/t/1", headers={"Range": "bytes=50-99"})
            durations.append(1000 * (time.perf_counter() - start))
            assert r.content == TRACK[50:100]
        memory = [s for s in Path(f"/proc/{proc.pid}/smaps_rollup").read_text().splitlines()
                  if s.startswith(("Pss:", "SwapPss:"))]
        print("Rust" if binary else "Python", f"ready {startup:.1f} ms, cached 206 median "
              f"{median(durations):.2f} ms", *(" ".join(s.split()) for s in memory))


async def truncated_track(binary):
    async def reply(reader, writer):
        try:
            head = await reader.readuntil(b"\r\n\r\n")
            if head.startswith(b"GET /api/auth/"):
                writer.write(b'HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{"token":"fake"}')
            else:
                length = b"1024" if b"/tracks/1/" in head else b"600000000"
                writer.write(b"HTTP/1.1 200 OK\r\nContent-Length: " + length + b"\r\n\r\nshort")
            await writer.drain()
        finally:
            writer.close()
            await writer.wait_closed()

    with listener() as sock:
        port = sock.getsockname()[1]
    with tempfile.TemporaryDirectory() as tmp:
        cache = Path(tmp) / "cache"
        token = Path(tmp) / "token"
        token.write_text("not-a-credential")
        async with await asyncio.start_server(reply, "127.0.0.1", 0) as api:
            addr = f"127.0.0.1:{port}"
            env = dict(os.environ, KOLONKA_PROXY_BIND=addr, ZGPD_TOKEN_FILE=str(token),
                       ZGPD_BASE=f"http://127.0.0.1:{api.sockets[0].getsockname()[1]}", KOLONKA_MUSIC_CACHE=str(cache))
            async with launch([str(binary)], env), httpx.AsyncClient(base_url=f"http://{addr}", trust_env=False) as client:
                for _ in range(200):
                    try:
                        await client.get("/health")
                        break
                    except httpx.ConnectError:
                        await asyncio.sleep(.025)
                for track in [1, 2, 1]:
                    result = await client.get(f"/t/{track}")
                    assert result.status_code == 502 and "fake" not in result.text
                    assert not list(cache.iterdir())


async def run(binary):
    await truncated_track(binary)
    counts = Counter()
    closed = asyncio.Event()
    app = FastAPI()

    @app.get("/api/auth/media-token")
    async def auth(request: Request):
        assert request.headers["authorization"] == "Bearer not-a-credential"
        counts["auth"] += 1
        return {"token": "test-token"}

    @app.get("/api/tracks/{track}/transcode")
    async def transcode(request: Request, track: str):
        assert request.headers["authorization"] == "Bearer not-a-credential"
        assert dict(request.query_params) == {"token": "test-token", "format": "mp3", "bitrate": "320"}
        counts[track] += 1
        await asyncio.sleep(.04)
        return Response(TRACK if track == "1" else b"", status_code=403 if track == "3" else 200)

    @app.get("/api/radio/stream/news")
    async def radio():
        async def frames():
            try:
                while True:
                    yield TRACK
                    await asyncio.sleep(.02)
            finally:
                closed.set()
        return StreamingResponse(frames())

    with listener() as sock:
        server = uvicorn.Server(uvicorn.Config(app, log_level="error", access_log=False))
        task = asyncio.create_task(server.serve(sockets=[sock]))
        try:
            for impl in [None, binary]:
                with tempfile.TemporaryDirectory() as td:
                    await exercise(impl, f"http://127.0.0.1:{sock.getsockname()[1]}", counts, closed, Path(td))
        finally:
            server.should_exit = True
            await task


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/kolonka-proxy")
    asyncio.run(run(parser.parse_args().binary.resolve()))
