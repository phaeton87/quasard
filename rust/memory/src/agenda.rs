use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "agenda.request" => finish(handle_request(s)),
        "agenda.project" => finish(handle_project(s)),
        "agenda._clock" => finish(handle_clock(s)),
        "agenda.spoken" => finish(handle_spoken(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_request(s: Scope) -> Body {
    s.set(
        "text",
        v(" ")
            .m(
                "join",
                vec![
                    s.get("re")?
                        .m("sub", vec![v("[,:;—–]"), v(" "), s.get("text")?])?
                        .m("split", vec![])?,
                ],
            )?
            .m("removeprefix", vec![v("а ")])?,
    )?;

    s.set(
        "matches",
        s.get("list")?
            .call(vec![s.get("_PERIOD")?.m("finditer", vec![s.get("text")?])?])?,
    )?;

    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("matches")?])?, v(1i64)],
    )?
    .truth()?
    {
        if (!(s.get("matches")?.truth()?)
            && s.get("_NO_PERIOD")?
                .m(
                    "fullmatch",
                    vec![s.get("text")?.m("strip", vec![v(" ?.!")])?],
                )?
                .truth()?
            && !(s
                .get("re")?
                .m(
                    "search",
                    vec![v("\\b(?:уборк\\w*|лоток|лотка)\\b"), s.get("text")?],
                )?
                .truth()?))
        {
            return Ok(Flow::Return(s.get("Period")?.call(vec![
                v(0i64),
                v(1i64),
                v("сегодня"),
            ])?));
        }
        return Ok(Flow::Return(none()));
    }
    s.set("match", s.get("matches")?.at(v(0i64))?)?;

    s.set(
        "rest",
        v(" ").m(
            "join",
            vec![
                op(
                    "add",
                    vec![
                        s.get("text")?.at(slice(
                            none(),
                            s.get("match")?.m("start", vec![])?,
                            none(),
                        )?)?,
                        s.get("text")?.at(slice(
                            s.get("match")?.m("end", vec![])?,
                            none(),
                            none(),
                        )?)?,
                    ],
                )?
                .m("split", vec![])?,
            ],
        )?,
    )?;

    if !(s.get("followup")?.truth()?
        && tuple(vec![v(""), v("в"), v("во"), v("на")])?.has(s.get("rest")?)?)
    {
        if (op("eq", vec![s.get("text")?, v("что у меня сегодня")])?.truth()?
            || !(s
                .get("_REQUEST")?
                .m("fullmatch", vec![s.get("rest")?])?
                .truth()?))
        {
            return Ok(Flow::Return(none()));
        }
        if (!(s
            .get("rest")?
            .m(
                "startswith",
                vec![tuple(vec![v("что"), v("каки"), v("како"), v("кака")])?],
            )?
            .truth()?)
            && !(s
                .get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:план\\w*|расписан\\w*|дел\\w*|событ\\w*|напомин\\w*)\\b"),
                        s.get("rest")?,
                    ],
                )?
                .truth()?))
        {
            return Ok(Flow::Return(none()));
        }
    }
    s.set("when", s.get("match")?.at(v(0i64))?)?;

    if s.get("_NEAR")?.has(s.get("when")?)? {
        return Ok(Flow::Return(s.get("Period")?.call(vec![
            s.get("_NEAR")?.m("index", vec![s.get("when")?])?,
            v(1i64),
            s.get("when")?,
        ])?));
    }
    if s.get("_WEEK")?.has(s.get("when")?)? {
        return Ok(Flow::Return(s.get("Period")?.call(vec![
            op(
                "mod",
                vec![
                    op(
                        "sub",
                        vec![
                            s.get("_WEEK")?.m("index", vec![s.get("when")?])?,
                            s.get("now")?.m("weekday", vec![])?,
                        ],
                    )?,
                    v(7i64),
                ],
            )?,
            v(1i64),
            s.get("when")?,
        ])?));
    }
    if s.get("when")?.m("startswith", vec![v("выходн")])?.truth()? {
        return Ok(Flow::Return(s.get("Period")?.call(vec![
            s.get("max")?.call(vec![
                v(0i64),
                op("sub", vec![v(5i64), s.get("now")?.m("weekday", vec![])?])?,
            ])?,
            {
                if op("eq", vec![s.get("now")?.m("weekday", vec![])?, v(6i64)])?.truth()? {
                    v(1i64)
                } else {
                    v(2i64)
                }
            },
            v("выходные"),
        ])?));
    }
    if s.get("when")?
        .m("startswith", vec![v("следующ")])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Period")?.call(vec![
            op("sub", vec![v(7i64), s.get("now")?.m("weekday", vec![])?])?,
            v(7i64),
            v("следующую неделю"),
        ])?));
    }
    if s.get("when")?.m("startswith", vec![v("эт")])?.truth()? {
        return Ok(Flow::Return(s.get("Period")?.call(vec![
            v(0i64),
            op("sub", vec![v(7i64), s.get("now")?.m("weekday", vec![])?])?,
            v("остаток недели"),
        ])?));
    }
    Ok(Flow::Return(s.get("WEEK")?))
}

