use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "timer_controls.valid_label" => finish(handle_valid_label(s)),
        "timer_controls._name_options" => finish(handle_name_options(s)),
        "timer_controls._ask_name" => finish(handle_ask_name(s)),
        "timer_controls._seconds" => finish(handle_seconds(s)),
        "timer_controls._group_shift" => finish(handle_group_shift(s)),
        "timer_controls.correct_dative" => finish(handle_correct_dative(s)),
        "timer_controls._change" => finish(handle_change(s)),
        "timer_controls._parse" => finish(handle_parse(s)),
        "timer_controls._target" => finish(handle_target(s)),
        "timer_controls._ordinal" => finish(handle_ordinal(s)),
        "timer_controls._matches" => finish(handle_matches(s)),
        "timer_controls._name_stems" => finish(handle_name_stems(s)),
        "timer_controls._for_name" => finish(handle_for_name(s)),
        "timer_controls._remaining" => finish(handle_remaining(s)),
        "timer_controls._name" => finish(handle_name(s)),
        "timer_controls._description" => finish(handle_description(s)),
        "timer_controls._select" => finish(handle_select(s)),
        "timer_controls._filtered" => finish(handle_filtered(s)),
        "timer_controls._next_event" => finish(handle_next_event(s)),
        "timer_controls._signature" => finish(handle_signature(s)),
        "timer_controls._affected" => finish(handle_affected(s)),
        "timer_controls._except_prompt" => finish(handle_except_prompt(s)),
        "timer_controls.receipt" => finish(handle_receipt(s)),
        "timer_controls.respond" => finish(handle_respond(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_valid_label(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = op(
            "le",
            vec![s.get("len")?.call(vec![s.get("label")?])?, v(48i64)],
        )?;
        if !value.truth()? {
            value
        } else {
            {
                let value = s.get("re")?.m(
                    "fullmatch",
                    vec![v("[а-яa-z]+(?:[ -][а-яa-z]+){0,2}"), s.get("label")?],
                )?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = v(!(s
                            .get("_RESERVED")?
                            .m("search", vec![s.get("label")?])?
                            .truth()?));
                        if !value.truth()? {
                            value
                        } else {
                            {
                                let value = v(!(s
                                    .get("_UNCERTAIN")?
                                    .m("search", vec![s.get("label")?])?
                                    .truth()?));
                                if !value.truth()? {
                                    value
                                } else {
                                    v(!(s
                                        .get("any")?
                                        .call(vec![{
                                            let s_gen = s.get("_rust_iter")?;
                                            let source = s.get("label")?.m("split", vec![])?;
                                            let s = s.child()?;
                                            let io = Events::default();
                                            let job = task(io.clone(), async move {
                                                for item in source.items()? {
                                                    s.set("word", item?)?;
                                                    io.emit(v(s
                                                        .get("_NUMBERS")?
                                                        .has(s.get("word")?)?))
                                                        .await?;
                                                }
                                                Ok(Flow::Next)
                                            })?;
                                            s_gen.call(vec![job])?
                                        }])?
                                        .truth()?))
                                }
                            }
                        }
                    }
                }
            }
        }
    }));
    Ok(Flow::Next)
}

fn handle_name_options(s: Scope) -> Body {
    // A genitive can sound like a plural. Do not silently replace a new name.
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("[а-я]{2,}(?:[гкхшщжч]и|[бвдзлмнпрстфц]ы)"),
                s.get("label")?,
            ],
        )?
        .truth()?
    {
        s.set(
            "other",
            op(
                "add",
                vec![
                    s.get("label")?
                        .at(slice(none(), op("neg", vec![v(1i64)])?, none())?)?,
                    v("а"),
                ],
            )?,
        )?;

        if s.get("valid_label")?.call(vec![s.get("other")?])?.truth()? {
            return Ok(Flow::Return(tuple(vec![s.get("other")?, s.get("label")?])?));
        }
    }
    Ok(Flow::Return(tuple(vec![])?))
}

fn handle_ask_name(s: Scope) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    if !(s.get("dialog")?.truth()?) {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Уточни номер таймера и новое имя командой «переименуй».",
        )])?));
    }
    let _ = s.get("store")?.attr("set_context")?.kw(
        vec![s.get("device")?],
        vec![
            ("pending", v("timer_choice")),
            ("action", v("name_choice")),
            ("dialog", s.get("dialog")?),
            ("ts", s.get("now")?),
            ("snapshot", s.get("_signature")?.call(vec![s.get("jobs")?])?),
            ("target", s.get("target")?),
            ("options", s.get("options")?),
        ],
    )?;
    return Ok(Flow::Return(s.get("Reply")?.call(vec![
        combine(vec![
            v("Как назвать таймер, «"),
            format_field(s.get("options")?.at(v(0i64))?, "", v(""))?,
            v("» или «"),
            format_field(s.get("options")?.at(v(1i64))?, "", v(""))?,
            v("»? Скажи нужное слово."),
        ])?,
        v(true),
    ])?));
    Ok(Flow::Next)
}

fn handle_seconds(s: Scope) -> Body {
    s.set(
        "body",
        s.get("body")?
            .m("removeprefix", vec![v("еще ")])?
            .m("removeprefix", vec![v("на ")])?,
    )?;

    if s.get("re")?
        .m("search", vec![v("[-−]|\\bминус\\b"), s.get("body")?])?
        .truth()?
    {
        return Ok(Flow::Return(none()));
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

fn handle_group_shift(s: Scope) -> Body {
    // Both word orders require an explicit group and a complete interval.
    // An exception, a range, or a second action invalidates the whole phrase.
    s.set(
        "subtract",
        v(tuple(vec![v("сократи"), v("уменьши"), v("убавь"), v("убери")])?.has(s.get("verb")?)?),
    )?;

    // Spoken «у всех таймеров» can lose its case ending in ASR. The
    // determiner, timer noun, operation and interval must still be explicit.
    s.set(
        "body",
        s.get("body")?.m(
            "replace",
            vec![v("у каждого таймера"), v("у всех таймеров")],
        )?,
    )?;

    for item in s.get("_GROUPS")?.items()? {
        {
            let [part0, part1, part2, part3] = item?.unpack()?;
            s.set("status", part0)?;
            s.set("direct", part1)?;
            s.set("dative", part2)?;
            s.set("other", part3)?;
        }
        s.set("extra", {
            if s.get("subtract")?.truth()? {
                op(
                    "add",
                    vec![v("у "), s.get("other")?.m("format", vec![v("(?:ов|ах)")])?],
                )?
            } else {
                op("add", vec![v("(?:ко? )?"), s.get("dative")?])?
            }
        })?;

        s.set(
            "target",
            combine(vec![
                v("(?:"),
                format_field(s.get("direct")?, "", v(""))?,
                v("|на "),
                format_field(s.get("other")?.m("format", vec![v("ах")])?, "", v(""))?,
                v("|"),
                format_field(s.get("extra")?, "", v(""))?,
                v(")"),
            ])?,
        )?;

        s.set(
            "match",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    op(
                        "add",
                        vec![
                            op("add", vec![s.get("target")?, v(" (.+)|(.+?) ")])?,
                            s.get("target")?,
                        ],
                    )?,
                    s.get("body")?,
                ],
            )?,
        )?;

        if !(s.get("match")?.truth()?) {
            continue;
        }
        s.set("amount", {
            let value = s.get("match")?.at(v(1i64))?;
            if value.truth()? {
                value
            } else {
                s.get("match")?.at(v(2i64))?
            }
        })?;

        s.set(
            "each",
            s.get("re")?
                .m("sub", vec![v("^(?:на )?по "), v(""), s.get("amount")?])?,
        )?;

        if op("ne", vec![s.get("each")?, s.get("amount")?])?.truth()? {
            s.set(
                "amount",
                dict(vec![
                    (v("минуте"), v("минуту")),
                    (v("секунде"), v("секунду")),
                    (v("часу"), v("час")),
                ])?
                .m("get", vec![s.get("each")?, s.get("each")?])?,
            )?;
        }
        if !(s
            .get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:не|или|либо|кроме|минус)\\b|\\bи$"),
                    s.get("amount")?,
                ],
            )?
            .truth()?)
        {
            if s.bind("seconds", s.get("_seconds")?.call(vec![s.get("amount")?])?)?
                .truth()?
            {
                return Ok(Flow::Return(s.get("Request")?.kw(
                    vec![v("shift_all"), s.get("status")?],
                    vec![("delta", {
                        if s.get("subtract")?.truth()? {
                            op("neg", vec![s.get("seconds")?])?
                        } else {
                            s.get("seconds")?
                        }
                    })],
                )?));
            }
        }
    }
    Ok(Flow::Return(s.get("Request")?.call(vec![v("clarify")])?))
}

