use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "app.create_app_loopback_only" => task(io.clone(), handle_create_app_loopback_only(s, io)),
        "app._QuietSubscribe_filter" => finish(handle_quietsubscribe_filter(s)),
        "app.create_app__warmup_callback" => finish(handle_create_app_warmup_callback(s)),
        "app.create_app__warmup" => task(io.clone(), handle_create_app_warmup(s, io)),
        "app.create_app__shutdown" => task(io.clone(), handle_create_app_shutdown(s, io)),
        "app.create_app_uni_ws" => task(io.clone(), handle_create_app_uni_ws(s, io)),
        "app.create_app_status" => task(io.clone(), handle_create_app_status(s, io)),
        "app.create_app_say" => task(io.clone(), handle_create_app_say(s, io)),
        "app.create_app_directive" => task(io.clone(), handle_create_app_directive(s, io)),
        "app.create_app_start_listening" => {
            task(io.clone(), handle_create_app_start_listening(s, io))
        }
        "app.create_app_cancel_listening" => {
            task(io.clone(), handle_create_app_cancel_listening(s, io))
        }
        "app.create_app_music_now" => task(io.clone(), handle_create_app_music_now(s, io)),
        "app.create_app" => finish(handle_create_app(s)),
        _ => Err(unknown(name)),
    }
}

async fn handle_create_app_loopback_only(s: Scope, io: Events) -> Body {
    // Служебные эндпоинты (wake, отладка) доступны только с локальной машины.
    if s.get("request")?
        .attr("url")?
        .attr("path")?
        .m("startswith", vec![s.get("_INTERNAL")?])?
        .truth()?
    {
        s.set("host", {
            if s.get("request")?.attr("client")?.truth()? {
                s.get("request")?.attr("client")?.attr("host")?
            } else {
                v("")
            }
        })?;

        s.set(
            "proxied",
            s.get("bool")?.call(vec![{
                let value = s
                    .get("request")?
                    .attr("headers")?
                    .m("get", vec![v("x-real-ip")])?;
                if value.truth()? {
                    value
                } else {
                    s.get("request")?
                        .attr("headers")?
                        .m("get", vec![v("x-forwarded-for")])?
                }
            }])?,
        )?;

        if (s.get("proxied")?.truth()?
            || !tuple(vec![v("127.0.0.1"), v("::1"), v("testclient")])?.has(s.get("host")?)?)
        {
            return Ok(Flow::Return(s.get("JSONResponse")?.kw(
                vec![dict(vec![
                    (v("status"), v("error")),
                    (v("error"), v("эндпоинт только локальный")),
                ])?],
                vec![("status_code", v(403i64))],
            )?));
        }
    }
    return Ok(Flow::Return(
        io.wait(s.get("call_next")?.call(vec![s.get("request")?])?)
            .await?,
    ));
    Ok(Flow::Next)
}

fn handle_quietsubscribe_filter(s: Scope) -> Body {
    s.set("message", s.get("record")?.m("getMessage", vec![])?)?;

    return Ok(Flow::Return({
        let value = v(!s.get("message")?.has(v("/v2/subscribe/websocket"))?);
        if !value.truth()? {
            value
        } else {
            v(!(s
                .get("message")?
                .m("startswith", vec![v("connection rejected (403")])?
                .truth()?))
        }
    }));
    Ok(Flow::Next)
}

fn handle_create_app_warmup_callback(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = s.get("f")?.m("exception", vec![])?;
        if !value.truth()? {
            value
        } else {
            s.get("log")?.attr("error")?.kw(
                vec![
                    v("Не удалось загрузить %s: %r"),
                    s.get("n")?,
                    s.get("f")?.m("exception", vec![])?,
                ],
                vec![("exc_info", s.get("f")?.m("exception", vec![])?)],
            )?
        }
    }));
    Ok(Flow::Next)
}

