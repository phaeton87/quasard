use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "lotok.match" => finish(handle_match(s)),
        "lotok.Lotok___init__" => finish(handle_lotok_init(s)),
        "lotok.Lotok__request" => task(io.clone(), handle_lotok_request(s, io)),
        "lotok.Lotok_clean" => task(io.clone(), handle_lotok_clean(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_match(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        return Ok(Flow::Return(s.get("core")?.m(
            "lotok",
            vec![s.get("strip_wake_word")?.call(vec![s.get("text")?])?],
        )?));
    }
    s.set(
        "text",
        v(" ").m(
            "join",
            vec![
                s.get("re")?
                    .m(
                        "sub",
                        vec![
                            v("[^\\w\\s]"),
                            v(" "),
                            s.get("strip_wake_word")?
                                .call(vec![s.get("text")?])?
                                .m("lower", vec![])?
                                .m("replace", vec![v("ё"), v("е")])?,
                        ],
                    )?
                    .m("split", vec![])?,
            ],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?
            .m("sub", vec![v("^алиса\\s+"), v(""), s.get("text")?])?,
    )?;

    Ok(Flow::Return(v(!s.get("re")?.m("fullmatch",vec![v("(?:убери|почисти|очисти)\\s+лоток(?: пожалуйста)?|(?:запусти|начни)\\s+(?:уборку|очистку)\\s+лотка(?: пожалуйста)?"),s.get("text")?])?.is(none()))))
}

fn handle_lotok_init(s: Scope) -> Body {
    {
        let value = s.get("Path")?.call(vec![s.get("os")?.attr("environ")?.m(
            "get",
            vec![
                v("LOTOK_ACCOUNT"),
                v("/opt/kolonka/home/lotok-account.json"),
            ],
        )?])?;
        s.get("self")?.field("account", value)?;
    }
    Ok(Flow::Next)
}

async fn handle_lotok_request(s: Scope, io: Events) -> Body {
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    {
        let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
            vec![],
            vec![
                ("base_url", s.get("cfg")?.at(v("base_url"))?),
                ("timeout", v(20i64)),
            ],
        )?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            s.set("client", entered)?;
            s.set(
                "response",
                io.wait(s.get("client")?.attr("request")?.kw(
                    vec![s.get("method")?, s.get("path")?],
                    vec![
                        ("json", s.get("body")?),
                        (
                            "headers",
                            dict(vec![(
                                v("Authorization"),
                                op("add", vec![v("Bearer "), s.get("cfg")?.at(v("token"))?])?,
                            )])?,
                        ),
                    ],
                )?)
                .await?,
            )?;

            if op(
                "eq",
                vec![s.get("response")?.attr("status_code")?, v(401i64)],
            )?
            .truth()?
            {
                s.set(
                    "login",
                    io.wait(s.get("client")?.attr("post")?.kw(
                        vec![v("/auth/login")],
                        vec![(
                            "json",
                            dict(vec![
                                (v("username"), s.get("cfg")?.at(v("username"))?),
                                (v("password"), s.get("cfg")?.at(v("password"))?),
                            ])?,
                        )],
                    )?)
                    .await?,
                )?;

                let _ = s.get("login")?.m("raise_for_status", vec![])?;
                {
                    let value = s.get("login")?.m("json", vec![])?.at(v("token"))?;
                    s.get("cfg")?.put(v("token"), value)?;
                }
                s.set(
                    "temporary",
                    s.get("self")?
                        .attr("account")?
                        .m("with_suffix", vec![v(".new")])?,
                )?;

                s.set(
                    "fd",
                    s.get("os")?.m(
                        "open",
                        vec![
                            s.get("temporary")?,
                            op(
                                "or_",
                                vec![
                                    op(
                                        "or_",
                                        vec![
                                            s.get("os")?.attr("O_WRONLY")?,
                                            s.get("os")?.attr("O_CREAT")?,
                                        ],
                                    )?,
                                    s.get("os")?.attr("O_TRUNC")?,
                                ],
                            )?,
                            v(384i64),
                        ],
                    )?,
                )?;

                {
                    let manager = s.get("os")?.m("fdopen", vec![s.get("fd")?, v("w")])?;
                    let entered = manager.m("__enter__", vec![])?;
                    let pending: Body = (|| -> Body {
                        s.set("file", entered)?;
                        let _ = s
                            .get("json")?
                            .m("dump", vec![s.get("cfg")?, s.get("file")?])?;
                        Ok(Flow::Next)
                    })();
                    let suppress = manager.m("__exit__", exit_args(&pending))?;
                    if pending.is_ok() || !suppress.truth()? {
                        match pending? {
                            Flow::Next => {}
                            other => return Ok(other),
                        }
                    }
                }
                let _ = s
                    .get("temporary")?
                    .m("replace", vec![s.get("self")?.attr("account")?])?;
                s.set(
                    "response",
                    io.wait(s.get("client")?.attr("request")?.kw(
                        vec![s.get("method")?, s.get("path")?],
                        vec![
                            ("json", s.get("body")?),
                            (
                                "headers",
                                dict(vec![(
                                    v("Authorization"),
                                    op("add", vec![v("Bearer "), s.get("cfg")?.at(v("token"))?])?,
                                )])?,
                            ),
                        ],
                    )?)
                    .await?,
                )?;
            }
            s.set("data", s.get("response")?.m("json", vec![])?)?;

            if s.get("response")?.attr("is_error")?.truth()? {
                return Err(error(s.get("RuntimeError")?.call(vec![{
                    let value = s.get("data")?.m("get", vec![v("detail")])?;
                    if value.truth()? {
                        value
                    } else {
                        {
                            let value = {
                                let value = s.get("data")?.m("get", vec![v("error")])?;
                                if value.truth()? { value } else { dict(vec![])? }
                            }
                            .m("get", vec![v("message")])?;
                            if value.truth()? {
                                value
                            } else {
                                v("Лоток не ответил.")
                            }
                        }
                    }
                }])?));
            }
            return Ok(Flow::Return(s.get("data")?));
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
    Ok(Flow::Next)
}

async fn handle_lotok_clean(s: Scope, io: Events) -> Body {
    match (match async {
        s.set(
            "state",
            io.wait(s.get("self")?.m("_request", vec![v("GET"), v("/device")])?)
                .await?,
        )?;

        if op(
            "eq",
            vec![s.get("state")?.m("get", vec![v("state")])?, v("cleaning")],
        )?
        .truth()?
        {
            return Ok(Flow::Return(v("Лоток уже убирается.")));
        }
        s.set(
            "action",
            s.get("next")?.call(vec![
                {
                    let s_gen = s.get("_rust_iter")?;
                    let source = s
                        .get("state")?
                        .m("get", vec![v("actions"), list(vec![])?])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("a", item?)?;
                            if !(op(
                                "eq",
                                vec![s.get("a")?.m("get", vec![v("id")])?, v("start_clean_up")],
                            )?
                            .truth()?)
                            {
                                continue;
                            }
                            io.emit(s.get("a")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                },
                none(),
            ])?,
        )?;

        if (!(s.get("action")?.truth()?)
            || !(s.get("action")?.m("get", vec![v("enabled")])?.truth()?))
        {
            return Ok(Flow::Return({
                let value = {
                    let value = s.get("action")?;
                    if value.truth()? { value } else { dict(vec![])? }
                }
                .m("get", vec![v("reason")])?;
                if value.truth()? {
                    value
                } else {
                    v("Сейчас очистка лотка недоступна.")
                }
            }));
        }
        s.set("serial", s.get("state")?.at(v("serial"))?)?;

        s.set(
            "result",
            io.wait(s.get("self")?.m(
                "_request",
                vec![
                    v("POST"),
                    combine(vec![
                        v("/devices/"),
                        format_field(s.get("serial")?, "", v(""))?,
                        v("/actions"),
                    ])?,
                    dict(vec![(v("action"), v("start_clean_up"))])?,
                ],
            )?)
            .await?,
        )?;

        s.set("record", s.get("result")?.at(v("action"))?)?;

        s.set(
            "deadline",
            op(
                "add",
                vec![s.get("time")?.m("monotonic", vec![])?, v(10i64)],
            )?,
        )?;

        while (op(
            "eq",
            vec![s.get("record")?.m("get", vec![v("phase")])?, v("sending")],
        )?
        .truth()?
            && op(
                "lt",
                vec![s.get("time")?.m("monotonic", vec![])?, s.get("deadline")?],
            )?
            .truth()?)
        {
            let _ = io
                .wait(s.get("asyncio")?.m("sleep", vec![v(0.25f64)])?)
                .await?;
            s.set(
                "record",
                io.wait(s.get("self")?.m(
                    "_request",
                    vec![
                        v("GET"),
                        combine(vec![
                            v("/devices/"),
                            format_field(s.get("serial")?, "", v(""))?,
                            v("/actions/"),
                            format_field(s.get("record")?.at(v("id"))?, "", v(""))?,
                        ])?,
                    ],
                )?)
                .await?,
            )?;
        }
        if op(
            "eq",
            vec![s.get("record")?.m("get", vec![v("phase")])?, v("failed")],
        )?
        .truth()?
        {
            return Ok(Flow::Return({
                let value = s.get("record")?.m("get", vec![v("message")])?;
                if value.truth()? {
                    value
                } else {
                    v("Не получилось запустить очистку лотка.")
                }
            }));
        }
        if (tuple(vec![v("accepted"), v("running"), v("completed")])?
            .has(s.get("record")?.m("get", vec![v("phase")])?)?
            && s.get("record")?.m("get", vec![v("confirmed")])?.truth()?)
        {
            return Ok(Flow::Return(v("Начинаю очистку лотка.")));
        }
        return Ok(Flow::Return(v(
            "Команда отправлена, но лоток пока не подтвердил запуск.",
        )));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("RuntimeError")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body { Ok(Flow::Return(s.get("str")?.call(vec![s.get("exc")?])?)) })()
        }
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("OSError")?,
                    s.get("ValueError")?,
                    s.get("KeyError")?,
                    s.get("TypeError")?,
                    s.get("httpx")?.attr("HTTPError")?,
                ])?,
            ) =>
        {
            (|| -> Body {
                return Ok(Flow::Return(v(
                    "Не удалось связаться с лотком. Попробуй ещё раз.",
                )));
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