// Only recover «таймерам» when both quantifiers and a complete interval agree.
fn handle_correct_dative(s: Scope) -> Body {
    if (!s.get("text")?.m("lower", vec![])?.has(v("таймером"))?
        || s.get("_UNCERTAIN")?
            .m("search", vec![s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    s.set(
        "fixed",
        s.get("re")?.attr("sub")?.kw(
            vec![v("(?<=\\bвсем )таймером\\b"), v("таймерам"), s.get("text")?],
            vec![("flags", s.get("re")?.attr("I")?)],
        )?,
    )?;

    if (op("ne", vec![s.get("fixed")?, s.get("text")?])?.truth()?
        && s.bind(
            "m",
            s.get("_CHANGE")?.m(
                "fullmatch",
                vec![s.get("normal")?.call(vec![s.get("fixed")?])?],
            )?,
        )?
        .truth()?)
    {
        if (s
            .get("re")?
            .m("search", vec![v("\\bпо "), s.get("m")?.at(v(2i64))?])?
            .truth()?
            && op(
                "eq",
                vec![
                    s.get("_group_shift")?
                        .call({
                            let mut args = Vec::new();
                            for item in s.get("m")?.m("groups", vec![])?.items()? {
                                args.push(item?);
                            }
                            args
                        })?
                        .attr("action")?,
                    v("shift_all"),
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("fixed")?));
        }
    }
    Ok(Flow::Return(s.get("text")?))
}

fn handle_change(s: Scope) -> Body {
    // The interval must be contiguous and complete, so a choice number is never added to it.
    s.set("sign", {
        if tuple(vec![v("сократи"), v("уменьши"), v("убавь"), v("убери")])?.has(s.get("verb")?)?
        {
            op("neg", vec![v(1i64)])?
        } else {
            v(1i64)
        }
    })?;

    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(.+?) (?:к|ко|с|у) (.+)"), s.get("body")?],
        )?,
    )?
    .truth()?
    {
        s.set(
            "seconds",
            s.get("_seconds")?.call(vec![s.get("m")?.at(v(1i64))?])?,
        )?;

        if s.get("seconds")?.truth()? {
            return Ok(Flow::Return(s.get("Request")?.call(vec![
                v("shift"),
                s.get("m")?.at(v(2i64))?,
                op("mul", vec![s.get("sign")?, s.get("seconds")?])?,
            ])?));
        }
    }
    s.set(
        "words",
        s.get("re")?
            .m("sub", vec![v("^(?:к|ко|у) "), v(""), s.get("body")?])?
            .m("split", vec![])?,
    )?;

    for item in s
        .get("range")?
        .call(vec![
            s.get("max")?.call(vec![
                v(1i64),
                op(
                    "sub",
                    vec![s.get("len")?.call(vec![s.get("words")?])?, v(12i64)],
                )?,
            ])?,
            s.get("len")?.call(vec![s.get("words")?])?,
        ])?
        .items()?
    {
        s.set("i", item?)?;
        if s.bind(
            "seconds",
            s.get("_seconds")?.call(vec![v(" ").m(
                "join",
                vec![s.get("words")?.at(slice(s.get("i")?, none(), none())?)?],
            )?])?,
        )?
        .truth()?
        {
            return Ok(Flow::Return(s.get("Request")?.call(vec![
                v("shift"),
                v(" ").m(
                    "join",
                    vec![s.get("words")?.at(slice(none(), s.get("i")?, none())?)?],
                )?,
                op("mul", vec![s.get("sign")?, s.get("seconds")?])?,
            ])?));
        }
    }
    Ok(Flow::Return(none()))
}

fn handle_parse(s: Scope) -> Body {
    if s.get("re")?.m("fullmatch",vec![v("какой таймер (?:сработает|прозвенит|закончится) (?:последним|позже всех)|(?:когда|во сколько|через сколько) (?:сработает|прозвенит|закончится) последний таймер|сколько(?: времени)? осталось до последнего таймера"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(s.get("Request")?.call(vec![v("last")])?));

}
    if s.get("re")?.m("fullmatch",vec![v("сколько(?: времени)? осталось (?:на каждом таймере|у каждого таймера|на всех таймерах)"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(s.get("Request")?.call(vec![v("list")])?));

}
    if s.get("re")?.m("fullmatch",vec![v("сколько(?: сейчас| у меня)? (?:работающих|запущенных) таймеров|сколько таймеров (?:идут|работают)"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(s.get("Request")?.call(vec![v("count"),v("running")])?));

}
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("сколько(?: сейчас| у меня)? приостановленных таймеров"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?.call(vec![v("count"), v("paused")])?,
        ));
    }
    if s.get("_ALARM")?
        .m("fullmatch", vec![s.get("t")?])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("alarm")])?));
    }
    if s.get("_REMINDER")?
        .m("fullmatch", vec![s.get("t")?])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("reminder")])?));
    }
    // A misheard prohibition must never be treated as an affirmative command.
    if s.get("re")?
        .m(
            "fullmatch",
            vec![v("нет меня (?:все )?таймер(?:ы|а)?(?: .+)?"), s.get("t")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("clarify")])?));
    }
    for item in tuple(vec![
        tuple(vec![s.get("_NEXT")?, v("next")])?,
        tuple(vec![s.get("_PAUSED")?, v("paused")])?,
        tuple(vec![s.get("_RUNNING")?, v("running")])?,
        tuple(vec![s.get("_PAUSE_ALL")?, v("pause_all")])?,
        tuple(vec![s.get("_RESUME_ALL")?, v("resume_all")])?,
    ])?
    .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("pattern", part0)?;
            s.set("action", part1)?;
        }
        if s.get("pattern")?
            .m("fullmatch", vec![s.get("t")?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("Request")?.call(vec![s.get("action")?])?,
            ));
        }
    }
    // A qualifier, self-correction or incomplete group instruction must never
    // become a new timer, a single named timer or a player command.
    if s.get("re")?.m("match",vec![v("^(?:поставь(?: на паузу)?|приостанови|продолж[иу]|продолжай|возобнови|запусти|сними(?: с паузы)?) (?:все )?(?:(?:приостановленные|активные|запущенные|работающие) )?таймеры\\b"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(s.get("Request")?.call(vec![v("clarify")])?));

}
    if s.get("_LIST")?.m("fullmatch", vec![s.get("t")?])?.truth()? {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("list")])?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("сколько(?: сейчас| у меня)? таймеров(?: сейчас)? на паузе"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?.call(vec![v("count"), v("paused")])?,
        ));
    }
    if s.get("_COUNT")?
        .m("fullmatch", vec![s.get("t")?])?
        .truth()?
    {
        s.set("running", {
            let value = v(s.get("t")?.m("split", vec![])?.has(v("активных"))?);
            if value.truth()? {
                value
            } else {
                s.get("t")?.m(
                    "endswith",
                    vec![tuple(vec![v(" работает"), v(" запущено")])?],
                )?
            }
        })?;

        return Ok(Flow::Return(s.get("Request")?.call(vec![v("count"), {
            if s.get("running")?.truth()? {
                v("running")
            } else {
                v("")
            }
        }])?));
    }
    s.set(
        "has_timer",
        s.get("_TIMER")?.m("search", vec![s.get("t")?])?,
    )?;

    if (!(s.get("has_timer")?.truth()?) && !(s.get("offered")?.truth()?)) {
        return Ok(Flow::Return(none()));
    }
    if s.get("_STATUS")?
        .m("fullmatch", vec![s.get("t")?])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("list")])?));
    }
    if s.bind("m", s.get("_RENAME")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        {
            let [part0, part1] = tuple(vec![
                {
                    let value = s.get("m")?.at(v(1i64))?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("m")?.at(v(3i64))?
                    }
                },
                {
                    let value = s.get("m")?.at(v(2i64))?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("m")?.at(v(4i64))?
                    }
                },
            ])?
            .unpack()?;
            s.set("target", part0)?;
            s.set("label", part1)?;
        }
        if (!(s.get("_target")?.call(vec![s.get("target")?])?.truth()?)
            || !(s.get("valid_label")?.call(vec![s.get("label")?])?.truth()?)
            || (s.get("m")?.at(v(3i64))?.truth()?
                && !(s
                    .get("_ordinal")?
                    .call(vec![s.get("_target")?.call(vec![s.get("target")?])?])?
                    .truth()?)))
        {
            return Ok(Flow::Return(s.get("Request")?.call(vec![v("clarify")])?));
        }
        return Ok(Flow::Return(s.get("Request")?.kw(
            vec![v("rename"), s.get("target")?],
            vec![("label", s.get("label")?)],
        )?));
    }
    if s.get("t")?
        .m("startswith", vec![v("переименуй ")])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("clarify")])?));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:как называется|как назван|какое название у|назови имя) (.+)"),
                s.get("t")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("name"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![v("(?:отмени|удали|выключи) все таймеры"), s.get("t")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("all")])?));
    }
    if s.bind("m", s.get("_READ")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("read"), {
            let value = s.get("m")?.at(v(1i64))?;
            if value.truth()? { value } else { v("") }
        }])?));
    }
    if s.bind("m", s.get("_DUE")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("due"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(таймер(?: .+?)?) сколько(?: еще| времени)? осталось"),
                s.get("t")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("read"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind("m", s.get("_CANCEL")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("cancel"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind("m", s.get("_RESUME")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![
            v("resume"),
            {
                let value = s.get("m")?.at(v(1i64))?;
                if value.truth()? {
                    value
                } else {
                    s.get("m")?.at(v(2i64))?
                }
            },
        ])?));
    }
    if s.bind("m", s.get("_PAUSE")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("pause"), {
            let value = s.get("m")?.at(v(1i64))?;
            if value.truth()? {
                value
            } else {
                {
                    let value = s.get("m")?.at(v(2i64))?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("m")?.at(v(3i64))?
                    }
                }
            }
        }])?));
    }
    if s.bind("m", s.get("_CHANGE")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        if s.get("t")?
            .m(
                "startswith",
                vec![tuple(vec![
                    v("добавь в "),
                    v("добавь дело "),
                    v("добавь заметку "),
                ])?],
            )?
            .truth()?
        {
            return Ok(Flow::Return(none()));
        }
        if s.get("re")?.m("search",vec![v("\\b(?:все|всем|всех|каждый|каждому|каждого) (?:\\w+ )?таймер(?:ы|ам|ов|ах|у|а|ом)?\\b"),s.get("m")?.at(v(2i64))?])?.truth()?{
return Ok(Flow::Return(s.get("_group_shift")?.call({
let mut args=Vec::new();for item in s.get("m")?.m("groups",vec![])?.items()?{args.push(item?);}args
})?));

}
        return Ok(Flow::Return(s.get("_change")?.call({
            let mut args = Vec::new();
            for item in s.get("m")?.m("groups", vec![])?.items()? {
                args.push(item?);
            }
            args
        })?));
    }
    Ok(Flow::Return(none()))
}