async fn handle_create_app_warmup(s: Scope, io: Events) -> Body {
    // модели ASR и TTS грузятся в фоне, чтобы HTTP поднялся сразу.
    // startup срабатывает на каждый uvicorn-сервер (80 и 443) — грузим один раз
    if s.get("getattr")?
        .call(vec![s.get("app")?.attr("state")?, v("warmed"), v(false)])?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    {
        let value = v(true);
        s.get("app")?.attr("state")?.field("warmed", value)?;
    }
    let _ = s.get("svc")?.attr("assistant")?.m("start", vec![])?;
    s.set("loop", s.get("asyncio")?.m("get_running_loop", vec![])?)?;

    for item in tuple(vec![
        tuple(vec![
            v("ASR"),
            s.get("svc")?.attr("recognizer")?.attr("load")?,
        ])?,
        tuple(vec![v("TTS"), s.get("svc")?.attr("tts")?.attr("load")?])?,
    ])?
    .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("name", part0)?;
            s.set("fn", part1)?;
        }
        s.set(
            "fut",
            s.get("loop")?
                .m("run_in_executor", vec![none(), s.get("fn")?])?,
        )?;

        let _ = s.get("fut")?.m(
            "add_done_callback",
            vec![
                s.get("_make_create_app__warmup_callback")?
                    .call(vec![s.captures()?, s.get("name")?])?,
            ],
        )?;
    }
    Ok(Flow::Next)
}

async fn handle_create_app_shutdown(s: Scope, io: Events) -> Body {
    let _ = io
        .wait(s.get("svc")?.m("close_connections", vec![])?)
        .await?;
    let _ = io
        .wait(s.get("svc")?.attr("assistant")?.m("close", vec![])?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_create_app_uni_ws(s: Scope, io: Events) -> Body {
    let _ = io.wait(s.get("ws")?.m("accept", vec![])?).await?;
    if s.get("getattr")?
        .call(vec![s.get("app")?.attr("state")?, v("closing"), v(false)])?
        .truth()?
    {
        let _ = io
            .wait(
                s.get("ws")?
                    .attr("close")?
                    .kw(vec![], vec![("code", v(1012i64))])?,
            )
            .await?;
        return Ok(Flow::Return(none()));
    }
    let _ = io
        .wait(
            s.get("UniproxySession")?
                .call(vec![s.get("ws")?, s.get("svc")?])?
                .m("run", vec![])?,
        )
        .await?;
    Ok(Flow::Next)
}

async fn handle_create_app_status(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(dict(vec![
        (v("devices"), {
            let source = s.get("store")?.m("known_devices", vec![])?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("d", item?)?;
                out.m(
                    "append",
                    vec![{
                        let source = tuple(vec![v("id"), v("name"), v("platform")])?;
                        let s = s.child()?;
                        let out = dict(vec![])?;
                        for item in source.items()? {
                            s.set("k", item?)?;
                            if !(s.get("d")?.has(s.get("k")?)?) {
                                continue;
                            }
                            out.put(s.get("k")?, s.get("d")?.at(s.get("k")?)?)?;
                        }
                        out
                    }],
                )?;
            }
            out
        }),
        (v("connections"), {
            let source = s.get("svc")?.attr("connections")?.m("items", vec![])?;
            let s = s.child()?;
            let out = dict(vec![])?;
            for item in source.items()? {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("k", part0)?;
                    s.set("v", part1)?;
                }
                out.put(s.get("k")?, s.get("len")?.call(vec![s.get("v")?])?)?;
            }
            out
        }),
    ])?));
    Ok(Flow::Next)
}

