"""Browser request lifecycle against real assets and in-memory responses."""
import unittest
from pathlib import Path

try:
    from playwright.sync_api import sync_playwright
except ImportError:
    sync_playwright = None


@unittest.skipUnless(sync_playwright, "Playwright required")
class PanelChatSession(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pw = sync_playwright().start()
        cls.addClassCleanup(cls.pw.stop)
        cls.browser = cls.pw.chromium.launch(headless=True)
        cls.addClassCleanup(cls.browser.close)

    def setUp(self):
        self.page = page = self.browser.new_page(viewport={"width": 390, "height": 844})
        self.addCleanup(page.close)
        page.set_default_timeout(4000)
        self.station = "online"
        self.today_ok = True
        self.agenda = []
        self.requests = []
        root = Path(__file__).resolve().parents[1] / "alice_server"

        def reply(route):
            path = route.request.url.split("?", 1)[0].split("/assistant/")[-1]
            if path == "":
                route.fulfill(path=root / "assistant_panel.html")
            elif path.startswith("static/"):
                route.fulfill(path=root / path)
            elif path == "today":
                route.fulfill(status=200 if self.today_ok else 503, json={"timeline": [], "station": self.station, "agenda": self.agenda})
            elif path == "ask":
                self.requests.append(route.request.post_data_json["text"])
                route.fulfill(json={"answer": "Свежий ответ"})
            else:
                route.fulfill(json={"history": [], "items": [], "jobs": [], "settings": {}})

        page.route("**/*", reply)
        page.goto("http://panel.local/assistant/")
        page.locator(".station-card").wait_for()

    def tab(self, label):
        self.page.get_by_role("button", name=label, exact=True).click()

    def test_workspace_geometry_and_read_position(self):
        page = self.page
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.route("**/assistant/data", lambda route: route.fulfill(json={
            "settings":{"workspace":4,"chat_epoch":0,"chat_private":False,"chat_reasoning":"low"},
            "items":[],"jobs":[],"history":[],"role":"admin"}))
        state = {"count":1,"error":False}

        def task(route):
            if state["error"]:
                route.fulfill(status=503,json={"detail":"Нет связи"})
                return
            route.fulfill(json={"cards":[dict(kind="draft",id=i,rev="v",label=f"Черновик {i}",
                status="Черновик",summary="Москва",lines=["Строка " * 6],
                actions=[dict(action="replace",label="Изменить комнату",step=0,field="Новая комната")])
                for i in range(state["count"])],"templates":[]})

        def chat(route):
            req = route.request.post_data_json
            if req["action"]=="list":
                route.fulfill(json={"topics":[dict(id=8,title="Гости",archived=0)],"decisions":[]})
                return
            end = req.get("before") or 65
            route.fulfill(json={"messages":[dict(id=i,role="assistant",content=f"Текст {i} "+("пример "*15),
                created=1700000000+i) for i in range(end-32,end)],"more":end>33})

        page.route("**/assistant/chat",chat)
        page.route("**/assistant/tasks",task)
        for width,height in [(1280,900),(340,680)]:
            page.set_viewport_size({"width":width,"height":height})
            page.reload()
            page.locator(".station-card").wait_for()
            if width<500:
                page.add_style_tag(content="html{font-size:21px}input,button,textarea{font-size:19px!important}")
            self.tab("Чат")
            page.locator(".chat-log .bubble").last.wait_for()
            page.locator(".chat-input input").fill("Мой черновик")
            page.locator(".desk-bar button").first.click()
            page.get_by_text("Гости",exact=True).click()
            page.locator(".chat-log .bubble").last.wait_for()
            self.assertEqual(page.locator(".chat-input input").input_value(),"")
            log=page.locator(".chat-log")
            log.evaluate("n=>n.scrollTop=0")
            row = page.locator(".bubble-text",has_text="Текст 33 ")
            pos=row.bounding_box()["y"]-log.bounding_box()["y"]
            self.tab("Показать предыдущие")
            page.wait_for_function("document.querySelectorAll('.chat-log .bubble').length===64")
            page.wait_for_timeout(100)
            bounds=row.bounding_box()
            self.assertAlmostEqual(bounds["y"]-log.bounding_box()["y"],pos,delta=1)
            page.locator(".desk-bar button").first.click()
            self.tab("Быстрый чат")
            self.assertEqual(page.locator(".chat-input input").input_value(),"Мой черновик")
            self.tab("Поручения")
            modal=page.locator("dialog.desk-modal")
            head=modal.locator(".desk-head")
            area=modal.locator(".desk-body")
            field=modal.locator("textarea")
            field.focus()
            field.fill("Не потерять")
            expected=head.bounding_box()
            for count,fail in [(1,False),(42,False),(42,True),(1,False)]:
                state.update(count=count,error=fail)
                page.locator(".desk-refresh").evaluate("btn=>btn.click()")
                if fail:
                    modal.get_by_text("Нет связи", exact=True).wait_for()
                else:
                    page.wait_for_function("n=>document.querySelectorAll('.desk-item').length===n",arg=count)
                page.wait_for_timeout(120)
                self.assertEqual(field.input_value(),"Не потерять")
                self.assertEqual(head.bounding_box(),expected)
                self.assertTrue(field.evaluate("e=>document.activeElement===e"))
                self.assertLessEqual(area.evaluate("el=>el.scrollWidth-el.clientWidth"),1)
                for direction in [1,1,-1,-1]:
                    box=area.bounding_box()
                    page.mouse.move(box["x"]+30,box["y"]+box["height"]*.55)
                    page.mouse.wheel(0,direction*5000)
                page.wait_for_timeout(180)
                self.assertEqual(expected,head.bounding_box())
                self.assertTrue(modal.get_by_text("Закрыть",exact=True).is_visible())
            self.tab("Закрыть")
            modal.wait_for(state="detached")
            self.assertEqual(page.locator(".chat-input input").input_value(),"Мой черновик")
        self.assertFalse(errors,errors)

    def test_station_updates_after_refresh_and_failure(self):
        page = self.page
        page.locator(".station-status", has_text="На связи").wait_for()
        self.station = "offline"
        self.tab("Обновить сводку")
        page.locator(".station-status", has_text="Нет связи с колонкой").wait_for()
        self.today_ok = False
        self.tab("Обновить сводку")
        page.locator(".station-status", has_text="Связь не проверена").wait_for()

    def test_week_navigation_refresh_and_error(self):
        page = self.page
        self.agenda = [{"weekday": "суббота", "short": "сб", "date": f"2026-12-{day}",
                        "label": f"{day} декабря", "events": []} for day in range(12, 19)]
        event = {"time": "09:30", "label": "Врач", "kind": "reminder"}
        self.agenda[1]["events"].append(event)
        self.tab("Обновить сводку")
        page.locator(".home-week summary").click()
        week = page.locator(".home-week")
        week.get_by_text("Врач").wait_for()
        self.assertEqual(week.locator("button").count(), 7)
        week.locator("button").nth(2).click()
        week.get_by_text("В расписании колонки на этот день пусто.").wait_for()
        self.agenda[2]["events"] = [dict(event, label="Купить корм")]
        self.tab("Обновить сводку")
        week.get_by_text("Купить корм").wait_for()
        self.assertNotIn("Врач", week.inner_text())
        self.assertTrue(page.evaluate("document.documentElement.scrollWidth <= innerWidth"))
        self.today_ok = False
        self.tab("Обновить сводку")
        week.wait_for(state="detached")

    def staged_stream(self):
        self.tab("Чат")
        self.page.evaluate("""() => {
            const original = window.fetch;
            window.fetch = (url, options) => {
                if (!url.endsWith('/ask')) return original(url, options);
                window.fetch = original;
                window.webSignal = options.signal;
                window.webRequest = JSON.parse(options.body);
                return Promise.resolve(new Response(new ReadableStream({
                    start(controller) {
                        const line = data => new TextEncoder().encode(JSON.stringify(data) + String.fromCharCode(10));
                        window.emit = data => controller.enqueue(line(data));
                        window.first = () => {
                            const bytes = line({type:'delta', source:'DeepSeek Flash', reasoning_effort:'high', text:'Пр'});
                            const pos = bytes.indexOf(208) + 1;
                            controller.enqueue(bytes.slice(0, pos));
                            window.finishFirst = () => controller.enqueue(bytes.slice(pos));
                        };
                        window.closeStream = () => controller.close();
                    }
                }), {headers: {'Content-Type':'application/x-ndjson; charset=utf-8'}}));
            };
        }""")
        box = self.page.get_by_label("Вопрос или команда")
        box.fill("первый вопрос")
        box.press("Enter")
        self.page.wait_for_function("window.webSignal !== undefined")
        self.assertTrue(self.page.evaluate("window.webRequest.stream"))

    def test_web_stream_utf8_navigation_follow_and_complete_once(self):
        self.staged_stream()
        page = self.page
        page.evaluate("first()")
        self.assertEqual(page.locator(".generating").count(), 0)
        page.evaluate("finishFirst()")
        page.get_by_text("Пр", exact=True).wait_for()
        self.tab("Дом")
        self.tab("Чат")
        self.assertEqual(page.locator(".generating .bubble-text").text_content(), "Пр")
        page.evaluate("""() => {
            emit({type:'delta', text:'ивет!'});
            emit({type:'delta', text:' <b>Пример</b>'});
        }""")
        page.get_by_text("Привет! <b>Пример</b>", exact=True).wait_for()
        self.assertEqual(page.locator(".generating b").count(), 0)
        extra = "\nДлинная строка" * 48
        page.evaluate("text => emit({type:'delta', text})", extra)
        page.wait_for_function("""() => {
            const log = document.querySelector('.chat-log');
            return log.scrollTop > 0 && log.scrollHeight - log.clientHeight - log.scrollTop < 3;
        }""")
        page.locator(".chat-log").evaluate("el => el.scrollTop = 0")
        page.locator(".chat-jump").wait_for()
        page.evaluate("() => emit({type:'delta', text:' конец'})")
        page.wait_for_function("document.querySelector('.generating').innerText.includes('конец')")
        self.assertEqual(page.locator(".chat-log").evaluate("el => el.scrollTop"), 0)
        text = "Привет! <b>Пример</b>" + extra + " конец"
        page.evaluate("""answer => emit({type:'done', ok:true, source:'DeepSeek Flash',
            reasoning_effort:'high', answer, spoken:false})""", text)
        page.locator(".generating").wait_for(state="detached")
        self.assertEqual(page.locator(".assistant .bubble-text").all_text_contents(), [text])
        self.assertEqual(page.locator(".assistant .chat-speaker").text_content(), "DeepSeek Flash · высокий уровень")
        self.assertTrue(page.evaluate("document.documentElement.scrollWidth <= innerWidth"))

    def test_web_stream_stop_keeps_partial_and_ignores_late_data(self):
        self.staged_stream()
        page = self.page
        page.evaluate("() => emit({type:'delta', text:'Прочитанная часть'})")
        self.tab("Остановить")
        self.assertTrue(page.evaluate("webSignal.aborted"))
        page.get_by_text("Генерация остановлена.").wait_for()
        page.evaluate("""() => {
            emit({type:'delta',text:' не показывать'});
            emit({type:'done',ok:true,answer:'не показывать'});
        }""")
        box = page.get_by_label("Вопрос или команда")
        box.fill("другой вопрос")
        box.press("Enter")
        page.get_by_text("Свежий ответ", exact=True).wait_for()
        self.assertEqual(page.locator(".assistant .bubble-text").all_text_contents(), ["Прочитанная часть", "Свежий ответ"])

    def test_web_stream_missing_final_event_is_not_success(self):
        self.staged_stream()
        page = self.page
        page.evaluate("() => {emit({type:'delta',text:'Начало'});closeStream();}")
        page.get_by_text("Ответ прерван.").wait_for()
        self.assertEqual(page.locator(".assistant .bubble-text").all_text_contents(), ["Начало"])
        self.assertEqual(page.locator(".generating").count(), 0)
        self.tab("Повторить")
        page.get_by_text("Свежий ответ", exact=True).wait_for()
        self.assertEqual(self.requests, ["первый вопрос"])

    def test_flash_selection_reload_and_save_failure(self):
        page = self.page
        pref = {"chat_reasoning": "none"}
        sent = []
        self.tab("Чат")
        self.assertEqual(page.locator(".chat-effort").count(), 0)
        page.route("**/assistant/data", lambda route: route.fulfill(json={
            "history": [], "items": [], "jobs": [], "settings": pref}))

        def save(route):
            pref.update(route.request.post_data_json)
            route.fulfill(json={"ok": True})

        def answer(route):
            req = route.request.post_data_json
            sent.append(req["reasoning_effort"])
            route.fulfill(json={"source": "DeepSeek Flash", "reasoning_effort": sent[-1], "answer": "Текст ответа."})

        page.route("**/assistant/settings", save)
        page.route("**/assistant/ask", answer)
        page.reload()
        self.tab("Чат")
        selector = page.get_by_role("combobox", name="Уровень рассуждений DeepSeek Flash")
        self.assertEqual(selector.input_value(), "none")
        self.assertEqual(selector.locator("option").all_text_contents(), ["Выключены", "Низкий", "Высокий", "Максимальный"])
        for idx, level in enumerate(("low", "none", "high", "max")):
            selector.select_option(level)
            page.locator(".chat-effort select:enabled").wait_for()
            self.assertEqual(pref["chat_reasoning"], level)
            box = page.get_by_label("Вопрос или команда")
            box.fill("Вопрос")
            box.press("Enter")
            page.locator(".bubble.assistant .bubble-text").nth(idx).wait_for()
            self.assertEqual(sent[-1], level)
        page.get_by_text("DeepSeek Flash · максимальный уровень").wait_for()
        self.tab("Дом")
        self.tab("Чат")
        self.assertEqual(selector.input_value(), "max")
        page.reload()
        self.tab("Чат")
        self.assertEqual(selector.input_value(), "max")
        for width in (320, 360, 390, 768, 1280):
            page.set_viewport_size({"width": width, "height": 820})
            self.assertTrue(page.evaluate("document.documentElement.scrollWidth <= innerWidth"), width)
            self.assertTrue(selector.evaluate("el => el.getBoundingClientRect().right <= innerWidth"), width)
        page.route("**/assistant/settings", lambda route: route.fulfill(status=503, json={}), times=1)
        selector.select_option("low")
        page.get_by_text("Уровень не сохранён", exact=False).wait_for()
        self.assertEqual(selector.input_value(), "max")
        page.route("**/assistant/ask", lambda route: route.fulfill(json={"source": "Qwen4", "answer": "Резерв."}), times=1)
        box.fill("Другой вопрос")
        box.press("Enter")
        page.get_by_text("Qwen4 · резерв").wait_for()

    def test_cancel_after_navigation_and_ignore_late_result(self):
        self.tab("Чат")
        page = self.page
        page.evaluate("""() => {
            const original = window.fetch;
            window.fetch = (url, opts) => {
                if (!url.endsWith('/ask')) return original(url, opts);
                window.fetch = original;
                window.pendingSignal = opts.signal;
                return new Promise(resolve => {
                    window.lateReply = () => resolve(new Response(JSON.stringify({answer:'Устаревший ответ'})));
                });
            };
        }""")
        box = page.get_by_label("Вопрос или команда")
        box.fill("первая команда")
        box.press("Enter")
        page.locator(".chat-log [role=status]").wait_for()
        self.tab("Дом")
        self.tab("Чат")
        box.fill("второй вопрос")
        page.locator(".chat-input button").click()
        self.assertTrue(page.evaluate("() => window.pendingSignal.aborted"))
        page.get_by_text("Команда могла выполниться", exact=False).wait_for()
        self.assertEqual(box.input_value(), "второй вопрос")
        box.press("Enter")
        page.get_by_text("Свежий ответ", exact=True).wait_for()
        page.evaluate("async () => {window.lateReply(); await new Promise(requestAnimationFrame)}")
        self.assertEqual(page.get_by_text("Устаревший ответ").count(), 0)
        self.assertEqual(self.requests, ["второй вопрос"])
        self.assertEqual(page.locator(".chat-log [role=status]").count(), 0)
