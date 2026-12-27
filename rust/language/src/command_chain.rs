use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "command_chain.Chain_local" => finish(handle_chain_local(s)),
        "command_chain._trim" => finish(handle_trim(s)),
        "command_chain._timers" => finish(handle_timers(s)),
        "command_chain._schedule" => finish(handle_schedule(s)),
        "command_chain._step" => finish(handle_step(s)),
        "command_chain._check" => finish(handle_check(s)),
        "command_chain.parse" => finish(handle_parse(s)),
        "command_chain.local_step" => task(io.clone(), handle_local_step(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_chain_local(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("all")?.call(vec![{
        let s_gen = s.get("_rust_iter")?;
        let source = s.get("self")?.attr("steps")?;
        let s = s.child()?;
        let io = Events::default();
        let job = task(io.clone(), async move {
            for item in source.items()? {
                s.set("s", item?)?;
                io.emit(v(tuple(vec![
                    v("clock"),
                    v("read"),
                    v("timer"),
                    v("alarm"),
                    v("reminder"),
                    v("shopping"),
                ])?
                .has(s.get("s")?.attr("kind")?)?))
                    .await?;
            }
            Ok(Flow::Next)
        })?;
        s_gen.call(vec![job])?
    }])?));
    Ok(Flow::Next)
}

fn handle_trim(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("_START")?
            .m("sub", vec![v(""), s.get("text")?.m("strip", vec![])?])?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    ));
    Ok(Flow::Next)
}

