use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "vacuum.match" => finish(handle_match(s)),
        "vacuum.Vacuum___init__" => finish(handle_vacuum_init(s)),
        "vacuum.Vacuum_execute" => task(io.clone(), handle_vacuum_execute(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_match(s: Scope) -> Body {
    if s.get("_vacuum")?.truth()? {
        s.set(
            "result",
            s.get("_vacuum")?.m(
                "resolve",
                vec![s.get("strip_wake_word")?.call(vec![s.get("text")?])?],
            )?,
        )?;

        return Ok(Flow::Return({
            if s.get("result")?.truth()? {
                s.get("VacuumCommand")?.call({
                    let mut args = Vec::new();
                    for item in s.get("result")?.items()? {
                        args.push(item?);
                    }
                    args
                })?
            } else {
                none()
            }
        }));
    }
    s.set(
        "normalized",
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
        "normalized",
        s.get("re")?
            .m("sub", vec![v("^алиса\\s+"), v(""), s.get("normalized")?])?,
    )?;

    s.set(
        "normalized",
        s.get("re")?.m(
            "sub",
            vec![v("^пожалуйста\\s+"), v(""), s.get("normalized")?],
        )?,
    )?;

    // «а теперь помой», «ну убери» — вводные слова перед командой пылесосу
    s.set("normalized", s.get("re")?.m("sub",vec![v("^(?:(?:а|но|ну|теперь|еще|ещё|давай|потом)\\s+)+(?=(?:помой|мой|вымой|помыть|убери|прибери|пропылесос\\w*|отправь|пошли|запусти|останови|приостанови|верни))"),v(""),s.get("normalized")?])?)?;

    // In «мой любимый цвет» the first word is a possessive, not a mop command.
    if s.get("re")?
        .m(
            "match",
            vec![v("мой (?:самый )?любимый\\b"), s.get("normalized")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    if (s.get("normalized")?.has(v("лоток"))? || s.get("normalized")?.has(v("лотка"))?) {
        return Ok(Flow::Return(none()));
    }
    for item in s.get("_CONTROLS")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("action", part0)?;
            s.set("pattern", part1)?;
        }
        if s.get("re")?
            .m(
                "fullmatch",
                vec![
                    op(
                        "add",
                        vec![
                            op("add", vec![v("(?:"), s.get("pattern")?])?,
                            v(")(?: пожалуйста)?"),
                        ],
                    )?,
                    s.get("normalized")?,
                ],
            )?
            .truth()?
        {
            return Ok(Flow::Return(s.get("VacuumCommand")?.call(vec![
                none(),
                v("vacuum"),
                s.get("action")?,
            ])?));
        }
    }
    s.set(
        "found",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:отправь|пошли|запусти)\\s+(?:робот\\s+)?(?:пылесос(?:а)?|его)(?:\\s+(.*))?"),
                s.get("normalized")?,
            ],
        )?,
    )?;

    s.set("mop", v(false))?;

    if s.get("found")?.truth()? {
        s.set("rest", {
            let value = s.get("found")?.m("group", vec![v(1i64)])?;
            if value.truth()? { value } else { v("") }
        })?;

        s.set(
            "mop",
            v(!s.get("re")?
                .m(
                    "search",
                    vec![v("\\b(?:мыть|помыть|вымыть)\\b"), s.get("rest")?],
                )?
                .is(none())),
        )?;
    } else {
        if s.get("re")?.m("search",vec![v("\\b(?:песню|песни|трек|альбом|плейлист|лайк|субтитры|избранного|избранное|озвучку|звук)\\b"),s.get("normalized")?])?.truth()?{
return Ok(Flow::Return(none()));

}
        s.set("found", s.get("re")?.m("fullmatch",vec![v("(?:убери|уберись|убирай|прибери|приберись|пропылесось|пропылесоси|пропылесосить|начни уборку|запусти уборку|сделай уборку)(?:\\s+(.*))?"),s.get("normalized")?])?)?;

        if !(s.get("found")?.truth()?) {
            s.set(
                "found",
                s.get("re")?.m(
                    "fullmatch",
                    vec![
                        v("(?:помой|вымой|мой|помыть|вымыть)(?:\\s+(.*))?"),
                        s.get("normalized")?,
                    ],
                )?,
            )?;

            s.set("mop", v(true))?;
        }
        if !(s.get("found")?.truth()?) {
            return Ok(Flow::Return(none()));
        }
        s.set("rest", {
            let value = s.get("found")?.m("group", vec![v(1i64)])?;
            if value.truth()? { value } else { v("") }
        })?;
    }
    // An unrecognized room, negation, or interrupted sentence must never
    // silently select the previous destination (which can be the entire flat).
    s.set("omitted", {
        let value = s.get("all")?.call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("rest")?.m("split", vec![])?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("word", item?)?;
                    io.emit(v(set(vec![
                        v("мыть"),
                        v("помыть"),
                        v("вымыть"),
                        v("пропылесосить"),
                        v("убирать"),
                        v("убраться"),
                        v("пол"),
                        v("полы"),
                        v("пожалуйста"),
                    ])?
                    .has(s.get("word")?)?))
                        .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?;
        if value.truth()? {
            value
        } else {
            v(tuple(vec![v("там же"), v("там")])?.has(s.get("rest")?)?)
        }
    })?;

    s.set("rest", s.get("re")?.m("sub",vec![v("\\b(?:мыть|помыть|вымыть|пропылесосить|убирать|убраться|пожалуйста|в|на|комнату|пол|полы)\\b"),v(" "),s.get("rest")?])?)?;

    s.set(
        "rest",
        v(" ").m("join", vec![s.get("rest")?.m("split", vec![])?])?,
    )?;

    s.set(
        "room",
        s.get("ROOM_ALIASES")?.m("get", vec![s.get("rest")?])?,
    )?;

    if s.get("room")?.is(none()) {
        // Only a self-correction between two known rooms, never an enumeration.
        s.set("correction", s.get("re")?.m("fullmatch",vec![v("(?:не (\\w+) а |(\\w+) (?:ой )?(?:нет |хотя )(?:лучше )?(?:не (\\w+) а )?)(\\w+)"),s.get("rest")?])?)?;

        if s.get("correction")?.truth()? {
            {
                let [part0, part1, part2, part3] =
                    s.get("correction")?.m("groups", vec![])?.unpack()?;
                s.set("first", part0)?;
                s.set("previous", part1)?;
                s.set("rejected", part2)?;
                s.set("replacement", part3)?;
            }
            s.set(
                "old",
                s.get("ROOM_ALIASES")?.m(
                    "get",
                    vec![{
                        let value = s.get("first")?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("previous")?
                        }
                    }],
                )?,
            )?;

            if (s.get("old")?.truth()?
                && (!(s.get("rejected")?.truth()?)
                    || op(
                        "eq",
                        vec![
                            s.get("ROOM_ALIASES")?.m("get", vec![s.get("rejected")?])?,
                            s.get("old")?,
                        ],
                    )?
                    .truth()?))
            {
                s.set(
                    "room",
                    s.get("ROOM_ALIASES")?
                        .m("get", vec![s.get("replacement")?])?,
                )?;
            }
        }
    }
    if tuple(vec![
        v("везде"),
        v("все"),
        v("всю квартиру"),
        v("все комнаты"),
        v("во всей квартире"),
        v("во всех комнатах"),
    ])?
    .has(s.get("rest")?)?
    {
        s.set("room", v("все"))?;
    }
    if tuple(vec![v("уберись"), v("уберись пожалуйста")])?.has(s.get("normalized")?)?
    {
        s.set("room", v("все"))?;
    }
    return Ok(Flow::Return(s.get("VacuumCommand")?.kw(
        vec![],
        vec![
            ("room", s.get("room")?),
            ("mode", {
                if s.get("mop")?.truth()? {
                    v("mop")
                } else {
                    v("vacuum")
                }
            }),
            ("reuse_last", {
                let value = v(s.get("room")?.is(none()));
                if !value.truth()? {
                    value
                } else {
                    s.get("omitted")?
                }
            }),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_vacuum_init(s: Scope) -> Body {
    {
        let value = s
            .get("os")?
            .attr("environ")?
            .m(
                "get",
                vec![v("VACUUM_SERVICE_URL"), v("http://127.0.0.1:9086")],
            )?
            .m("rstrip", vec![v("/")])?;
        s.get("self")?.field("base_url", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("last_ok", value)?;
    }
    Ok(Flow::Next)
}

async fn handle_vacuum_execute(s: Scope, io: Events) -> Body {
    {
        let value = v(false);
        s.get("self")?.field("last_ok", value)?;
    }
    if (op("eq", vec![s.get("command")?.attr("action")?, v("clean")])?.truth()?
        && s.get("command")?.attr("room")?.is(none()))
    {
        return Ok(Flow::Return(v(
            "Уточни комнату: коридор, кабинет, прихожая, кухня, спальня или гостиная.",
        )));
    }
    match (match async {
        {
            let manager = s
                .get("httpx")?
                .attr("AsyncClient")?
                .kw(vec![], vec![("timeout", v(30i64))])?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("client", entered)?;
                s.set(
                    "response",
                    io.wait(s.get("client")?.attr("post")?.kw(
                        vec![op(
                            "add",
                            vec![
                                op("add", vec![s.get("self")?.attr("base_url")?, v("/")])?,
                                s.get("command")?.attr("action")?,
                            ],
                        )?],
                        vec![("json", {
                            if op("eq", vec![s.get("command")?.attr("action")?, v("clean")])?
                                .truth()?
                            {
                                dict(vec![
                                    (v("room"), s.get("command")?.attr("room")?),
                                    (v("mode"), s.get("command")?.attr("mode")?),
                                ])?
                            } else {
                                none()
                            }
                        })],
                    )?)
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
        if s.get("response")?.attr("is_error")?.truth()? {
            s.set(
                "detail",
                s.get("response")?
                    .m("json", vec![])?
                    .m("get", vec![v("detail"), v("Пылесос не ответил.")])?,
            )?;

            return Ok(Flow::Return(s.get("str")?.call(vec![s.get("detail")?])?));
        }
        s.set("result", s.get("response")?.m("json", vec![])?)?;

        if op(
            "ne",
            vec![s.get("result")?.m("get", vec![v("status")])?, v("ok")],
        )?
        .truth()?
        {
            return Ok(Flow::Return(v("Не получилось отправить пылесос.")));
        }
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("httpx")?.attr("HTTPError")?,
                    s.get("ValueError")?,
                ])?,
            ) =>
        {
            (|| -> Body {
                return Ok(Flow::Return(v(
                    "Не удалось связаться с пылесосом. Попробуй ещё раз.",
                )));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    {
        let value = v(true);
        s.get("self")?.field("last_ok", value)?;
    }
    if op("ne", vec![s.get("command")?.attr("action")?, v("clean")])?.truth()? {
        return Ok(Flow::Return(
            dict(vec![
                (v("pause"), v("Останавливаю пылесос.")),
                (v("stop"), v("Отменяю уборку.")),
                (v("resume"), v("Продолжаю уборку.")),
                (v("dock"), v("Отправляю пылесос на базу.")),
            ])?
            .at(s.get("command")?.attr("action")?)?,
        ));
    }
    s.set("task", {
        if op("eq", vec![s.get("command")?.attr("mode")?, v("mop")])?.truth()? {
            v("мыть пол")
        } else {
            v("пылесосить")
        }
    })?;

    if op("eq", vec![s.get("command")?.attr("room")?, v("все")])?.truth()? {
        s.set("task", {
            if op("eq", vec![s.get("command")?.attr("mode")?, v("mop")])?.truth()? {
                v("влажную")
            } else {
                v("сухую")
            }
        })?;

        return Ok(Flow::Return(combine(vec![
            v("Начинаю "),
            format_field(s.get("task")?, "", v(""))?,
            v(" уборку всей квартиры."),
        ])?));
    }
    return Ok(Flow::Return(combine(vec![
        v("Отправляю пылесос "),
        format_field(
            s.get("ROOM_LABELS")?.m(
                "get",
                vec![
                    s.get("command")?.attr("room")?,
                    op("add", vec![v("в "), s.get("command")?.attr("room")?])?,
                ],
            )?,
            "",
            v(""),
        )?,
        v(" "),
        format_field(s.get("task")?, "", v(""))?,
        v("."),
    ])?));
    Ok(Flow::Next)
}
