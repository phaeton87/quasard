use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "spoken_requests._cleaning" => finish(handle_cleaning(s)),
        "spoken_requests.next_room" => finish(handle_next_room(s)),
        "spoken_requests._tv_sound" => finish(handle_tv_sound(s)),
        "spoken_requests.spoken_control" => finish(handle_spoken_control(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_cleaning(s: Scope) -> Body {
    if s.bind(
        "m",
        s.get("_ROOM_FIRST")?.m("fullmatch", vec![s.get("t")?])?,
    )?
    .truth()?
    {
        {
            let [part0, part1] = s.get("m")?.m("groups", vec![])?.unpack()?;
            s.set("room", part0)?;
            s.set("task", part1)?;
        }
    } else {
        if s.bind("m", s.get("_ROOM_LAST")?.m("fullmatch", vec![s.get("t")?])?)?
            .truth()?
        {
            {
                let [part0, part1] = s.get("m")?.m("groups", vec![])?.unpack()?;
                s.set("task", part0)?;
                s.set("room", part1)?;
            }
        } else {
            return Ok(Flow::Return(none()));
        }
    }
    if s.get("_WET")?
        .m("fullmatch", vec![s.get("task")?])?
        .truth()?
    {
        return Ok(Flow::Return(op(
            "add",
            vec![v("помой "), s.get("_ROOMS")?.at(s.get("room")?)?],
        )?));
    }
    if s.get("_DRY")?
        .m("fullmatch", vec![s.get("task")?])?
        .truth()?
    {
        return Ok(Flow::Return(op(
            "add",
            vec![v("убери "), s.get("_ROOMS")?.at(s.get("room")?)?],
        )?));
    }
    Ok(Flow::Return(none()))
}

// Only consumed by the next turn of a successful room-specific voice command.
fn handle_next_room(s: Scope) -> Body {
    if (!tuple(vec![v("mop"), v("vacuum")])?.has(s.get("mode")?)?
        || s.get("re")?
            .m("search", vec![v("[?«»\"“”…]|\\.{2,}"), s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "t",
        s.get("normal")?
            .call(vec![s.get("text")?])?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    s.set("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("(?:а |и )?(?:теперь |еще |так же |то же самое )"),
                                s.get("_ROOM")?,
                            ],
                        )?,
                        v("(?: тоже)?"),
                    ],
                )?,
                s.get("t")?,
            ],
        )?;
        if value.truth()? {
            value
        } else {
            s.get("re")?.m(
                "fullmatch",
                vec![
                    op(
                        "add",
                        vec![
                            op("add", vec![v("(?:и |а )?"), s.get("_ROOM")?])?,
                            v(" (?:тоже|так же|то же самое)"),
                        ],
                    )?,
                    s.get("t")?,
                ],
            )?
        }
    })?;

    if s.get("m")?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                {
                    if op("eq", vec![s.get("mode")?, v("mop")])?.truth()? {
                        v("помой ")
                    } else {
                        v("убери ")
                    }
                },
                s.get("_ROOMS")?.at(s.get("m")?.at(v(1i64))?)?,
            ],
        )?));
    }
    Ok(Flow::Return(none()))
}

fn handle_tv_sound(s: Scope) -> Body {
    if !(s
        .get("re")?
        .m(
            "search",
            vec![
                op(
                    "add",
                    vec![op("add", vec![v("\\b"), s.get("_TV")?])?, v("\\b")],
                )?,
                s.get("t")?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("t", s.get("t")?.m("removeprefix", vec![v("сделай ")])?)?;

    s.set("target", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![op("add", vec![s.get("_TV")?, v(" (.+)")])?, s.get("t")?],
        )?;
        if value.truth()? {
            value
        } else {
            s.get("re")?.m(
                "fullmatch",
                vec![op("add", vec![v("(.+?) "), s.get("_TV")?])?, s.get("t")?],
            )?
        }
    })?;

    if s.get("target")?.truth()? {
        s.set("body", s.get("target")?.at(v(1i64))?)?;
    } else {
        if s.bind(
            "target",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    op(
                        "add",
                        vec![
                            op("add", vec![v("(звук|громкость) "), s.get("_TV")?])?,
                            v(" (\\w+)"),
                        ],
                    )?,
                    s.get("t")?,
                ],
            )?,
        )?
        .truth()?
        {
            s.set(
                "body",
                op(
                    "add",
                    vec![
                        op("add", vec![s.get("target")?.at(v(1i64))?, v(" ")])?,
                        s.get("target")?.at(v(2i64))?,
                    ],
                )?,
            )?;
        } else {
            return Ok(Flow::Return(none()));
        }
    }
    s.set("pair", s.get("re")?.m("fullmatch",vec![v("(?:сделай )?(?:звук |громкость )?(?:чуть |немного )?(\\w+)(?: звук| громкость)?"),s.get("body")?])?)?;

    if (!(s.get("pair")?.truth()?) || !s.get("_SOUND")?.has(s.get("pair")?.at(v(1i64))?)?) {
        return Ok(Flow::Return(none()));
    }
    if (tuple(vec![v("отключи"), v("выключи"), v("включи"), v("верни")])?
        .has(s.get("pair")?.at(v(1i64))?)?
        && !s.get("body")?.m("split", vec![])?.has(v("звук"))?)
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            s.get("_SOUND")?.at(s.get("pair")?.at(v(1i64))?)?,
            v(" на телевизоре"),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_spoken_control(s: Scope) -> Body {
    if (op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("text")?])?, v(160i64)],
    )?
    .truth()?
        || s.get("re")?
            .m("search", vec![v("[«»\"“”…]|\\.{2,}"), s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "t",
        s.get("_ADDRESS")?
            .m(
                "sub",
                vec![v(""), s.get("normal")?.call(vec![s.get("text")?])?],
            )?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    if s.get("re")?.m("fullmatch",vec![v("(?:скажи |подскажи )?(?:кто (?:исполняет|поет) (?:эту песню|этот трек)|чья это песня|что за композиция (?:сейчас )?играет)"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(v("как называется эта песня")));

}
    if s.get("re")?.m("fullmatch",vec![v("(?:что|какая песня|какой трек) (?:будет играть|заиграет) (?:следующим|следующей|дальше)|(?:что|какая песня) (?:пойдет|будет) после этой песни"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(v("что дальше в очереди")));

}
    if (s.get("text")?.has(v("?"))? && !(s.get("re")?.m("fullmatch",vec![v("(?:(?:а )?(?:ты )?(?:можешь|не могла бы(?: ты)?) .+|(?:пропылесосишь|помоешь) .+)"),s.get("normal")?.call(vec![s.get("text")?])?])?.truth()?)){
return Ok(Flow::Return(none()));

}
    if s.bind("command", {
        let value = s.get("_cleaning")?.call(vec![s.get("t")?])?;
        if value.truth()? {
            value
        } else {
            s.get("_tv_sound")?.call(vec![s.get("t")?])?
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(s.get("command")?));
    }
    return Ok(Flow::Return(s.get("next")?.call(vec![
        {
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("_CONTROLS")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    {
                        let [part0, part1] = item?.unpack()?;
                        s.set("pattern", part0)?;
                        s.set("command", part1)?;
                    }
                    if !(s
                        .get("pattern")?
                        .m("fullmatch", vec![s.get("t")?])?
                        .truth()?)
                    {
                        continue;
                    }
                    io.emit(s.get("command")?).await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        },
        none(),
    ])?));
    Ok(Flow::Next)
}