fn handle_target(s: Scope) -> Body {
    s.set(
        "text",
        s.get("text")?.m("removeprefix", vec![v("только ")])?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:таймер[ауе]?|таймером)(?: под названием| с названием)?(?: |$)"),
                v(""),
                s.get("text")?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(
        s.get("re")?
            .m(
                "sub",
                vec![v(" (?:таймер[ауе]?|вариант)$"), v(""), s.get("text")?],
            )?
            .m("removeprefix", vec![v("номер ")])?
            .m("removeprefix", vec![v("вариант ")])?,
    ));
    Ok(Flow::Next)
}

fn handle_ordinal(s: Scope) -> Body {
    return Ok(Flow::Return({
        if s.get("re")?
            .m("fullmatch", vec![v("\\d{1,3}"), s.get("target")?])?
            .truth()?
        {
            s.get("int")?.call(vec![s.get("target")?])?
        } else {
            s.get("_NUMBERS")?.m("get", vec![s.get("target")?])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_matches(s: Scope) -> Body {
    // A name may itself sound like a number or a duration. Never silently
    // choose one interpretation if it points to a different job.
    s.set("number", s.get("_ordinal")?.call(vec![s.get("target")?])?)?;

    s.set("seconds", {
        if s.get("target")?.m("startswith", vec![v("на ")])?.truth()? {
            s.get("_seconds")?.call(vec![s.get("target")?])?
        } else {
            none()
        }
    })?;

    return Ok(Flow::Return({
        let source = s.get("enumerate")?.call(vec![s.get("jobs")?, v(1i64)])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("i", part0)?;
                s.set("j", part1)?;
            }
            if !(op("eq", vec![s.get("i")?, s.get("number")?])?.truth()?
                || op(
                    "eq",
                    vec![
                        s.get("normal")?.call(vec![s.get("j")?.at(v("label"))?])?,
                        s.get("target")?,
                    ],
                )?
                .truth()?
                || (s.get("seconds")?.truth()?
                    && op(
                        "lt",
                        vec![
                            s.get("abs")?.call(vec![op(
                                "sub",
                                vec![
                                    {
                                        let value = s.get("j")?.at(v("remaining"))?;
                                        if value.truth()? {
                                            value
                                        } else {
                                            op(
                                                "sub",
                                                vec![
                                                    s.get("j")?.at(v("due"))?,
                                                    s.get("j")?.at(v("created"))?,
                                                ],
                                            )?
                                        }
                                    },
                                    s.get("seconds")?,
                                ],
                            )?])?,
                            v(0.25f64),
                        ],
                    )?
                    .truth()?))
            {
                continue;
            }
            out.m("append", vec![s.get("j")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_name_stems(s: Scope) -> Body {
    s.set(
        "endings",
        dict(vec![
            (v("а"), tuple(vec![v(""), v("о")])?),
            (v("я"), tuple(vec![v("й"), v("ь"), v("е")])?),
            (v("ы"), tuple(vec![v("а")])?),
            (v("и"), tuple(vec![v("а"), v("я"), v("ь")])?),
        ])?,
    )?;

    return Ok(Flow::Return({
        let source = s.get("endings")?.m(
            "get",
            vec![
                s.get("word")?.at(op("neg", vec![v(1i64)])?)?,
                tuple(vec![])?,
            ],
        )?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("tail", item?)?;
            out.m(
                "add",
                vec![op(
                    "add",
                    vec![
                        s.get("word")?
                            .at(slice(none(), op("neg", vec![v(1i64)])?, none())?)?,
                        s.get("tail")?,
                    ],
                )?],
            )?;
        }
        out
    }));
    Ok(Flow::Next)
}

// Match «для чая» only in a question. Exact names take priority.
fn handle_for_name(s: Scope) -> Body {
    if !(s
        .bind(
            "m",
            s.get("re")?.m(
                "fullmatch",
                vec![v("(?:для|до) ([а-я]+)"), s.get("target")?],
            )?,
        )?
        .truth()?)
    {
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set("word", s.get("m")?.at(v(1i64))?)?;

    s.set("direct", {
        let source = s.get("jobs")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("j", item?)?;
            if !(op(
                "eq",
                vec![
                    s.get("normal")?.call(vec![s.get("j")?.at(v("label"))?])?,
                    s.get("word")?,
                ],
            )?
            .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("j")?])?;
        }
        out
    })?;

    if s.get("direct")?.truth()? {
        return Ok(Flow::Return(s.get("direct")?));
    }
    s.set("stems", s.get("_name_stems")?.call(vec![s.get("word")?])?)?;

    return Ok(Flow::Return({
        let source = s.get("jobs")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("j", item?)?;
            if !(s
                .get("stems")?
                .has(s.get("normal")?.call(vec![s.get("j")?.at(v("label"))?])?)?)
            {
                continue;
            }
            out.m("append", vec![s.get("j")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_remaining(s: Scope) -> Body {
    return Ok(Flow::Return({
        if op("eq", vec![s.get("job")?.at(v("status"))?, v("paused")])?.truth()? {
            s.get("job")?.at(v("remaining"))?
        } else {
            s.get("max")?.call(vec![
                v(0i64),
                op("sub", vec![s.get("job")?.at(v("due"))?, s.get("now")?])?,
            ])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_name(s: Scope) -> Body {
    return Ok(Flow::Return({
        if op(
            "eq",
            vec![
                s.get("normal")?.call(vec![s.get("job")?.at(v("label"))?])?,
                v("таймер"),
            ],
        )?
        .truth()?
        {
            v("Таймер")
        } else {
            op("add", vec![v("Таймер "), s.get("job")?.at(v("label"))?])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_description(s: Scope) -> Body {
    if tuple(vec![v("ringing"), v("notifying")])?.has(s.get("job")?.at(v("status"))?)? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                s.get("_name")?.call(vec![s.get("job")?])?,
                v(" уже сработал"),
            ],
        )?));
    }
    s.set("paused", {
        if op("eq", vec![s.get("job")?.at(v("status"))?, v("paused")])?.truth()? {
            v(" на паузе.")
        } else {
            v(".")
        }
    })?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    op(
                        "add",
                        vec![s.get("_name")?.call(vec![s.get("job")?])?, s.get("paused")?],
                    )?,
                    v(" Осталось "),
                ],
            )?,
            s.get("say_duration")?.call(vec![
                s.get("_remaining")?
                    .call(vec![s.get("job")?, s.get("now")?])?,
            ])?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_select(s: Scope) -> Body {
    if op("eq", vec![s.get("action")?, v("paused")])?.truth()? {
        return Ok(Flow::Return({
            let source = s.get("jobs")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("j", item?)?;
                if !(op("eq", vec![s.get("j")?.at(v("status"))?, v("paused")])?.truth()?) {
                    continue;
                }
                out.m("append", vec![s.get("j")?])?;
            }
            out
        }));
    }
    return Ok(Flow::Return({
        let source = s.get("jobs")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("j", item?)?;
            if !(op("eq", vec![s.get("j")?.at(v("status"))?, v("active")])?.truth()?
                && op("gt", vec![s.get("j")?.at(v("due"))?, s.get("now")?])?.truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("j")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_filtered(s: Scope) -> Body {
    s.set(
        "selected",
        s.get("_select")?
            .call(vec![s.get("jobs")?, s.get("action")?, s.get("now")?])?,
    )?;

    if op("eq", vec![s.get("action")?, v("paused")])?.truth()? {
        if !(s.get("selected")?.truth()?) {
            return Ok(Flow::Return(v("Таймеров на паузе нет.")));
        }
    } else {
        if !(s.get("selected")?.truth()?) {
            return Ok(Flow::Return(v("Сейчас ни один таймер не идёт.")));
        }
        if tuple(vec![v("next"), v("last")])?.has(s.get("action")?)? {
            // The store orders by due time. Report every tie, never pick a
            // follow-up target silently when several timers finish together.
            s.set(
                "due",
                s.get("selected")?
                    .at({
                        if op("eq", vec![s.get("action")?, v("last")])?.truth()? {
                            op("neg", vec![v(1i64)])?
                        } else {
                            v(0i64)
                        }
                    })?
                    .at(v("due"))?,
            )?;

            s.set("first", {
                let source = s.get("selected")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("j", item?)?;
                    if !(op("eq", vec![s.get("j")?.at(v("due"))?, s.get("due")?])?.truth()?) {
                        continue;
                    }
                    out.m("append", vec![s.get("_name")?.call(vec![s.get("j")?])?])?;
                }
                out
            })?;

            s.set("verb", {
                if op(
                    "eq",
                    vec![s.get("len")?.call(vec![s.get("first")?])?, v(1i64)],
                )?
                .truth()?
                {
                    v("сработает")
                } else {
                    v("сработают")
                }
            })?;

            s.set("when", {
                if s.get("clock")?.truth()? {
                    s.get("say_due")?.call(vec![s.get("due")?, s.get("tz")?])?
                } else {
                    op(
                        "add",
                        vec![
                            v("через "),
                            s.get("say_duration")?.kw(
                                vec![op("sub", vec![s.get("due")?, s.get("now")?])?],
                                vec![("accusative", v(true))],
                            )?,
                        ],
                    )?
                }
            })?;

            return Ok(Flow::Return(combine(vec![
                format_field(v(", ").m("join", vec![s.get("first")?])?, "", v(""))?,
                v(" "),
                format_field(s.get("verb")?, "", v(""))?,
                v(" "),
                format_field(s.get("when")?, "", v(""))?,
                v("."),
            ])?));
        }
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            v(". ").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("selected")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("j", item?)?;
                            io.emit(
                                s.get("_description")?
                                    .call(vec![s.get("j")?, s.get("now")?])?,
                            )
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?,
            v("."),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_next_event(s: Scope) -> Body {
    s.set(
        "jobs",
        s.get("store")?.m(
            "jobs",
            vec![
                s.get("device")?,
                tuple(vec![s.get("kind")?])?,
                tuple(vec![v("active")])?,
            ],
        )?,
    )?;

    s.set("upcoming", {
        let source = s.get("jobs")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("j", item?)?;
            if !(op("gt", vec![s.get("j")?.at(v("due"))?, s.get("now")?])?.truth()?) {
                continue;
            }
            out.m("append", vec![s.get("j")?])?;
        }
        out
    })?;

    if !(s.get("upcoming")?.truth()?) {
        return Ok(Flow::Return({
            if op("eq", vec![s.get("kind")?, v("alarm")])?.truth()? {
                v("Предстоящих будильников нет.")
            } else {
                v("Предстоящих напоминаний нет.")
            }
        }));
    }
    s.set("due", s.get("upcoming")?.at(v(0i64))?.at(v("due"))?)?;

    if s.get("relative")?.truth()? {
        s.set(
            "when",
            op(
                "add",
                vec![
                    v("через "),
                    s.get("say_duration")?.kw(
                        vec![op("sub", vec![s.get("due")?, s.get("now")?])?],
                        vec![("accusative", v(true))],
                    )?,
                ],
            )?,
        )?;
    } else {
        s.set("zone", s.get("ZoneInfo")?.call(vec![s.get("tz")?])?)?;

        s.set(
            "local",
            s.get("datetime")?
                .m("fromtimestamp", vec![s.get("due")?, s.get("zone")?])?,
        )?;

        s.set(
            "days",
            op(
                "sub",
                vec![
                    s.get("local")?.m("date", vec![])?,
                    s.get("datetime")?
                        .m("fromtimestamp", vec![s.get("now")?, s.get("zone")?])?
                        .m("date", vec![])?,
                ],
            )?
            .attr("days")?,
        )?;

        s.set(
            "when",
            s.get("say_due")?.call(vec![s.get("due")?, s.get("tz")?])?,
        )?;

        if tuple(vec![v(0i64), v(1i64)])?.has(s.get("days")?)? {
            s.set(
                "when",
                op(
                    "add",
                    vec![
                        {
                            if op("eq", vec![s.get("days")?, v(0i64)])?.truth()? {
                                v("сегодня ")
                            } else {
                                v("завтра ")
                            }
                        },
                        s.get("when")?.m("partition", vec![v(", ")])?.at(v(2i64))?,
                    ],
                )?,
            )?;
        }
        if s.get("local")?.attr("second")?.truth()? {
            s.set(
                "when",
                op(
                    "iadd",
                    vec![
                        s.get("when")?,
                        op(
                            "add",
                            vec![
                                v(" "),
                                s.get("say_duration")?
                                    .call(vec![s.get("local")?.attr("second")?])?,
                            ],
                        )?,
                    ],
                )?,
            )?;
        }
    }
    if op("eq", vec![s.get("kind")?, v("alarm")])?.truth()? {
        return Ok(Flow::Return(combine(vec![
            v("Ближайший будильник прозвенит "),
            format_field(s.get("when")?, "", v(""))?,
            v("."),
        ])?));
    }
    s.set(
        "labels",
        v(", ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("upcoming")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("j", item?)?;
                        if !(op("eq", vec![s.get("j")?.at(v("due"))?, s.get("due")?])?.truth()?) {
                            continue;
                        }
                        io.emit(op(
                            "add",
                            vec![
                                op("add", vec![v("«"), s.get("j")?.at(v("label"))?])?,
                                v("»"),
                            ],
                        )?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?,
    )?;

    return Ok(Flow::Return(combine(vec![
        v("Напомню "),
        format_field(s.get("when")?, "", v(""))?,
        v(" — "),
        format_field(s.get("labels")?, "", v(""))?,
        v("."),
    ])?));
    Ok(Flow::Next)
}

fn handle_signature(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("repr")?
                        .call(vec![{
                            let source = s.get("jobs")?;
                            let s = s.child()?;
                            let out = list(vec![])?;
                            for item in source.items()? {
                                s.set("j", item?)?;
                                out.m(
                                    "append",
                                    vec![tuple(vec![
                                        s.get("j")?.at(v("created"))?,
                                        s.get("schedule_followup")?
                                            .m("fingerprint", vec![s.get("j")?])?,
                                    ])?],
                                )?;
                            }
                            out
                        }])?
                        .m("encode", vec![])?,
                ],
            )?
            .m("hexdigest", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_affected(s: Scope) -> Body {
    s.set(
        "active",
        s.get("_select")?
            .call(vec![s.get("jobs")?, v("running"), s.get("now")?])?,
    )?;

    s.set("paused", {
        let source = s
            .get("_select")?
            .call(vec![s.get("jobs")?, v("paused"), s.get("now")?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("j", item?)?;
            if !(op("gt", vec![s.get("j")?.at(v("remaining"))?, v(0i64)])?.truth()?) {
                continue;
            }
            out.m("append", vec![s.get("j")?])?;
        }
        out
    })?;

    if (op("eq", vec![s.get("req")?.attr("action")?, v("pause_all")])?.truth()?
        || op("eq", vec![s.get("req")?.attr("target")?, v("active")])?.truth()?)
    {
        return Ok(Flow::Return(s.get("active")?));
    }
    if (op("eq", vec![s.get("req")?.attr("action")?, v("resume_all")])?.truth()?
        || op("eq", vec![s.get("req")?.attr("target")?, v("paused")])?.truth()?)
    {
        return Ok(Flow::Return(s.get("paused")?));
    }
    return Ok(Flow::Return(op(
        "add",
        vec![s.get("active")?, s.get("paused")?],
    )?));
    Ok(Flow::Next)
}

fn handle_except_prompt(s: Scope) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    {
        let [part0, part1, part2] = s.get("t")?.m("partition", vec![v(" кроме ")])?.unpack()?;
        s.set("base", part0)?;
        s.set("_", part1)?;
        s.set("word", part2)?;
    }
    s.set(
        "word",
        s.get("word")?.m("removeprefix", vec![v("таймера ")])?,
    )?;

    // As for an unqualified «продолжу», this can only open a question.
    // Preserve the exclusion through confirmation; never rewrite the utterance.
    s.set("req", {
        if op("eq", vec![s.get("base")?, v("продолжу все таймеры")])?.truth()? {
            s.get("Request")?.call(vec![v("resume_all")])?
        } else {
            s.get("_parse")?.call(vec![s.get("base")?, v(false)])?
        }
    })?;

    if (!(s.get("req")?.truth()?)
        || !tuple(vec![v("pause_all"), v("resume_all"), v("shift_all")])?
            .has(s.get("req")?.attr("action")?)?)
    {
        return Ok(Flow::Return(none()));
    }
    if (!(s.get("dialog")?.truth()?)
        || !(s
            .get("re")?
            .m("fullmatch", vec![v("[а-яa-z]{2,36}"), s.get("word")?])?
            .truth()?)
        || !(s.get("valid_label")?.call(vec![s.get("word")?])?.truth()?)
        || s.get("_UNCERTAIN")?
            .m(
                "search",
                vec![s.get("re")?.attr("sub")?.kw(
                    vec![v("\\bкроме\\b"), v(""), s.get("text")?],
                    vec![("count", v(1i64)), ("flags", s.get("re")?.attr("I")?)],
                )?],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
    }
    // Include exact AND inflected candidates. A collision must never silently
    // exclude a different timer. Irregular plurals cannot be derived by suffix.
    s.set("names", set(vec![s.get("word")?])?)?;

    let _ = s.get("names")?.m(
        "update",
        vec![s.get("_name_stems")?.call(vec![s.get("word")?])?],
    )?;
    if op("eq", vec![s.get("word")?, v("яиц")])?.truth()? {
        let _ = s.get("names")?.m("add", vec![v("яйца")])?;
    }
    s.set("matched", {
        let source = s.get("jobs")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("j", item?)?;
            if !(s
                .get("names")?
                .has(s.get("normal")?.call(vec![s.get("j")?.at(v("label"))?])?)?
                && s.get("valid_label")?
                    .call(vec![
                        s.get("normal")?.call(vec![s.get("j")?.at(v("label"))?])?,
                    ])?
                    .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("j")?])?;
        }
        out
    })?;

    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("matched")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Таймеры не меняла. Не удалось однозначно определить исключение.",
        )])?));
    }
    s.set("skip", s.get("matched")?.at(v(0i64))?)?;

    s.set("targets", {
        let source =
            s.get("_affected")?
                .call(vec![s.get("jobs")?, s.get("req")?, s.get("now")?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("j", item?)?;
            if !(op(
                "ne",
                vec![s.get("j")?.at(v("id"))?, s.get("skip")?.at(v("id"))?],
            )?
            .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("j")?.at(v("id"))?])?;
        }
        out
    })?;

    if !(s.get("targets")?.truth()?) {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Таймеры не меняла. Других подходящих таймеров нет.",
        )])?));
    }
    s.set(
        "verb",
        dict(vec![
            (v("pause_all"), v("Приостановить")),
            (v("resume_all"), v("Возобновить")),
            (v("shift_all"), {
                if op("gt", vec![s.get("req")?.attr("delta")?, v(0i64)])?.truth()? {
                    v("Продлить")
                } else {
                    v("Сократить")
                }
            }),
        ])?
        .at(s.get("req")?.attr("action")?)?,
    )?;

    s.set("amount", {
        if s.get("req")?.attr("delta")?.truth()? {
            op(
                "add",
                vec![
                    v(" на "),
                    s.get("say_duration")?.kw(
                        vec![s.get("abs")?.call(vec![s.get("req")?.attr("delta")?])?],
                        vec![("accusative", v(true))],
                    )?,
                ],
            )?
        } else {
            v("")
        }
    })?;

    s.set("n", s.get("len")?.call(vec![s.get("targets")?])?)?;

    s.set(
        "prompt",
        combine(vec![
            v("Таймеры не меняла. Пропущу таймер «"),
            format_field(s.get("skip")?.at(v("label"))?, "", v(""))?,
            v("». "),
            format_field(s.get("verb")?, "", v(""))?,
            v(" "),
            format_field(
                {
                    if op("lt", vec![s.get("n")?, v(100i64)])?.truth()? {
                        s.get("_number")?.call(vec![s.get("n")?])?
                    } else {
                        s.get("n")?
                    }
                },
                "",
                v(""),
            )?,
            v(" "),
            format_field(
                s.get("_plural")?.call(vec![
                    s.get("n")?,
                    v("таймер"),
                    v("таймера"),
                    v("таймеров"),
                ])?,
                "",
                v(""),
            )?,
            format_field(s.get("amount")?, "", v(""))?,
            v("?"),
        ])?,
    )?;

    let _ = s.get("store")?.attr("set_context")?.kw(
        vec![s.get("device")?],
        vec![
            ("pending", v("timer_choice")),
            ("dialog", s.get("dialog")?),
            ("ts", s.get("now")?),
            ("snapshot", s.get("_signature")?.call(vec![s.get("jobs")?])?),
            ("action", v("confirm_except")),
            ("operation", s.get("req")?.attr("action")?),
            ("target", s.get("req")?.attr("target")?),
            ("delta", s.get("req")?.attr("delta")?),
            ("skip", s.get("skip")?.at(v("id"))?),
            ("targets", s.get("targets")?),
            ("prompt", s.get("prompt")?),
        ],
    )?;
    return Ok(Flow::Return(
        s.get("Reply")?.call(vec![s.get("prompt")?, v(true)])?,
    ));
    Ok(Flow::Next)
}

fn handle_receipt(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("repr")?
                        .call(vec![tuple(vec![
                            s.get("device")?,
                            s.get("dialog")?,
                            s.get("event")?,
                            s.get("text")?,
                        ])?])?
                        .m("encode", vec![])?,
                ],
            )?
            .m("digest", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_respond(s: Scope) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set("store", s.get("assistant")?.attr("store")?)?;

    s.set(
        "t",
        s.get("t")?
            .m("removeprefix", vec![v("а ")])?
            .m("removeprefix", vec![v("давай ")])?,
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

    if (s.get("prior")?.truth()?
        && tuple(vec![
            v("нет"),
            v("отбой"),
            v("не надо"),
            v("не меняй"),
            v("отмена"),
            v("передумал"),
            v("передумала"),
            v("забудь"),
        ])?
        .has(s.get("t")?)?)
    {
        return Ok(Flow::Return(
            s.get("Reply")?.call(vec![v("Хорошо, таймеры не меняю.")])?,
        ));
    }
    s.set("repeat", {
        let value = s.get("prior")?;
        if !value.truth()? {
            value
        } else {
            v(tuple(vec![
                v("еще раз"),
                v("повтори"),
                v("повтори варианты"),
                v("повтори список"),
            ])?
            .has(s.get("t")?)?)
        }
    })?;

    if (s.get("t")?.has(v("таймером"))?
        && !(s
            .get("_UNCERTAIN")?
            .m("search", vec![s.get("text")?])?
            .truth()?))
    {
        s.set("t", s.get("correct_dative")?.call(vec![s.get("t")?])?)?;
    }
    s.set(
        "req",
        s.get("_parse")?.call(vec![
            s.get("t")?,
            s.get("bool")?.call(vec![s.get("prior")?])?,
        ])?,
    )?;

    s.set(
        "explicit",
        s.get("bool")?
            .call(vec![s.get("_TIMER")?.m("search", vec![s.get("t")?])?])?,
    )?;

    if (!(s.get("prior")?.truth()?) && !(s.get("req")?.truth()?)) {
        return Ok(Flow::Return(none()));
    }
    // Even an empty list or a failed lookup ends the previous selection.
    // Otherwise «первый» could play a movie, or «ещё минуту» edit an unrelated job.
    s.set("ctx", s.get("store")?.m("context", vec![s.get("device")?])?)?;

    if (tuple(vec![v("media_choice"), v("emby_episode")])?
        .has(s.get("ctx")?.m("get", vec![v("pending")])?)?
        || s.get("ctx")?.m("get", vec![v("schedule_focus")])?.truth()?)
    {
        let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
    }
    if (s.get("req")?.truth()?
        && tuple(vec![v("alarm"), v("reminder")])?.has(s.get("req")?.attr("action")?)?)
    {
        s.set(
            "relative",
            s.get("t")?.m(
                "startswith",
                vec![tuple(vec![v("через сколько"), v("сколько ")])?],
            )?,
        )?;

        return Ok(Flow::Return(s.get("Reply")?.call(vec![
            s.get("_next_event")?.call(vec![
                s.get("store")?,
                s.get("device")?,
                s.get("req")?.attr("action")?,
                s.get("now")?,
                s.get("assistant")?.attr("tz")?,
                s.get("relative")?,
            ])?,
        ])?));
    }
    s.set(
        "jobs",
        s.get("store")?.m(
            "jobs",
            vec![s.get("device")?, tuple(vec![v("timer"), v("pomodoro")])?],
        )?,
    )?;

    if (s.get("req")?.truth()? && s.get("_FILTERS")?.has(s.get("req")?.attr("action")?)?) {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![
            s.get("_filtered")?.call(vec![
                s.get("jobs")?,
                s.get("req")?.attr("action")?,
                s.get("now")?,
                s.get("assistant")?.attr("tz")?,
                s.get("t")?.m("startswith", vec![v("во сколько ")])?,
            ])?,
        ])?));
    }
    s.set("exclude_id", none())?;

    if (s.get("explicit")?.truth()? && s.get("t")?.has(v(" кроме "))?) {
        s.set(
            "question",
            s.get("_except_prompt")?.call(vec![
                s.get("store")?,
                s.get("device")?,
                s.get("jobs")?,
                s.get("text")?,
                s.get("t")?,
                s.get("dialog")?,
                s.get("now")?,
            ])?,
        )?;

        if s.get("question")?.truth()? {
            return Ok(Flow::Return(s.get("question")?));
        }
    }
    if (s.get("prior")?.truth()?
        && op(
            "eq",
            vec![s.get("prior")?.at(v("action"))?, v("confirm_except")],
        )?
        .truth()?)
    {
        if (s.get("repeat")?.truth()?
            || tuple(vec![v("да"), v("да подтверждаю"), v("подтверждаю")])?.has(s.get("t")?)?)
        {
            s.set(
                "req",
                s.get("Request")?.call(vec![
                    s.get("prior")?.at(v("operation"))?,
                    s.get("prior")?.at(v("target"))?,
                    s.get("prior")?.at(v("delta"))?,
                ])?,
            )?;

            s.set("exclude_id", s.get("prior")?.at(v("skip"))?)?;

            s.set("targets", {
                let source =
                    s.get("_affected")?
                        .call(vec![s.get("jobs")?, s.get("req")?, s.get("now")?])?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("j", item?)?;
                    if !(op("ne", vec![s.get("j")?.at(v("id"))?, s.get("exclude_id")?])?.truth()?) {
                        continue;
                    }
                    out.m("append", vec![s.get("j")?.at(v("id"))?])?;
                }
                out
            })?;

            if (!(s.get("dialog")?.truth()?)
                || op(
                    "ne",
                    vec![s.get("prior")?.at(v("dialog"))?, s.get("dialog")?],
                )?
                .truth()?
                || !({
                    let left = v(0i64);
                    let right = op("sub", vec![s.get("now")?, s.get("prior")?.at(v("ts"))?])?;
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
                || op(
                    "ne",
                    vec![
                        s.get("prior")?.at(v("snapshot"))?,
                        s.get("_signature")?.call(vec![s.get("jobs")?])?,
                    ],
                )?
                .truth()?
                || op(
                    "ne",
                    vec![s.get("prior")?.at(v("targets"))?, s.get("targets")?],
                )?
                .truth()?)
            {
                return Ok(Flow::Return(
                    s.get("Reply")?.call(vec![s.get("_CHANGED")?])?,
                ));
            }
            if s.get("_UNCERTAIN")?
                .m("search", vec![s.get("text")?])?
                .truth()?
            {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
            }
            if s.get("repeat")?.truth()? {
                let _ = s
                    .get("store")?
                    .attr("set_context")?
                    .kw(vec![s.get("device")?], vec![("", s.get("prior")?)])?;
                return Ok(Flow::Return(
                    s.get("Reply")?
                        .call(vec![s.get("prior")?.at(v("prompt"))?, v(true)])?,
                ));
            }
        } else {
            if !(s.get("explicit")?.truth()?) {
                return Ok(Flow::Return({
                    if s.get("req")?.truth()? {
                        s.get("Reply")?.call(vec![s.get("_REFUSE")?])?
                    } else {
                        none()
                    }
                }));
            } else {
                if !(s.get("req")?.truth()?) {
                    return Ok(Flow::Return(none()));
                }
            }
        }
        s.set("prior", none())?;
    }
    if (s.get("prior")?.truth()?
        && op(
            "eq",
            vec![s.get("prior")?.at(v("action"))?, v("confirm_resume")],
        )?
        .truth()?
        && (!(s.get("explicit")?.truth()?) || !(s.get("req")?.truth()?)))
    {
        if (tuple(vec![
            v("да"),
            v("возобнови"),
            v("да возобнови"),
            v("да продолжи"),
            v("продолжи"),
        ])?
        .has(s.get("t")?)?
            || s.get("repeat")?.truth()?)
        {
            if (!(s.get("dialog")?.truth()?)
                || op(
                    "ne",
                    vec![s.get("prior")?.at(v("dialog"))?, s.get("dialog")?],
                )?
                .truth()?
                || !({
                    let left = v(0i64);
                    let right = op("sub", vec![s.get("now")?, s.get("prior")?.at(v("ts"))?])?;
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
                || op(
                    "ne",
                    vec![
                        s.get("prior")?.at(v("snapshot"))?,
                        s.get("_signature")?.call(vec![s.get("jobs")?])?,
                    ],
                )?
                .truth()?)
            {
                return Ok(Flow::Return(
                    s.get("Reply")?.call(vec![s.get("_CHANGED")?])?,
                ));
            }
            if s.get("repeat")?.truth()? {
                let _ = s
                    .get("store")?
                    .attr("set_context")?
                    .kw(vec![s.get("device")?], vec![("", s.get("prior")?)])?;
                return Ok(Flow::Return(
                    s.get("Reply")?
                        .call(vec![v("Возобновить все таймеры на паузе?"), v(true)])?,
                ));
            }
            if s.get("_UNCERTAIN")?
                .m("search", vec![s.get("text")?])?
                .truth()?
            {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
            }
            s.set("req", s.get("Request")?.call(vec![v("resume_all")])?)?;
        } else {
            if !(s.get("req")?.truth()?) {
                return Ok(Flow::Return(none()));
            } else {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
            }
        }
        s.set("prior", none())?;
    }
    if (s.get("req")?.truth()?
        && op("eq", vec![s.get("req")?.attr("action")?, v("clarify")])?.truth()?)
    {
        if (op("eq", vec![s.get("t")?, v("продолжу все таймеры")])?.truth()?
            && s.get("dialog")?.truth()?
            && !(s
                .get("_UNCERTAIN")?
                .m("search", vec![s.get("text")?])?
                .truth()?)
            && s.get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("jobs")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("j", item?)?;
                            io.emit({
                                let value =
                                    op("eq", vec![s.get("j")?.at(v("status"))?, v("paused")])?;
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
                .truth()?)
        {
            let _ = s.get("store")?.attr("set_context")?.kw(
                vec![s.get("device")?],
                vec![
                    ("pending", v("timer_choice")),
                    ("dialog", s.get("dialog")?),
                    ("ts", s.get("now")?),
                    ("snapshot", s.get("_signature")?.call(vec![s.get("jobs")?])?),
                    ("action", v("confirm_resume")),
                ],
            )?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                v("Таймеры не меняла. Возобновить все таймеры на паузе?"),
                v(true),
            ])?));
        }
        return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
    }
    if (s.get("prior")?.truth()?
        && op(
            "eq",
            vec![s.get("prior")?.at(v("action"))?, v("name_choice")],
        )?
        .truth()?
        && (!(s.get("explicit")?.truth()?) || !(s.get("req")?.truth()?)))
    {
        // Only the actual word is an answer. “Да” or a number cannot change a name.
        if (s.get("repeat")?.truth()?
            || s.get("prior")?.at(v("options"))?.has(s.get("t")?)?
            || tuple(vec![
                v("да"),
                v("первый"),
                v("второй"),
                v("первое"),
                v("второе"),
                v("1"),
                v("2"),
            ])?
            .has(s.get("t")?)?)
        {
            if (!(s.get("dialog")?.truth()?)
                || op(
                    "ne",
                    vec![s.get("prior")?.at(v("dialog"))?, s.get("dialog")?],
                )?
                .truth()?
                || !({
                    let left = v(0i64);
                    let right = op("sub", vec![s.get("now")?, s.get("prior")?.at(v("ts"))?])?;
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
                || op(
                    "ne",
                    vec![
                        s.get("prior")?.at(v("snapshot"))?,
                        s.get("_signature")?.call(vec![s.get("jobs")?])?,
                    ],
                )?
                .truth()?)
            {
                return Ok(Flow::Return(
                    s.get("Reply")?.call(vec![s.get("_CHANGED")?])?,
                ));
            }
            if (s.get("repeat")?.truth()? || !s.get("prior")?.at(v("options"))?.has(s.get("t")?)?) {
                return Ok(Flow::Return(s.get("_ask_name")?.call(vec![
                    s.get("store")?,
                    s.get("device")?,
                    s.get("dialog")?,
                    s.get("prior")?.at(v("ts"))?,
                    s.get("jobs")?,
                    s.get("prior")?.at(v("target"))?,
                    s.get("prior")?.at(v("options"))?,
                ])?));
            }
            if (!(s.get("valid_label")?.call(vec![s.get("t")?])?.truth()?)
                || s.get("_UNCERTAIN")?
                    .m("search", vec![s.get("text")?])?
                    .truth()?)
            {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
            }
            s.set(
                "req",
                s.get("Request")?.kw(
                    vec![v("rename"), s.get("prior")?.at(v("target"))?],
                    vec![("label", s.get("t")?)],
                )?,
            )?;
        } else {
            if (!(s.get("req")?.truth()?) && !(s.get("explicit")?.truth()?)) {
                return Ok(Flow::Return(none()));
            } else {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
            }
        }
        s.set("prior", none())?;
    }
    if s.get("prior")?.truth()? {
        // A new command with its own subject takes precedence over a pending question.
        if s.get("repeat")?.truth()? {
            s.set(
                "req",
                s.get("Request")?.kw(
                    vec![s.get("prior")?.at(v("action"))?],
                    vec![("delta", s.get("prior")?.at(v("delta"))?)],
                )?,
            )?;
        } else {
            if (s.get("req")?.is(none())
                && tuple(vec![v("торой"), v("фторой")])?.has(s.get("t")?)?
                && !(s
                    .get("_matches")?
                    .call(vec![s.get("jobs")?, s.get("t")?])?
                    .truth()?))
            {
                // A clipped initial consonant is recoverable only for a read-only
                // list. Never infer a number to cancel, move or pause a timer.
                if (op("ne", vec![s.get("prior")?.at(v("action"))?, v("list")])?.truth()?
                    || s.get("_UNCERTAIN")?
                        .m("search", vec![s.get("text")?])?
                        .truth()?)
                {
                    return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
                }
                s.set("req", s.get("Request")?.call(vec![v("read"), v("второй")])?)?;
            } else {
                if (s.get("req")?.is(none())
                    && (s
                        .get("_matches")?
                        .call(vec![
                            s.get("jobs")?,
                            s.get("_target")?.call(vec![s.get("t")?])?,
                        ])?
                        .truth()?
                        || s.get("t")?
                            .m("startswith", vec![tuple(vec![v("номер "), v("вариант ")])?])?
                            .truth()?
                        || s.get("_NUMBERS")?.has(s.get("t")?)?))
                {
                    s.set(
                        "req",
                        s.get("Request")?.call(vec![
                            {
                                if op("eq", vec![s.get("prior")?.at(v("action"))?, v("list")])?
                                    .truth()?
                                {
                                    v("read")
                                } else {
                                    s.get("prior")?.at(v("action"))?
                                }
                            },
                            s.get("t")?,
                            s.get("prior")?.at(v("delta"))?,
                        ])?,
                    )?;
                } else {
                    if !(s.get("req")?.truth()?) {
                        if s.get("re")?
                            .m(
                                "fullmatch",
                                vec![
                                    v("(?:(?:только |не )?(?:номер |вариант )?\\w+ ){1,4}\\w+"),
                                    s.get("t")?,
                                ],
                            )?
                            .truth()?
                        {
                            s.set("words", s.get("t")?.m("split", vec![])?)?;

                            if s.get("all")?
                                .call(vec![{
                                    let s_gen = s.get("_rust_iter")?;
                                    let source = s.get("words")?;
                                    let s = s.child()?;
                                    let io = Events::default();
                                    let job = task(io.clone(), async move {
                                        for item in source.items()? {
                                            s.set("word", item?)?;
                                            io.emit({
                                                let value =
                                                    v(s.get("_NUMBERS")?.has(s.get("word")?)?);
                                                if value.truth()? {
                                                    value
                                                } else {
                                                    {
                                                        let value = s
                                                            .get("word")?
                                                            .m("isdecimal", vec![])?;
                                                        if value.truth()? {
                                                            value
                                                        } else {
                                                            v(tuple(vec![
                                                                v("номер"),
                                                                v("вариант"),
                                                                v("а"),
                                                                v("не"),
                                                                v("только"),
                                                                v("или"),
                                                            ])?
                                                            .has(s.get("word")?)?)
                                                        }
                                                    }
                                                }
                                            })
                                            .await?;
                                        }
                                        Ok(Flow::Next)
                                    })?;
                                    s_gen.call(vec![job])?
                                }])?
                                .truth()?
                            {
                                return Ok(Flow::Return(
                                    s.get("Reply")?.call(vec![s.get("_REFUSE")?])?,
                                ));
                            }
                        }
                        if tuple(vec![
                            v("пауза"),
                            v("дальше"),
                            v("назад"),
                            v("продолжи"),
                            v("еще"),
                            v("ещё"),
                        ])?
                        .has(s.get("t")?)?
                        {
                            return Ok(Flow::Return(
                                s.get("Reply")?.call(vec![s.get("_REFUSE")?])?,
                            ));
                        }
                        return Ok(Flow::Return(none()));
                    } else {
                        if (!(s.get("explicit")?.truth()?)
                            && s.get("_ordinal")?
                                .call(vec![
                                    s.get("_target")?
                                        .call(vec![s.get("req")?.attr("target")?])?,
                                ])?
                                .is(none()))
                        {
                            return Ok(Flow::Return(none()));
                        }
                    }
                }
            }
        }
        if (!(tuple(vec![v("count"), v("list")])?.has(s.get("req")?.attr("action")?)?
            && !(s.get("repeat")?.truth()?))
            && (op(
                "ne",
                vec![s.get("prior")?.at(v("dialog"))?, s.get("dialog")?],
            )?
            .truth()?
                || !({
                    let left = v(0i64);
                    let right = op("sub", vec![s.get("now")?, s.get("prior")?.at(v("ts"))?])?;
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
                || op(
                    "ne",
                    vec![
                        s.get("prior")?.at(v("snapshot"))?,
                        s.get("_signature")?.call(vec![s.get("jobs")?])?,
                    ],
                )?
                .truth()?))
        {
            return Ok(Flow::Return(
                s.get("Reply")?.call(vec![s.get("_CHANGED")?])?,
            ));
        }
    }
    if !(s.get("jobs")?.truth()?) {
        return Ok(Flow::Return(
            s.get("Reply")?.call(vec![v("Активных таймеров нет.")])?,
        ));
    }
    if op("eq", vec![s.get("req")?.attr("action")?, v("count")])?.truth()? {
        s.set("count", {
            if s.get("req")?.attr("target")?.truth()? {
                s.get("len")?.call(vec![s.get("_select")?.call(vec![
                    s.get("jobs")?,
                    s.get("req")?.attr("target")?,
                    s.get("now")?,
                ])?])?
            } else {
                s.get("len")?.call(vec![s.get("jobs")?])?
            }
        })?;

        if !(s.get("count")?.truth()?) {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![{
                if op("eq", vec![s.get("req")?.attr("target")?, v("paused")])?.truth()? {
                    v("Таймеров на паузе нет.")
                } else {
                    v("Нет работающих таймеров.")
                }
            }])?));
        }
        s.set("number", {
            if op("lt", vec![s.get("count")?, v(100i64)])?.truth()? {
                s.get("_number")?.call(vec![s.get("count")?])?
            } else {
                s.get("count")?
            }
        })?;

        s.set(
            "prefix",
            dict(vec![
                (v("paused"), v("На паузе")),
                (v("running"), v("Сейчас в работе")),
            ])?
            .m("get", vec![s.get("req")?.attr("target")?, v("Сейчас")])?,
        )?;

        return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
            format_field(s.get("prefix")?, "", v(""))?,
            v(" "),
            format_field(s.get("number")?, "", v(""))?,
            v(" "),
            format_field(
                s.get("_plural")?.call(vec![
                    s.get("count")?,
                    v("таймер"),
                    v("таймера"),
                    v("таймеров"),
                ])?,
                "",
                v(""),
            )?,
            v("."),
        ])?])?));
    }
    if (!tuple(vec![v("list"), v("read"), v("due"), v("name")])?
        .has(s.get("req")?.attr("action")?)?
        && s.get("_UNCERTAIN")?
            .m("search", vec![s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
    }
    if op("eq", vec![s.get("req")?.attr("action")?, v("shift_all")])?.truth()? {
        match (match (|| -> Body {
            s.set(
                "count",
                s.get("store")?.attr("shift_timers")?.kw(
                    vec![
                        s.get("device")?,
                        s.get("jobs")?,
                        s.get("now")?,
                        s.get("req")?.attr("delta")?,
                    ],
                    vec![
                        ("status", s.get("req")?.attr("target")?),
                        ("exclude_id", s.get("exclude_id")?),
                    ],
                )?,
            )?;

            Ok(Flow::Next)
        })() {
            Err(failure) if matches(&failure, s.get("ValueError")?) => (|| -> Body {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                    "Таймеры не меняла. Для одного из них получится недопустимое время.",
                )])?));
                Ok(Flow::Next)
            })(),
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
        if s.get("count")?.is(none()) {
            return Ok(Flow::Return(
                s.get("Reply")?.call(vec![s.get("_CHANGED")?])?,
            ));
        }
        if !(s.get("count")?.truth()?) {
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![v("Нет таймеров, у которых можно изменить время.")])?,
            ));
        }
        s.set("verb", {
            if op("gt", vec![s.get("req")?.attr("delta")?, v(0i64)])?.truth()? {
                v("Продлила")
            } else {
                v("Сократила")
            }
        })?;

        s.set("number", {
            if op("lt", vec![s.get("count")?, v(100i64)])?.truth()? {
                s.get("_number")?.call(vec![s.get("count")?])?
            } else {
                s.get("count")?
            }
        })?;

        s.set(
            "amount",
            s.get("say_duration")?.kw(
                vec![s.get("abs")?.call(vec![s.get("req")?.attr("delta")?])?],
                vec![("accusative", v(true))],
            )?,
        )?;

        return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
            format_field(s.get("verb")?, "", v(""))?,
            v(" "),
            format_field(s.get("number")?, "", v(""))?,
            v(" "),
            format_field(
                s.get("_plural")?.call(vec![
                    s.get("count")?,
                    v("таймер"),
                    v("таймера"),
                    v("таймеров"),
                ])?,
                "",
                v(""),
            )?,
            v(" на "),
            format_field(s.get("amount")?, "", v(""))?,
            v("."),
        ])?])?));
    }
    if tuple(vec![v("pause_all"), v("resume_all")])?.has(s.get("req")?.attr("action")?)? {
        s.set(
            "pause",
            op("eq", vec![s.get("req")?.attr("action")?, v("pause_all")])?,
        )?;

        s.set(
            "count",
            s.get("store")?.attr("set_timers_paused")?.kw(
                vec![s.get("device")?, s.get("jobs")?, s.get("now")?],
                vec![
                    ("paused", s.get("pause")?),
                    ("exclude_id", s.get("exclude_id")?),
                ],
            )?,
        )?;

        if s.get("count")?.is(none()) {
            return Ok(Flow::Return(
                s.get("Reply")?.call(vec![s.get("_CHANGED")?])?,
            ));
        }
        if !(s.get("count")?.truth()?) {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![{
                if s.get("pause")?.truth()? {
                    v("Нет работающих таймеров.")
                } else {
                    v("Таймеров на паузе нет.")
                }
            }])?));
        }
        s.set("verb", {
            if s.get("pause")?.truth()? {
                v("Приостановила")
            } else {
                v("Возобновила")
            }
        })?;

        s.set("number", {
            if op("lt", vec![s.get("count")?, v(100i64)])?.truth()? {
                s.get("_number")?.call(vec![s.get("count")?])?
            } else {
                s.get("count")?
            }
        })?;

        return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
            format_field(s.get("verb")?, "", v(""))?,
            v(" "),
            format_field(s.get("number")?, "", v(""))?,
            v(" "),
            format_field(
                s.get("_plural")?.call(vec![
                    s.get("count")?,
                    v("таймер"),
                    v("таймера"),
                    v("таймеров"),
                ])?,
                "",
                v(""),
            )?,
            v("."),
        ])?])?));
    }
    if op("eq", vec![s.get("req")?.attr("action")?, v("all")])?.truth()? {
        s.set("selected", s.get("jobs")?)?;
    } else {
        s.set(
            "target",
            s.get("_target")?
                .call(vec![s.get("req")?.attr("target")?])?,
        )?;

        s.set("selected", {
            if s.get("target")?.truth()? {
                s.get("_matches")?
                    .call(vec![s.get("jobs")?, s.get("target")?])?
            } else {
                s.get("jobs")?
            }
        })?;

        if (!(s.get("selected")?.truth()?)
            && tuple(vec![v("read"), v("due"), v("name")])?.has(s.get("req")?.attr("action")?)?)
        {
            s.set(
                "selected",
                s.get("_for_name")?
                    .call(vec![s.get("jobs")?, s.get("target")?])?,
            )?;
        }
        if !(s.get("selected")?.truth()?) {
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![v("Такого таймера нет. Скажи «покажи таймеры».")])?,
            ));
        }
        if op("eq", vec![s.get("req")?.attr("action")?, v("rename")])?.truth()? {
            // Never carry a proposed name into an unrelated follow-up or let an
            // ordinal win over a different timer with that name.
            if (op(
                "ne",
                vec![s.get("len")?.call(vec![s.get("selected")?])?, v(1i64)],
            )?
            .truth()?
                || !(s.get("target")?.truth()?)
                || s.get("re")?
                    .m("search", vec![v("[;:]|[.!]\\s+\\S"), s.get("text")?])?
                    .truth()?)
            {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
            }
            if (s.get("t")?.m("startswith", vec![v("назови ")])?.truth()?
                && s.bind(
                    "options",
                    s.get("_name_options")?
                        .call(vec![s.get("req")?.attr("label")?])?,
                )?
                .truth()?)
            {
                return Ok(Flow::Return(s.get("_ask_name")?.call(vec![
                    s.get("store")?,
                    s.get("device")?,
                    s.get("dialog")?,
                    s.get("now")?,
                    s.get("jobs")?,
                    s.get("req")?.attr("target")?,
                    s.get("options")?,
                ])?));
            }
            if s.get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("jobs")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("j", item?)?;
                            io.emit(op(
                                "eq",
                                vec![
                                    s.get("normal")?.call(vec![s.get("j")?.at(v("label"))?])?,
                                    s.get("req")?.attr("label")?,
                                ],
                            )?)
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?
            {
                return Ok(Flow::Return(
                    s.get("Reply")?
                        .call(vec![v("Такое имя уже есть. Таймеры не меняла.")])?,
                ));
            }
        }
        if (op("eq", vec![s.get("req")?.attr("action")?, v("list")])?.truth()?
            || op(
                "ne",
                vec![s.get("len")?.call(vec![s.get("selected")?])?, v(1i64)],
            )?
            .truth()?
            || s.get("repeat")?.truth()?)
        {
            let _ = s.get("store")?.attr("set_context")?.kw(
                vec![s.get("device")?],
                vec![
                    ("pending", v("timer_choice")),
                    ("dialog", s.get("dialog")?),
                    ("ts", {
                        if s.get("repeat")?.truth()? {
                            s.get("prior")?.at(v("ts"))?
                        } else {
                            s.get("now")?
                        }
                    }),
                    ("snapshot", s.get("_signature")?.call(vec![s.get("jobs")?])?),
                    ("action", s.get("req")?.attr("action")?),
                    ("delta", s.get("req")?.attr("delta")?),
                ],
            )?;
            s.set("prompt", {
                if op("eq", vec![s.get("req")?.attr("action")?, v("list")])?.truth()? {
                    v("Таймеры")
                } else {
                    v("Какой таймер?")
                }
            })?;

            s.set(
                "options",
                v("; ").m(
                    "join",
                    vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("enumerate")?.call(vec![s.get("jobs")?, v(1i64)])?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                {
                                    let [part0, part1] = item?.unpack()?;
                                    s.set("i", part0)?;
                                    s.set("j", part1)?;
                                }
                                io.emit(combine(vec![
                                    format_field(s.get("i")?, "", v(""))?,
                                    v(": "),
                                    format_field(
                                        s.get("_description")?
                                            .call(vec![s.get("j")?, s.get("now")?])?,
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
            )?;

            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                {
                    if op("eq", vec![s.get("req")?.attr("action")?, v("list")])?.truth()? {
                        combine(vec![
                            format_field(s.get("prompt")?, "", v(""))?,
                            v(": "),
                            format_field(s.get("options")?, "", v(""))?,
                            v("."),
                        ])?
                    } else {
                        combine(vec![
                            format_field(s.get("prompt")?, "", v(""))?,
                            v(" "),
                            format_field(s.get("options")?, "", v(""))?,
                            v("."),
                        ])?
                    }
                },
                {
                    let value = s.get("bool")?.call(vec![s.get("dialog")?])?;
                    if value.truth()? {
                        value
                    } else {
                        op("ne", vec![s.get("req")?.attr("action")?, v("list")])?
                    }
                },
            ])?));
        }
    }
    s.set("job", s.get("selected")?.at(v(0i64))?)?;

    if op("eq", vec![s.get("req")?.attr("action")?, v("name")])?.truth()? {
        if op(
            "eq",
            vec![
                s.get("normal")?.call(vec![s.get("job")?.at(v("label"))?])?,
                v("таймер"),
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![v("У этого таймера нет имени.")])?,
            ));
        }
        return Ok(Flow::Return(s.get("Reply")?.call(vec![op(
            "add",
            vec![
                op(
                    "add",
                    vec![v("Этот таймер называется «"), s.get("job")?.at(v("label"))?],
                )?,
                v("»."),
            ],
        )?])?));
    }
    if tuple(vec![v("read"), v("due")])?.has(s.get("req")?.attr("action")?)? {
        let _ = s.get("schedule_followup")?.m(
            "remember",
            vec![
                s.get("store")?,
                s.get("device")?,
                s.get("job")?.at(v("id"))?,
                s.get("dialog")?,
                s.get("now")?,
            ],
        )?;
        if (op("eq", vec![s.get("job")?.at(v("status"))?, v("active")])?.truth()?
            && op("eq", vec![s.get("req")?.attr("action")?, v("due")])?.truth()?)
        {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
                format_field(s.get("_name")?.call(vec![s.get("job")?])?, "", v(""))?,
                v(" сработает "),
                format_field(
                    s.get("say_due")?.call(vec![
                        s.get("job")?.at(v("due"))?,
                        s.get("assistant")?.attr("tz")?,
                    ])?,
                    "",
                    v(""),
                )?,
                v("."),
            ])?])?));
        }
        return Ok(Flow::Return(s.get("Reply")?.call(vec![op(
            "add",
            vec![s.get("_description")?.call(vec![s.get("job")?,s.get("now")?])?,v(".")],
        )?])?));
    }
    if tuple(vec![v("all"), v("cancel")])?.has(s.get("req")?.attr("action")?)? {
        s.set(
            "values",
            s.get("dict")?
                .kw(vec![], vec![("status", v("cancelled"))])?,
        )?;

        s.set("answer", {
            if op("eq", vec![s.get("req")?.attr("action")?, v("all")])?.truth()? {
                combine(vec![
                    v("Отменено таймеров: "),
                    format_field(s.get("len")?.call(vec![s.get("jobs")?])?, "", v(""))?,
                    v("."),
                ])?
            } else {
                combine(vec![
                    v("Отменила: "),
                    format_field(s.get("job")?.at(v("label"))?, "", v(""))?,
                    v("."),
                ])?
            }
        })?;
    } else {
        s.set(
            "remaining",
            s.get("_remaining")?
                .call(vec![s.get("job")?, s.get("now")?])?,
        )?;

        if (!tuple(vec![v("active"), v("paused")])?.has(s.get("job")?.at(v("status"))?)?
            || op("le", vec![s.get("remaining")?, v(0i64)])?.truth()?)
        {
            return Ok(Flow::Return(
                s.get("Reply")?.call(vec![v("Таймер уже сработал.")])?,
            ));
        }
        if op("eq", vec![s.get("req")?.attr("action")?, v("rename")])?.truth()? {
            s.set(
                "values",
                s.get("dict")?
                    .kw(vec![], vec![("label", s.get("req")?.attr("label")?)])?,
            )?;

            s.set(
                "answer",
                combine(vec![
                    format_field(s.get("_name")?.call(vec![s.get("job")?])?, "", v(""))?,
                    v(" теперь называется «"),
                    format_field(s.get("req")?.attr("label")?, "", v(""))?,
                    v("»."),
                ])?,
            )?;
        } else {
            if op("eq", vec![s.get("req")?.attr("action")?, v("pause")])?.truth()? {
                if op("eq", vec![s.get("job")?.at(v("status"))?, v("paused")])?.truth()? {
                    return Ok(Flow::Return(s.get("Reply")?.call(vec![op(
                        "add",
                        vec![
                                s.get("_description")?
                                    .call(vec![s.get("job")?, s.get("now")?])?,
                                v("."),
                            ],
                    )?])?));
                }
                s.set(
                    "values",
                    s.get("dict")?.kw(
                        vec![],
                        vec![("status", v("paused")), ("remaining", s.get("remaining")?)],
                    )?,
                )?;

                s.set(
                    "answer",
                    combine(vec![
                        format_field(s.get("_name")?.call(vec![s.get("job")?])?, "", v(""))?,
                        v(" на паузе. Осталось "),
                        format_field(
                            s.get("say_duration")?.call(vec![s.get("remaining")?])?,
                            "",
                            v(""),
                        )?,
                        v("."),
                    ])?,
                )?;
            } else {
                if op("eq", vec![s.get("req")?.attr("action")?, v("resume")])?.truth()? {
                    if op("ne", vec![s.get("job")?.at(v("status"))?, v("paused")])?.truth()? {
                        return Ok(Flow::Return(
                            s.get("Reply")?.call(vec![v("Этот таймер уже работает.")])?,
                        ));
                    }
                    s.set(
                        "values",
                        s.get("dict")?.kw(
                            vec![],
                            vec![
                                ("status", v("active")),
                                ("due", op("add", vec![s.get("now")?, s.get("remaining")?])?),
                            ],
                        )?,
                    )?;

                    s.set(
                        "answer",
                        combine(vec![
                            v("Продолжаю. Осталось "),
                            format_field(
                                s.get("say_duration")?.call(vec![s.get("remaining")?])?,
                                "",
                                v(""),
                            )?,
                            v("."),
                        ])?,
                    )?;
                } else {
                    if op("eq", vec![s.get("req")?.attr("action")?, v("shift")])?.truth()? {
                        s.set(
                            "remaining",
                            op(
                                "iadd",
                                vec![s.get("remaining")?, s.get("req")?.attr("delta")?],
                            )?,
                        )?;

                        if !({
                            let left = v(0i64);
                            let right = s.get("remaining")?;
                            if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                                let left = right;
                                let right = op("mul", vec![v(366i64), v(86400i64)])?;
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
                            return Ok(Flow::Return(
                                s.get("Reply")?
                                    .call(vec![v("Время не меняла. Назови другой срок.")])?,
                            ));
                        }
                        s.set(
                            "values",
                            s.get("dict")?.kw(
                                vec![],
                                vec![
                                    ("remaining", s.get("remaining")?),
                                    ("due", op("add", vec![s.get("now")?, s.get("remaining")?])?),
                                ],
                            )?,
                        )?;

                        s.set(
                            "answer",
                            combine(vec![
                                format_field(
                                    s.get("_name")?.call(vec![s.get("job")?])?,
                                    "",
                                    v(""),
                                )?,
                                v(". Теперь осталось "),
                                format_field(
                                    s.get("say_duration")?.call(vec![s.get("remaining")?])?,
                                    "",
                                    v(""),
                                )?,
                                v("."),
                            ])?,
                        )?;
                    } else {
                        return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("_REFUSE")?])?));
                    }
                }
            }
        }
    }
    if !(s
        .get("store")?
        .attr("change_timers")?
        .kw(
            vec![s.get("device")?, s.get("jobs")?, s.get("selected")?],
            vec![("", s.get("values")?)],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(
            s.get("Reply")?.call(vec![s.get("_CHANGED")?])?,
        ));
    }
    if tuple(vec![v("all"), v("cancel")])?.has(s.get("req")?.attr("action")?)? {
        if (s.get("assistant")?.attr("ringing")?.has(s.get("device")?)?
            && s.get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("selected")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("j", item?)?;
                            io.emit(op(
                                "eq",
                                vec![
                                    s.get("j")?.at(v("id"))?,
                                    s.get("assistant")?
                                        .attr("ringing")?
                                        .at(s.get("device")?)?
                                        .at(v(0i64))?,
                                ],
                            )?)
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?)
        {
            let _ = s
                .get("assistant")?
                .attr("ringing")?
                .m("pop", vec![s.get("device")?, none()])?;
        }
        let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
    } else {
        let _ = s.get("schedule_followup")?.m(
            "remember",
            vec![
                s.get("store")?,
                s.get("device")?,
                s.get("job")?.at(v("id"))?,
                s.get("dialog")?,
                s.get("now")?,
            ],
        )?;
    }
    Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("answer")?])?))
}