// Expand a shared unit only for an explicitly counted pair.
fn handle_timers(s: Scope) -> Body {
    s.set("pair", s.get("re")?.m("fullmatch",vec![v("(?:(?:поставь|запусти|заведи|установи) )?(?:мне )?(?:два|2) таймера (?:один )?на (.+?) и (?:(?:другой|второй) )?(?:на )?(.+)"),s.get("text")?])?)?;

    if !(s.get("pair")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1] = s.get("pair")?.m("groups", vec![])?.unpack()?;
        s.set("left", part0)?;
        s.set("right", part1)?;
    }
    if (!(s.get("seconds")?.call(vec![s.get("left")?])?.truth()?)
        && s.bind(
            "unit",
            s.get("re")?.m(
                "search",
                vec![
                    v(" (секунд\\w*|минут\\w*|час\\w*|мин|сек)$"),
                    s.get("right")?,
                ],
            )?,
        )?
        .truth()?)
    {
        s.set(
            "left",
            op("iadd", vec![s.get("left")?, s.get("unit")?.at(v(0i64))?])?,
        )?;
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("seconds")?.call(vec![s.get("left")?])?,
            s.get("seconds")?.call(vec![s.get("right")?])?,
        ])?
        .unpack()?;
        s.set("a", part0)?;
        s.set("b", part1)?;
    }
    if (!(s.get("a")?.truth()?)
        || !(s.get("b")?.truth()?)
        || op("eq", vec![s.get("a")?, s.get("b")?])?.truth()?)
    {
        return Ok(Flow::Return(s.get("_UNCLEAR")?));
    }
    return Ok(Flow::Return(s.get("Chain")?.call(vec![
        s.get("tuple")?.call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = tuple(vec![s.get("a")?, s.get("b")?])?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("n", item?)?;
                    io.emit(s.get("Step")?.call(vec![
                        v("timer"),
                        s.get("Schedule")?.call(vec![v("таймер"), s.get("n")?])?,
                    ])?)
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_schedule(s: Scope) -> Body {
    if s.bind(
        "match",
        s.get("_TIMER")?.m("fullmatch", vec![s.get("text")?])?,
    )?
    .truth()?
    {
        {
            let [part0, part1] = s.get("match")?.m("groups", vec![])?.unpack()?;
            s.set("label", part0)?;
            s.set("amount", part1)?;
        }
        if s.get("label")?.truth()? {
            // Use the same validation as named spoken timers, including ambiguous labels.
            if !(s
                .get("timer_request")?
                .call(vec![combine(vec![
                    v("засеки "),
                    format_field(s.get("amount")?, "", v(""))?,
                    v(" для "),
                    format_field(s.get("label")?, "", v(""))?,
                ])?])?
                .truth()?)
            {
                return Ok(Flow::Return(none()));
            }
        }
        if s.bind("n", s.get("seconds")?.call(vec![s.get("amount")?])?)?
            .truth()?
        {
            return Ok(Flow::Return(s.get("Step")?.call(vec![
                v("timer"),
                s.get("Schedule")?.call(vec![
                    {
                        let value = s.get("label")?;
                        if value.truth()? {
                            value
                        } else {
                            v("таймер")
                        }
                    },
                    s.get("n")?,
                ])?,
            ])?));
        }
    }
    if s.bind(
        "match",
        s.get("_ALARM")?.m("fullmatch", vec![s.get("text")?])?,
    )?
    .truth()?
    {
        {
            let [part0, part1, part2] = s
                .get("when")?
                .kw(
                    vec![s.get("match")?.at(v(1i64))?],
                    vec![("tz", s.get("tz")?)],
                )?
                .unpack()?;
            s.set("due", part0)?;
            s.set("repeat", part1)?;
            s.set("rest", part2)?;
        }
        if (s.get("due")?.truth()?
            && !(s.get("repeat")?.truth()?)
            && !(s.get("rest")?.m("strip", vec![])?.truth()?))
        {
            return Ok(Flow::Return(s.get("Step")?.call(vec![
                    v("alarm"),
                    s.get("Schedule")?
                        .kw(vec![v("Пора вставать")], vec![("due", s.get("due")?)])?,
                ])?));
        }
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![v("напомни(?: мне)? через .+ .+"), s.get("text")?],
        )?
        .truth()?
    {
        s.set(
            "words",
            s.get("text")?
                .m("split", vec![v("через "), v(1i64)])?
                .at(v(1i64))?
                .m("split", vec![])?,
        )?;

        for item in s
            .get("range")?
            .call(vec![
                op(
                    "sub",
                    vec![s.get("len")?.call(vec![s.get("words")?])?, v(1i64)],
                )?,
                v(0i64),
                op("neg", vec![v(1i64)])?,
            ])?
            .items()?
        {
            s.set("i", item?)?;
            if s.bind(
                "delay",
                s.get("seconds")?.call(vec![v(" ").m(
                    "join",
                    vec![s.get("words")?.at(slice(none(), s.get("i")?, none())?)?],
                )?])?,
            )?
            .truth()?
            {
                s.set(
                    "label",
                    v(" ").m(
                        "join",
                        vec![s.get("words")?.at(slice(s.get("i")?, none(), none())?)?],
                    )?,
                )?;

                if !(s
                    .get("re")?
                    .m(
                        "search",
                        vec![
                            v("\\b(?:секунд\\w*|минут\\w*|час\\w*|через|завтра|сегодня)\\b"),
                            s.get("label")?,
                        ],
                    )?
                    .truth()?)
                {
                    return Ok(Flow::Return(s.get("Step")?.call(vec![
                            v("reminder"),
                            s.get("Schedule")?
                                .call(vec![s.get("label")?, s.get("delay")?])?,
                        ])?));
                }
            }
        }
    }
    Ok(Flow::Return(none()))
}

fn handle_step(s: Scope) -> Body {
    s.set("text", s.get("_trim")?.call(vec![s.get("raw")?])?)?;

    if !(s.get("text")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    if s.bind(
        "match",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(?:поставь|засеки) (.+) на таймер"), s.get("text")?],
        )?,
    )?
    .truth()?
    {
        if s.get("seconds")?
            .call(vec![s.get("match")?.at(v(1i64))?])?
            .truth()?
        {
            s.set(
                "text",
                op(
                    "add",
                    vec![v("поставь таймер на "), s.get("match")?.at(v(1i64))?],
                )?,
            )?;
        }
    }
    if (s.get("previous")?.truth()?
        && op("eq", vec![s.get("previous")?.attr("kind")?, v("tv")])?.truth()?
        && op(
            "eq",
            vec![s.get("previous")?.attr("value")?.attr("action")?, v("on")],
        )?
        .truth()?
        && s.get("re")?
            .m("match", vec![v("(?:фильм|сериал) "), s.get("text")?])?
            .truth()?)
    {
        s.set("text", op("add", vec![v("включи "), s.get("text")?])?)?;
    }
    if tuple(vec![v("музыку"), v("телевизор"), v("телек"), v("тв")])?.has(s.get("text")?)?
    {
        if (s.get("previous")?.truth()?
            && op("eq", vec![s.get("previous")?.attr("kind")?, v("tv")])?.truth()?
            && op("eq", vec![s.get("text")?, v("музыку")])?.truth()?
            && tuple(vec![v("on"), v("off")])?
                .has(s.get("previous")?.attr("value")?.attr("action")?)?)
        {
            s.set(
                "text",
                op(
                    "add",
                    vec![
                        {
                            if op(
                                "eq",
                                vec![s.get("previous")?.attr("value")?.attr("action")?, v("on")],
                            )?
                            .truth()?
                            {
                                v("включи ")
                            } else {
                                v("выключи ")
                            }
                        },
                        s.get("text")?,
                    ],
                )?,
            )?;
        } else {
            if (s.get("previous")?.truth()?
                && op("eq", vec![s.get("previous")?.attr("kind")?, v("music")])?.truth()?
                && op("ne", vec![s.get("text")?, v("музыку")])?.truth()?
                && tuple(vec![v("wave"), v("pause")])?
                    .has(s.get("previous")?.attr("value")?.at(v(0i64))?)?)
            {
                s.set(
                    "text",
                    op(
                        "add",
                        vec![
                            {
                                if op(
                                    "eq",
                                    vec![s.get("previous")?.attr("value")?.at(v(0i64))?, v("wave")],
                                )?
                                .truth()?
                                {
                                    v("включи ")
                                } else {
                                    v("выключи ")
                                }
                            },
                            s.get("text")?,
                        ],
                    )?,
                )?;
            } else {
                return Ok(Flow::Return(none()));
            }
        }
    }
    if (s.get("previous")?.truth()?
        && op("eq", vec![s.get("previous")?.attr("kind")?, v("timer")])?.truth()?
        && s.get("re")?
            .m(
                "fullmatch",
                vec![v("(?:(?:один|второй|другой) )?на .+"), s.get("text")?],
            )?
            .truth()?)
    {
        s.set(
            "text",
            op(
                "add",
                vec![
                    v("таймер на "),
                    s.get("text")?
                        .m("split", vec![v("на "), v(1i64)])?
                        .at(v(1i64))?,
                ],
            )?,
        )?;
    }
    if (s.get("previous")?.truth()?
        && op("eq", vec![s.get("previous")?.attr("kind")?, v("robot")])?.truth()?
        && op(
            "eq",
            vec![
                s.get("previous")?.attr("value")?.attr("action")?,
                v("clean"),
            ],
        )?
        .truth()?)
    {
        s.set("robot", s.get("previous")?.attr("value")?)?;

        if op("eq", vec![s.get("text")?, v("лоток")])?.truth()? {
            return Ok(Flow::Return(s.get("Step")?.call(vec![v("tray")])?));
        }
        if s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("(?:помой|вымой|протри|пропылесось)(?: там же| там)?(?: полы?)?"),
                    s.get("text")?,
                ],
            )?
            .truth()?
        {
            return Ok(Flow::Return(s.get("Step")?.call(vec![
                v("robot"),
                s.get("replace")?.kw(
                    vec![s.get("robot")?],
                    vec![("mode", {
                        if s.get("text")?
                            .m("startswith", vec![v("пропылесось")])?
                            .truth()?
                        {
                            v("vacuum")
                        } else {
                            v("mop")
                        }
                    })],
                )?,
            ])?));
        }
        s.set("text", {
            let value = s.get("next_room")?.call(vec![
                op("add", vec![v("теперь "), s.get("text")?])?,
                s.get("robot")?.attr("mode")?,
            ])?;
            if value.truth()? {
                value
            } else {
                s.get("text")?
            }
        })?;
    }
    s.set(
        "intent",
        s.get("timer_reply")?.call(vec![
            s.get("interpret_voice")?.call(vec![s.get("text")?])?,
            v(false),
        ])?,
    )?;

    if (!(s.get("intent")?.truth()?)
        || s.get("intent")?.attr("multiple_actions")?.truth()?
        || s.get("intent")?.attr("declined")?.truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "text",
        s.get("intent")?
            .attr("text")?
            .m("lower", vec![])?
            .m("replace", vec![v("ё"), v("е")])?,
    )?;

    if s.bind(
        "task",
        s.get("_schedule")?
            .call(vec![s.get("text")?, s.get("tz")?])?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("task")?));
    }
    if (s.get("previous")?.truth()?
        && s.get("text")?
            .m("startswith", vec![tuple(vec![v("добавь "), v("запиши ")])?])?
            .truth()?
        && s.get("shopping")?
            .m("batch_addition", vec![s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(
            s.get("Step")?.call(vec![v("shopping"), s.get("text")?])?,
        ));
    }
    if (s.get("previous")?.truth()?
        && op("eq", vec![s.get("previous")?.attr("kind")?, v("read")])?.truth()?
        && s.get("previous")?
            .attr("value")?
            .m("startswith", vec![v("покажи ")])?
            .truth()?
        && tuple(vec![v("таймеры"), v("будильники"), v("напоминания")])?.has(s.get("text")?)?)
    {
        s.set("text", op("add", vec![v("покажи "), s.get("text")?])?)?;
    }
    if s.bind("match", s.get("re")?.m("fullmatch",vec![v("(?:какие(?: у меня)?|покажи|прочитай|мои) (?:активные )?(таймеры|будильники|напоминания)"),s.get("text")?])?)?.truth()?{
s.set("text", op("add",vec![v("покажи "),s.get("match")?.at(v(1i64))?])?)?;


}
    if s.get("re")?.m("fullmatch",vec![v("(?:(?:скажи|подскажи|расскажи) )?(?:(?:какая )?завтра (?:будет )?погода|(?:какая )?(?:будет )?погод[ау] (?:на )?завтра)"),s.get("text")?])?.truth()?{
s.set("text", v("погода на завтра"))?;


}
    if tuple(vec![
        v("погоду"),
        v("скажи погоду"),
        v("расскажи погоду"),
        v("какая сейчас погода"),
        v("какая погода сейчас"),
        v("какая сегодня погода"),
        v("какая погода сегодня"),
    ])?
    .has(s.get("text")?)?
    {
        s.set("text", v("какая погода"))?;
    }
    if (s.get("previous")?.truth()?
        && op("eq", vec![s.get("previous")?.attr("kind")?, v("read")])?.truth()?
        && tuple(vec![v("что с пылесосом"), v("состояние лотка")])?
            .has(s.get("previous")?.attr("value")?)?)
    {
        if tuple(vec![v("пылесосом"), v("с пылесосом")])?.has(s.get("text")?)? {
            s.set("text", v("что с пылесосом"))?;
        }
        if tuple(vec![v("лотком"), v("с лотком")])?.has(s.get("text")?)? {
            s.set("text", v("состояние лотка"))?;
        }
    }
    if tuple(vec![v("что с лотком"), v("состояние лотка")])?.has(s.get("text")?)?
    {
        s.set("text", v("состояние лотка"))?;
    }
    if tuple(vec![
        v("где пылесос"),
        v("состояние пылесоса"),
        v("заряд пылесоса"),
    ])?
    .has(s.get("text")?)?
    {
        s.set("text", v("что с пылесосом"))?;
    }
    match (match (|| -> Body {
        s.set("_datetime", s.import("datetime", 0, "datetime")?)?;
        s.set("_ZoneInfo", s.import("zoneinfo", 0, "ZoneInfo")?)?;
        s.set("_agenda_request", s.import("agenda", 1, "request")?)?;
        s.set(
            "agenda_hit",
            s.get("bool")?
                .call(vec![s.get("_agenda_request")?.call(vec![
                    s.get("text")?,
                    s.get("_datetime")?
                        .m("now", vec![s.get("_ZoneInfo")?.call(vec![s.get("tz")?])?])?,
                ])?])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            s.set("agenda_hit", v(false))?;

            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if (s.get("agenda_hit")?.truth()?
        || s.get("_READ")?.has(s.get("text")?)?
        || s.get("_NEWS")?.m("match", vec![s.get("text")?])?.truth()?
        || s.get("_CURRENCY")?
            .m("search", vec![s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(
            s.get("Step")?.call(vec![v("read"), s.get("text")?])?,
        ));
    }
    if s.get("lotok")?.m("match", vec![s.get("text")?])?.truth()? {
        return Ok(Flow::Return(s.get("Step")?.call(vec![v("tray")])?));
    }
    if s.bind("robot", s.get("vacuum")?.m("match", vec![s.get("text")?])?)?
        .truth()?
    {
        if (op("ne", vec![s.get("robot")?.attr("action")?, v("clean")])?.truth()?
            || s.get("robot")?.attr("room")?.truth()?)
        {
            return Ok(Flow::Return(
                s.get("Step")?.call(vec![v("robot"), s.get("robot")?])?,
            ));
        }
    }
    s.set(
        "screen",
        s.get("bool")?.call(vec![{
            let value = s.get("previous")?;
            if !value.truth()? {
                value
            } else {
                op("eq", vec![s.get("previous")?.attr("kind")?, v("tv")])?
            }
        }])?,
    )?;

    if (s.get("screen")?.truth()?
        && s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("(?:продолжи|продолжай|поставь на паузу|пауза|возобнови)"),
                    s.get("text")?,
                ],
            )?
            .truth()?)
    {
        s.set("text", {
            if !s.get("text")?.has(v("пауз"))? {
                v("продолжи фильм с этого места")
            } else {
                v("поставь фильм на паузу")
            }
        })?;
    }
    if (s.get("screen")?.truth()?
        && s.bind("move", s.get("media_move")?.call(vec![s.get("text")?])?)?
            .truth()?
        && !(s.get("move")?.attr("target")?.truth()?))
    {
        return Ok(Flow::Return(s.get("Step")?.call(vec![
            v("tv"),
            s.get("tv")?.attr("Command")?.kw(
                vec![v("seek")],
                vec![
                    ("kind", v("current")),
                    ("value", s.get("move")?.attr("seconds")?),
                ],
            )?,
        ])?));
    }
    s.set(
        "command",
        s.get("tv")?
            .attr("match")?
            .kw(vec![s.get("text")?], vec![("active", s.get("screen")?)])?,
    )?;

    if (s.get("command")?.truth()? && s.get("_VIDEO")?.has(s.get("command")?.attr("action")?)?) {
        if tuple(vec![
            v("pause"),
            v("resume"),
            v("stop"),
            v("start"),
            v("seek"),
        ])?
        .has(s.get("command")?.attr("action")?)?
        {
            s.set(
                "command",
                s.get("replace")?
                    .kw(vec![s.get("command")?], vec![("kind", v("current"))])?,
            )?;
        }
        return Ok(Flow::Return(
            s.get("Step")?.call(vec![v("tv"), s.get("command")?])?,
        ));
    }
    if (s.get("command")?.truth()?
        && tuple(vec![v("play"), v("episode"), v("season")])?
            .has(s.get("command")?.attr("action")?)?
        && s.get("command")?.attr("title")?.truth()?
        && s.get("re")?
            .m(
                "match",
                vec![
                    v("^(?:включи|поставь|запусти) (?:фильм|сериал|видео) "),
                    s.get("text")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(
            s.get("Step")?.call(vec![v("play"), s.get("command")?])?,
        ));
    }
    s.set(
        "local",
        s.get("intents")?
            .attr("match")?
            .kw(vec![s.get("text")?], vec![("timezone", s.get("tz")?)])?,
    )?;

    if (s.get("local")?.truth()?
        && s.get("local")?.attr("directives")?.truth()?
        && s.get("all")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("local")?.attr("directives")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("d", item?)?;
                        io.emit(v(tuple(vec![
                            v("sound_louder"),
                            v("sound_quiter"),
                            v("sound_set_level"),
                        ])?
                        .has(s.get("d")?.at(v("name"))?)?))
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Step")?.call(
            vec![v("volume"),s.get("tuple")?.call(vec![s.get("local")?.attr("directives")?])?],
        )?));
    }
    if (s.get("local")?.truth()? && s.get("local")?.attr("text")?.truth()? && !(s.get("local")?.attr("directives")?.truth()?) && (s.get("local")?.attr("text")?.m("startswith",vec![tuple(vec![v("Сейчас "),v("Сегодня "),v("Завтра "),v("Послезавтра "),v("Вчера "),v("Позавчера "),v("Через неделю "),v("Через месяц "),v("Новый год "),v("До ")])?])?.truth()? || s.get("re")?.m("match",vec![v("^В .+ сейчас "),s.get("local")?.attr("text")?])?.truth()? || s.get("re")?.m("match",vec![v("^[А-ЯЁ][а-яё]+ [а-яё]+ .+ года — (?:понедельник|вторник|среда|четверг|пятница|суббота|воскресенье)\\.$"),s.get("local")?.attr("text")?])?.truth()? || s.get("re")?.m("match",vec![v("^В [а-яё]+ \\d{4} года — "),s.get("local")?.attr("text")?])?.truth()? || s.get("re")?.m("match",vec![v("^(?:Да|Нет), сегодня (?:понедельник|вторник|среда|четверг|пятница|суббота|воскресенье)\\.$"),s.get("local")?.attr("text")?])?.truth()? || s.get("re")?.m("match",vec![v("^[А-ЯЁ][а-яё]+(?: [а-яё]+)+ — (?:Международный женский день|День .+|Праздник .+|Новый год|Рождество Христово)\\.$"),s.get("local")?.attr("text")?])?.truth()? || s.get("re")?.m("match",vec![v("^(?:Международный женский день|День .+|Праздник .+|Новый год|Рождество Христово) — [а-яё]+ [а-яё]+\\.$"),s.get("local")?.attr("text")?])?.truth()?)){
// Только часы/дата/календарь; отговорки вроде «Светильник не подключён» обязаны остаться fail-closed.
return Ok(Flow::Return(s.get("Step")?.call(vec![v("clock"),s.get("text")?])?));

}
    s.set(
        "music",
        s.get("intents")?.m("match_music", vec![s.get("text")?])?,
    )?;

    if (s.get("music")?.truth()?
        && s.get("_MUSIC")?.has(s.get("music")?.at(v(0i64))?)?
        && s.get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:музык\\w*|трек\\w*|песн\\w*|волн\\w*|очереди)\\b"),
                    s.get("text")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(
            s.get("Step")?.call(vec![v("music"), s.get("music")?])?,
        ));
    }
    Ok(Flow::Return(none()))
}

