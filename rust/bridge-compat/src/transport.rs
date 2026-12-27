use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "transport.serve" => task(io.clone(), handle_serve(s, io)),
        _ => Err(unknown(name)),
    }
}

async fn handle_serve(s: Scope, io: Events) -> Body {
    s.set("HTTPModes", s.import("granian.constants", 0, "HTTPModes")?)?;
    s.set(
        "Interfaces",
        s.import("granian.constants", 0, "Interfaces")?,
    )?;
    s.set(
        "SSLProtocols",
        s.import("granian.constants", 0, "SSLProtocols")?,
    )?;
    s.set("Server", s.import("granian.server.embed", 0, "Server")?)?;
    // Keep the station's TLS 1.2 support and concurrent WS/streaming requests.
    // The embedded workers share the caller's asyncio loop. Neither worker owns
    // lifespan, otherwise there would be two independent shutdown sequences.
    s.set(
        "options",
        s.get("dict")?.kw(
            vec![],
            vec![
                ("target", s.get("app")?),
                ("address", s.get("settings")?.attr("host")?),
                ("interface", s.get("Interfaces")?.attr("ASGINL")?),
                ("http", s.get("HTTPModes")?.attr("http1")?),
                ("log_enabled", v(false)),
            ],
        )?,
    )?;

    s.set("servers", list(vec![])?)?;

    if s.get("settings")?.attr("https_port")?.truth()? {
        if (s.get("cert")?.m("is_file", vec![])?.truth()?
            && s.get("key")?.m("is_file", vec![])?.truth()?)
        {
            let _ = s.get("servers")?.m(
                "append",
                vec![s.get("Server")?.kw(
                    vec![],
                    vec![
                        ("port", s.get("settings")?.attr("https_port")?),
                        ("ssl_cert", s.get("cert")?),
                        ("ssl_key", s.get("key")?),
                        ("ssl_protocol_min", s.get("SSLProtocols")?.attr("tls12")?),
                        ("", s.get("options")?),
                    ],
                )?],
            )?;
        } else {
            let _ = s.get("logging")?.m(
                "warning",
                vec![
                    v("HTTPS отключён, проверьте %s и %s"),
                    s.get("cert")?,
                    s.get("key")?,
                ],
            )?;
        }
    }
    if s.get("settings")?.attr("http_port")?.truth()? {
        let _ = s.get("servers")?.m(
            "append",
            vec![s.get("Server")?.kw(
                vec![],
                vec![
                    ("port", s.get("settings")?.attr("http_port")?),
                    ("", s.get("options")?),
                ],
            )?],
        )?;
    }
    if !(s.get("servers")?.truth()?) {
        return Err(error(
            s.get("SystemExit")?
                .call(vec![v("Не настроен ни один порт")])?,
        ));
    }
    s.set("loop", s.get("asyncio")?.m("get_running_loop", vec![])?)?;

    s.set("signals", {
        if s.get("stop")?.is(none()) {
            tuple(vec![
                s.get("signal")?.attr("SIGTERM")?,
                s.get("signal")?.attr("SIGINT")?,
            ])?
        } else {
            tuple(vec![])?
        }
    })?;

    s.set("stop", {
        let value = s.get("stop")?;
        if value.truth()? {
            value
        } else {
            s.get("asyncio")?.m("Event", vec![])?
        }
    })?;

    for item in s.get("signals")?.items()? {
        s.set("sig", item?)?;
        let _ = s.get("loop")?.m(
            "add_signal_handler",
            vec![s.get("sig")?, s.get("stop")?.attr("set")?],
        )?;
    }
    match ({
        let pending: Body = async {
            s.set("api", s.get("app")?.attr("app")?)?;

            {
                let manager = s
                    .get("api")?
                    .attr("router")?
                    .m("lifespan_context", vec![s.get("api")?])?;
                let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
                let pending: Body = async {
                    s.set("workers", {
                        let source = s.get("servers")?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("server", item?)?;
                            out.m(
                                "append",
                                vec![s.get("asyncio")?.m(
                                    "create_task",
                                    vec![s.get("server")?.m("serve", vec![])?],
                                )?],
                            )?;
                        }
                        out
                    })?;

                    s.set(
                        "shutdown",
                        s.get("asyncio")?
                            .m("create_task", vec![s.get("stop")?.m("wait", vec![])?])?,
                    )?;

                    match ({
                        let pending: Body = async {
                            {
                                let [part0, part1] = io
                                    .wait(s.get("asyncio")?.attr("wait")?.kw(
                                        vec![list({
                                            let mut args = Vec::new();
                                            for item in s.get("workers")?.items()? {
                                                args.push(item?);
                                            }
                                            args.push(s.get("shutdown")?);
                                            args
                                        })?],
                                        vec![(
                                            "return_when",
                                            s.get("asyncio")?.attr("FIRST_COMPLETED")?,
                                        )],
                                    )?)
                                    .await?
                                    .unpack()?;
                                s.set("done", part0)?;
                                s.set("_", part1)?;
                            }
                            for item in s.get("done")?.items()? {
                                s.set("task", item?)?;
                                if !s.get("task")?.is(s.get("shutdown")?) {
                                    let _ = s.get("task")?.m("result", vec![])?;
                                    return Err(error(
                                        s.get("RuntimeError")?
                                            .call(vec![v("HTTP listener stopped unexpectedly")])?,
                                    ));
                                }
                            }
                            Ok::<Flow, PyErr>(Flow::Next)
                        }
                        .await;
                        match async {
                            let _ = s.get("shutdown")?.m("cancel", vec![])?;
                            // Close long-lived sockets while both Rust workers can still
                            // deliver the close frame. Don't accept replacement sessions.
                            {
                                let value = v(true);
                                s.get("api")?.attr("state")?.field("closing", value)?;
                            }
                            match ({
                                let pending: Body = async {
                                    let _ = io
                                        .wait(s.get("asyncio")?.m(
                                            "wait_for",
                                            vec![
                                                    s.get("api")?
                                                        .attr("state")?
                                                        .attr("svc")?
                                                        .m("close_connections", vec![])?,
                                                    v(5i64),
                                                ],
                                        )?)
                                        .await?;
                                    Ok::<Flow, PyErr>(Flow::Next)
                                }
                                .await;
                                match async {
                                    for item in s.get("servers")?.items()? {
                                        s.set("server", item?)?;
                                        let _ = s.get("server")?.m("stop", vec![])?;
                                    }
                                    let _ = io
                                        .wait(s.get("asyncio")?.m(
                                            "wait_for",
                                            vec![
                                                s.get("asyncio")?.m("gather", {
                                                    let mut args = Vec::new();
                                                    for item in s.get("workers")?.items()? {
                                                        args.push(item?);
                                                    }
                                                    args
                                                })?,
                                                v(12i64),
                                            ],
                                        )?)
                                        .await?;
                                    Ok::<Flow, PyErr>(Flow::Next)
                                }
                                .await?
                                {
                                    Flow::Next => {}
                                    other => return Ok(other),
                                }
                                pending
                            })? {
                                Flow::Next => {}
                                other => return Ok(other),
                            }
                            Ok::<Flow, PyErr>(Flow::Next)
                        }
                        .await?
                        {
                            Flow::Next => {}
                            other => return Ok(other),
                        }
                        pending
                    })? {
                        Flow::Next => {}
                        other => return Ok(other),
                    }
                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await;
                let suppress = io
                    .wait(manager.m("__aexit__", exit_args(&pending))?)
                    .await?;
                if pending.is_ok() || !suppress.truth()? {
                    match pending? {
                        Flow::Next => {}
                        other => return Ok(other),
                    }
                }
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match (|| -> Body {
            for item in s.get("signals")?.items()? {
                s.set("sig", item?)?;
                let _ = s
                    .get("loop")?
                    .m("remove_signal_handler", vec![s.get("sig")?])?;
            }
            Ok(Flow::Next)
        })()? {
            Flow::Next => {}
            other => return Ok(other),
        }
        pending
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}
