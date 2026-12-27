use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "timer_speech._second_opinion" => finish(handle_second_opinion(s)),
        "timer_speech.refine" => task(io.clone(), handle_refine(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_second_opinion(s: Scope) -> Body {
    if op("eq", vec![s.get("phrase")?, v("продолжу все таймеры")])?.truth()? {
        // A statement is not a request. Require the exact imperative in
        // two different acoustic views, without extra words or uncertainty.
        for item in tuple(vec![
            s.get("dict")?.kw(vec![], vec![("pad", v(160i64))])?,
            s.get("dict")?.kw(vec![], vec![("speed", v(1.08f64))])?,
        ])?
        .items()?
        {
            s.set("settings", item?)?;
            s.set(
                "alt",
                s.get("decode")?
                    .kw(vec![s.get("pcm")?], vec![("", s.get("settings")?)])?,
            )?;

            if (s
                .get("_UNCERTAIN")?
                .m("search", vec![s.get("alt")?])?
                .truth()?
                || op(
                    "ne",
                    vec![
                        s.get("normal")?.call(vec![s.get("alt")?])?,
                        v("продолжи все таймеры"),
                    ],
                )?
                .truth()?)
            {
                return Ok(Flow::Return(none()));
            }
        }
        return Ok(Flow::Return(s.get("alt")?));
    }
    if s.bind(
        "negative",
        s.get("_NEGATIVE")?.m("fullmatch", vec![s.get("phrase")?])?,
    )?
    .truth()?
    {
        s.set(
            "alt",
            s.get("decode")?
                .kw(vec![s.get("pcm")?], vec![("pad", v(1024i64))])?,
        )?;

        s.set(
            "match",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("не (?:отменяй|отменять|отмени) (.+)"),
                    s.get("normal")?.call(vec![s.get("alt")?])?,
                ],
            )?,
        )?;

        return Ok(Flow::Return({
            if (s.get("match")?.truth()?
                && op(
                    "eq",
                    vec![
                        s.get("match")?.at(v(1i64))?,
                        s.get("negative")?.at(v(1i64))?,
                    ],
                )?
                .truth()?)
            {
                s.get("alt")?
            } else {
                none()
            }
        }));
    }
    if s.get("_NEW")?
        .m("fullmatch", vec![s.get("phrase")?])?
        .truth()?
    {
        // No dictionary of invented names. Only accept a final inflection
        // change independently heard at both rates with identical numbering.
        s.set(
            "a",
            s.get("decode")?
                .kw(vec![s.get("pcm")?], vec![("speed", v(0.95f64))])?,
        )?;

        if op(
            "ne",
            vec![
                s.get("normal")?.call(vec![s.get("a")?])?,
                s.get("phrase")?
                    .at(slice(none(), op("neg", vec![v(1i64)])?, none())?)?,
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "b",
            s.get("decode")?
                .kw(vec![s.get("pcm")?], vec![("speed", v(0.88f64))])?,
        )?;

        return Ok(Flow::Return({
            if (op(
                "eq",
                vec![
                    s.get("normal")?.call(vec![s.get("b")?])?,
                    s.get("normal")?.call(vec![s.get("a")?])?,
                ],
            )?
            .truth()?
                && !(s
                    .get("_UNCERTAIN")?
                    .m(
                        "search",
                        vec![op(
                            "add",
                            vec![op("add", vec![s.get("a")?, v(" ")])?, s.get("b")?],
                        )?],
                    )?
                    .truth()?))
            {
                s.get("a")?
            } else {
                none()
            }
        }));
    }
    {
        let [part0, part1] = s
            .get("_EXISTING")?
            .m("fullmatch", vec![s.get("phrase")?])?
            .m("groups", vec![])?
            .unpack()?;
        s.set("prefix", part0)?;
        s.set("original", part1)?;
    }
    s.set("votes", list(vec![])?)?;

    for item in tuple(vec![
        s.get("dict")?.kw(vec![], vec![("pad", v(320i64))])?,
        s.get("dict")?.kw(vec![], vec![("speed", v(0.96f64))])?,
        s.get("dict")?.kw(vec![], vec![("speed", v(1.04f64))])?,
    ])?
    .items()?
    {
        s.set("settings", item?)?;
        s.set(
            "alt",
            s.get("decode")?
                .kw(vec![s.get("pcm")?], vec![("", s.get("settings")?)])?,
        )?;

        s.set(
            "m",
            s.get("_EXISTING")?.m(
                "fullmatch",
                vec![s.get("normal")?.call(vec![s.get("alt")?])?],
            )?,
        )?;

        if (s
            .get("_UNCERTAIN")?
            .m("search", vec![s.get("alt")?])?
            .truth()?
            || !(s.get("m")?.truth()?)
            || op("ne", vec![s.get("m")?.at(v(1i64))?, s.get("prefix")?])?.truth()?
            || op("eq", vec![s.get("m")?.at(v(2i64))?, s.get("original")?])?.truth()?)
        {
            // One clipped final syllable is inconclusive, never a vote.
            if (s
                .get("re")?
                .m(
                    "fullmatch",
                    vec![
                        op(
                            "add",
                            vec![
                                s.get("re")?.m("escape", vec![s.get("prefix")?])?,
                                v("[а-яa-z]{1,2}"),
                            ],
                        )?,
                        s.get("normal")?.call(vec![s.get("alt")?])?,
                    ],
                )?
                .truth()?
                && !s.get("names")?.has(
                    s.get("normal")?
                        .call(vec![s.get("alt")?])?
                        .m("removeprefix", vec![s.get("prefix")?])?,
                )?
                && !(s
                    .get("_UNCERTAIN")?
                    .m("search", vec![s.get("alt")?])?
                    .truth()?))
            {
                continue;
            }
            return Ok(Flow::Return(none()));
        }
        if (!(s
            .get("valid_label")?
            .call(vec![s.get("m")?.at(v(2i64))?])?
            .truth()?)
            || op(
                "ne",
                vec![
                    s.get("names")?.m("count", vec![s.get("m")?.at(v(2i64))?])?,
                    v(1i64),
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        let _ = s.get("votes")?.m("append", vec![s.get("alt")?])?;
    }
    if (op(
        "ge",
        vec![s.get("len")?.call(vec![s.get("votes")?])?, v(2i64)],
    )?
    .truth()?
        && op(
            "eq",
            vec![
                s.get("len")?.call(vec![{
                    let source = s.get("votes")?;
                    let s = s.child()?;
                    let out = set(vec![])?;
                    for item in source.items()? {
                        s.set("v", item?)?;
                        out.m("add", vec![s.get("normal")?.call(vec![s.get("v")?])?])?;
                    }
                    out
                }])?,
                v(1i64),
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(s.get("votes")?.at(v(0i64))?));
    }
    Ok(Flow::Return(none()))
}

async fn handle_refine(s: Scope, io: Events) -> Body {
    if (!(s
        .get("_is_russian")?
        .call(vec![s.get("recognizer")?.attr("cfg")?.attr("language")?])?
        .truth()?)
        || !({
            let left = op("floordiv", vec![s.get("ASR_RATE")?, v(5i64)])?;
            let right = s.get("pcm")?.attr("size")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = op("mul", vec![s.get("ASR_RATE")?, v(7i64)])?;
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
        return Ok(Flow::Return(s.get("text")?));
    }
    if (s.get("text")?.m("lower", vec![])?.has(v("таймером"))?
        && !(s
            .get("store")?
            .m("context", vec![s.get("device")?])?
            .m("get", vec![v("pending")])?
            .truth()?))
    {
        return Ok(Flow::Return(
            s.get("correct_dative")?.call(vec![s.get("text")?])?,
        ));
    }
    s.set("phrase", s.get("normal")?.call(vec![s.get("text")?])?)?;

    s.set(
        "negative",
        s.get("_NEGATIVE")?.m("fullmatch", vec![s.get("phrase")?])?,
    )?;

    {
        let [part0, part1] = tuple(vec![
            s.get("_EXISTING")?.m("fullmatch", vec![s.get("phrase")?])?,
            s.get("_NEW")?.m("fullmatch", vec![s.get("phrase")?])?,
        ])?
        .unpack()?;
        s.set("existing", part0)?;
        s.set("new", part1)?;
    }
    s.set(
        "group",
        op("eq", vec![s.get("phrase")?, v("продолжу все таймеры")])?,
    )?;

    if (!(s.get("negative")?.truth()?)
        && (!(s.get("existing")?.truth()? || s.get("new")?.truth()? || s.get("group")?.truth()?)
            || s.get("_UNCERTAIN")?
                .m("search", vec![s.get("text")?])?
                .truth()?))
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    if s.get("store")?
        .m("context", vec![s.get("device")?])?
        .m("get", vec![v("pending")])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    s.set("jobs", {
        if !(s.get("negative")?.truth()?) {
            s.get("store")?.m(
                "jobs",
                vec![s.get("device")?, tuple(vec![v("timer"), v("pomodoro")])?],
            )?
        } else {
            list(vec![])?
        }
    })?;

    if (s.get("group")?.truth()?
        && !(s
            .get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("jobs")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("j", item?)?;
                        io.emit({
                            let value = op("eq", vec![s.get("j")?.at(v("status"))?, v("paused")])?;
                            if !value.truth()? {
                                value
                            } else {
                                op("gt", vec![s.get("j")?.at(v("remaining"))?, v(0i64)])?
                            }
                        })
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?))
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    s.set("names", {
        let source = s.get("jobs")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("j", item?)?;
            out.m(
                "append",
                vec![s.get("normal")?.call(vec![s.get("j")?.at(v("label"))?])?],
            )?;
        }
        out
    })?;

    if (s.get("existing")?.truth()?
        && (!(s.get("jobs")?.truth()?)
            || s.get("names")?.has(s.get("existing")?.at(v(2i64))?)?
            || !(s
                .get("valid_label")?
                .call(vec![s.get("existing")?.at(v(2i64))?])?
                .truth()?)))
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    if (s.get("new")?.truth()?
        && (!(s
            .get("_ordinal")?
            .call(vec![s.get("new")?.at(v(2i64))?])?
            .truth()?)
            || s.get("names")?.has(s.get("new")?.at(v(3i64))?)?
            || s.get("names")?.has(s.get("new")?.at(v(3i64))?.at(slice(
                none(),
                op("neg", vec![v(1i64)])?,
                none(),
            )?)?)?
            || !(s
                .get("valid_label")?
                .call(vec![s.get("new")?.at(v(3i64))?])?
                .truth()?)
            || !(s
                .get("valid_label")?
                .call(vec![s.get("new")?.at(v(3i64))?.at(slice(
                    none(),
                    op("neg", vec![v(1i64)])?,
                    none(),
                )?)?])?
                .truth()?)))
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    match (match async {
        s.set(
            "alternative",
            io.wait(s.get("asyncio")?.m(
                "to_thread",
                vec![
                    s.get("_second_opinion")?,
                    s.get("recognizer")?.attr("local_variant")?,
                    s.get("pcm")?,
                    s.get("phrase")?,
                    s.get("names")?,
                ],
            )?)
            .await?,
        )?;

        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Пропускаю перепроверку таймера (%s)"),
                        s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                    ],
                )?;
                Ok(Flow::Return(s.get("text")?))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if (!(s.get("alternative")?.truth()?)
        || s.get("store")?
            .m("context", vec![s.get("device")?])?
            .m("get", vec![v("pending")])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    if (!(s.get("negative")?.truth()?)
        && op(
            "ne",
            vec![
                s.get("store")?.m(
                    "jobs",
                    vec![s.get("device")?, tuple(vec![v("timer"), v("pomodoro")])?],
                )?,
                s.get("jobs")?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    Ok(Flow::Return(s.get("alternative")?))
}
