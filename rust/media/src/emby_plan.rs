use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "emby_plan.typed_plan" => task(io.clone(), handle_typed_plan(s, io)),
        "emby_plan.validate" => finish(handle_validate(s)),
        _ => Err(unknown(name)),
    }
}

// Одна попытка в пределах таймаута; любая ошибка или неверная схема — None.
async fn handle_typed_plan(s: Scope, io: Events) -> Body {
    if (!(s
        .get("cfg")?
        .attr("plan_model")?
        .m("strip", vec![])?
        .truth()?)
        || !(s
            .get("cfg")?
            .attr("plan_base_url")?
            .m("strip", vec![])?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "body",
        dict(vec![
            (v("model"), s.get("cfg")?.attr("plan_model")?),
            (
                v("messages"),
                list(vec![
                    dict(vec![
                        (v("role"), v("system")),
                        (v("content"), s.get("SYSTEM_PROMPT")?),
                    ])?,
                    dict(vec![
                        (v("role"), v("user")),
                        (
                            v("content"),
                            op("add", vec![s.get("text")?, v(" /no_think")])?,
                        ),
                    ])?,
                ])?,
            ),
            (v("temperature"), v(0i64)),
            (v("max_tokens"), v(300i64)),
            (v("stream"), v(false)),
            (
                v("response_format"),
                dict(vec![(v("type"), v("json_object"))])?,
            ),
        ])?,
    )?;

    s.set(
        "url",
        op(
            "add",
            vec![
                s.get("cfg")?
                    .attr("plan_base_url")?
                    .m("rstrip", vec![v("/")])?,
                v("/chat/completions"),
            ],
        )?,
    )?;

    match (match async {
        {
            let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
                vec![],
                vec![(
                    "timeout",
                    s.get("httpx")?.attr("Timeout")?.kw(
                        vec![s.get("cfg")?.attr("plan_timeout_s")?],
                        vec![("connect", v(2.0f64))],
                    )?,
                )],
            )?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("client", entered)?;
                s.set(
                    "response",
                    io.wait(
                        s.get("client")?
                            .attr("post")?
                            .kw(vec![s.get("url")?], vec![("json", s.get("body")?)])?,
                    )
                    .await?,
                )?;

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
        let _ = s.get("response")?.m("raise_for_status", vec![])?;
        s.set(
            "payload",
            s.get("json")?.m(
                "loads",
                vec![
                    s.get("response")?
                        .m("json", vec![])?
                        .at(v("choices"))?
                        .at(v(0i64))?
                        .at(v("message"))?
                        .at(v("content"))?,
                ],
            )?,
        )?;

        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "info",
                    vec![
                        v("План Эмби от локальной модели не получен: %s"),
                        s.get("exc")?,
                    ],
                )?;
                Ok(Flow::Return(none()))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    return Ok(Flow::Return(
        s.get("validate")?
            .call(vec![s.get("payload")?, s.get("text")?])?,
    ));
    Ok(Flow::Next)
}

// Жёсткая проверка по закрытому списку; всё сомнительное — None.
fn handle_validate(s: Scope) -> Body {
    if !(s
        .get("isinstance")?
        .call(vec![s.get("payload")?, s.get("dict")?])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("action", s.get("payload")?.m("get", vec![v("action")])?)?;

    if (!(s
        .get("isinstance")?
        .call(vec![s.get("action")?, s.get("str")?])?
        .truth()?)
        || !s.get("PLAN_ACTIONS")?.has(s.get("action")?)?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("kind", s.get("payload")?.m("get", vec![v("kind"), v("")])?)?;

    if !tuple(vec![v(""), v("movie"), v("series")])?.has(s.get("kind")?)? {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "genre",
        s.get("payload")?.m("get", vec![v("genre"), v("")])?,
    )?;

    if !tuple({
        let mut args = Vec::new();
        args.push(v(""));
        for item in s.get("GENRES")?.items()? {
            args.push(item?);
        }
        args
    })?
    .has(s.get("genre")?)?
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "title",
        s.get("payload")?.m("get", vec![v("title"), v("")])?,
    )?;

    if (!(s
        .get("isinstance")?
        .call(vec![s.get("title")?, s.get("str")?])?
        .truth()?)
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("title")?])?, v(80i64)],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("phrase_n", s.get("normal")?.call(vec![s.get("phrase")?])?)?;

    if (s.get("title")?.truth()?
        && !s
            .get("phrase_n")?
            .has(s.get("normal")?.call(vec![s.get("title")?])?)?)
    {
        return Ok(Flow::Return(none()));
    }
    // Предпочтения берём только из фразы: выдуманное genre/kind/нумерация не сохраняются.
    if (s.get("genre")?.truth()?
        && !s
            .get("phrase_n")?
            .has(s.get("_GENRE_STEMS")?.at(s.get("genre")?)?)?)
    {
        s.set("genre", v(""))?;
    }
    s.set("kind", {
        if s.get("phrase_n")?.has(v("фильм"))? {
            v("Movie")
        } else {
            {
                if s.get("phrase_n")?.has(v("сериал"))? {
                    v("Series")
                } else {
                    v("")
                }
            }
        }
    })?;

    {
        let [part0, part1] = tuple(vec![
            s.get("payload")?.m("get", vec![v("season"), v(0i64)])?,
            s.get("payload")?.m("get", vec![v("episode"), v(0i64)])?,
        ])?
        .unpack()?;
        s.set("season", part0)?;
        s.set("episode", part1)?;
    }
    for item in tuple(vec![s.get("season")?, s.get("episode")?])?.items()? {
        s.set("value", item?)?;
        if (s
            .get("isinstance")?
            .call(vec![s.get("value")?, s.get("bool")?])?
            .truth()?
            || !(s
                .get("isinstance")?
                .call(vec![s.get("value")?, s.get("int")?])?
                .truth()?)
            || !({
                let left = v(0i64);
                let right = s.get("value")?;
                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = v(50i64);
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
            .truth()?))
        {
            return Ok(Flow::Return(none()));
        }
    }
    if ((s.get("season")?.truth()? || s.get("episode")?.truth()?)
        && !(s
            .get("re")?
            .m("search", vec![v("сери|сезон"), s.get("phrase_n")?])?
            .truth()?))
    {
        {
            let value = v(0i64);
            s.set("season", value.clone())?;
            s.set("episode", value.clone())?;
        }
    }
    s.set(
        "no_play",
        s.get("payload")?.m("get", vec![v("no_play"), v(false)])?,
    )?;

    if !(s
        .get("isinstance")?
        .call(vec![s.get("no_play")?, s.get("bool")?])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(s.get("EmbyRequest")?.kw(
        vec![],
        vec![
            ("goal", s.get("action")?),
            ("kind", s.get("kind")?),
            ("genre", s.get("genre")?),
            ("title", s.get("title")?.m("strip", vec![])?),
            ("season", s.get("season")?),
            ("episode", s.get("episode")?),
            ("deny_play", s.get("no_play")?),
        ],
    )?));
    Ok(Flow::Next)
}