fn handle_project(s: Scope) -> Body {
    s.set("zone", s.get("ZoneInfo")?.call(vec![s.get("tz")?])?)?;

    s.set(
        "start",
        op(
            "add",
            vec![
                s.get("now")?
                    .m("astimezone", vec![s.get("zone")?])?
                    .attr("replace")?
                    .kw(
                        vec![],
                        vec![
                            ("hour", v(0i64)),
                            ("minute", v(0i64)),
                            ("second", v(0i64)),
                            ("microsecond", v(0i64)),
                        ],
                    )?,
                s.get("timedelta")?
                    .kw(vec![], vec![("days", s.get("period")?.attr("offset")?)])?,
            ],
        )?,
    )?;

    s.set(
        "lower",
        s.get("max")?.call(vec![
            s.get("start")?.m("timestamp", vec![])?,
            s.get("now")?.m("timestamp", vec![])?,
        ])?,
    )?;

    s.set(
        "upper",
        op(
            "add",
            vec![
                s.get("start")?,
                s.get("timedelta")?
                    .kw(vec![], vec![("days", s.get("period")?.attr("days")?)])?,
            ],
        )?
        .m("timestamp", vec![])?,
    )?;

    s.set("entries", s.get("set")?.call(vec![])?)?;

    for item in s.get("jobs")?.items()? {
        s.set("job", item?)?;
        if (!tuple(vec![v("alarm"), v("reminder"), v("action")])?
            .has(s.get("job")?.at(v("kind"))?)?
            || op("ne", vec![s.get("job")?.at(v("status"))?, v("active")])?.truth()?)
        {
            continue;
        }
        s.set("due", s.get("job")?.at(v("due"))?)?;

        match (match (|| -> Body {
            s.set(
                "rec",
                s.get("json")?
                    .m("loads", vec![s.get("job")?.at(v("recurrence"))?])?,
            )?;

            Ok(Flow::Next)
        })() {
            Err(failure)
                if matches(
                    &failure,
                    tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
                ) =>
            {
                (|| -> Body {
                    s.set("rec", dict(vec![])?)?;

                    Ok(Flow::Next)
                })()
            }
            value => value,
        })? {
            Flow::Next => {}
            Flow::Continue => continue,
            Flow::Break => {
                break;
            }
            other => return Ok(other),
        }
        while op("lt", vec![s.get("due")?, s.get("upper")?])?.truth()? {
            if op("ge", vec![s.get("due")?, s.get("lower")?])?.truth()? {
                let _ = s.get("entries")?.m(
                    "add",
                    vec![tuple(vec![
                        s.get("due")?,
                        s.get("job")?.at(v("label"))?,
                        s.get("job")?.at(v("kind"))?,
                    ])?],
                )?;
            }
            match (match (|| -> Body {
                if (!(s
                    .get("isinstance")?
                    .call(vec![s.get("rec")?, s.get("dict")?])?
                    .truth()?)
                    || !(s.get("rec")?.truth()?))
                {
                    return Ok(Flow::Break);
                }
                s.set(
                    "due",
                    s.get("next_due")?.call(vec![
                        s.get("due")?,
                        s.get("rec")?,
                        s.get("max")?.call(vec![
                            s.get("due")?,
                            op("sub", vec![s.get("lower")?, v(0.001f64)])?,
                        ])?,
                        s.get("tz")?,
                    ])?,
                )?;

                Ok(Flow::Next)
            })() {
                Err(failure)
                    if matches(
                        &failure,
                        tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
                    ) =>
                {
                    (|| -> Body {
                        return Ok(Flow::Break);
                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                Flow::Continue => continue,
                Flow::Break => {
                    break;
                }
                other => return Ok(other),
            }
        }
    }
    for item in s.get("plans")?.items()? {
        s.set("plan", item?)?;
        s.set("due", s.get("plan")?.m("get", vec![v("due")])?)?;

        if (op("eq", vec![s.get("plan")?.at(v("status"))?, v("planned")])?.truth()?
            && s.get("due")?.truth()?
            && {
                let left = s.get("lower")?;
                let right = s.get("due")?;
                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = s.get("upper")?;
                    if op("lt", vec![left.clone(), right.clone()])?.truth()? {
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
            let _ = s.get("entries")?.m(
                "add",
                vec![tuple(vec![
                    s.get("due")?,
                    s.get("plan")?.at(v("label"))?,
                    v("plan"),
                ])?],
            )?;
        }
    }
    s.set("days", list(vec![])?)?;

    for item in s
        .get("range")?
        .call(vec![s.get("period")?.attr("days")?])?
        .items()?
    {
        s.set("i", item?)?;
        s.set(
            "day",
            op(
                "add",
                vec![
                    s.get("start")?,
                    s.get("timedelta")?
                        .kw(vec![], vec![("days", s.get("i")?)])?,
                ],
            )?,
        )?;

        let _ = s.get("days")?.m(
            "append",
            vec![dict(vec![
                (
                    v("date"),
                    s.get("day")?.m("date", vec![])?.m("isoformat", vec![])?,
                ),
                (
                    v("weekday"),
                    s.get("_DAYS")?.at(s.get("day")?.m("weekday", vec![])?)?,
                ),
                (
                    v("short"),
                    tuple(vec![
                        v("пн"),
                        v("вт"),
                        v("ср"),
                        v("чт"),
                        v("пт"),
                        v("сб"),
                        v("вс"),
                    ])?
                    .at(s.get("day")?.m("weekday", vec![])?)?,
                ),
                (
                    v("label"),
                    combine(vec![
                        format_field(s.get("day")?.attr("day")?, "", v(""))?,
                        v(" "),
                        format_field(
                            s.get("MONTHS")?
                                .at(op("sub", vec![s.get("day")?.attr("month")?, v(1i64)])?)?,
                            "",
                            v(""),
                        )?,
                    ])?,
                ),
                (v("events"), list(vec![])?),
            ])?],
        )?;
    }
    for item in s.get("sorted")?.call(vec![s.get("entries")?])?.items()? {
        {
            let [part0, part1, part2] = item?.unpack()?;
            s.set("due", part0)?;
            s.set("label", part1)?;
            s.set("kind", part2)?;
        }
        s.set(
            "local",
            s.get("datetime")?
                .m("fromtimestamp", vec![s.get("due")?, s.get("zone")?])?,
        )?;

        let _ = s
            .get("days")?
            .at(op(
                "sub",
                vec![
                    s.get("local")?.m("date", vec![])?,
                    s.get("start")?.m("date", vec![])?,
                ],
            )?
            .attr("days")?)?
            .at(v("events"))?
            .m(
                "append",
                vec![dict(vec![
                    (v("time"), s.get("local")?.m("strftime", vec![v("%H:%M")])?),
                    (v("label"), s.get("label")?),
                    (v("kind"), s.get("kind")?),
                ])?],
            )?;
    }
    Ok(Flow::Return(s.get("days")?))
}

fn handle_clock(s: Scope) -> Body {
    {
        let [part0, part1] = s
            .get("map")?
            .call(vec![
                s.get("int")?,
                s.get("stamp")?.m("split", vec![v(":")])?,
            ])?
            .unpack()?;
        s.set("hour", part0)?;
        s.set("minute", part1)?;
    }
    if (!(s.get("hour")?.truth()?) && !(s.get("minute")?.truth()?)) {
        return Ok(Flow::Return(v("в полночь")));
    }
    s.set(
        "result",
        op(
            "add",
            vec![v("в "), {
                if op("eq", vec![s.get("hour")?, v(1i64)])?.truth()? {
                    v("час")
                } else {
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![s.get("_number")?.call(vec![s.get("hour")?])?, v(" ")],
                            )?,
                            s.get("_plural")?.call(vec![
                                s.get("hour")?,
                                v("час"),
                                v("часа"),
                                v("часов"),
                            ])?,
                        ],
                    )?
                }
            }],
        )?,
    )?;

    if s.get("minute")?.truth()? {
        s.set(
            "minutes",
            s.get("_number")?
                .call(vec![s.get("minute")?, v(true)])?
                .m("replace", vec![v("одна"), v("одну")])?,
        )?;

        s.set(
            "result",
            op(
                "iadd",
                vec![
                    s.get("result")?,
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![op("add", vec![v(" "), s.get("minutes")?])?, v(" ")],
                            )?,
                            s.get("_plural")?.call(vec![
                                s.get("minute")?,
                                v("минуту"),
                                v("минуты"),
                                v("минут"),
                            ])?,
                        ],
                    )?,
                ],
            )?,
        )?;
    }
    Ok(Flow::Return(s.get("result")?))
}

