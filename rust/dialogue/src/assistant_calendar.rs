use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "assistant_calendar.today_events" => task(io.clone(), handle_today_events(s, io)),
        _ => Err(unknown(name)),
    }
}

async fn handle_today_events(s: Scope, io: Events) -> Body {
    match (match async {
        if !(s
            .get("url")?
            .m("startswith", vec![v("https://")])?
            .truth()?)
        {
            return Ok(Flow::Return(v(
                "Ссылка календаря должна начинаться с HTTPS.",
            )));
        }
        s.set("Calendar", s.import("icalendar", 0, "Calendar")?)?;
        s.set(
            "recurring_ical_events",
            s.import("recurring_ical_events", 0, "")?,
        )?;
        {
            let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
                vec![],
                vec![("timeout", v(8i64)), ("follow_redirects", v(true))],
            )?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("c", entered)?;
                s.set(
                    "response",
                    io.wait(s.get("c")?.m("get", vec![s.get("url")?])?).await?,
                )?;

                let _ = s.get("response")?.m("raise_for_status", vec![])?;
                if op(
                    "gt",
                    vec![
                        s.get("len")?
                            .call(vec![s.get("response")?.attr("content")?])?,
                        v(2000000i64),
                    ],
                )?
                .truth()?
                {
                    return Ok(Flow::Return(v("Файл календаря слишком большой.")));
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
        s.set("zone", s.get("ZoneInfo")?.call(vec![s.get("tz")?])?)?;

        s.set(
            "start",
            {
                let value = s.get("now")?;
                if value.truth()? {
                    value
                } else {
                    s.get("datetime")?.m("now", vec![s.get("zone")?])?
                }
            }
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
        )?;

        s.set(
            "start",
            op(
                "iadd",
                vec![
                    s.get("start")?,
                    s.get("timedelta")?
                        .kw(vec![], vec![("days", s.get("offset_days")?)])?,
                ],
            )?,
        )?;

        s.set(
            "end",
            op(
                "add",
                vec![
                    s.get("start")?,
                    s.get("timedelta")?
                        .kw(vec![], vec![("days", s.get("span_days")?)])?,
                ],
            )?,
        )?;

        s.set(
            "events",
            s.get("recurring_ical_events")?
                .m(
                    "of",
                    vec![
                        s.get("Calendar")?
                            .m("from_ical", vec![s.get("response")?.attr("content")?])?,
                    ],
                )?
                .m("between", vec![s.get("start")?, s.get("end")?])?,
        )?;

        s.set("titles", list(vec![])?)?;

        for item in s.get("events")?.items()? {
            s.set("event", item?)?;
            s.set("when", s.get("event")?.m("decoded", vec![v("DTSTART")])?)?;

            if s.get("isinstance")?
                .call(vec![s.get("when")?, s.get("datetime")?])?
                .truth()?
            {
                s.set("local", {
                    if s.get("when")?.attr("tzinfo")?.truth()? {
                        s.get("when")?.m("astimezone", vec![s.get("zone")?])?
                    } else {
                        s.get("when")?
                            .attr("replace")?
                            .kw(vec![], vec![("tzinfo", s.get("zone")?)])?
                    }
                })?;

                s.set("stamp", s.get("local")?.m("strftime", vec![v("%H:%M")])?)?;

                if s.get("spoken")?.truth()? {
                    s.set("stamp", s.get("_clock")?.call(vec![s.get("stamp")?])?)?;
                }
            } else {
                s.set(
                    "local",
                    s.get("datetime")?.m(
                        "combine",
                        vec![
                            s.get("when")?,
                            s.get("datetime")?.attr("min")?.m("time", vec![])?,
                            s.get("zone")?,
                        ],
                    )?,
                )?;

                s.set("stamp", v("весь день"))?;
            }
            if op("lt", vec![s.get("local")?, s.get("start")?])?.truth()? {
                {
                    let [part0, part1] =
                        tuple(vec![s.get("start")?, v("продолжается")])?.unpack()?;
                    s.set("local", part0)?;
                    s.set("stamp", part1)?;
                }
            }
            if op("gt", vec![s.get("span_days")?, v(1i64)])?.truth()? {
                s.set(
                    "stamp",
                    combine(vec![
                        format_field(
                            s.get("_day_words")?
                                .call(vec![s.get("local")?.attr("day")?])?,
                            "",
                            v(""),
                        )?,
                        v(" "),
                        format_field(
                            s.get("MONTHS")?
                                .at(op("sub", vec![s.get("local")?.attr("month")?, v(1i64)])?)?,
                            "",
                            v(""),
                        )?,
                        v(", "),
                        format_field(s.get("stamp")?, "", v(""))?,
                    ])?,
                )?;
            }
            let _ = s.get("titles")?.m(
                "append",
                vec![tuple(vec![
                    s.get("local")?.m("timestamp", vec![])?,
                    op(
                        "add",
                        vec![
                            op("add", vec![s.get("stamp")?, v(": ")])?,
                            s.get("str")?.call(vec![
                                s.get("event")?.m("get", vec![v("SUMMARY"), v("Событие")])?,
                            ])?,
                        ],
                    )?,
                ])?],
            )?;
        }
        if !(s.get("label")?.truth()?) {
            s.set(
                "label",
                dict(vec![
                    (v(0i64), v("сегодня")),
                    (v(1i64), v("завтра")),
                    (v(2i64), v("послезавтра")),
                ])?
                .m(
                    "get",
                    vec![
                        s.get("offset_days")?,
                        combine(vec![
                            format_field(
                                s.get("_day_words")?
                                    .call(vec![s.get("start")?.attr("day")?])?,
                                "",
                                v(""),
                            )?,
                            v(" "),
                            format_field(
                                s.get("MONTHS")?.at(op(
                                    "sub",
                                    vec![s.get("start")?.attr("month")?, v(1i64)],
                                )?)?,
                                "",
                                v(""),
                            )?,
                        ])?,
                    ],
                )?,
            )?;
        }
        if !(s.get("titles")?.truth()?) {
            return Ok(Flow::Return(combine(vec![
                v("В календаре на "),
                format_field(s.get("label")?, "", v(""))?,
                v(" событий нет."),
            ])?));
        }
        s.set("tail", {
            if op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("titles")?])?, v(8i64)],
            )?
            .truth()?
            {
                v(". Есть и другие события.")
            } else {
                v("")
            }
        })?;

        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        combine(vec![
                            v("Календарь на "),
                            format_field(s.get("label")?, "", v(""))?,
                            v(": "),
                        ])?,
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s
                                    .get("sorted")?
                                    .call(vec![s.get("titles")?])?
                                    .at(slice(none(), v(8i64), none())?)?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        {
                                            let [part0, part1] = item?.unpack()?;
                                            s.set("_", part0)?;
                                            s.set("title", part1)?;
                                        }
                                        io.emit(s.get("title")?).await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                    ],
                )?,
                s.get("tail")?,
            ],
        )?));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            return Ok(Flow::Return(v(
                "Личный календарь сейчас прочитать не удалось.",
            )));
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}
