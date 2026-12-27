use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "spoken_time.seconds" => finish(handle_seconds(s)),
        "spoken_time.length_timer" => finish(handle_length_timer(s)),
        "spoken_time.timer_request" => finish(handle_timer_request(s)),
        "spoken_time.media_move" => finish(handle_media_move(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_seconds(s: Scope) -> Body {
    s.set(
        "spoken_numbers",
        s.import("emby_commands", 1, "spoken_numbers")?,
    )?;
    if s.get("_SIMPLE")?.has(s.get("value")?)? {
        return Ok(Flow::Return(s.get("_SIMPLE")?.at(s.get("value")?)?));
    }
    if tuple(vec![v("час"), v("минуту"), v("секунду")])?.has(s.get("value")?)? {
        s.set("value", op("add", vec![v("1 "), s.get("value")?])?)?;
    }
    {
        let [part0, part1] = tuple(vec![v(0i64), v(86400i64)])?.unpack()?;
        s.set("total", part0)?;
        s.set("previous", part1)?;
    }
    while s
        .bind("part", s.get("_PART")?.m("match", vec![s.get("value")?])?)?
        .truth()?
    {
        {
            let [part0, part1, part2] = s.get("part")?.m("groups", vec![])?.unpack()?;
            s.set("amount", part0)?;
            s.set("half", part1)?;
            s.set("unit", part2)?;
        }
        s.set("multiplier", {
            if s.get("unit")?.m("startswith", vec![v("час")])?.truth()? {
                v(3600i64)
            } else {
                {
                    if s.get("unit")?.m("startswith", vec![v("мин")])?.truth()? {
                        v(60i64)
                    } else {
                        v(1i64)
                    }
                }
            }
        })?;

        if (op("ge", vec![s.get("multiplier")?, s.get("previous")?])?.truth()?
            || (s.get("half")?.truth()?
                && op("eq", vec![s.get("multiplier")?, v(1i64)])?.truth()?))
        {
            return Ok(Flow::Return(none()));
        }
        s.set("number", {
            if tuple(vec![v("пару"), v("пара")])?.has(s.get("amount")?)? {
                v("2")
            } else {
                s.get("spoken_numbers")?.call(vec![s.get("amount")?])?
            }
        })?;

        if !(s.get("number")?.m("isdigit", vec![])?.truth()?) {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "total",
            op(
                "iadd",
                vec![
                    s.get("total")?,
                    op(
                        "add",
                        vec![
                            op(
                                "mul",
                                vec![
                                    s.get("int")?.call(vec![s.get("number")?])?,
                                    s.get("multiplier")?,
                                ],
                            )?,
                            {
                                if s.get("half")?.truth()? {
                                    op("floordiv", vec![s.get("multiplier")?, v(2i64)])?
                                } else {
                                    v(0i64)
                                }
                            },
                        ],
                    )?,
                ],
            )?,
        )?;

        if op(
            "eq",
            vec![
                s.get("part")?.m("end", vec![])?,
                s.get("len")?.call(vec![s.get("value")?])?,
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return({
                if {
                    let left = v(0i64);
                    let right = s.get("total")?;
                    if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                        let left = right;
                        let right = v(86400i64);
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
                .truth()?
                {
                    s.get("total")?
                } else {
                    none()
                }
            }));
        }
        if (s.get("half")?.truth()?
            || op(
                "ne",
                vec![
                    s.get("value")?.at(s.get("part")?.m("end", vec![])?)?,
                    v(" "),
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "value",
            s.get("value")?
                .at(slice(
                    op("add", vec![s.get("part")?.m("end", vec![])?, v(1i64)])?,
                    none(),
                    none(),
                )?)?
                .m("removeprefix", vec![v("и ")])?,
        )?;

        s.set("previous", s.get("multiplier")?)?;
    }
    Ok(Flow::Return(none()))
}

// An incomplete or cancelled timer must never turn into a title search.
fn handle_length_timer(s: Scope) -> Body {
    if s.get("re")?
        .m("search", vec![v("[«»\"“”]"), s.get("text")?])?
        .truth()?
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return(s.get("bool")?.call(vec![
        s.get("_TIMER_LIKE")?.m(
            "match",
            vec![s.get("_LEAD")?.m(
                "sub",
                vec![v(""), s.get("normal")?.call(vec![s.get("text")?])?],
            )?],
        )?,
    ])?));
    Ok(Flow::Next)
}

fn handle_timer_request(s: Scope) -> Body {
    if (op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("text")?])?, v(160i64)],
    )?
    .truth()?
        || s.get("_UNSAFE")?
            .m("search", vec![s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "t",
        s.get("_LEAD")?
            .m(
                "sub",
                vec![v(""), s.get("normal")?.call(vec![s.get("text")?])?],
            )?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    if s.get("re")?.m("fullmatch",vec![v("сколько (?:еще |времени )?(?:осталось )?до (?:звонка|сигнала|конца) таймера|через сколько (?:прозвенит|сработает|закончится) таймер"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(v("сколько осталось на таймере")));

}
    if (s.get("text")?.has(v("?"))?
        && !(s
            .get("normal")?
            .call(vec![s.get("text")?])?
            .m("startswith", vec![v("можешь ")])?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    s.set("label", none())?;

    s.set(
        "t",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\bчасовой таймер\\b"),
                v("одночасовой таймер"),
                s.get("t")?,
            ],
        )?,
    )?;

    {
        let [part0, part1, part2] = s.get("t")?.m("partition", vec![v(" нет ")])?.unpack()?;
        s.set("first", part0)?;
        s.set("repair", part1)?;
        s.set("revised", part2)?;
    }
    if s.bind(
        "adjective",
        s.get("_TIMER_LENGTH")?
            .m("fullmatch", vec![s.get("first")?])?,
    )?
    .truth()?
    {
        {
            let [part0, part1, part2] = s.get("adjective")?.m("groups", vec![])?.unpack()?;
            s.set("number", part0)?;
            s.set("unit", part1)?;
            s.set("label", part2)?;
        }
        s.set("count", {
            if s.get("number")?.m("isdigit", vec![])?.truth()? {
                s.get("int")?.call(vec![s.get("number")?])?
            } else {
                s.get("_ADJECTIVE")?.m("get", vec![s.get("number")?])?
            }
        })?;

        if !(s.get("count")?.truth()?) {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "multiplier",
            dict(vec![
                (v("минутный"), v(60i64)),
                (v("секундный"), v(1i64)),
                (v("часовой"), v(3600i64)),
            ])?
            .at(s.get("unit")?)?,
        )?;

        s.set(
            "delay",
            op("mul", vec![s.get("count")?, s.get("multiplier")?])?,
        )?;

        if s.get("repair")?.truth()? {
            s.set(
                "value",
                s.get("revised")?
                    .m("removeprefix", vec![v("лучше ")])?
                    .m("removeprefix", vec![v("на ")])?,
            )?;

            if s.get("re")?
                .m("fullmatch", vec![s.get("_COUNT")?, s.get("value")?])?
                .truth()?
            {
                s.set(
                    "value",
                    op(
                        "iadd",
                        vec![
                            s.get("value")?,
                            dict(vec![
                                (v(60i64), v(" минут")),
                                (v(1i64), v(" секунд")),
                                (v(3600i64), v(" часов")),
                            ])?
                            .at(s.get("multiplier")?)?,
                        ],
                    )?,
                )?;
            }
            s.set("delay", s.get("seconds")?.call(vec![s.get("value")?])?)?;
        }
    } else {
        if s.bind("signal", {
            let value = s.get("re")?.m(
                "fullmatch",
                vec![
                    op("add", vec![s.get("_SIGNAL")?, v(" через (.+)")])?,
                    s.get("t")?,
                ],
            )?;
            if value.truth()? {
                value
            } else {
                s.get("re")?.m(
                    "fullmatch",
                    vec![
                        op("add", vec![v("через (.+) "), s.get("_SIGNAL")?])?,
                        s.get("t")?,
                    ],
                )?
            }
        })?
        .truth()?
        {
            s.set(
                "delay",
                s.get("seconds")?
                    .call(vec![s.get("signal")?.at(v(1i64))?])?,
            )?;
        } else {
            if s.bind(
                "named",
                s.get("re")?.m(
                    "fullmatch",
                    vec![v("(?:засеки|отсчитай)(?: мне)? (.+)"), s.get("t")?],
                )?,
            )?
            .truth()?
            {
                {
                    let [part0, part1, part2] = s
                        .get("named")?
                        .at(v(1i64))?
                        .m("partition", vec![v(" для ")])?
                        .unpack()?;
                    s.set("before", part0)?;
                    s.set("sep", part1)?;
                    s.set("after", part2)?;
                }
                if s.get("sep")?.truth()? {
                    {
                        let [part0, part1] = tuple(vec![
                            s.get("seconds")?
                                .call(vec![s.get("before")?.m("removeprefix", vec![v("на ")])?])?,
                            s.get("after")?,
                        ])?
                        .unpack()?;
                        s.set("delay", part0)?;
                        s.set("label", part1)?;
                    }
                } else {
                    if s.get("before")?.m("startswith", vec![v("для ")])?.truth()? {
                        s.set(
                            "words",
                            s.get("before")?.m("split", vec![])?.at(slice(
                                v(1i64),
                                none(),
                                none(),
                            )?)?,
                        )?;

                        {
                            let mut exhausted = true;
                            for item in s
                                .get("range")?
                                .call(vec![
                                    v(1i64),
                                    s.get("min")?.call(vec![
                                        v(4i64),
                                        s.get("len")?.call(vec![s.get("words")?])?,
                                    ])?,
                                ])?
                                .items()?
                            {
                                s.set("length", item?)?;
                                s.set(
                                    "label",
                                    v(" ").m(
                                        "join",
                                        vec![s.get("words")?.at(slice(
                                            none(),
                                            s.get("length")?,
                                            none(),
                                        )?)?],
                                    )?,
                                )?;

                                s.set(
                                    "delay",
                                    s.get("seconds")?.call(vec![
                                        v(" ")
                                            .m(
                                                "join",
                                                vec![s.get("words")?.at(slice(
                                                    s.get("length")?,
                                                    none(),
                                                    none(),
                                                )?)?],
                                            )?
                                            .m("removeprefix", vec![v("на ")])?,
                                    ])?,
                                )?;

                                if s.get("delay")?.truth()? {
                                    exhausted = false;
                                    break;
                                }
                            }
                            if exhausted {
                                return Ok(Flow::Return(none()));
                            }
                        }
                    } else {
                        return Ok(Flow::Return(none()));
                    }
                }
            } else {
                return Ok(Flow::Return(none()));
            }
        }
    }
    if (!(s.get("delay")?.truth()?) || op("gt", vec![s.get("delay")?, v(86400i64)])?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    if s.get("label")?.truth()? {
        s.set("valid_label", s.import("timer_controls", 1, "valid_label")?)?;
        if (!(s.get("valid_label")?.call(vec![s.get("label")?])?.truth()?) || s.get("any")?.call(vec![{
let s_gen=s.get("_rust_iter")?;let source=s.get("label")?.m("split",vec![])?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("word", item?)?;
io.emit(s.get("re")?.m("fullmatch",vec![s.get("_COUNT")?,s.get("word")?])?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}])?.truth()? || s.get("re")?.m("search",vec![v("\\b(?:не|нет|отбой|через|пару|полторы?|если|завтра|сегодня|минут\\w*|час\\w*|секунд\\w*)\\b"),s.get("label")?])?.truth()?){
return Ok(Flow::Return(none()));

}
    }
    return Ok(Flow::Return(combine(vec![
        v("поставь таймер"),
        format_field(
            {
                if s.get("label")?.truth()? {
                    op("add", vec![v(" "), s.get("label")?])?
                } else {
                    v("")
                }
            },
            "",
            v(""),
        )?,
        v(" на "),
        format_field(s.get("delay")?, "", v(""))?,
        v(" секунд"),
    ])?));
    Ok(Flow::Next)
}

fn handle_media_move(s: Scope) -> Body {
    if (op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("text")?])?, v(140i64)],
    )?
    .truth()?
        || s.get("text")?.has(v("?"))?
        || s.get("_UNSAFE")?
            .m("search", vec![s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "t",
        s.get("_LEAD")?
            .m(
                "sub",
                vec![v(""), s.get("normal")?.call(vec![s.get("text")?])?],
            )?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    s.set(
        "screen",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(.+) (?:на телевизоре|на тв|в эмби|в emby)"), s.get("t")?],
        )?,
    )?;

    if s.get("screen")?.truth()? {
        s.set("t", s.get("screen")?.at(v(1i64))?)?;
    }
    s.set("item", s.get("_ITEM")?.m("search", vec![s.get("t")?])?)?;

    s.set("target", {
        if s.get("item")?.truth()? {
            s.get("_MEDIA")?.at(s.get("item")?.at(v(1i64))?)?
        } else {
            v("")
        }
    })?;

    if s.get("screen")?.truth()? {
        if op("eq", vec![s.get("target")?, v("music")])?.truth()? {
            return Ok(Flow::Return(none()));
        }
        s.set("target", v("video"))?;
    }
    if s.get("item")?.truth()? {
        s.set(
            "t",
            v(" ").m(
                "join",
                vec![
                    op(
                        "add",
                        vec![
                            s.get("t")?.at(slice(
                                none(),
                                s.get("item")?.m("start", vec![])?,
                                none(),
                            )?)?,
                            s.get("t")?.at(slice(
                                s.get("item")?.m("end", vec![])?,
                                none(),
                                none(),
                            )?)?,
                        ],
                    )?
                    .m("split", vec![])?,
                ],
            )?,
        )?;
    }
    if (op("eq",vec![s.get("target")?,v("music")])?.truth()? && s.get("re")?.m("fullmatch",vec![v("(?:(?:включи|сыграй|поставь|начни|верни|давай) )?(?:сначала|с начала|с самого начала|в начало)"),s.get("t")?])?.truth()?){
return Ok(Flow::Return(s.get("Move")?.call(vec![s.get("target")?,v(0i64)])?));

}
    if s.bind("repeat", s.get("re")?.m("fullmatch",vec![v("(?:повтори|покажи еще раз|проиграй еще раз|повтори еще раз) последн(?:ие|их|юю|ий) (.+)"),s.get("t")?])?)?.truth()?{
{
let [part0,part1]=tuple(vec![s.get("repeat")?.at(v(1i64))?,op("neg",vec![v(1i64)])?])?.unpack()?;s.set("amount", part0)?;
s.set("sign", part1)?;

}

}else{
s.set("command", s.get("re")?.m("fullmatch",vec![v("(перемотай|мотни|отмотай|верни|откати|промотай|пропусти|пролистай)(?: (вперед|назад))?(?: на)? (.+?)(?: (вперед|назад))?"),s.get("t")?])?)?;

if !(s.get("command")?.truth()?){
return Ok(Flow::Return(none()));

}
{
let [part0,part1,part2,part3]=s.get("command")?.m("groups",vec![])?.unpack()?;s.set("verb", part0)?;
s.set("first", part1)?;
s.set("amount", part2)?;
s.set("last", part3)?;

}
s.set("implied", s.get("_DIRECTION")?.m("get",vec![s.get("verb")?])?)?;

s.set("sign", dict(vec![(v("вперед"),v(1i64)),(v("назад"),op("neg",vec![v(1i64)])?)])?.m("get",vec![{
let value=s.get("first")?;if value.truth()? {value} else { s.get("last")? }
},s.get("implied")?])?)?;

if (!(s.get("sign")?.truth()?) || (s.get("first")?.truth()? && s.get("last")?.truth()?) || (s.get("implied")?.truth()? && op("ne",vec![s.get("implied")?,s.get("sign")?])?.truth()?)){
return Ok(Flow::Return(none()));

}

}
    if s.bind("duration", s.get("seconds")?.call(vec![s.get("amount")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Move")?.call(vec![
            s.get("target")?,
            op("mul", vec![s.get("sign")?, s.get("duration")?])?,
        ])?));
    }
    Ok(Flow::Return(none()))
}
