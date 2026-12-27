"""Loopback only. Synthetic TLS keys, temporary store, no model or device I/O."""
import asyncio
import json
from pathlib import Path
import socket
import ssl
import subprocess
import sys
import tempfile
from unittest.mock import AsyncMock, Mock, patch

import httpx
from websockets.legacy.client import connect

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from alice_server import aliceapi as wire  # noqa: E402
from alice_server.app import create_app  # noqa: E402
from alice_server.assistant_store import AssistantStore  # noqa: E402
from alice_server.config import Config  # noqa: E402
from alice_server.transport import serve  # noqa: E402
from alice_server.uniproxy import Services  # noqa: E402


def free_ports():
    with socket.socket() as http, socket.socket() as tls:
        http.bind(("127.0.0.1", 0))
        tls.bind(("127.0.0.1", 0))
        return http.getsockname()[1], tls.getsockname()[1]


async def exercise(root):
    cfg = Config()
    cfg.server.data_dir = str(root)
    cfg.server.host = "127.0.0.1"
    cfg.server.http_port, cfg.server.https_port = free_ports()
    cert, key = root / "test.crt", root / "test.key"
    subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
                    "-subj", "/CN=localhost", "-addext", "subjectAltName=IP:127.0.0.1",
                    "-keyout", key, "-out", cert], check=True, stderr=subprocess.PIPE)
    tls = ssl.create_default_context(cafile=cert)
    tls.maximum_version = ssl.TLSVersion.TLSv1_2
    resumed = asyncio.Event()
    detached = asyncio.Event()

    async def stream(device, prompt, **kw):
        try:
            yield "Проверка "
            if prompt == "обрыв":
                await asyncio.Event().wait()
            await resumed.wait()
            yield "связи"
        finally:
            if prompt == "обрыв":
                detached.set()

    svc = Mock(cfg=cfg, connections={})
    svc.assistant.svc = svc
    svc.dialog.stream = stream
    svc.assistant.store = AssistantStore(root / "temporary.db")
    svc.assistant.close = AsyncMock()
    svc.close_connections = lambda: Services.close_connections(svc)
    with patch("alice_server.app.Services", return_value=svc):
        app = create_app(cfg)
    stop = asyncio.Event()
    server = asyncio.create_task(serve(app, cfg.server, cert, key, stop=stop))
    host = f"127.0.0.1:{cfg.server.http_port}"
    secure = f"127.0.0.1:{cfg.server.https_port}"
    try:
        async with httpx.AsyncClient(verify=tls, trust_env=False) as client:
            for _ in range(200):
                if server.done():
                    server.result()
                try:
                    response = await client.get(f"http://{host}/_status")
                    assert response.status_code == 200
                    break
                except httpx.ConnectError:
                    await asyncio.sleep(.025)
            else:
                raise TimeoutError("listener startup")
            for url in (f"http://{host}", f"https://{secure}"):
                for path in ("/_status", "/host.net/_status"):
                    r = await client.get(url + path, headers={"X-Forwarded-For": "127.0.0.1"})
                    assert r.status_code == 403, (url, path, r.status_code)
                r = await client.post(url + "/assistant/ask", json={"text": "test"})
                assert r.status_code == 401, r.status_code
            base = f"https://{secure}/assistant"
            headers = {"Origin": f"https://{secure}"}
            credentials = {"username": "admin", "password": (root / "admin_password.txt").read_text().strip()}
            assert (await client.post(base + "/login", headers=headers, json=credentials)).status_code == 200
            data = {"text": "проверка", "request_id": "test_session_001", "temporary": True, "stream": True}
            async with client.stream("POST", base + "/ask", headers=headers, json=data) as response:
                assert response.status_code == 200, response.status_code
                assert response.headers["content-type"].startswith("application/x-ndjson")
                lines = response.aiter_lines()
                first = json.loads(await anext(lines))
                assert first["seq"] == 1 and first["text"] == "Проверка "
                resumed.set()
                tail = [json.loads(line) async for line in lines if line]
                assert [item["seq"] for item in tail] == [2, 3]
                assert tail[-1]["answer"] == "Проверка связи" and tail[-1]["ok"]
            data.update(text="обрыв", request_id="test_session_002")
            async with client.stream("POST", base + "/ask", headers=headers, json=data) as response:
                assert json.loads(await anext(response.aiter_lines()))["seq"] == 1
            await asyncio.wait_for(detached.wait(), 4)
            assert (await client.post(base + "/logout", headers=headers, json={})).status_code == 200
            assert (await client.post(base + "/ask", headers=headers, json=data)).status_code == 401
            hdr = {"x-uprx-device-id": "test", "x-uprx-ssid": "trial"}
            async with connect(f"ws://{host}/uni.ws", extra_headers=hdr) as ws:
                await ws.send(json.dumps({"event": {"header": {"namespace": "System", "name": "SynchronizeState",
                                                              "messageId": "m"}, "payload": {}}}))
                assert json.loads(await ws.recv())["directive"]["payload"]["SessionId"] == "trial"
                assert json.loads(await ws.recv())["directive"]["header"]["name"] == "Push"
                async with connect(f"wss://{secure}/host.net/uni.ws", ssl=tls, extra_headers=hdr) as wss:
                    await wss.send(wire.encode_client({"Event": {"Header": {"MessageId": "m"},
                                                                  "SynchronizeStateRequest": {}}}))
                    reply = wire.decode_server(await wss.recv())["Event"]
                    assert reply["SynchronizeStateResponse"]["SessionId"] == "trial"
                    assert "Push" in wire.decode_server(await wss.recv())["Event"]
                    status = (await client.get(f"http://{host}/_status")).json()
                    assert status["connections"] == {"test": 2}
                    stop.set()
                    await asyncio.wait_for(asyncio.gather(ws.wait_closed(), wss.wait_closed()), 6)
    finally:
        stop.set()
        await server
        svc.assistant.store.db.close()
    svc.assistant.start.assert_called_once()
    svc.assistant.close.assert_awaited_once()
    svc.recognizer.load.assert_called_once()
    svc.tts.load.assert_called_once()
    assert not svc.connections
    print("HTTP/HTTPS 401, login, NDJSON, cancellation, logout, loopback 403, WS JSON, WSS AAPI (TLS 1.2), shared state and shutdown OK")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        asyncio.run(asyncio.wait_for(exercise(Path(directory)), 40))