fn handle_spoken(s: Scope) -> Body {
    s.set("groups", list(vec![])?)?;

    s.set("left", s.get("limit")?)?;

    for item in s.get("days")?.items()? {
        s.set("day", item?)?;
        s.set(
            "events",
            s.get("day")?
                .at(v("events"))?
                .at(slice(none(), s.get("left")?, none())?)?,
        )?;

        if !(s.get("events")?.truth()?) {
            continue;
        }
        s.set("prefix", v(""))?;

        if op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("days")?])?, v(1i64)],
        )?
        .truth()?
        {
            s.set(
                "date",
                s.get("datetime")?
                    .m("fromisoformat", vec![s.get("day")?.at(v("date"))?])?,
            )?;

            s.set(
                "prefix",
                combine(vec![
                    format_field(s.get("day")?.at(v("weekday"))?, "", v(""))?,
                    v(", "),
                    format_field(
                        s.get("_day_words")?
                            .call(vec![s.get("date")?.attr("day")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("MONTHS")?
                            .at(op("sub", vec![s.get("date")?.attr("month")?, v(1i64)])?)?,
                        "",
                        v(""),
                    )?,
                    v(". "),
                ])?,
            )?;
        }
        let _ = s.get("groups")?.m(
            "append",
            vec![op(
                "add",
                vec![
                    s.get("prefix")?,
                    v("; ").m(
                        "join",
                        vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("events")?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("e", item?)?;
                                    io.emit(combine(vec![
                                        format_field(s.get("e")?.at(v("label"))?, "", v(""))?,
                                        v(", "),
                                        format_field(
                                            s.get("_clock")?
                                                .call(vec![s.get("e")?.at(v("time"))?])?,
                                            "",
                                            v(""),
                                        )?,
                                    ])?)
                                    .await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }],
                    )?,
                ],
            )?],
        )?;
        s.set(
            "left",
            op(
                "isub",
                vec![s.get("left")?, s.get("len")?.call(vec![s.get("events")?])?],
            )?,
        )?;
    }
    s.set(
        "extra",
        op(
            "sub",
            vec![
                s.get("sum")?.call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("days")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("d", item?)?;
                            io.emit(s.get("len")?.call(vec![s.get("d")?.at(v("events"))?])?)
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?,
                s.get("limit")?,
            ],
        )?,
    )?;

    if op("gt", vec![s.get("extra")?, v(0i64)])?.truth()? {
        let _ = s.get("groups")?.m(
            "append",
            vec![op(
                "add",
                vec![v("И ещё "), {
                    if op("lt", vec![s.get("extra")?, v(100i64)])?.truth()? {
                        combine(vec![
                            format_field(
                                s.get("_number")?.call(vec![s.get("extra")?])?,
                                "",
                                v(""),
                            )?,
                            v(" "),
                            format_field(
                                s.get("_plural")?.call(vec![
                                    s.get("extra")?,
                                    v("событие"),
                                    v("события"),
                                    v("событий"),
                                ])?,
                                "",
                                v(""),
                            )?,
                        ])?
                    } else {
                        v("больше девяноста девяти событий")
                    }
                }],
            )?],
        )?;
    }
    Ok(Flow::Return(v(". ").m("join", vec![s.get("groups")?])?))
}
