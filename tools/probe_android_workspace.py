"""Geometry checks on a disposable read-only Android emulator with a fresh candidate APK.

Set ANDROID_SERIAL, WORKSPACE_SHOTS (a new empty directory) and ANDROID_EMULATOR_PID.
Run with adb on PATH on the emulator host. No physical device or real account is supported.
"""

import os
import re
import subprocess
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
from xml.etree import ElementTree as ET

root = Path(os.environ["WORKSPACE_SHOTS"])
assert root.resolve().is_relative_to(Path("/devel/tmp")) and not list(root.iterdir())
pid = int(os.environ["ANDROID_EMULATOR_PID"])
argv = Path(f"/proc/{pid}/cmdline").read_bytes().split(b"\0")
assert b"-read-only" in argv and b"-port" in argv
assert os.environ["ANDROID_SERIAL"] == "emulator-" + argv[argv.index(b"-port") + 1].decode()

serial = os.environ["ANDROID_SERIAL"]
assert re.fullmatch("emulator-[0-9]+", serial)


def adb(*args):
    return subprocess.check_output(["adb", "-s", serial, *args], stdin=subprocess.DEVNULL, timeout=65)


def shell(cmd):
    return adb("shell", cmd).decode().strip()


def dump():
    for _ in range(5):
        raw = adb("exec-out", "uiautomator", "dump", "/dev/tty")
        if b"</hierarchy>" in raw:
            break
        time.sleep(0.7)
    assert b"</hierarchy>" in raw, raw[:90]
    return [node.attrib for node in ET.fromstring(raw[: raw.index(b"</hierarchy>") + 12]).iter("node")]


def ident(n):
    return n["resource-id"].split("/")[-1]


def bounds(n):
    return list(map(int, re.findall(r"\d+", n["bounds"])))


def find(nodes, label):
    return next((n for n in nodes if label in [ident(n), n["text"], n["content-desc"]]), None)


def click(n):
    x, y, u, v = bounds(n)
    shell(f"input tap {(x + u) // 2} {(y + v) // 2}")


def wait(label):
    for i in range(6):
        n = find(dump(), label)
        if n:
            return n
        time.sleep(0.3)
    raise AssertionError(label)


def tap(label):
    click(wait(label))


def capture(name):
    with open(os.path.join(root, name + ".png"), "wb") as fp:
        fp.write(adb("exec-out", "screencap", "-p"))


def show():
    for n in dump():
        if n["text"] or n["content-desc"] or n["class"].endswith("EditText"):
            print(ident(n), n["bounds"], (n["text"] or n["content-desc"])[:36])


assert shell("getprop ro.kernel.qemu") == "1"

data = {
    "items": [],
    "jobs": [],
    "memory": [],
    "history": [],
    "plans": [],
    "custom_scenarios": [],
    "timezone": "Europe/Moscow",
    "role": "admin",
    "settings": {"workspace": 4, "chat_private": False, "chat_epoch": 0, "chat_reasoning": "none", "topic_ids": [1]},
}


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        self.do_POST()

    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
        action = req.get("action", "list")
        path = self.path.split("?")[0].rsplit("/", 1)[-1]
        state = (root / "mode").read_text().strip()
        resp = {"ok": True}
        code = 200
        if path == "data":
            resp = dict(data)
            if state == "old":
                resp["settings"] = {"chat_reasoning": "none"}
        if path == "today":
            resp = {"station": "online", "agenda": [], "timeline": []}
        if path == "version.json":
            resp = {"version_name": "3.47", "version_code": 50}
        if path == "chat" and action == "list":
            resp.update(topics=[{"id": 1, "title": "Гости", "rev": 1}], decisions=[])
        if path == "chat" and action == "page":
            end = (req.get("before") or 81) - 1
            resp.update(
                messages=[
                    dict(
                        id=i,
                        role="assistant",
                        content=f"Тест {i}. Длинное сообщение. " + "пример " * 20,
                        source="DeepSeek Flash",
                        created=1700000000 + i,
                        reasoning_effort="low",
                    )
                    for i in range(max(1, end - 31), end + 1)
                ],
                more=end > 32,
            )
        if path == "tasks":
            if state == "error":
                code = 503
                resp.update(detail="Нет связи с сервером")
            elif state == "wait":
                time.sleep(2)
            resp.update(
                cards=[
                    dict(
                        id=i,
                        kind="draft",
                        rev="rev",
                        label=f"Поручение {i}",
                        status="Черновик",
                        summary="Сегодня в 18 часов",
                        lines=["Кухня", "Коридор"],
                        actions=[
                            {"label": "Изменить комнату", "action": "replace", "field": "Новая комната", "step": 0},
                            {"label": "Подтвердить", "action": "confirm", "confirm": True},
                        ],
                    )
                    for i in range(1 if state == "short" else 15)
                ],
                templates=[],
            )
        if path == "ask":
            resp.update(answer="Ответ", message_id=82)
        self.send_response(code)
        if path == "login":
            self.send_header("Set-Cookie", "assistant_session=test; Path=/assistant")
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(json.dumps(resp).encode())