// Поставить объявление в очередь с подтверждением воспроизведения от станции.
async fn handle_create_app_say(s: Scope, io: Events) -> Body {
    s.set("conns", {
        let value = s
            .get("svc")?
            .attr("connections")?
            .m("get", vec![s.get("device_id")?])?;
        if value.truth()? {
            value
        } else {
            s.get("set")?.call(vec![])?
        }
    })?;

    if !(s.get("conns")?.truth()?) {
        return Ok(Flow::Return(dict(vec![
            (v("status"), v("error")),
            (v("error"), v("станция не подключена")),
        ])?));
    }
    s.set(
        "text",
        s.get("str")?
            .call(vec![s.get("body")?.m("get", vec![v("text"), v("")])?])?
            .m("strip", vec![])?,
    )?;

    if !({
        let left = v(1i64);
        let right = s.get("len")?.call(vec![s.get("text")?])?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(2000i64);
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                v(true)
            } else {
                v(false)
            }
        } else {
            v(false)
        }
    }
    .truth()?)
    {
        return Ok(Flow::Return(dict(vec![
            (v("status"), v("error")),
            (
                v("error"),
                v("текст должен содержать от 1 до 2000 символов"),
            ),
        ])?));
    }
    s.set(
        "token",
        s.get("svc")?
            .attr("assistant")?
            .attr("store")?
            .m("enqueue", vec![s.get("device_id")?, s.get("text")?])?,
    )?;

    return Ok(Flow::Return(dict(vec![
        (v("status"), v("queued")),
        (v("delivery_id"), s.get("token")?),
    ])?));
    Ok(Flow::Next)
}

