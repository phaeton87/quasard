use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "__main__._serve" => task(io.clone(), handle_serve(s, io)),
        "__main__.main" => finish(handle_main(s)),
        _ => Err(unknown(name)),
    }
}

async fn handle_serve(s: Scope, io: Events) -> Body {
    s.set("app", s.get("create_app")?.call(vec![s.get("cfg")?])?)?;

    s.set("servers", list(vec![])?)?;

    s.set("s", s.get("cfg")?.attr("server")?)?;

    {
        let [part0, part1] = tuple(vec![
            s.get("cfg")?
                .m("resolve", vec![s.get("s")?.attr("certfile")?])?,
            s.get("cfg")?
                .m("resolve", vec![s.get("s")?.attr("keyfile")?])?,
        ])?
        .unpack()?;
        s.set("cert", part0)?;
        s.set("key", part1)?;
    }
    s.set(
        "transport",
        s.get("os")?.m(
            "getenv",
            vec![v("KOLONKA_HTTP"), {
                if op("eq", vec![s.get("ENGINE")?, v("rust")])?.truth()? {
                    v("granian")
                } else {
                    v("uvicorn")
                }
            }],
        )?,
    )?;

    if op("eq", vec![s.get("transport")?, v("granian")])?.truth()? {
        s.set("serve", s.import("transport", 1, "serve")?)?;
        return Ok(Flow::Return(
            io.wait(s.get("serve")?.call(vec![
                s.get("app")?,
                s.get("s")?,
                s.get("cert")?,
                s.get("key")?,
            ])?)
            .await?,
        ));
    }
    if op("ne", vec![s.get("transport")?, v("uvicorn")])?.truth()? {
        return Err(error(
            s.get("SystemExit")?
                .call(vec![v("KOLONKA_HTTP must be granian or uvicorn")])?,
        ));
    }
    s.set(
        "common",
        s.get("dict")?.kw(
            vec![],
            vec![
                ("app", s.get("app")?),
                ("host", s.get("s")?.attr("host")?),
                (
                    "log_level",
                    s.get("s")?.attr("log_level")?.m("lower", vec![])?,
                ),
                ("ws_ping_interval", none()),
                (
                    "ws_max_size",
                    op(
                        "mul",
                        vec![op("mul", vec![v(16i64), v(1024i64)])?, v(1024i64)],
                    )?,
                ),
                ("proxy_headers", v(false)),
                ("timeout_graceful_shutdown", v(10i64)),
            ],
        )?,
    )?;

    if s.get("s")?.attr("https_port")?.truth()? {
        if (s.get("cert")?.m("exists", vec![])?.truth()?
            && s.get("key")?.m("exists", vec![])?.truth()?)
        {
            let _ = s.get("servers")?.m(
                "append",
                vec![s.get("uvicorn")?.m(
                    "Server",
                    vec![s.get("uvicorn")?.attr("Config")?.kw(
                        vec![],
                        vec![
                            ("port", s.get("s")?.attr("https_port")?),
                            ("ssl_certfile", s.get("str")?.call(vec![s.get("cert")?])?),
                            ("ssl_keyfile", s.get("str")?.call(vec![s.get("key")?])?),
                            ("", s.get("common")?),
                        ],
                    )?],
                )?],
            )?;
        } else {
            let _ = s.get("logging")?.m(
                "warning",
                vec![
                    v("HTTPS отключён: нет %s / %s (см. tools/gen_certs.py)"),
                    s.get("cert")?,
                    s.get("key")?,
                ],
            )?;
        }
    }
    if s.get("s")?.attr("http_port")?.truth()? {
        let _ = s.get("servers")?.m(
            "append",
            vec![s.get("uvicorn")?.m(
                "Server",
                vec![s.get("uvicorn")?.attr("Config")?.kw(
                    vec![],
                    vec![
                        ("port", s.get("s")?.attr("http_port")?),
                        ("", s.get("common")?),
                    ],
                )?],
            )?],
        )?;
    }
    if !(s.get("servers")?.truth()?) {
        return Err(error(
            s.get("SystemExit")?
                .call(vec![v("Не настроен ни один порт")])?,
        ));
    }
    let _ = io
        .wait(s.get("asyncio")?.m("gather", {
            let mut args = Vec::new();
            for item in {
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("servers")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("srv", item?)?;
                        io.emit(s.get("srv")?.m("serve", vec![])?).await?;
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
    Ok(Flow::Next)
}

fn handle_main(s: Scope) -> Body {
    s.set(
        "ap",
        s.get("argparse")?.attr("ArgumentParser")?.kw(
            vec![],
            vec![(
                "description",
                v("Локальный бэкенд голосового ассистента (GigaAM + LLM + TTS)"),
            )],
        )?,
    )?;

    let _ = s
        .get("ap")?
        .attr("add_argument")?
        .kw(vec![v("--config")], vec![("default", none())])?;
    s.set("args", s.get("ap")?.m("parse_args", vec![])?)?;

    s.set(
        "cfg",
        s.get("load_config")?
            .call(vec![s.get("args")?.attr("config")?])?,
    )?;

    s.set(
        "fmt",
        v("%(asctime)s %(levelname)-5s %(name)s: %(message)s"),
    )?;

    let _ = s.get("logging")?.attr("basicConfig")?.kw(
        vec![],
        vec![
            ("level", s.get("cfg")?.attr("server")?.attr("log_level")?),
            ("format", s.get("fmt")?),
        ],
    )?;
    // Журнал и так шумит служебными строками: каждый HTTP-заход httpx в нём не нужен.
    let _ = s
        .get("logging")?
        .m("getLogger", vec![v("httpx")])?
        .m("setLevel", vec![s.get("logging")?.attr("WARNING")?])?;
    // дублируем лог в файл: удобно смотреть удалённо и после закрытия окна
    let _ = s
        .get("cfg")?
        .attr("data_path")?
        .attr("mkdir")?
        .kw(vec![], vec![("parents", v(true)), ("exist_ok", v(true))])?;
    s.set(
        "fh",
        s.get("logging")?
            .attr("handlers")?
            .attr("RotatingFileHandler")?
            .kw(
                vec![op(
                    "truediv",
                    vec![s.get("cfg")?.attr("data_path")?, v("server.log")],
                )?],
                vec![
                    ("maxBytes", v(5000000i64)),
                    ("backupCount", v(3i64)),
                    ("encoding", v("utf-8")),
                ],
            )?,
    )?;

    let _ = s.get("fh")?.m(
        "setFormatter",
        vec![s.get("logging")?.m("Formatter", vec![s.get("fmt")?])?],
    )?;
    let _ = s
        .get("logging")?
        .m("getLogger", vec![])?
        .m("addHandler", vec![s.get("fh")?])?;
    for item in tuple(vec![v("uvicorn"), v("uvicorn.error")])?.items()? {
        s.set("name", item?)?;
        let _ = s
            .get("logging")?
            .m("getLogger", vec![s.get("name")?])?
            .m("addHandler", vec![s.get("fh")?])?;
    }
    let _ = s
        .get("asyncio")?
        .m("run", vec![s.get("_serve")?.call(vec![s.get("cfg")?])?])?;
    Ok(Flow::Next)
}