fn handle_check(s: Scope) -> Body {
    if op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("steps")?])?, v(6i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("Chain")?.kw(
            vec![],
            vec![(
                "error",
                v("Назови до шести команд за раз. Пока ничего не меняю."),
            )],
        )?));
    }
    if (s.get("question")?.truth()?
        && !(s
            .get("all")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("steps")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("s", item?)?;
                        io.emit({
                            let value = v(tuple(vec![v("clock"), v("read")])?
                                .has(s.get("s")?.attr("kind")?)?);
                            if value.truth()? {
                                value
                            } else {
                                {
                                    let value = {
                                        let value =
                                            op("eq", vec![s.get("s")?.attr("kind")?, v("music")])?;
                                        if !value.truth()? {
                                            value
                                        } else {
                                            v(tuple(vec![
                                                v("what"),
                                                v("queue"),
                                                v("remaining"),
                                                v("position"),
                                            ])?
                                            .has(s.get("s")?.attr("value")?.at(v(0i64))?)?)
                                        }
                                    };
                                    if value.truth()? {
                                        value
                                    } else {
                                        {
                                            let value =
                                                op("eq", vec![s.get("s")?.attr("kind")?, v("tv")])?;
                                            if !value.truth()? {
                                                value
                                            } else {
                                                v(tuple(vec![
                                                    v("remaining"),
                                                    v("what"),
                                                    v("volume_get"),
                                                ])?
                                                .has(s.get("s")?.attr("value")?.attr("action")?)?)
                                            }
                                        }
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
            .truth()?))
    {
        return Ok(Flow::Return(s.get("_UNCLEAR")?));
    }
    // A track switch needs the station's playback receipt. Do not mix two
    // player transports, or silently apply two mutually exclusive settings.
    s.set("occupied", s.get("set")?.call(vec![])?)?;

    for item in s.get("enumerate")?.call(vec![s.get("steps")?])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("step", part1)?;
        }
        if (s
            .get("steps")?
            .at(slice(none(), s.get("i")?, none())?)?
            .has(s.get("step")?)?
            || (tuple(vec![v("shopping"), v("reminder"), v("play")])?
                .has(s.get("step")?.attr("kind")?)?
                && op(
                    "ne",
                    vec![
                        s.get("i")?,
                        op(
                            "sub",
                            vec![s.get("len")?.call(vec![s.get("steps")?])?, v(1i64)],
                        )?,
                    ],
                )?
                .truth()?))
        {
            return Ok(Flow::Return(s.get("_UNCLEAR")?));
        }
        s.set("slot", s.get("step")?.attr("kind")?)?;

        if tuple(vec![
            v("clock"),
            v("read"),
            v("timer"),
            v("alarm"),
            v("reminder"),
            v("shopping"),
        ])?
        .has(s.get("slot")?)?
        {
            continue;
        }
        if (op("eq", vec![s.get("slot")?, v("robot")])?.truth()?
            && op(
                "eq",
                vec![s.get("step")?.attr("value")?.attr("action")?, v("clean")],
            )?
            .truth()?)
        {
            if (s.get("occupied")?.has(v("robot"))?
                || s.get("any")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("steps")?.at(slice(none(), s.get("i")?, none())?)?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("s", item?)?;
                                io.emit({
                                    let value =
                                        op("eq", vec![s.get("s")?.attr("kind")?, v("robot")])?;
                                    if !value.truth()? {
                                        value
                                    } else {
                                        v(tuple(vec![
                                            s.get("s")?.attr("value")?.attr("room")?,
                                            s.get("step")?.attr("value")?.attr("room")?,
                                        ])?
                                        .has(v("все"))?)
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
                return Ok(Flow::Return(s.get("_UNCLEAR")?));
            }
            let _ = s.get("occupied")?.m("add", vec![v("clean")])?;
            continue;
        }
        if (op("eq", vec![s.get("slot")?, v("robot")])?.truth()?
            && s.get("occupied")?.has(v("clean"))?)
        {
            return Ok(Flow::Return(s.get("_UNCLEAR")?));
        }
        if op("eq", vec![s.get("slot")?, v("play")])?.truth()? {
            if op(
                "and_",
                vec![
                    s.get("occupied")?,
                    set(vec![v("music"), v("volume"), v("power_off"), v("playback")])?,
                ],
            )?
            .truth()?
            {
                return Ok(Flow::Return(s.get("_UNCLEAR")?));
            }
        }
        if (op("eq", vec![s.get("slot")?, v("music")])?.truth()?
            && tuple(vec![v("what"), v("queue"), v("remaining"), v("position")])?
                .has(s.get("step")?.attr("value")?.at(v(0i64))?)?)
        {
            continue;
        }
        if op("eq", vec![s.get("slot")?, v("tv")])?.truth()? {
            s.set("action", s.get("step")?.attr("value")?.attr("action")?)?;

            if (s.get("occupied")?.has(v("power_off"))?
                || (op("eq", vec![s.get("action")?, v("off")])?.truth()?
                    && s.get("any")?
                        .call(vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("steps")?.at(slice(none(), s.get("i")?, none())?)?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("s", item?)?;
                                    io.emit(op("eq", vec![s.get("s")?.attr("kind")?, v("tv")])?)
                                        .await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }])?
                        .truth()?))
            {
                return Ok(Flow::Return(s.get("_UNCLEAR")?));
            }
            s.set(
                "slot",
                dict(vec![
                    (v("off"), v("power_off")),
                    (v("on"), v("power_on")),
                    (v("louder"), v("tv_volume")),
                    (v("quieter"), v("tv_volume")),
                    (v("volume"), v("tv_volume")),
                    (v("mute"), v("tv_mute")),
                    (v("unmute"), v("tv_mute")),
                    (v("sub_on"), v("subs")),
                    (v("sub_eng"), v("subs")),
                    (v("sub_off"), v("subs")),
                    (v("start"), v("seek")),
                    (v("pause"), v("playback")),
                    (v("resume"), v("playback")),
                    (v("stop"), v("playback")),
                    (v("next"), v("playback")),
                    (v("prev"), v("playback")),
                ])?
                .m("get", vec![s.get("action")?, s.get("action")?])?,
            )?;
        }
        if s.get("occupied")?.has(s.get("slot")?)? {
            return Ok(Flow::Return(s.get("_UNCLEAR")?));
        }
        let _ = s.get("occupied")?.m("add", vec![s.get("slot")?])?;
    }
    // A single robot cannot run two independent jobs. Keep the requested
    // order in the existing persistent scheduler and gate on actual completion.
    s.set("robots", {
        let source = s.get("enumerate")?.call(vec![s.get("steps")?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("i", part0)?;
                s.set("step", part1)?;
            }
            if !(op("eq", vec![s.get("step")?.attr("kind")?, v("robot")])?.truth()?) {
                continue;
            }
            out.m("append", vec![s.get("i")?])?;
        }
        out
    })?;

    if op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("robots")?])?, v(1i64)],
    )?
    .truth()?
    {
        if op(
            "ne",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "sub",
                            vec![
                                s.get("robots")?.at(op("neg", vec![v(1i64)])?)?,
                                s.get("robots")?.at(v(0i64))?,
                            ],
                        )?,
                        v(1i64),
                    ],
                )?,
                s.get("len")?.call(vec![s.get("robots")?])?,
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(s.get("_UNCLEAR")?));
        }
        s.set(
            "rooms",
            s.get("tuple")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("robots")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("i", item?)?;
                        io.emit(s.get("steps")?.at(s.get("i")?)?.attr("value")?)
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?,
        )?;

        {
            let value = list(vec![
                s.get("Step")?.call(vec![v("rooms"), s.get("rooms")?])?,
            ])?;
            s.get("steps")?.put(
                slice(
                    s.get("robots")?.at(v(0i64))?,
                    op(
                        "add",
                        vec![s.get("robots")?.at(op("neg", vec![v(1i64)])?)?, v(1i64)],
                    )?,
                    none(),
                )?,
                value,
            )?;
        }
    }
    if (op(
        "eq",
        vec![
            s.get("steps")?
                .at(op("neg", vec![v(1i64)])?)?
                .attr("kind")?,
            v("play"),
        ],
    )?
    .truth()?
        && op(
            "ge",
            vec![s.get("len")?.call(vec![s.get("steps")?])?, v(2i64)],
        )?
        .truth()?
        && op(
            "eq",
            vec![
                s.get("steps")?.at(op("neg", vec![v(2i64)])?)?,
                s.get("Step")?
                    .call(vec![v("tv"), s.get("tv")?.m("Command", vec![v("on")])?])?,
            ],
        )?
        .truth()?)
    {
        s.get("steps")?.remove(op("neg", vec![v(2i64)])?)?;
    }
    return Ok(Flow::Return(
        s.get("Chain")?
            .call(vec![s.get("tuple")?.call(vec![s.get("steps")?])?])?,
    ));
    Ok(Flow::Next)
}

