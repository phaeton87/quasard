use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "station_cli.send_text" => task(io.clone(), handle_send_text(s, io)),
        "station_cli.send" => task(io.clone(), handle_send(s, io)),
        _ => Err(unknown(name)),
    }
}

// Создать настоящий TextInput с refMessageId; пустой ref прошивка игнорирует.
async fn handle_send_text(s: Scope, io: Events) -> Body {
    if (!(s
        .get("isinstance")?
        .call(vec![s.get("text")?, s.get("str")?])?
        .truth()?)
        || !({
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
        || s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("text")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("c", item?)?;
                        io.emit(op(
                            "lt",
                            vec![s.get("ord")?.call(vec![s.get("c")?])?, v(32i64)],
                        )?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    s.set("writer", none())?;

    match ({
        let pending: Body = match async {
            {
                let [part0, part1] = io
                    .wait(s.get("asyncio")?.m(
                        "wait_for",
                        vec![
                                s.get("asyncio")?
                                    .m("open_connection", vec![v("127.0.0.1"), v(9087i64)])?,
                                v(0.5f64),
                            ],
                    )?)
                    .await?
                    .unpack()?;
                s.set("reader", part0)?;
                s.set("writer", part1)?;
            }
            let _ = s.get("writer")?.m(
                "write",
                vec![op(
                    "add",
                    vec![
                        s.get("json")?
                            .attr("dumps")?
                            .kw(
                                vec![dict(vec![
                                    (v("command"), v("q")),
                                    (v("text"), s.get("text")?),
                                ])?],
                                vec![("ensure_ascii", v(false))],
                            )?
                            .m("encode", vec![])?,
                        bytes(&[10]),
                    ],
                )?],
            )?;
            let _ = io.wait(s.get("writer")?.m("drain", vec![])?).await?;
            return Ok(Flow::Return(op(
                "eq",
                vec![
                    s.get("json")?
                        .m(
                            "loads",
                            vec![
                                io.wait(s.get("asyncio")?.m(
                                    "wait_for",
                                    vec![s.get("reader")?.m("readline", vec![])?, v(3i64)],
                                )?)
                                .await?,
                            ],
                        )?
                        .m("get", vec![v("status")])?,
                    v("ok"),
                ],
            )?));
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure)
                if matches(
                    &failure,
                    tuple(vec![
                        s.get("OSError")?,
                        s.get("ValueError")?,
                        s.get("asyncio")?.attr("TimeoutError")?,
                    ])?,
                ) =>
            {
                (|| -> Body { Ok(Flow::Return(v(false))) })()
            }
            value => value,
        };
        match async {
            if !s.get("writer")?.is(none()) {
                let _ = s.get("writer")?.m("close", vec![])?;
                let _ = io.wait(s.get("writer")?.m("wait_closed", vec![])?).await?;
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
    Ok(Flow::Next)
}

async fn handle_send(s: Scope, io: Events) -> Body {
    s.set("key", s.get("_CMD")?.m("get", vec![s.get("name")?])?)?;

    if !(s.get("key")?.truth()?) {
        return Ok(Flow::Return(v(false)));
    }
    s.set("writer", none())?;

    match ({
        let pending: Body = match async {
            {
                let [part0, part1] = io
                    .wait(s.get("asyncio")?.m(
                        "wait_for",
                        vec![
                                s.get("asyncio")?
                                    .m("open_connection", vec![v("127.0.0.1"), v(9087i64)])?,
                                v(0.3f64),
                            ],
                    )?)
                    .await?
                    .unpack()?;
                s.set("reader", part0)?;
                s.set("writer", part1)?;
            }
            let _ = s.get("writer")?.m(
                "write",
                vec![op(
                    "add",
                    vec![
                        s.get("json")?
                            .m("dumps", vec![dict(vec![(v("command"), s.get("key")?)])?])?
                            .m("encode", vec![])?,
                        bytes(&[10]),
                    ],
                )?],
            )?;
            let _ = io.wait(s.get("writer")?.m("drain", vec![])?).await?;
            s.set(
                "reply",
                io.wait(s.get("asyncio")?.m(
                    "wait_for",
                    vec![s.get("reader")?.m("readline", vec![])?, v(2.5f64)],
                )?)
                .await?,
            )?;

            if op(
                "eq",
                vec![
                    s.get("json")?
                        .m("loads", vec![s.get("reply")?])?
                        .m("get", vec![v("status")])?,
                    v("ok"),
                ],
            )?
            .truth()?
            {
                let _ = s.get("log")?.m(
                    "info",
                    vec![
                        v("station_cli: %s (%s), постоянное соединение"),
                        s.get("name")?,
                        s.get("key")?,
                    ],
                )?;
                return Ok(Flow::Return(v(true)));
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure)
                if matches(
                    &failure,
                    tuple(vec![
                        s.get("OSError")?,
                        s.get("ValueError")?,
                        s.get("asyncio")?.attr("TimeoutError")?,
                    ])?,
                ) =>
            {
                (|| -> Body { Ok(Flow::Next) })()
            }
            value => value,
        };
        match async {
            if !s.get("writer")?.is(none()) {
                let _ = s.get("writer")?.m("close", vec![])?;
                let _ = io.wait(s.get("writer")?.m("wait_closed", vec![])?).await?;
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
    s.set(
        "remote",
        combine(vec![
            v("export LD_LIBRARY_PATH=/system/vendor/quasar/libs; { sleep 0.25; printf '%s\\n' '"),
            format_field(s.get("key")?, "", v(""))?,
            v("'; sleep 0.75; printf '%s\\n' x; } | "),
            format_field(s.get("CLI")?, "", v(""))?,
            v(" cli > /dev/null 2>&1"),
        ])?,
    )?;

    s.set(
        "proc",
        io.wait(s.get("asyncio")?.attr("create_subprocess_exec")?.kw(
            vec![
                v("ssh"),
                v("-i"),
                s.get("SSH_KEY")?,
                v("-p"),
                s.get("PORT")?,
                v("-o"),
                v("StrictHostKeyChecking=no"),
                v("-o"),
                v("UserKnownHostsFile=/dev/null"),
                v("-o"),
                v("BatchMode=yes"),
                v("-o"),
                v("ConnectTimeout=5"),
                s.get("HOST")?,
                s.get("remote")?,
            ],
            vec![
                (
                    "stdout",
                    s.get("asyncio")?.attr("subprocess")?.attr("DEVNULL")?,
                ),
                (
                    "stderr",
                    s.get("asyncio")?.attr("subprocess")?.attr("DEVNULL")?,
                ),
            ],
        )?)
        .await?,
    )?;

    match (match async {
        let _ = io
            .wait(s.get("asyncio")?.attr("wait_for")?.kw(
                vec![s.get("proc")?.m("wait", vec![])?],
                vec![("timeout", v(12i64))],
            )?)
            .await?;
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("asyncio")?.attr("TimeoutError")?) => {
            async {
                let _ = s.get("proc")?.m("kill", vec![])?;
                let _ = io.wait(s.get("proc")?.m("wait", vec![])?).await?;
                let _ = s.get("log")?.m(
                    "warning",
                    vec![v("station_cli: таймаут команды %s"), s.get("name")?],
                )?;
                return Ok(Flow::Return(v(false)));
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    let _ = s.get("log")?.m(
        "info",
        vec![
            v("station_cli: %s (%s) rc=%s"),
            s.get("name")?,
            s.get("key")?,
            s.get("proc")?.attr("returncode")?,
        ],
    )?;
    return Ok(Flow::Return(op(
        "eq",
        vec![s.get("proc")?.attr("returncode")?, v(0i64)],
    )?));
    Ok(Flow::Next)
}