// Отправить станции произвольную client_action-директиву (отладка плеера).
async fn handle_create_app_directive(s: Scope, io: Events) -> Body {
    s.set("conns", {
        let value = s
            .get("svc")?
            .attr("connections")?
            .m("get", vec![s.get("device_id")?])?;
        if value.truth()? {
            value
        } else {
            s.get("set")?.call(vec![])?
        }
    })?;

    if !(s.get("conns")?.truth()?) {
        return Ok(Flow::Return(dict(vec![
            (v("status"), v("error")),
            (v("error"), v("станция не подключена")),
        ])?));
    }
    s.set(
        "sess",
        s.get("next")?
            .call(vec![s.get("iter")?.call(vec![s.get("conns")?])?])?,
    )?;

    s.set("name", s.get("body")?.m("get", vec![v("name"), v("")])?)?;

    s.set("payload", {
        let value = s.get("body")?.m("get", vec![v("payload")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set("sub", s.get("body")?.m("get", vec![v("sub_name")])?)?;

    s.set(
        "d",
        dict(vec![
            (v("name"), s.get("name")?),
            (v("type"), v("client_action")),
            (v("payload"), s.get("payload")?),
            (v("is_led_silent"), v(true)),
        ])?,
    )?;

    if s.get("sub")?.truth()? {
        {
            let value = s.get("sub")?;
            s.get("d")?.put(v("sub_name"), value)?;
        }
    }
    let _ = io
        .wait(
            s.get("sess")?
                .m("speak_directives", vec![list(vec![s.get("d")?])?])?,
        )
        .await?;
    return Ok(Flow::Return(dict(vec![
        (v("status"), v("ok")),
        (v("sent"), s.get("d")?),
    ])?));
    Ok(Flow::Next)
}

// Открыть диалог на станции без «Алисы» (для своего wake-word).
async fn handle_create_app_start_listening(s: Scope, io: Events) -> Body {
    s.set("cli_send", s.import("station_cli", 1, "send")?)?;
    s.set("conns", {
        let value = s
            .get("svc")?
            .attr("connections")?
            .m("get", vec![s.get("device_id")?])?;
        if value.truth()? {
            value
        } else {
            s.get("set")?.call(vec![])?
        }
    })?;

    if !(s.get("conns")?.truth()?) {
        return Ok(Flow::Return(dict(vec![
            (v("status"), v("error")),
            (v("error"), v("станция не подключена")),
        ])?));
    }
    s.set("previous", {
        let source = s.get("conns")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("sess", item?)?;
            for item in s
                .get("sess")?
                .attr("_voice")?
                .m("values", vec![])?
                .items()?
            {
                s.set("req", item?)?;
                out.m("add", vec![s.get("req")?.attr("ref")?])?;
            }
        }
        out
    })?;

    if !(io
        .wait(s.get("cli_send")?.call(vec![v("listen")])?)
        .await?
        .truth()?)
    {
        return Ok(Flow::Return(dict(vec![
            (v("status"), v("error")),
            (v("error"), v("команда CLI не выполнена")),
        ])?));
    }
    // Код 0 у CLI не подтверждает открытый микрофон: ждём новый запрос
    // и декодированные аудиокадры именно от этой станции.
    s.set("loop", s.get("asyncio")?.m("get_running_loop", vec![])?)?;

    s.set(
        "deadline",
        op("add", vec![s.get("loop")?.m("time", vec![])?, v(3i64)])?,
    )?;

    while op(
        "lt",
        vec![s.get("loop")?.m("time", vec![])?, s.get("deadline")?],
    )?
    .truth()?
    {
        for item in {
            let value = s
                .get("svc")?
                .attr("connections")?
                .m("get", vec![s.get("device_id")?])?;
            if value.truth()? {
                value
            } else {
                tuple(vec![])?
            }
        }
        .items()?
        {
            s.set("sess", item?)?;
            for item in s
                .get("sess")?
                .attr("_voice")?
                .m("values", vec![])?
                .items()?
            {
                s.set("req", item?)?;
                if (!s.get("previous")?.has(s.get("req")?.attr("ref")?)?
                    && !(s.get("req")?.attr("finalized")?.truth()?)
                    && s.get("req")?
                        .attr("decoder")?
                        .attr("pcm")?
                        .attr("size")?
                        .truth()?)
                {
                    let _ = s.get("sess")?.m("mark_wake", vec![s.get("req")?])?;
                    return Ok(Flow::Return(dict(vec![
                        (v("status"), v("ok")),
                        (v("request_id"), s.get("req")?.attr("request_id")?),
                    ])?));
                }
            }
        }
        let _ = io
            .wait(s.get("asyncio")?.m("sleep", vec![v(0.05f64)])?)
            .await?;
    }
    return Ok(Flow::Return(dict(vec![
        (v("status"), v("error")),
        (v("error"), v("станция не начала передачу аудио")),
    ])?));
    Ok(Flow::Next)
}

// Остановить ответ и закрыть микрофон до следующей активации.
async fn handle_create_app_cancel_listening(s: Scope, io: Events) -> Body {
    s.set("cli_send", s.import("station_cli", 1, "send")?)?;
    let _ = s
        .get("svc")?
        .attr("assistant")?
        .m("stop", vec![s.get("device_id")?])?;
    s.set(
        "conns",
        s.get("tuple")?.call(vec![{
            let value = s
                .get("svc")?
                .attr("connections")?
                .m("get", vec![s.get("device_id")?])?;
            if value.truth()? {
                value
            } else {
                tuple(vec![])?
            }
        }])?,
    )?;

    if !(s.get("conns")?.truth()?) {
        return Ok(Flow::Return(dict(vec![
            (v("status"), v("error")),
            (v("error"), v("станция не подключена")),
        ])?));
    }
    let _ = io
        .wait(s.get("asyncio")?.m("gather", {
            let mut args = Vec::new();
            for item in {
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("conns")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("sess", item?)?;
                        io.emit(s.get("sess")?.m("cancel_dialog", vec![])?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }
            .items()?
            {
                args.push(item?);
            }
            args
        })?)
        .await?;
    if !(io
        .wait(s.get("cli_send")?.call(vec![v("cancel")])?)
        .await?
        .truth()?)
    {
        return Ok(Flow::Return(dict(vec![
            (v("status"), v("error")),
            (v("error"), v("команда отмены CLI не выполнена")),
        ])?));
    }
    Ok(Flow::Return(dict(vec![(v("status"), v("ok"))])?))
}

// Запустить музыку на станции без голоса (отладка).
async fn handle_create_app_music_now(s: Scope, io: Events) -> Body {
    s.set("conns", {
        let value = s
            .get("svc")?
            .attr("connections")?
            .m("get", vec![s.get("device_id")?])?;
        if value.truth()? {
            value
        } else {
            s.get("set")?.call(vec![])?
        }
    })?;

    if !(s.get("conns")?.truth()?) {
        return Ok(Flow::Return(dict(vec![
            (v("status"), v("error")),
            (v("error"), v("станция не подключена")),
        ])?));
    }
    match (match async {
        s.set(
            "sess",
            s.get("next")?
                .call(vec![s.get("iter")?.call(vec![s.get("conns")?])?])?,
        )?;

        s.set("action", s.get("body")?.m("get", vec![v("action")])?)?;

        if op("eq", vec![s.get("action")?, v("status")])?.truth()? {
            return Ok(Flow::Return(dict(vec![
                (v("status"), v("ok")),
                (v("player"), {
                    let value = s
                        .get("svc")?
                        .attr("music")?
                        .attr("player_states")?
                        .m("get", vec![s.get("device_id")?])?;
                    if value.truth()? { value } else { dict(vec![])? }
                }),
            ])?));
        }
        if tuple(vec![v("pause"), v("resume")])?.has(s.get("action")?)? {
            s.set("method", {
                if op("eq", vec![s.get("action")?, v("pause")])?.truth()? {
                    s.get("svc")?.attr("music")?.attr("pause_directives")?
                } else {
                    s.get("svc")?.attr("music")?.attr("resume_directives")?
                }
            })?;

            s.set(
                "directives",
                io.wait(s.get("method")?.call(vec![
                        s.get("device_id")?,
                        s.get("str")?
                            .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?,
                    ])?)
                .await?,
            )?;

            if s.get("directives")?.truth()? {
                let _ = io
                    .wait(
                        s.get("sess")?
                            .m("speak_directives", vec![s.get("directives")?])?,
                    )
                    .await?;
            }
            return Ok(Flow::Return(dict(vec![
                (v("status"), v("ok")),
                (v("action"), s.get("action")?),
            ])?));
        }
        if !s.get("action")?.is(none()) {
            return Ok(Flow::Return(dict(vec![
                (v("status"), v("error")),
                (v("error"), v("неизвестное действие")),
            ])?));
        }
        s.set("q", s.get("body")?.m("get", vec![v("q"), v("")])?)?;

        s.set(
            "session",
            io.wait({
                if tuple(vec![v(""), v("волна")])?.has(s.get("q")?)? {
                    s.get("svc")?
                        .attr("music")?
                        .m("start_wave", vec![s.get("device_id")?])?
                } else {
                    s.get("svc")?
                        .attr("music")?
                        .m("start_search", vec![s.get("device_id")?, s.get("q")?])?
                }
            })
            .await?,
        )?;

        if s.get("session")?.is(none()) {
            return Ok(Flow::Return(dict(vec![
                (v("status"), v("error")),
                (v("error"), v("ничего не нашлось")),
            ])?));
        }
        s.set(
            "track",
            io.wait(
                s.get("svc")?
                    .attr("music")?
                    .m("step", vec![s.get("device_id")?, v(1i64)])?,
            )
            .await?,
        )?;

        if s.get("track")?.is(none()) {
            return Ok(Flow::Return(dict(vec![
                (v("status"), v("error")),
                (v("error"), v("пустая очередь")),
            ])?));
        }
        s.set(
            "rid",
            s.get("str")?
                .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?,
        )?;

        s.set(
            "directives",
            io.wait(s.get("svc")?.attr("music")?.m(
                "play_directives",
                vec![s.get("device_id")?, s.get("rid")?, s.get("track")?],
            )?)
            .await?,
        )?;

        let _ = io
            .wait(
                s.get("sess")?
                    .m("speak_directives", vec![s.get("directives")?])?,
            )
            .await?;
        return Ok(Flow::Return(dict(vec![
            (v("status"), v("ok")),
            (
                v("track"),
                combine(vec![
                    format_field(s.get("track")?.attr("artists")?, "", v(""))?,
                    v(" — "),
                    format_field(s.get("track")?.attr("title")?, "", v(""))?,
                ])?,
            ),
            (
                v("queue"),
                s.get("len")?.call(vec![s.get("session")?.attr("queue")?])?,
            ),
        ])?));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                return Ok(Flow::Return(dict(vec![
                    (v("status"), v("error")),
                    (
                        v("error"),
                        op(
                            "add",
                            vec![
                                v("ошибка музыки: "),
                                s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                            ],
                        )?,
                    ),
                ])?));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_create_app(s: Scope) -> Body {
    s.set("store", s.get("Store")?.call(vec![s.get("cfg")?])?)?;

    s.set("svc", s.get("Services")?.call(vec![s.get("cfg")?])?)?;

    s.set(
        "app",
        s.get("FastAPI")?.kw(
            vec![],
            vec![
                ("title", v("Alice backend emulator")),
                ("docs_url", v("/_docs")),
                ("redoc_url", none()),
                ("openapi_url", v("/_openapi.json")),
            ],
        )?,
    )?;

    {
        let value = s.get("svc")?;
        s.get("app")?.attr("state")?.field("svc", value)?;
    }
    {
        let value = s.get("store")?;
        s.get("app")?.attr("state")?.field("store", value)?;
    }
    s.set(
        "_INTERNAL",
        tuple(vec![
            v("/_status"),
            v("/_say"),
            v("/_directive"),
            v("/_listen"),
            v("/_cancel"),
            v("/_music"),
        ])?,
    )?;

    s.set(
        "loopback_only",
        s.get("app")?.m("middleware", vec![v("http")])?.call(vec![
            s.get("_make_create_app_loopback_only")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;

    for item in tuple(vec![
        v("uvicorn.access"),
        v("uvicorn.error"),
        v("websockets.server"),
    ])?
    .items()?
    {
        s.set("logger_name", item?)?;
        s.set(
            "logger",
            s.get("logging")?
                .m("getLogger", vec![s.get("logger_name")?])?,
        )?;

        if !(s
            .get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("logger")?.attr("filters")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("f", item?)?;
                        io.emit(
                            s.get("isinstance")?
                                .call(vec![s.get("f")?, s.get("_QuietSubscribe")?])?,
                        )
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
        {
            let _ = s
                .get("logger")?
                .m("addFilter", vec![s.get("_QuietSubscribe")?.call(vec![])?])?;
        }
    }
    s.set(
        "_warmup",
        s.get("app")?.m("on_event", vec![v("startup")])?.call(vec![
            s.get("_make_create_app__warmup")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "_shutdown",
        s.get("app")?
            .m("on_event", vec![v("shutdown")])?
            .call(vec![
                s.get("_make_create_app__shutdown")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "uni_ws",
        s.get("app")?
            .m("websocket", vec![v("/uni.ws")])?
            .call(vec![
                s.get("_make_create_app_uni_ws")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "status",
        s.get("app")?.m("get", vec![v("/_status")])?.call(vec![
            s.get("_make_create_app_status")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "say",
        s.get("app")?
            .m("post", vec![v("/_say/{device_id}")])?
            .call(vec![
                s.get("_make_create_app_say")?.call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "directive",
        s.get("app")?
            .m("post", vec![v("/_directive/{device_id}")])?
            .call(vec![
                s.get("_make_create_app_directive")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "start_listening",
        s.get("app")?
            .m("post", vec![v("/_listen/{device_id}")])?
            .call(vec![
                s.get("_make_create_app_start_listening")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "cancel_listening",
        s.get("app")?
            .m("post", vec![v("/_cancel/{device_id}")])?
            .call(vec![
                s.get("_make_create_app_cancel_listening")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "music_now",
        s.get("app")?
            .m("post", vec![v("/_music/{device_id}")])?
            .call(vec![
                s.get("_make_create_app_music_now")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "assistant_router",
        s.import("assistant_panel", 1, "router")?,
    )?;
    let _ = s.get("app")?.m(
        "include_router",
        vec![
            s.get("assistant_router")?
                .call(vec![s.get("svc")?.attr("assistant")?])?,
        ],
    )?;
    let _ = s.get("app")?.m(
        "include_router",
        vec![
            s.get("build_router")?
                .call(vec![s.get("cfg")?, s.get("store")?])?,
        ],
    )?;
    let _ = s.get("app")?.attr("add_api_route")?.kw(
        vec![v("/{path:path}"), s.get("fallback")?],
        vec![(
            "methods",
            list(vec![v("GET"), v("POST"), v("PUT"), v("DELETE"), v("PATCH")])?,
        )],
    )?;
    return Ok(Flow::Return(
        s.get("HostPrefixMiddleware")?.call(vec![s.get("app")?])?,
    ));
    Ok(Flow::Next)
}