// None leaves a single utterance or an existing workflow entirely untouched.
fn handle_parse(s: Scope) -> Body {
    s.set(
        "raw",
        v(" ")
            .m(
                "join",
                vec![
                    s.get("text")?
                        .m("lower", vec![])?
                        .m("replace", vec![v("ё"), v("е")])?
                        .m("split", vec![])?,
                ],
            )?
            .m("strip", vec![])?,
    )?;

    // «Поставь, пожалуйста, таймер…»: вежливое слово в середине не должно
    // превращать одну просьбу в несколько действий из-за запятых вокруг него.
    s.set("raw", v(" ").m("join",vec![s.get("re")?.m("sub",vec![v("\\s*[,;]?\\s*(?:пожалуйста|будь добр[а]?|будь любезн[а]?)\\b[,;]?\\s*"),v(" "),s.get("raw")?])?.m("split",vec![])?])?)?;

    s.set(
        "raw",
        s.get("re")?.m(
            "sub",
            vec![v("\\b([а-яё]{2,})-ка\\b"), v("\\1"), s.get("raw")?],
        )?,
    )?;

    s.set(
        "raw",
        s.get("re")?
            .m("sub", vec![v("\\bже\\b\\s*"), v(""), s.get("raw")?])?
            .m("strip", vec![])?,
    )?;

    if !(s
        .get("_JOIN")?
        .m("search", vec![s.get("raw")?.m("rstrip", vec![v(".!?")])?])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("_DATE_QUESTION")?
        .m("match", vec![s.get("raw")?.m("strip", vec![])?])?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set("t", s.get("normal")?.call(vec![s.get("raw")?])?)?;

    if (s.get("_DATA")?.m("match", vec![s.get("t")?])?.truth()?
        || s.get("_DELAYED")?.m("search", vec![s.get("t")?])?.truth()?
        || s.get("re")?
            .m(
                "search",
                vec![v("\\b(?:сценарий|сценария|из задания)\\b"), s.get("t")?],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("quoted", v(""))?;

    if s.get("re")?
        .m("search", vec![v("[«»\"“”„]"), s.get("raw")?])?
        .truth()?
    {
        // A quoted movie title may contain connectors. Accept a complete, final title only.
        s.set("title", s.get("re")?.m("fullmatch",vec![v("([^«»\"“”„]+?\\b(?:и|затем|потом) (?:включи |поставь )?(?:фильм|сериал) )(?:«([^«»\"“”]+)»|\"([^«»\"“”]+)\"|„([^«»\"“”]+)“|“([^«»\"“”]+)”)[.!]?"),s.get("raw")?])?)?;

        if !(s.get("title")?.truth()?) {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "quoted",
            s.get("normal")?.call(vec![s.get("next")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source =
                    s.get("title")?
                        .m("groups", vec![])?
                        .at(slice(v(1i64), none(), none())?)?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("v", item?)?;
                        if !(s.get("v")?.truth()?) {
                            continue;
                        }
                        io.emit(s.get("v")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?])?,
        )?;

        if !(s.get("quoted")?.truth()?) {
            return Ok(Flow::Return(s.get("_UNCLEAR")?));
        }
        s.set(
            "raw",
            op("add", vec![s.get("title")?.at(v(1i64))?, v("название")])?,
        )?;
    }
    // Remove only fillers and punctuation between complete clauses. A decimal
    // or a minus sign above must never become a positive timer.
    s.set(
        "words",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\s*[,;.!?]+\\s*(?=(?:и|а|потом|затем|заодно|после этого|плюс)\\b)"),
                v(" "),
                s.get("raw")?,
            ],
        )?,
    )?;

    s.set(
        "words",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(?:слушай|пожалуйста|сперва|сначала|давай),\\s+"),
                v(""),
                s.get("words")?,
            ],
        )?,
    )?;

    s.set(
        "words",
        s.get("re")?
            .m(
                "sub",
                vec![v(",\\s*пожалуйста\\b,?"), v(""), s.get("words")?],
            )?
            .m("strip", vec![v(" .!?")])?,
    )?;

    if s.bind(
        "pair",
        s.get("_timers")?
            .call(vec![s.get("_trim")?.call(vec![s.get("words")?])?])?,
    )?
    .truth()?
    {
        if !(s.get("pair")?.attr("error")?.truth()?) {
            return Ok(Flow::Return({
                if (s.get("raw")?.has(v("?"))?
                    || s.get("_UNSAFE")?
                        .m("search", vec![s.get("raw")?])?
                        .truth()?)
                {
                    s.get("_UNCLEAR")?
                } else {
                    s.get("pair")?
                }
            }));
        }
        if !(s.get("re")?.m("search",vec![v("\\b(?:и|затем|потом) (?:скажи|поставь|включи|выключи|почисти|убери|сделай) "),s.get("words")?])?.truth()?){
return Ok(Flow::Return(s.get("_UNCLEAR")?));

}
    }
    s.set(
        "words",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(скажи|подскажи),\\s+(?=(?:сколько|который|како[ей]|какая|что)\\b)"),
                v("\\1 "),
                s.get("words")?,
            ],
        )?,
    )?;

    s.set(
        "words",
        s.get("re")?
            .m("sub", vec![v("\\b(мин|сек)\\."), v("\\1"), s.get("words")?])?,
    )?;

    s.set("words", s.get("re")?.m("sub",vec![v("\\b(час(?:а|ов)?|минут[ыуа]?|мин) и (?=(?:\\d+|[а-я]+)(?: [а-я]+)? (?:минут\\w*|секунд\\w*|сек)\\b)"),v("\\1 "),s.get("words")?])?)?;

    s.set("parts", list(vec![])?)?;

    s.set("pos", v(0i64))?;

    for item in s
        .get("_JOIN")?
        .m("finditer", vec![s.get("words")?])?
        .items()?
    {
        s.set("boundary", item?)?;
        let _ = s.get("parts")?.m(
            "append",
            vec![
                s.get("words")?
                    .at(slice(
                        s.get("pos")?,
                        s.get("boundary")?.m("start", vec![])?,
                        none(),
                    )?)?
                    .m("strip", vec![])?,
            ],
        )?;
        s.set("pos", s.get("boundary")?.m("end", vec![])?)?;

        s.set(
            "tail",
            s.get("words")?
                .at(slice(s.get("pos")?, none(), none())?)?
                .m("lstrip", vec![])?,
        )?;

        // A free-text field can end the chain, never introduce another command.
        if (s
            .get("tail")?
            .m(
                "startswith",
                vec![tuple(vec![v("добавь "), v("запиши "), v("напомни ")])?],
            )?
            .truth()?
            || s.get("re")?
                .m(
                    "match",
                    vec![
                        v("(?:(?:включи|поставь|запусти) )?(?:фильм|сериал) "),
                        s.get("tail")?,
                    ],
                )?
                .truth()?)
        {
            if !(s
                .get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("_JOIN")?.m("split", vec![s.get("tail")?])?.at(slice(
                        v(1i64),
                        none(),
                        none(),
                    )?)?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("p", item?)?;
                            io.emit(
                                s.get("_CUE")?
                                    .m("match", vec![s.get("_trim")?.call(vec![s.get("p")?])?])?,
                            )
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?)
            {
                break;
            }
            if s.get("tail")?
                .m(
                    "startswith",
                    vec![tuple(vec![v("добавь "), v("запиши "), v("напомни ")])?],
                )?
                .truth()?
            {
                return Ok(Flow::Return(s.get("_UNCLEAR")?));
            }
        }
    }
    let _ = s.get("parts")?.m(
        "append",
        vec![
            s.get("words")?
                .at(slice(s.get("pos")?, none(), none())?)?
                .m("strip", vec![])?,
        ],
    )?;
    if op(
        "lt",
        vec![s.get("len")?.call(vec![s.get("parts")?])?, v(2i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "first",
        s.get("_trim")?.call(vec![s.get("parts")?.at(v(0i64))?])?,
    )?;

    // Commas in a correction, a title or a single request are not separate actions.
    s.set(
        "other",
        s.get("any")?.call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("parts")?.at(slice(v(1i64), none(), none())?)?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("p", item?)?;
                    io.emit(
                        s.get("_CUE")?
                            .m("match", vec![s.get("_trim")?.call(vec![s.get("p")?])?])?,
                    )
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?,
    )?;

    if (!(s.get("other")?.truth()?)
        && !(s
            .get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:и|затем|потом|заодно|плюс|после этого|а еще)\\b"),
                    s.get("words")?,
                ],
            )?
            .truth()?))
    {
        if !(s
            .get("all")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("parts")?.at(slice(v(1i64), none(), none())?)?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("part", item?)?;
                        io.emit(s.get("next_room")?.call(vec![
                            op("add", vec![v("теперь "), s.get("part")?])?,
                            v("vacuum"),
                        ])?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
    }
    if (op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("text")?])?, v(400i64)],
    )?
    .truth()?
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("parts")?])?, v(10i64)],
        )?
        .truth()?)
    {
        return Ok(Flow::Return({
            if s.get("_CUE")?.m("match", vec![s.get("first")?])?.truth()? {
                s.get("_UNCLEAR")?
            } else {
                none()
            }
        }));
    }
    if (!(s.get("first")?.truth()?)
        || s.get("_DATA")?.m("match", vec![s.get("first")?])?.truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("pair", {
        if op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("parts")?])?, v(2i64)],
        )?
        .truth()?
        {
            s.get("_timers")?.call(vec![op(
                "add",
                vec![
                    op("add", vec![s.get("first")?, v(" и ")])?,
                    s.get("parts")?.at(v(1i64))?,
                ],
            )?])?
        } else {
            none()
        }
    })?;

    // A shared room can also follow both verbs: «пропылесось и помой кухню».
    if tuple(vec![
        v("пропылесось"),
        v("пропылесоси"),
        v("помой"),
        v("вымой"),
        v("убери"),
    ])?
    .has(s.get("first")?)?
    {
        s.set(
            "second",
            s.get("_step")?
                .call(vec![s.get("parts")?.at(v(1i64))?, none(), s.get("tz")?])?,
        )?;

        if (s.get("second")?.truth()?
            && op("eq", vec![s.get("second")?.attr("kind")?, v("robot")])?.truth()?
            && s.get("vacuum")?
                .attr("ROOM_LABELS")?
                .has(s.get("second")?.attr("value")?.attr("room")?)?
            && op(
                "ne",
                vec![s.get("second")?.attr("value")?.attr("room")?, v("все")],
            )?
            .truth()?)
        {
            s.set(
                "first",
                op(
                    "iadd",
                    vec![
                        s.get("first")?,
                        op(
                            "add",
                            vec![v(" "), s.get("second")?.attr("value")?.attr("room")?],
                        )?,
                    ],
                )?,
            )?;
        }
    }
    s.set("one", {
        if (s.get("pair")?.truth()? && s.get("pair")?.attr("steps")?.truth()?) {
            s.get("pair")?.attr("steps")?.at(v(0i64))?
        } else {
            s.get("_step")?
                .call(vec![s.get("first")?, none(), s.get("tz")?])?
        }
    })?;

    if (s.get("one")?.is(none())
        || op("eq", vec![s.get("one")?.attr("kind")?, v("play")])?.truth()?)
    {
        // A question mark between unrelated sentences or after a short
        // confirmation does not make the utterance a batch.
        if (s.get("other")?.truth()?
            && (s.get("_CUE")?.m("match", vec![s.get("first")?])?.truth()?
                || s.get("re")?
                    .m(
                        "search",
                        vec![
                            v("\\b(?:ли|скажу|попрошу|объясни|почему|представь|допустим|если)\\b"),
                            s.get("first")?,
                        ],
                    )?
                    .truth()?
                || s.get("re")?
                    .m(
                        "search",
                        vec![v("\\b(?:покупки|покупок)\\b"), s.get("first")?],
                    )?
                    .truth()?
                || s.get("re")?
                    .m(
                        "match",
                        vec![
                            v("(?:не |если |хочу посмотреть |скажи |подскажи )"),
                            s.get("first")?,
                        ],
                    )?
                    .truth()?))
        {
            return Ok(Flow::Return(s.get("_UNCLEAR")?));
        }
        return Ok(Flow::Return(none()));
    }
    if s.get("_UNSAFE")?
        .m("search", vec![s.get("raw")?])?
        .truth()?
    {
        return Ok(Flow::Return({
            if s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:отбой|отмена|передумала?|не надо|не нужно)$"),
                        s.get("t")?,
                    ],
                )?
                .truth()?
            {
                s.get("_CANCEL")?
            } else {
                s.get("_UNCLEAR")?
            }
        }));
    }
    s.set("steps", {
        if (s.get("pair")?.truth()? && s.get("pair")?.attr("steps")?.truth()?) {
            s.get("list")?.call(vec![s.get("pair")?.attr("steps")?])?
        } else {
            list(vec![s.get("one")?])?
        }
    })?;

    for item in s
        .get("parts")?
        .at(slice(
            s.get("len")?.call(vec![s.get("steps")?])?,
            none(),
            none(),
        )?)?
        .items()?
    {
        s.set("part", item?)?;
        s.set(
            "step",
            s.get("_step")?.call(vec![
                s.get("part")?,
                s.get("steps")?.at(op("neg", vec![v(1i64)])?)?,
                s.get("tz")?,
            ])?,
        )?;

        if s.get("step")?.is(none()) {
            return Ok(Flow::Return(s.get("_UNCLEAR")?));
        }
        let _ = s.get("steps")?.m("append", vec![s.get("step")?])?;
    }
    if s.get("quoted")?.truth()? {
        if op(
            "ne",
            vec![
                s.get("steps")?
                    .at(op("neg", vec![v(1i64)])?)?
                    .attr("kind")?,
                v("play"),
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(s.get("_UNCLEAR")?));
        }
        {
            let value = s.get("Step")?.call(vec![
                v("play"),
                s.get("replace")?.kw(
                    vec![
                        s.get("steps")?
                            .at(op("neg", vec![v(1i64)])?)?
                            .attr("value")?,
                    ],
                    vec![("title", s.get("quoted")?)],
                )?,
            ])?;
            s.get("steps")?.put(op("neg", vec![v(1i64)])?, value)?;
        }
    }
    return Ok(Flow::Return(
        s.get("_check")?
            .call(vec![s.get("steps")?, v(s.get("raw")?.has(v("?"))?)])?,
    ));
    Ok(Flow::Next)
}

