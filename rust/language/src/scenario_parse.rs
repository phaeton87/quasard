use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "scenario_parse._classify" => finish(handle_classify(s)),
        "scenario_parse.normal" => finish(handle_normal(s)),
        "scenario_parse.classify" => finish(handle_classify_inner(s)),
        "scenario_parse.parse" => finish(handle_parse(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_classify(s: Scope) -> Body {
    if s.get("_rules")?.truth()? {
        return Ok(Flow::Return(
            s.get("_rules")?.m("classify", vec![s.get("body")?])?,
        ));
    }
    if s.get("NEGATION_RE")?
        .m(
            "search",
            vec![s.get("body")?.m("strip", vec![v(" .,:;-—")])?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("negation"), none(), v(false)])?));
    }
    for item in s.get("enumerate")?.call(vec![s.get("RULES")?])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            {
                let [part0, part1, part2] = part1.unpack()?;
                s.set("_", part0)?;
                s.set("_", part1)?;
                s.set("patterns", part2)?;
            }
        }
        if s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("patterns")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("p", item?)?;
                        io.emit(
                            s.get("re")?
                                .m("search", vec![s.get("p")?, s.get("body")?])?,
                        )
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
        {
            return Ok(Flow::Return(tuple(vec![
                v("ok"),
                s.get("i")?,
                s.get("bool")?
                    .call(vec![s.get("QUIET_RE")?.m("search", vec![s.get("body")?])?])?,
            ])?));
        }
    }
    if s.get("ROOM_RE")?
        .m("search", vec![s.get("body")?])?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("room"), none(), v(false)])?));
    }
    if s.get("AMBIGUOUS_RE")?
        .m("search", vec![s.get("body")?])?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("ambiguous"), none(), v(false)])?));
    }
    Ok(Flow::Return(tuple(vec![v("unknown"), none(), v(false)])?))
}

fn handle_normal(s: Scope) -> Body {
    s.set(
        "text",
        s.get("text")?
            .m("lower", vec![])?
            .m("replace", vec![v("ё"), v("е")])?,
    )?;

    s.set(
        "text",
        s.get("re")?
            .m("sub", vec![v("[!?«»\\\";]"), v(" "), s.get("text")?])?,
    )?;

    return Ok(Flow::Return(
        v(" ").m("join", vec![s.get("text")?.m("split", vec![])?])?,
    ));
    Ok(Flow::Next)
}

fn handle_classify_inner(s: Scope) -> Body {
    s.set(
        "clause",
        s.get("FILLER_RE")?
            .m("sub", vec![v(""), s.get("clause")?])?
            .m("strip", vec![v(" .,:;-—")])?,
    )?;

    if !(s.get("clause")?.truth()?) {
        return Ok(Flow::Return(dict(vec![
            (v("text"), s.get("clause")?),
            (v("status"), v("unknown")),
            (v("action"), none()),
            (v("label"), v("")),
            (v("delay_s"), v(0i64)),
            (v("note"), v("Пустой шаг.")),
        ])?));
    }
    {
        let [part0, part1] = s
            .get("interval_from")?
            .call(vec![s.get("clause")?])?
            .unpack()?;
        s.set("sec", part0)?;
        s.set("body", part1)?;
    }
    if !(s.get("sec")?.truth()?) {
        {
            let [part0, part1] = tuple(vec![v(0i64), s.get("clause")?])?.unpack()?;
            s.set("sec", part0)?;
            s.set("body", part1)?;
        }
    }
    s.set("sec", s.get("int")?.call(vec![s.get("sec")?])?)?;

    {
        let [part0, part1, part2] = s.get("_classify")?.call(vec![s.get("body")?])?.unpack()?;
        s.set("status", part0)?;
        s.set("index", part1)?;
        s.set("quiet", part2)?;
    }
    if op("eq", vec![s.get("status")?, v("negation")])?.truth()? {
        return Ok(Flow::Return(dict(vec![
            (v("text"), s.get("clause")?),
            (v("status"), v("negation")),
            (v("action"), none()),
            (v("label"), v("")),
            (v("delay_s"), s.get("sec")?),
            (
                v("note"),
                v(
                    "Шаг с отрицанием: не исполняется и не сохраняется. Убери его или опиши действие без «не».",
                ),
            ),
        ])?));
    }
    if op("eq", vec![s.get("status")?, v("ok")])?.truth()? {
        {
            let [part0, part1, part2] = s.get("RULES")?.at(s.get("index")?)?.unpack()?;
            s.set("action", part0)?;
            s.set("label", part1)?;
            s.set("_", part2)?;
        }
        s.set("note", {
            if (op("eq", vec![s.get("action")?, v("music_on")])?.truth()?
                && s.get("quiet")?.truth()?)
            {
                s.get("QUIET_NOTE")?
            } else {
                v("")
            }
        })?;

        return Ok(Flow::Return(dict(vec![
            (v("text"), s.get("clause")?),
            (v("status"), v("ok")),
            (v("action"), s.get("action")?),
            (v("label"), s.get("label")?),
            (v("delay_s"), s.get("sec")?),
            (v("note"), s.get("note")?),
        ])?));
    }
    if op("eq", vec![s.get("status")?, v("room")])?.truth()? {
        return Ok(Flow::Return(dict(vec![
            (v("text"), s.get("clause")?),
            (v("status"), v("unknown")),
            (v("action"), none()),
            (v("label"), v("")),
            (v("delay_s"), s.get("sec")?),
            (
                v("note"),
                v(
                    "Уборка отдельной комнаты в сценарии не поддерживается: убери шаг или убери всю квартиру.",
                ),
            ),
        ])?));
    }
    if op("eq", vec![s.get("status")?, v("ambiguous")])?.truth()? {
        return Ok(Flow::Return(dict(vec![
            (v("text"), s.get("clause")?),
            (v("status"), v("ambiguous")),
            (v("action"), none()),
            (v("label"), v("")),
            (v("delay_s"), s.get("sec")?),
            (
                v("note"),
                v(
                    "Непонятно, какое устройство или действие: назови цель точно (телевизор, музыка, пылесос, лоток).",
                ),
            ),
        ])?));
    }
    return Ok(Flow::Return(dict(vec![
        (v("text"), s.get("clause")?),
        (v("status"), v("unknown")),
        (v("action"), none()),
        (v("label"), v("")),
        (v("delay_s"), s.get("sec")?),
        (
            v("note"),
            v(
                "Шаг не распознан: сценарий понимает телевизор, музыку, пылесос и лоток. Назови действие точно.",
            ),
        ),
    ])?));
    Ok(Flow::Next)
}

// Свободная фраза → шаги в порядке упоминания. Ничего не исполняет и не пишет.
fn handle_parse(s: Scope) -> Body {
    s.set(
        "normalized",
        s.get("normal")?.call(vec![{
            let value = s.get("text")?;
            if value.truth()? { value } else { v("") }
        }])?,
    )?;

    if !(s.get("normalized")?.truth()?) {
        return Ok(Flow::Return(list(vec![])?));
    }
    return Ok(Flow::Return({
        let source = s.get("SPLIT_RE")?.m("split", vec![s.get("normalized")?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("clause", item?)?;
            if !(s.get("clause")?.m("strip", vec![])?.truth()?) {
                continue;
            }
            out.m(
                "append",
                vec![s.get("classify")?.call(vec![s.get("clause")?])?],
            )?;
        }
        out
    }));
    Ok(Flow::Next)
}
