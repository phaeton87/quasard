use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "schedule_followup.single_unit" => finish(handle_single_unit(s)),
        "schedule_followup._seconds" => finish(handle_seconds(s)),
        "schedule_followup._clock" => finish(handle_clock(s)),
        "schedule_followup.parse_change" => finish(handle_parse_change(s)),
        "schedule_followup.fingerprint" => finish(handle_fingerprint(s)),
        "schedule_followup.remember" => finish(handle_remember(s)),
        "schedule_followup.reply" => finish(handle_reply(s)),
        _ => Err(unknown(name)),
    }
}

// Only inherit a unit explicitly heard once in the preceding request.
fn handle_single_unit(s: Scope) -> Body {
    s.set(
        "units",
        s.get("_UNIT")?.m(
            "findall",
            vec![
                s.get("interval_words")?
                    .call(vec![s.get("normal")?.call(vec![s.get("source")?])?])?,
            ],
        )?,
    )?;

    return Ok(Flow::Return({
        if op(
            "eq",
            vec![s.get("len")?.call(vec![s.get("units")?])?, v(1i64)],
        )?
        .truth()?
        {
            s.get("units")?.at(v(0i64))?
        } else {
            v("")
        }
    }));
    Ok(Flow::Next)
}

fn handle_seconds(s: Scope) -> Body {
    if (!(s.get("body")?.truth()?)
        || s.get("re")?
            .m(
                "search",
                vec![v("\\b(?:минус|или|либо|не)\\b|[-−]|\\bи$"), s.get("body")?],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if (s.get("unit")?.truth()? && !(s.get("_UNIT")?.m("search", vec![s.get("body")?])?.truth()?)) {
        s.set("body", {
            let value = s
                .get("corrected_interval")?
                .call(vec![s.get("body")?, s.get("unit")?])?;
            if value.truth()? {
                value
            } else {
                s.get("body")?
            }
        })?;
    }
    {
        let [part0, part1] = s
            .get("interval_from")?
            .call(vec![op("add", vec![v("через "), s.get("body")?])?])?
            .unpack()?;
        s.set("seconds", part0)?;
        s.set("rest", part1)?;
    }
    return Ok(Flow::Return({
        if (s.get("seconds")?.truth()? && !(s.get("rest")?.m("strip", vec![])?.truth()?)) {
            s.get("seconds")?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_clock(s: Scope) -> Body {
    // A new clock reading keeps the date of the original request, even across midnight.
    if !(s
        .get("re")?
        .m(
            "match",
            vec![
                v("(?:сегодня |завтра |послезавтра )?(?:в |на |к |без |пол|четверть )"),
                s.get("body")?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("re")?
        .m(
            "search",
            vec![v("\\b(?:через|минус|или|либо|не)\\b"), s.get("body")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1, part2] = s
            .get("when")?
            .call(vec![s.get("body")?, s.get("now")?, s.get("zone")?])?
            .unpack()?;
        s.set("parsed", part0)?;
        s.set("rec", part1)?;
        s.set("rest", part2)?;
    }
    if (!(s.get("parsed")?.truth()?) || s.get("rest")?.truth()? || s.get("rec")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    if s.get("_DATE")?.m("search", vec![s.get("body")?])?.truth()? {
        return Ok(Flow::Return(s.get("parsed")?));
    }
    s.set("tz", s.get("ZoneInfo")?.call(vec![s.get("zone")?])?)?;

    s.set(
        "clock",
        s.get("datetime")?
            .m("fromtimestamp", vec![s.get("parsed")?, s.get("tz")?])?,
    )?;

    s.set(
        "original",
        s.get("datetime")?
            .m("fromtimestamp", vec![s.get("due")?, s.get("tz")?])?,
    )?;

    return Ok(Flow::Return(
        s.get("original")?
            .attr("replace")?
            .kw(
                vec![],
                vec![
                    ("hour", s.get("clock")?.attr("hour")?),
                    ("minute", s.get("clock")?.attr("minute")?),
                    ("second", v(0i64)),
                    ("microsecond", v(0i64)),
                ],
            )?
            .m("timestamp", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_parse_change(s: Scope) -> Body {
    s.set(
        "t",
        s.get("normal")?
            .call(vec![s.get("raw")?])?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    s.set(
        "t",
        v(" ").m(
            "join",
            vec![
                s.get("re")?
                    .m("sub", vec![v("(?<!\\d),|,(?!\\d)"), v(" "), s.get("t")?])?
                    .m("split", vec![])?,
            ],
        )?,
    )?;

    if s.bind(
        "inverted",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:давай )?(раньше|позже|попозже|пораньше) на (.+)"),
                s.get("t")?,
            ],
        )?,
    )?
    .truth()?
    {
        s.set(
            "t",
            combine(vec![
                v("на "),
                format_field(s.get("inverted")?.at(v(2i64))?, "", v(""))?,
                v(" "),
                format_field(s.get("inverted")?.at(v(1i64))?, "", v(""))?,
            ])?,
        )?;
    }
    if s.get("_READ")?.m("fullmatch", vec![s.get("t")?])?.truth()? {
        return Ok(Flow::Return(s.get("Change")?.call(vec![v("read")])?));
    }
    if s.bind(
        "question",
        s.get("_WHEN")?.m("fullmatch", vec![s.get("t")?])?,
    )?
    .truth()?
    {
        s.set(
            "required",
            dict(vec![
                (v("разбудишь"), v("alarm")),
                (v("напомнишь"), v("reminder")),
            ])?
            .m("get", vec![s.get("question")?.at(v(1i64))?])?,
        )?;

        return Ok(Flow::Return({
            if (s.get("required")?.is(none())
                || op("eq", vec![s.get("required")?, s.get("job")?.at(v("kind"))?])?.truth()?)
            {
                s.get("Change")?.call(vec![v("due")])?
            } else {
                none()
            }
        }));
    }
    if (op("eq", vec![s.get("job")?.at(v("kind"))?, v("alarm")])?.truth()?
        && s.get("_ALARM_TIME")?
            .m("fullmatch", vec![s.get("t")?])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Change")?.call(vec![v("due")])?));
    }
    s.set(
        "adjust",
        s.get("_ADJUST")?.m("fullmatch", vec![s.get("t")?])?,
    )?;

    s.set("shift", s.get("_SHIFT")?.m("fullmatch", vec![s.get("t")?])?)?;

    if (s.get("raw")?.has(v("?"))?
        && ((s.get("adjust")?.truth()?
            && s.get("_seconds")?
                .call(vec![s.get("adjust")?.at(v(2i64))?])?
                .truth()?)
            || s.get("shift")?.truth()?))
    {
        return Ok(Flow::Return(s.get("Change")?.call(vec![v("question")])?));
    }
    if s.get("re")?
        .m("search", vec![v("[?«»\"“”]|[.]{2}|…"), s.get("raw")?])?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("shift")?.truth()? {
        s.set(
            "seconds",
            s.get("_seconds")?
                .call(vec![s.get("shift")?.at(v(1i64))?])?,
        )?;

        if s.get("seconds")?.truth()? {
            return Ok(Flow::Return(s.get("Change")?.call(vec![v("shift"), {
                if s.get("shift")?.at(v(2i64))?.has(v("раньше"))? {
                    op("neg", vec![s.get("seconds")?])?
                } else {
                    s.get("seconds")?
                }
            }])?));
        }
    }
    if s.get("adjust")?.truth()? {
        // Do not appropriate a follow-up about a note, shopping or another domain.
        if s.bind(
            "seconds",
            s.get("_seconds")?
                .call(vec![s.get("adjust")?.at(v(2i64))?])?,
        )?
        .truth()?
        {
            s.set(
                "less",
                v(
                    tuple(vec![v("минус"), v("убавь"), v("сократи"), v("уменьши")])?
                        .has(s.get("adjust")?.at(v(1i64))?)?,
                ),
            )?;

            return Ok(Flow::Return(s.get("Change")?.call(vec![v("shift"), {
                if s.get("less")?.truth()? {
                    op("neg", vec![s.get("seconds")?])?
                } else {
                    s.get("seconds")?
                }
            }])?));
        }
        if (s
            .get("_UNIT")?
            .m("search", vec![s.get("adjust")?.at(v(2i64))?])?
            .truth()?
            && s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:не|нет|передумала?)\\b"),
                        s.get("adjust")?.at(v(2i64))?,
                    ],
                )?
                .truth()?)
        {
            return Ok(Flow::Return(s.get("Change")?.call(vec![v("withdrawn")])?));
        }
    }
    if s.bind(
        "contrast",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:нет )?не ((?:в|на|через) .+?) а ((?:в|на|через) .+)"),
                s.get("t")?,
            ],
        )?,
    )?
    .truth()?
    {
        {
            let [part0, part1] = s.get("contrast")?.m("groups", vec![])?.unpack()?;
            s.set("old", part0)?;
            s.set("body", part1)?;
        }
        if (s.get("old")?.m("startswith", vec![v("в ")])?.truth()?
            && op("ne", vec![s.get("job")?.at(v("kind"))?, v("timer")])?.truth()?)
        {
            s.set(
                "matches",
                op(
                    "eq",
                    vec![
                        s.get("_clock")?.call(vec![
                            s.get("old")?,
                            s.get("job")?.at(v("due"))?,
                            s.get("now")?,
                            s.get("zone")?,
                        ])?,
                        s.get("job")?.at(v("due"))?,
                    ],
                )?,
            )?;
        } else {
            s.set(
                "previous",
                s.get("_seconds")?.call(vec![
                    s.get("old")?
                        .m("split", vec![v(" "), v(1i64)])?
                        .at(v(1i64))?,
                    s.get("unit")?,
                ])?,
            )?;

            // Compare the stated interval, independent of how long the timer has run.
            s.set("scheduled", {
                let value = s.get("job")?.at(v("remaining"))?;
                if value.truth()? {
                    value
                } else {
                    op(
                        "sub",
                        vec![s.get("job")?.at(v("due"))?, s.get("job")?.at(v("created"))?],
                    )?
                }
            })?;

            s.set("matches", {
                let value = s.get("previous")?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = op("eq", vec![s.get("job")?.at(v("status"))?, v("active")])?;
                        if !value.truth()? {
                            value
                        } else {
                            op(
                                "lt",
                                vec![
                                    s.get("abs")?.call(vec![op(
                                        "sub",
                                        vec![s.get("scheduled")?, s.get("previous")?],
                                    )?])?,
                                    v(0.25f64),
                                ],
                            )?
                        }
                    }
                }
            })?;
        }
        if !(s.get("matches")?.truth()?) {
            return Ok(Flow::Return(s.get("Change")?.call(vec![v("mismatch")])?));
        }
    } else {
        if s.bind("lead", s.get("_CORRECT")?.m("match", vec![s.get("t")?])?)?
            .truth()?
        {
            s.set(
                "body",
                s.get("t")?
                    .at(slice(s.get("lead")?.m("end", vec![])?, none(), none())?)?,
            )?;
        } else {
            return Ok(Flow::Return(none()));
        }
    }
    s.set("relative", {
        let value = s.get("body")?.m("startswith", vec![v("через ")])?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("body")?.m("startswith", vec![v("на ")])?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = op("eq", vec![s.get("job")?.at(v("kind"))?, v("timer")])?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("unit")?
                        }
                    }
                }
            }
        }
    })?;

    if s.get("relative")?.truth()? {
        s.set(
            "duration",
            s.get("body")?
                .m("split", vec![v(" "), v(1i64)])?
                .at(v(1i64))?,
        )?;

        s.set(
            "seconds",
            s.get("_seconds")?
                .call(vec![s.get("duration")?, s.get("unit")?])?,
        )?;

        if s.get("seconds")?.truth()? {
            return Ok(Flow::Return(s.get("Change")?.call(vec![
                v("reset"),
                s.get("seconds")?,
                {
                    let value = s.get("single_unit")?.call(vec![s.get("duration")?])?;
                    if value.truth()? {
                        value
                    } else {
                        {
                            if s.get("corrected_interval")?
                                .call(vec![s.get("duration")?, s.get("unit")?])?
                                .truth()?
                            {
                                s.get("unit")?
                            } else {
                                v("")
                            }
                        }
                    }
                },
            ])?));
        }
    }
    if (s.get("body")?.m("startswith", vec![v("на ")])?.truth()?
        && s.get("_seconds")?
            .call(vec![s.get("body")?.at(slice(v(3i64), none(), none())?)?])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Change")?.call(vec![v("unclear")])?));
    }
    if (op("ne", vec![s.get("job")?.at(v("kind"))?, v("timer")])?.truth()?
        && s.bind(
            "stamp",
            s.get("_clock")?.call(vec![
                s.get("body")?,
                s.get("job")?.at(v("due"))?,
                s.get("now")?,
                s.get("zone")?,
            ])?,
        )?
        .truth()?)
    {
        return Ok(Flow::Return(s.get("Change")?.call(vec![
            v("clock"),
            op("sub", vec![s.get("stamp")?, s.get("now")?])?,
        ])?));
    }
    if (s
        .get("re")?
        .m(
            "fullmatch",
            vec![v("(?:через|на|в)(?: [\\w :]+)?"), s.get("body")?],
        )?
        .truth()?
        && (s
            .get("re")?
            .m(
                "search",
                vec![
                    v("\\d|\\b(?:минут\\w*|час\\w*|секунд\\w*)\\b"),
                    s.get("body")?,
                ],
            )?
            .truth()?
            || s.get("corrected_interval")?
                .call(vec![
                    s.get("body")?.m("partition", vec![v(" ")])?.at(v(2i64))?,
                    v("минут"),
                ])?
                .truth()?))
    {
        return Ok(Flow::Return(s.get("Change")?.call(vec![v("unclear")])?));
    }
    Ok(Flow::Return(none()))
}