def test_dialog(tag):
    nodes = dump()

    def anchors(nodes):
        return [bounds(find(nodes, s)) for s in ("Поручения", "Обновить", "Закрыть")]

    expected = anchors(nodes)
    print(tag, expected)
    field = next(n for n in nodes if n["class"].endswith("EditText"))
    click(field)
    shell("input keycombination KEYCODE_CTRL_LEFT KEYCODE_A;input text testDraft")
    time.sleep(2)
    nodes = dump()
    if "mInputShown=true" in shell("dumpsys input_method | grep mInputShown"):
        capture(tag + "-keyboard")
        assert find(nodes, "Закрыть")
        shell("input keyevent BACK")
        time.sleep(1)
        nodes = dump()
    expected = anchors(nodes)
    for state in ("short", "wait", "error", "long"):
        (root / "mode").write_text(state)
        click(find(nodes, "Обновить"))
        time.sleep(0.5 if state != "wait" else 2.4)
        nodes = dump()
        print(state, anchors(nodes))
        assert anchors(nodes) == expected
        assert find(nodes, "testDraft") and find(nodes, "testDraft")["focused"] == "true"
        if state == "error":
            assert find(nodes, "Нет связи с сервером")
    capture(tag + "-long")
    x, y, r, b = expected[1]
    x = 125
    y0 = expected[0][3] + 85
    for start, end in [(y - 60, y0), (y0, y - 60)]:
        for _ in range(8):
            shell(";".join(f"input swipe {x} {start} {x} {end} 180" for i in range(5)))
            time.sleep(0.7)
            nodes = dump()
            assert anchors(nodes) == expected
            if start > end and any("Поручение 14" in n["text"] for n in nodes):
                break
            if start < end and find(nodes, "testDraft"):
                break
        assert anchors(nodes) == expected
        print("boundary", [n["text"][:17] for n in nodes if "Черновик" in n["text"]])
        if start > end:
            assert any("Поручение 14" in n["text"] for n in nodes)
        else:
            assert find(nodes, "testDraft")
        capture(tag + ("-end" if start > end else "-top"))
    if not find(nodes, "Изменить комнату"):
        shell(f"input swipe {x} {y - 90} {x} {y0} 810")
        nodes = dump()
    assert find(nodes, "Изменить комнату")
    click(find(nodes, "Изменить комнату"))
    time.sleep(0.5)
    edit = dump()
    capture(tag + "-edit")
    assert any(n["text"].upper() == "ОТМЕНА" for n in edit), [n["text"] for n in edit if n["text"]]
    assert any(n["text"].upper() == "СОХРАНИТЬ" for n in edit)
    shell("input keyevent BACK")
    tap("Закрыть")
    print(tag, "OK")


def check():
    shell("settings put secure show_ime_with_hard_keyboard 0; wm dismiss-keyguard; am start -W -n ru.kolonka.panel/.LoginActivity")
    nodes = dump()
    if find(nodes, "aerr_wait"):
        click(find(nodes, "aerr_wait"))
        time.sleep(2)
        nodes = dump()
    if not find(nodes, "server"):
        wait("server")
        nodes = dump()
    if find(nodes, "server"):
        x, y, r, b = bounds(find(nodes, "server"))

        def pos(id):
            x, y, r, b = bounds(find(nodes, id))
            return f"input tap {(x + r) // 2} {(y + b) // 2}"

        shell(
            pos("server")
            + ";input keyevent KEYCODE_MOVE_END;input keycombination KEYCODE_CTRL_LEFT KEYCODE_A;input text http://127.0.0.1:19679/assistant;"
            + pos("user")
            + ";input text test;"
            + pos("pass")
            + ";input text test;"
            + pos("connect")
        )
        time.sleep(3)
    shell("wm size 900x1850;settings put system font_scale 1.35")
    time.sleep(1)
    tap("navChat")
    tap("chatTasks")
    test_dialog("narrow")

    shell("settings put secure show_ime_with_hard_keyboard 1")
    tap("chatTasks")
    tap("Текст поручения") if find(dump(), "Текст поручения") else click(next(n for n in dump() if n["class"].endswith("EditText")))
    for _ in range(24):
        if "mInputShown=true" in shell("dumpsys input_method | grep mInputShown"):
            break
        time.sleep(0.5)
    else:
        raise AssertionError("keyboard missing")
    capture("ime")
    assert find(dump(), "Закрыть")
    shell("input keyevent BACK;settings put secure show_ime_with_hard_keyboard 0")
    if find(dump(), "Закрыть"):
        tap("Закрыть")
    shell("wm size reset; settings put system font_scale 1.0")
    time.sleep(2)
    if not find(dump(), "chatTasks"):
        tap("navChat")
    tap("chatTasks")
    test_dialog("normal")


if __name__ == "__main__":
    (root / "mode").write_text("short")
    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        adb("reverse", "tcp:19679", "tcp:" + str(server.server_port))
        try:
            check()
        finally:
            shell("wm size reset;settings put system font_scale 1.0;settings put secure show_ime_with_hard_keyboard 0")
            adb("reverse", "--remove", "tcp:19679")
            server.shutdown()