// The speaker and panel share the same schedule and read-only handlers.
async fn handle_local_step(s: Scope, io: Events) -> Body {
    {
        let [part0, part1] = tuple(vec![
            s.get("step")?.attr("kind")?,
            s.get("step")?.attr("value")?,
        ])?
        .unpack()?;
        s.set("kind", part0)?;
        s.set("value", part1)?;
    }
    if op("eq", vec![s.get("kind")?, v("clock")])?.truth()? {
        return Ok(Flow::Return(
            s.get("intents")?
                .attr("match")?
                .kw(
                    vec![s.get("value")?],
                    vec![("timezone", s.get("assistant")?.attr("tz")?)],
                )?
                .attr("text")?,
        ));
    }
    if op("eq", vec![s.get("kind")?, v("shopping")])?.truth()? {
        return Ok(Flow::Return({
            let value = s.get("shopping")?.m(
                "respond",
                vec![
                    s.get("assistant")?.attr("store")?,
                    s.get("device")?,
                    s.get("value")?,
                    s.get("value")?,
                    s.get("dialog")?,
                    s.get("time")?.m("time", vec![])?,
                    dict(vec![])?,
                ],
            )?;
            if value.truth()? {
                value
            } else {
                v("Список не меняла.")
            }
        }));
    }
    if op("eq", vec![s.get("kind")?, v("read")])?.truth()? {
        s.set(
            "reply",
            io.wait(s.get("assistant")?.attr("handle")?.kw(
                vec![s.get("device")?, s.get("value")?],
                vec![("dialog", s.get("dialog")?), ("event", s.get("event")?)],
            )?)
            .await?,
        )?;

        return Ok(Flow::Return({
            if s.get("reply")?.truth()? {
                s.get("reply")?.attr("text")?
            } else {
                v("Не удалось получить ответ.")
            }
        }));
    }
    if op("eq", vec![s.get("kind")?, v("rooms")])?.truth()? {
        if s.get("assistant")?
            .attr("plans")?
            .m("room_queues", vec![s.get("device")?])?
            .truth()?
        {
            return Ok(Flow::Return(v(
                "Уже есть очередь уборки. Чтобы заменить её, скажи «отмени уборку».",
            )));
        }
        s.set("queue", {
            let source = s.get("value")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("c", item?)?;
                out.m(
                    "append",
                    vec![dict(vec![
                        (v("kind"), v("vacuum")),
                        (
                            v("params"),
                            dict(vec![
                                (v("room"), s.get("c")?.attr("room")?),
                                (v("mode"), s.get("c")?.attr("mode")?),
                            ])?,
                        ),
                        (v("wait"), v(true)),
                    ])?],
                )?;
            }
            out
        })?;

        s.set(
            "plan",
            dict(vec![
                (v("steps"), s.get("queue")?),
                (
                    v("label"),
                    s.get("assistant_plans")?
                        .m("make_label", vec![s.get("queue")?])?,
                ),
            ])?,
        )?;

        let _ = s.get("assistant_plans")?.attr("create_plan")?.kw(
            vec![s.get("assistant")?, s.get("device")?, s.get("plan")?],
            vec![("source", v("voice_rooms"))],
        )?;
        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        v("Записала уборку. Сначала "),
                        v(". Затем ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("value")?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        s.set("c", item?)?;
                                        io.emit(op(
                                            "add",
                                            vec![
                                                {
                                                    if op(
                                                        "eq",
                                                        vec![s.get("c")?.attr("mode")?, v("mop")],
                                                    )?
                                                    .truth()?
                                                    {
                                                        v("помыть ")
                                                    } else {
                                                        v("пропылесосить ")
                                                    }
                                                },
                                                dict(vec![
                                                    (v("кухня"), v("кухню")),
                                                    (v("гостиная"), v("гостиную")),
                                                    (v("спальня"), v("спальню")),
                                                    (v("прихожая"), v("прихожую")),
                                                ])?
                                                .m(
                                                    "get",
                                                    vec![
                                                        s.get("c")?.attr("room")?,
                                                        s.get("c")?.attr("room")?,
                                                    ],
                                                )?,
                                            ],
                                        )?)
                                        .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                    ],
                )?,
                v("."),
            ],
        )?));
    }
    if tuple(vec![v("timer"), v("alarm"), v("reminder")])?.has(s.get("kind")?)? {
        s.set("due", {
            let value = s.get("value")?.attr("due")?;
            if value.truth()? {
                value
            } else {
                op(
                    "add",
                    vec![s.get("started")?, s.get("value")?.attr("seconds")?],
                )?
            }
        })?;

        if op("le", vec![s.get("due")?, s.get("time")?.m("time", vec![])?])?.truth()? {
            return Ok(Flow::Return(v("Время уже прошло.")));
        }
        s.set(
            "result",
            s.get("assistant")?.attr("create_schedule")?.kw(
                vec![
                    s.get("device")?,
                    s.get("kind")?,
                    s.get("value")?.attr("label")?,
                    s.get("due")?,
                    dict(vec![])?,
                ],
                vec![
                    ("dialog", s.get("dialog")?),
                    ("source", {
                        if s.get("value")?.attr("seconds")?.truth()? {
                            combine(vec![
                                v("на "),
                                format_field(s.get("value")?.attr("seconds")?, "", v(""))?,
                                v(" секунд"),
                            ])?
                        } else {
                            v("")
                        }
                    }),
                    ("requested_seconds", s.get("value")?.attr("seconds")?),
                ],
            )?,
        )?;

        return Ok(Flow::Return(s.get("result")?.attr("text")?));
    }
    return Err(error(
        s.get("ValueError")?.call(vec![v("unknown local step")])?,
    ));
    Ok(Flow::Next)
}