fn handle_fingerprint(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("repr")?
                        .call(vec![s.get("tuple")?.call(vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = tuple(vec![
                                v("id"),
                                v("kind"),
                                v("status"),
                                v("label"),
                                v("due"),
                                v("remaining"),
                                v("recurrence"),
                                v("payload"),
                            ])?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("k", item?)?;
                                    io.emit(s.get("job")?.at(s.get("k")?)?).await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }])?])?
                        .m("encode", vec![])?,
                ],
            )?
            .m("hexdigest", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_remember(s: Scope) -> Body {
    s.set(
        "job",
        s.get("store")?
            .m("job", vec![s.get("job_id")?, s.get("device")?])?,
    )?;

    if (!(s.get("job")?.truth()?)
        || !tuple(vec![v("timer"), v("reminder"), v("alarm")])?
            .has(s.get("job")?.at(v("kind"))?)?
        || op("ne", vec![s.get("job")?.at(v("recurrence"))?, v("{}")])?.truth()?
        || (op("ne", vec![s.get("job")?.at(v("status"))?, v("active")])?.truth()?
            && !(op("eq", vec![s.get("job")?.at(v("kind"))?, v("timer")])?.truth()?
                && op("eq", vec![s.get("job")?.at(v("status"))?, v("paused")])?.truth()?)))
    {
        let _ = s
            .get("store")?
            .attr("set_context")?
            .kw(vec![s.get("device")?], vec![("job_id", s.get("job_id")?)])?;
        return Ok(Flow::Return(none()));
    }
    let _ = s.get("store")?.attr("set_context")?.kw(
        vec![s.get("device")?],
        vec![
            ("job_id", s.get("job_id")?),
            ("dialog", s.get("dialog")?),
            ("ts", s.get("now")?),
            (
                "schedule_focus",
                s.get("fingerprint")?.call(vec![s.get("job")?])?,
            ),
            ("schedule_unit", s.get("unit")?),
            (
                "corrections",
                s.get("list")?.call(vec![s.get("events")?])?.at(slice(
                    op("neg", vec![v(8i64)])?,
                    none(),
                    none(),
                )?)?,
            ),
        ],
    )?;
    Ok(Flow::Next)
}

fn handle_reply(s: Scope) -> Body {
    s.set("ctx", s.get("store")?.m("context", vec![s.get("device")?])?)?;

    if !(s.get("ctx")?.m("get", vec![v("schedule_focus")])?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "job",
        s.get("store")?.m(
            "job",
            vec![s.get("ctx")?.at(v("job_id"))?, s.get("device")?],
        )?,
    )?;

    if (op(
        "ne",
        vec![s.get("ctx")?.m("get", vec![v("dialog")])?, s.get("dialog")?],
    )?
    .truth()?
        || !({
            let left = v(0i64);
            let right = op("sub", vec![s.get("now")?, s.get("ctx")?.at(v("ts"))?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("ttl")?;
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
        || !(s.get("job")?.truth()?)
        || op(
            "ne",
            vec![
                s.get("fingerprint")?.call(vec![s.get("job")?])?,
                s.get("ctx")?.at(v("schedule_focus"))?,
            ],
        )?
        .truth()?
        || (op("eq", vec![s.get("job")?.at(v("status"))?, v("active")])?.truth()?
            && op("le", vec![s.get("job")?.at(v("due"))?, s.get("now")?])?.truth()?))
    {
        let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
        return Ok(Flow::Return(none()));
    }
    s.set(
        "change",
        s.get("parse_change")?.call(vec![
            s.get("raw")?,
            s.get("job")?,
            s.get("ctx")?.at(v("schedule_unit"))?,
            s.get("now")?,
            s.get("zone")?,
        ])?,
    )?;

    s.set(
        "legacy",
        s.get("re")?.m(
            "match",
            vec![
                v("^(?:еще|добавь еще|продли на|сократи на)\\b"),
                s.get("normal")?.call(vec![s.get("raw")?])?,
            ],
        )?,
    )?;

    if (!(s.get("change")?.truth()?)
        || (!(s.get("dialog")?.truth()?)
            && !(s.get("legacy")?.truth()?
                && op("eq", vec![s.get("change")?.attr("kind")?, v("shift")])?.truth()?)))
    {
        // Keep the existing selection for explicit management and bare resume only.
        if (!(s.get("re")?.m("fullmatch",vec![v("продолжи|возобнови"),s.get("normal")?.call(vec![s.get("raw")?])?])?.truth()?) && !(s.get("re")?.m("match",vec![v("^(?:продолжи|приостанови|отмени|сократи|продли|увеличь|поставь на паузу) (?:таймер|будильник|напоминание)\\b"),s.get("normal")?.call(vec![s.get("raw")?])?])?.truth()?)){
let _ = s.get("store")?.m("set_context",vec![s.get("device")?])?;

}
        return Ok(Flow::Return(none()));
    }
    if op("eq", vec![s.get("change")?.attr("kind")?, v("mismatch")])?.truth()? {
        return Ok(Flow::Return(v(
            "Предыдущее время не совпало. Повтори команду целиком.",
        )));
    }
    if op("eq", vec![s.get("change")?.attr("kind")?, v("withdrawn")])?.truth()? {
        let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
        return Ok(Flow::Return(v("Хорошо, время не меняю.")));
    }
    if op("eq", vec![s.get("change")?.attr("kind")?, v("unclear")])?.truth()? {
        return Ok(Flow::Return(v(
            "Время не меняла. Уточни, например «лучше через десять минут».",
        )));
    }
    s.set(
        "paused",
        op("eq", vec![s.get("job")?.at(v("status"))?, v("paused")])?,
    )?;

    s.set("remaining", {
        if s.get("paused")?.truth()? {
            s.get("job")?.at(v("remaining"))?
        } else {
            op("sub", vec![s.get("job")?.at(v("due"))?, s.get("now")?])?
        }
    })?;

    if (op("eq", vec![s.get("change")?.attr("kind")?, v("due")])?.truth()?
        && !(s.get("paused")?.truth()?))
    {
        s.set(
            "title",
            dict(vec![
                (v("timer"), v("Таймер")),
                (v("alarm"), v("Будильник")),
                (v("reminder"), v("Напоминание")),
            ])?
            .at(s.get("job")?.at(v("kind"))?)?,
        )?;

        if (op("eq", vec![s.get("job")?.at(v("kind"))?, v("reminder")])?.truth()?
            || (op("eq", vec![s.get("job")?.at(v("kind"))?, v("timer")])?.truth()?
                && op("ne", vec![s.get("job")?.at(v("label"))?, v("таймер")])?.truth()?))
        {
            s.set(
                "title",
                op(
                    "iadd",
                    vec![
                        s.get("title")?,
                        op(
                            "add",
                            vec![
                                op("add", vec![v(" «"), s.get("job")?.at(v("label"))?])?,
                                v("»"),
                            ],
                        )?,
                    ],
                )?,
            )?;
        }
        s.set("tz", s.get("ZoneInfo")?.call(vec![s.get("zone")?])?)?;

        s.set(
            "due",
            s.get("datetime")?.m(
                "fromtimestamp",
                vec![s.get("job")?.at(v("due"))?, s.get("tz")?],
            )?,
        )?;

        s.set(
            "days",
            op(
                "sub",
                vec![
                    s.get("due")?.m("date", vec![])?,
                    s.get("datetime")?
                        .m("fromtimestamp", vec![s.get("now")?, s.get("tz")?])?
                        .m("date", vec![])?,
                ],
            )?
            .attr("days")?,
        )?;

        s.set(
            "stamp",
            s.get("say_due")?
                .call(vec![s.get("job")?.at(v("due"))?, s.get("zone")?])?,
        )?;

        if s.get("due")?.attr("second")?.truth()? {
            s.set(
                "stamp",
                op(
                    "iadd",
                    vec![
                        s.get("stamp")?,
                        op(
                            "add",
                            vec![
                                v(" "),
                                s.get("say_duration")?
                                    .call(vec![s.get("due")?.attr("second")?])?,
                            ],
                        )?,
                    ],
                )?,
            )?;
        } else {
            if !(s.get("due")?.attr("minute")?.truth()?) {
                s.set(
                    "stamp",
                    s.get("stamp")?.m("removesuffix", vec![v(" ноль минут")])?,
                )?;
            }
        }
        if tuple(vec![v(0i64), v(1i64), v(2i64)])?.has(s.get("days")?)? {
            s.set(
                "day",
                tuple(vec![v("сегодня"), v("завтра"), v("послезавтра")])?.at(s.get("days")?)?,
            )?;

            return Ok(Flow::Return(combine(vec![
                format_field(s.get("title")?, "", v(""))?,
                v(" сработает "),
                format_field(s.get("day")?, "", v(""))?,
                v(" "),
                format_field(
                    s.get("stamp")?
                        .m("split", vec![v(", "), v(1i64)])?
                        .at(op("neg", vec![v(1i64)])?)?,
                    "",
                    v(""),
                )?,
                v("."),
            ])?));
        }
        return Ok(Flow::Return(combine(vec![
            format_field(s.get("title")?, "", v(""))?,
            v(". Дата и время — "),
            format_field(s.get("stamp")?, "", v(""))?,
            v("."),
        ])?));
    }
    s.set("key", {
        if s.get("event")?.truth()? {
            s.get("hashlib")?
                .m(
                    "sha256",
                    vec![
                        combine(vec![
                            format_field(s.get("event")?, "", v(""))?,
                            v("\u{0000}"),
                            format_field(s.get("normal")?.call(vec![s.get("raw")?])?, "", v(""))?,
                        ])?
                        .m("encode", vec![])?,
                    ],
                )?
                .m("hexdigest", vec![])?
        } else {
            none()
        }
    })?;

    s.set("events", s.get("ctx")?.at(v("corrections"))?)?;

    if (tuple(vec![v("shift"), v("reset"), v("clock")])?.has(s.get("change")?.attr("kind")?)?
        && !s.get("events")?.has(s.get("key")?)?)
    {
        s.set("remaining", {
            if op("eq", vec![s.get("change")?.attr("kind")?, v("shift")])?.truth()? {
                op(
                    "add",
                    vec![s.get("remaining")?, s.get("change")?.attr("seconds")?],
                )?
            } else {
                s.get("change")?.attr("seconds")?
            }
        })?;

        if !({
            let left = v(0i64);
            let right = s.get("remaining")?;
            if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("_MAX")?;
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
        {
            return Ok(Flow::Return(v(
                "Время не меняла. Назови другой срок, который ещё не прошёл.",
            )));
        }
        if !(s
            .get("store")?
            .m(
                "retime",
                vec![
                    s.get("job")?,
                    op("add", vec![s.get("now")?, s.get("remaining")?])?,
                    s.get("remaining")?,
                ],
            )?
            .truth()?)
        {
            let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
            return Ok(Flow::Return(v(
                "Задание уже изменилось. Время оставила как есть.",
            )));
        }
        s.set("unit", {
            if op("eq", vec![s.get("change")?.attr("kind")?, v("shift")])?.truth()? {
                s.get("ctx")?.at(v("schedule_unit"))?
            } else {
                s.get("change")?.attr("unit")?
            }
        })?;

        let _ = s.get("remember")?.call(vec![
            s.get("store")?,
            s.get("device")?,
            s.get("job")?.at(v("id"))?,
            s.get("dialog")?,
            s.get("now")?,
            s.get("unit")?,
            op(
                "add",
                vec![s.get("events")?, {
                    if s.get("key")?.truth()? {
                        list(vec![s.get("key")?])?
                    } else {
                        list(vec![])?
                    }
                }],
            )?,
        ])?;
    }
    s.set("prefix", {
        if op("eq", vec![s.get("change")?.attr("kind")?, v("question")])?.truth()? {
            v("Время не меняла. ")
        } else {
            v("")
        }
    })?;

    if op("eq", vec![s.get("job")?.at(v("kind"))?, v("timer")])?.truth()? {
        s.set(
            "title",
            op(
                "add",
                vec![v("Таймер"), {
                    if op("ne", vec![s.get("job")?.at(v("label"))?, v("таймер")])?.truth()? {
                        op("add", vec![v(" "), s.get("job")?.at(v("label"))?])?
                    } else {
                        v("")
                    }
                }],
            )?,
        )?;

        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![op("add", vec![s.get("prefix")?, s.get("title")?])?, {
                                        if s.get("paused")?.truth()? {
                                            v(" на паузе.")
                                        } else {
                                            v(".")
                                        }
                                    }],
                                )?,
                                v(" Осталось "),
                            ],
                        )?,
                        s.get("say_duration")?.call(vec![s.get("remaining")?])?,
                    ],
                )?,
                v("."),
            ],
        )?));
    }
    s.set("title", {
        if op("eq", vec![s.get("job")?.at(v("kind"))?, v("alarm")])?.truth()? {
            v("Будильник")
        } else {
            op(
                "add",
                vec![
                    op(
                        "add",
                        vec![v("Напоминание «"), s.get("job")?.at(v("label"))?],
                    )?,
                    v("»"),
                ],
            )?
        }
    })?;

    if tuple(vec![v("read"), v("question")])?.has(s.get("change")?.attr("kind")?)? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                op("add", vec![s.get("prefix")?, s.get("title")?])?,
                                v(". Осталось "),
                            ],
                        )?,
                        s.get("say_duration")?.call(vec![s.get("remaining")?])?,
                    ],
                )?,
                v("."),
            ],
        )?));
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    op("add", vec![s.get("title")?, v(" ")])?,
                    s.get("say_due")?.call(vec![
                        op("add", vec![s.get("now")?, s.get("remaining")?])?,
                        s.get("zone")?,
                    ])?,
                ],
            )?,
            v("."),
        ],
    )?));
    Ok(Flow::Next)
}
