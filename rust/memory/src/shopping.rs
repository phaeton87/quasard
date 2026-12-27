use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "shopping._parse" => finish(handle_parse(s)),
        "shopping._parts" => finish(handle_parts(s)),
        "shopping._addition" => finish(handle_addition(s)),
        "shopping.batch_addition" => finish(handle_batch_addition(s)),
        "shopping._signature" => finish(handle_signature(s)),
        "shopping.respond_remember" => finish(handle_respond_remember(s)),
        "shopping.respond" => finish(handle_respond(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_parse(s: Scope) -> Body {
    if s.get("re")?.m("match",vec![v("(?:добавь|запиши|замени|исправь|удали|убери) (?:в |к )?(?:заметк\\w*|идею|дело|дела|список дел|списка дел|таймер|будильник|напоминание)\\b"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(none()));

}
    if (tuple(vec![v("список покупок"),v("что купить"),v("прочитай список покупок"),v("покажи покупки"),v("что в списке покупок"),v("что у меня в списке покупок")])?.has(s.get("t")?)? || s.get("re")?.m("fullmatch",vec![v("(?:а )?что (?:у нас |у меня |нам |мне )?(?:еще )?(?:осталось|нужно|надо) (?:докупить|купить)"),s.get("t")?])?.truth()?){
return Ok(Flow::Return(s.get("Request")?.call(vec![v("list")])?));

}
    if s.get("re")?.m("fullmatch",vec![combine(vec![v("(?:а )?сколько (?:всего )?(?:(?:пунктов|позиций|товаров|продуктов) )?(?:у нас |у меня )?"),format_field(s.get("_IN")?,"",v(""))?])?,s.get("t")?])?.truth()?{
return Ok(Flow::Return(s.get("Request")?.call(vec![v("count")])?));

}
    if (s.get("re")?.m("fullmatch",vec![v("(?:а )?сколько(?: (?:сейчас|всего|еще|у меня|у нас|осталось|в списке|покупок|покупки|позиций|пунктов|товаров|продуктов))+"),s.get("t")?])?.truth()? && s.get("re")?.m("search",vec![v("\\b(?:покуп\\w*|позиц\\w*|пункт\\w*|товар\\w*|продукт\\w*)\\b"),s.get("t")?])?.truth()?){
return Ok(Flow::Return(s.get("Request")?.call(vec![v("count")])?));

}
    if op("eq", vec![s.get("t")?, v("очисти список покупок")])?.truth()? {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("clear")])?));
    }
    if s.bind("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![
                combine(vec![
                    v("(?:и |а )?еще (?:добавь |запиши )?"),
                    format_field(s.get("_TO")?, "", v(""))?,
                    v(" (.+)"),
                ])?,
                s.get("t")?,
            ],
        )?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("re")?.m(
                    "fullmatch",
                    vec![
                        combine(vec![
                            v("(?:и |а )?еще (?:добавь |запиши )?(.+) "),
                            format_field(s.get("_TO")?, "", v(""))?,
                        ])?,
                        s.get("t")?,
                    ],
                )?;
                if value.truth()? {
                    value
                } else {
                    {
                        let value = s.get("re")?.m(
                            "fullmatch",
                            vec![
                                combine(vec![
                                    v("(?:добавь|запиши) "),
                                    format_field(s.get("_TO")?, "", v(""))?,
                                    v("(?:[: ,]+(.+))?"),
                                ])?,
                                s.get("t")?,
                            ],
                        )?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("re")?.m(
                                "fullmatch",
                                vec![
                                    combine(vec![
                                        v("(?:добавь|запиши) (.+?) "),
                                        format_field(s.get("_TO")?, "", v(""))?,
                                    ])?,
                                    s.get("t")?,
                                ],
                            )?
                        }
                    }
                }
            }
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("add"), {
            let value = s.get("m")?.at(v(1i64))?;
            if value.truth()? { value } else { v("") }
        }])?));
    }
    if s.bind("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![
                combine(vec![
                    format_field(s.get("_REMOVE")?, "", v(""))?,
                    v(" (.+?) "),
                    format_field(s.get("_FROM")?, "", v(""))?,
                ])?,
                s.get("t")?,
            ],
        )?;
        if value.truth()? {
            value
        } else {
            s.get("re")?.m(
                "fullmatch",
                vec![
                    combine(vec![
                        format_field(s.get("_REMOVE")?, "", v(""))?,
                        v(" "),
                        format_field(s.get("_FROM")?, "", v(""))?,
                        v(" (.+)"),
                    ])?,
                    s.get("t")?,
                ],
            )?
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("finish"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![
                combine(vec![
                    v("(?:исправь|замени|поменяй) (?:покупку|"),
                    format_field(s.get("_IN")?, "", v(""))?,
                    v(") (.+?) на (.+)"),
                ])?,
                s.get("t")?,
            ],
        )?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("re")?.m(
                    "fullmatch",
                    vec![
                        combine(vec![
                            format_field(s.get("_IN")?, "", v(""))?,
                            v(" (?:исправь|замени|поменяй) (.+?) на (.+)"),
                        ])?,
                        s.get("t")?,
                    ],
                )?;
                if value.truth()? {
                    value
                } else {
                    s.get("re")?.m(
                        "fullmatch",
                        vec![
                            combine(vec![
                                v("(?:исправь|замени|поменяй) (.+?) на (.+) "),
                                format_field(s.get("_IN")?, "", v(""))?,
                            ])?,
                            s.get("t")?,
                        ],
                    )?
                }
            }
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![
            v("rename"),
            s.get("m")?.at(v(1i64))?,
            s.get("m")?.at(v(2i64))?,
        ])?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("что (?:я |мы )?(?:уже )?(?:купил[аи]?|взял[аи]?)|что (?:уже )?куплено"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?.call(vec![v("bought_list")])?,
        ));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(?:(?:я|мы) )?(?:уже )?купил[аи]? (.+)"), s.get("t")?],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("bought"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    // Don't interpret a dictated note, a reminder or a new command by its tail.
    if s.get("re")?.m("match",vec![v("(?:напомни|добавь (?:дело|в дела)|запиши|создай|сохрани|заметка|запомни|поставь|включи|выключи|найди|расскажи|поищи|в заметки|к заметке)\\b"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(none()));

}
    s.set("t", s.get("t")?.m("removeprefix", vec![v("а ")])?)?;

    if s.get("re")?
        .m(
            "match",
            vec![
                v("(?:как|зачем|когда|где|почему|если|какие|кто)\\b"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    if s.bind("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![
                combine(vec![
                    v("(.+?) (?:(?:у нас|у меня) )?(?:уже )?есть "),
                    format_field(s.get("_IN")?, "", v(""))?,
                ])?,
                s.get("t")?,
            ],
        )?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("re")?.m(
                    "fullmatch",
                    vec![
                        combine(vec![
                            format_field(s.get("_IN")?, "", v(""))?,
                            v(" (?:уже )?есть (.+)"),
                        ])?,
                        s.get("t")?,
                    ],
                )?;
                if value.truth()? {
                    value
                } else {
                    {
                        let value = s.get("re")?.m(
                            "fullmatch",
                            vec![
                                combine(vec![
                                    v("есть(?: ли)? (.+?) "),
                                    format_field(s.get("_IN")?, "", v(""))?,
                                ])?,
                                s.get("t")?,
                            ],
                        )?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("re")?.m(
                                "fullmatch",
                                vec![
                                    combine(vec![
                                        v("(?:ты )?добавила (.+?) "),
                                        format_field(s.get("_TO")?, "", v(""))?,
                                    ])?,
                                    s.get("t")?,
                                ],
                            )?
                        }
                    }
                }
            }
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("contains"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:надо|нужно) ли (?:нам |мне )?купить (.+)"),
                s.get("t")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("contains"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if !(s.get("active")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    if tuple(vec![
        v("что осталось"),
        v("что еще осталось"),
        v("что осталось в списке"),
        v("что еще в списке"),
    ])?
    .has(s.get("t")?)?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![v("list")])?));
    }
    if s.bind("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![v("(.+?) (?:уже )?(?:там |в списке )есть"), s.get("t")?],
        )?;
        if value.truth()? {
            value
        } else {
            {
                let value = s
                    .get("re")?
                    .m("fullmatch", vec![v("(.+?) (?:уже )?в списке"), s.get("t")?])?;
                if value.truth()? {
                    value
                } else {
                    s.get("re")?.m(
                        "fullmatch",
                        vec![v("(.+?) (?:надо|нужно) купить"), s.get("t")?],
                    )?
                }
            }
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("contains"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![
                combine(vec![
                    v("(.+?) (?:(?:я|мы) )?(?:уже )?"),
                    format_field(s.get("_DONE")?, "", v(""))?,
                ])?,
                s.get("t")?,
            ],
        )?;
        if value.truth()? {
            value
        } else {
            s.get("re")?.m(
                "fullmatch",
                vec![
                    combine(vec![v("(?:я |мы )?(?:уже )?взял[аи]? (.+)")])?,
                    s.get("t")?,
                ],
            )?
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("bought"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind(
        "m",
        s.get("re")?
            .m("fullmatch", vec![v("добавь еще (.+)"), s.get("t")?])?,
    )?
    .truth()?
    {
        return Ok(Flow::Return({
            if s.get("_OTHER_TOPIC")?
                .m("search", vec![s.get("m")?.at(v(1i64))?])?
                .truth()?
            {
                none()
            } else {
                s.get("Request")?
                    .call(vec![v("add"), s.get("m")?.at(v(1i64))?])?
            }
        }));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(?:и )?еще (добавь |запиши )?(.+)"), s.get("t")?],
        )?,
    )?
    .truth()?
    {
        if s.get("_OTHER_TOPIC")?
            .m("search", vec![s.get("m")?.at(v(2i64))?])?
            .truth()?
        {
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(s.get("Request")?.kw(
            vec![v("add"), s.get("m")?.at(v(2i64))?],
            vec![("implicit", v(!(s.get("m")?.at(v(1i64))?.truth()?)))],
        )?));
    }
    s.set(
        "plain",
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
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:нет )?вместо (\\w+) (?:добавь |возьми |лучше )?(.+)"),
                s.get("plain")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![
            v("instead"),
            s.get("m")?.at(v(1i64))?,
            s.get("m")?.at(v(2i64))?,
        ])?));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:нет )?(.+?) (?:пока )?не (?:надо|нужно)"),
                s.get("plain")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("decline"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![v("(?:нет |ой )?не (.+?) а (.+)"), s.get("plain")?],
        )?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("re")?.m(
                    "fullmatch",
                    vec![v("(?:замени|поменяй) (.+?) на (.+)"), s.get("plain")?],
                )?;
                if value.truth()? {
                    value
                } else {
                    s.get("re")?.m(
                        "fullmatch",
                        vec![v("(.+?) замени на (.+)"), s.get("plain")?],
                    )?
                }
            }
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.call(vec![
            v("replace"),
            s.get("m")?.at(v(1i64))?,
            s.get("m")?.at(v(2i64))?,
        ])?));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:нет лучше|ой лучше|нет давай лучше) (.+)"),
                s.get("plain")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("Request")?.kw(
            vec![v("last")],
            vec![("replacement", s.get("m")?.at(v(1i64))?)],
        )?));
    }
    if s.bind("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![v("(?:убери|вычеркни) (.+) из списка"), s.get("t")?],
        )?;
        if value.truth()? {
            value
        } else {
            s.get("re")?.m(
                "fullmatch",
                vec![v("(?:вычеркни|убери из списка) (.+)"), s.get("t")?],
            )?
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .call(vec![v("finish"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if (s.get("asked")?.truth()?
        && s.bind("parts", s.get("_parts")?.call(vec![s.get("t")?])?)?
            .truth()?
        && s.get("all")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("parts")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("x", item?)?;
                        io.emit(s.get("_FOOD")?.m("fullmatch", vec![s.get("x")?])?)
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
    {
        return Ok(Flow::Return(
            s.get("Request")?
                .kw(vec![v("add"), s.get("t")?], vec![("implicit", v(true))])?,
        ));
    }
    Ok(Flow::Return(none()))
}

fn handle_parts(s: Scope) -> Body {
    s.set(
        "body",
        s.get("re")?.m(
            "sub",
            vec![v(",\\s+(?=(?:и|а еще) )"), v(" "), s.get("body")?],
        )?,
    )?;

    s.set("parts", {
        let source = s.get("_SPLIT")?.m("split", vec![s.get("body")?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            out.m("append", vec![s.get("s")?.m("strip", vec![])?])?;
        }
        out
    })?;

    if !(s
        .get("all")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("parts")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("s", item?)?;
                    io.emit({
                        let value = s.get("s")?;
                        if !value.truth()? {
                            value
                        } else {
                            {
                                let value = op(
                                    "le",
                                    vec![s.get("len")?.call(vec![s.get("s")?])?, v(1000i64)],
                                )?;
                                if !value.truth()? {
                                    value
                                } else {
                                    {
                                        let value = s
                                            .get("re")?
                                            .m("search", vec![v("\\w"), s.get("s")?])?;
                                        if !value.truth()? {
                                            value
                                        } else {
                                            v(!(s
                                                .get("_FORBIDDEN")?
                                                .m("search", vec![s.get("s")?])?
                                                .truth()?))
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
        .truth()?)
    {
        return Ok(Flow::Return(list(vec![])?));
    }
    return Ok(Flow::Return(s.get("list")?.call(vec![
        s.get("dict")?.m("fromkeys", vec![s.get("parts")?])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_addition(s: Scope) -> Body {
    // Correct only a single unambiguous product before writing anything.
    s.set(
        "phrase",
        v(" ").m(
            "join",
            vec![
                s.get("re")?
                    .m("sub", vec![v("(?<!\\d),|,(?!\\d)"), v(" "), s.get("body")?])?
                    .m("split", vec![])?,
            ],
        )?,
    )?;

    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:(.+?) (?:ой |нет )?)?не (.+?) а (.+)"),
                s.get("phrase")?,
            ],
        )?,
    )?
    .truth()?
    {
        if ((s.get("m")?.at(v(1i64))?.truth()?
            && op(
                "ne",
                vec![s.get("m")?.at(v(1i64))?, s.get("m")?.at(v(2i64))?],
            )?
            .truth()?)
            || op(
                "ne",
                vec![
                    s.get("len")?
                        .call(vec![s.get("_parts")?.call(vec![s.get("m")?.at(v(2i64))?])?])?,
                    v(1i64),
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(list(vec![])?));
        }
        return Ok(Flow::Return(
            s.get("_parts")?.call(vec![s.get("m")?.at(v(3i64))?])?,
        ));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(.+?)[ ,]+(?:а[ ,]+)?(?:ой[ ,]+)?(?:нет|хотя)[ ,]+лучше[ ,]+(.+)"),
                s.get("body")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return({
            if op(
                "eq",
                vec![
                    s.get("len")?
                        .call(vec![s.get("_parts")?.call(vec![s.get("m")?.at(v(1i64))?])?])?,
                    v(1i64),
                ],
            )?
            .truth()?
            {
                s.get("_parts")?.call(vec![s.get("m")?.at(v(2i64))?])?
            } else {
                list(vec![])?
            }
        }));
    }
    Ok(Flow::Return(s.get("_parts")?.call(vec![s.get("body")?])?))
}

// Recognize only a complete addition. Never let a list item become another action.
fn handle_batch_addition(s: Scope) -> Body {
    s.set(
        "req",
        s.get("_parse")?.call(vec![s.get("text")?, v(false)])?,
    )?;

    return Ok(Flow::Return(s.get("bool")?.call(vec![{
        let value = s.get("req")?;
        if !value.truth()? {
            value
        } else {
            {
                let value = op("eq", vec![s.get("req")?.attr("action")?, v("add")])?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = v(!(s
                            .get("_OTHER_TOPIC")?
                            .m("search", vec![s.get("req")?.attr("item")?])?
                            .truth()?));
                        if !value.truth()? {
                            value
                        } else {
                            s.get("_parts")?.call(vec![s.get("req")?.attr("item")?])?
                        }
                    }
                }
            }
        }
    }])?));
    Ok(Flow::Next)
}

fn handle_signature(s: Scope) -> Body {
    s.set("values", {
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            out.m(
                "append",
                vec![tuple(vec![
                    s.get("r")?.at(v("id"))?,
                    s.get("r")?.at(v("title"))?,
                    s.get("r")?.at(v("value"))?,
                    s.get("r")?.at(v("done"))?,
                    s.get("r")?.at(v("created"))?,
                ])?],
            )?;
        }
        out
    })?;

    return Ok(Flow::Return(
        s.get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("repr")?
                        .call(vec![s.get("values")?])?
                        .m("encode", vec![])?,
                ],
            )?
            .m("hexdigest", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_respond_remember(s: Scope) -> Body {
    if s.get("dialog")?.truth()? {
        let _ = s.get("store")?.attr("set_context")?.kw(
            vec![s.get("device")?],
            vec![
                ("item_kind", v("shopping")),
                ("dialog", s.get("dialog")?),
                ("ts", s.get("now")?),
                (
                    "shopping_focus",
                    s.get("_signature")?.call(vec![s.get("rows")?])?,
                ),
                ("last_purchase", s.get("last")?),
                ("shopping_prompt", s.get("prompt")?),
            ],
        )?;
    }
    Ok(Flow::Next)
}

fn handle_respond(s: Scope) -> Body {
    // Only an explicit answer about clearing can delete the entire voice list.
    // A generic "да" might answer another person in the room.
    if op(
        "eq",
        vec![
            s.get("prior")?.m("get", vec![v("shopping_prompt")])?,
            v("clear"),
        ],
    )?
    .truth()?
    {
        if s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("да[, ]+очисти(?: список(?: покупок)?)?|подтверждаю очистку"),
                    s.get("t")?,
                ],
            )?
            .truth()?
        {
            if s.get("re")?
                .m("search", vec![v("[?«»\"“”]|\\.{2}|…"), s.get("raw")?])?
                .truth()?
            {
                return Ok(Flow::Return(v("Список не меняла.")));
            }
            s.set(
                "all_rows",
                s.get("store")?
                    .m("items", vec![s.get("device")?, v("shopping"), v(true)])?,
            )?;

            if (op(
                "ne",
                vec![
                    s.get("prior")?.at(v("shopping_focus"))?,
                    s.get("_signature")?.call(vec![s.get("all_rows")?])?,
                ],
            )?
            .truth()?
                || s.get("store")?
                    .attr("update_shopping")?
                    .kw(
                        vec![s.get("device")?, s.get("all_rows")?],
                        vec![("clear", v(true))],
                    )?
                    .is(none()))
            {
                return Ok(Flow::Return(v(
                    "Покупки уже изменились. Список не очищала.",
                )));
            }
            return Ok(Flow::Return(v("Список покупок очищен.")));
        }
        if tuple(vec![
            v("нет"),
            v("нет, не надо"),
            v("не надо"),
            v("отмена"),
            v("да"),
            v("не очищай"),
            v("отбой"),
        ])?
        .has(s.get("t")?)?
        {
            return Ok(Flow::Return(v("Список не меняла.")));
        }
        s.set("prior", dict(vec![])?)?;
    }
    s.set(
        "req",
        s.get("_parse")?.call(vec![
            s.get("t")?,
            s.get("bool")?.call(vec![s.get("prior")?])?,
            op(
                "eq",
                vec![
                    s.get("prior")?.m("get", vec![v("shopping_prompt")])?,
                    v("items"),
                ],
            )?,
        ])?,
    )?;

    if !(s.get("req")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "rows",
        s.get("store")?
            .m("items", vec![s.get("device")?, v("shopping")])?,
    )?;

    if (s.get("prior")?.truth()?
        && op(
            "ne",
            vec![
                s.get("prior")?.at(v("shopping_focus"))?,
                s.get("_signature")?.call(vec![s.get("rows")?])?,
            ],
        )?
        .truth()?)
    {
        s.set("req", s.get("_parse")?.call(vec![s.get("t")?, v(false)])?)?;

        if !(s.get("req")?.truth()?) {
            return Ok(Flow::Return(v(
                "Покупки уже изменились. Повтори команду целиком.",
            )));
        }
        s.set("prior", dict(vec![])?)?;
    }
    s.set("names", {
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            out.m(
                "append",
                vec![s.get("normal")?.call(vec![s.get("r")?.at(v("title"))?])?],
            )?;
        }
        out
    })?;

    s.set(
        "remember",
        s.get("_make_respond_remember")?
            .call(vec![s.captures()?, none(), none()])?,
    )?;
    if op("eq", vec![s.get("req")?.attr("action")?, v("list")])?.truth()? {
        let _ = s.get("remember")?.call(vec![])?;
        return Ok(Flow::Return({
            if s.get("rows")?.truth()? {
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("Нужно купить: "),
                                v("; ").m(
                                    "join",
                                    vec![{
                                        let s_gen = s.get("_rust_iter")?;
                                        let source = s.get("rows")?;
                                        let s = s.child()?;
                                        let io = Events::default();
                                        let job = task(io.clone(), async move {
                                            for item in source.items()? {
                                                s.set("r", item?)?;
                                                io.emit(s.get("r")?.at(v("title"))?).await?;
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
                )?
            } else {
                v("Список покупок пуст.")
            }
        }));
    }
    if op("eq", vec![s.get("req")?.attr("action")?, v("count")])?.truth()? {
        let _ = s.get("remember")?.call(vec![])?;
        s.set("n", s.get("len")?.call(vec![s.get("rows")?])?)?;

        return Ok(Flow::Return(combine(vec![
            v("В списке покупок "),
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
                s.get("_plural")?
                    .call(vec![s.get("n")?, v("пункт"), v("пункта"), v("пунктов")])?,
                "",
                v(""),
            )?,
            v("."),
        ])?));
    }
    if op("eq", vec![s.get("req")?.attr("action")?, v("bought_list")])?.truth()? {
        let _ = s.get("remember")?.call(vec![])?;
        s.set("done", {
            let source = s
                .get("store")?
                .m("items", vec![s.get("device")?, v("shopping"), v(true)])?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("r", item?)?;
                if !(s.get("r")?.at(v("done"))?.truth()?) {
                    continue;
                }
                out.m("append", vec![s.get("r")?.at(v("title"))?])?;
            }
            out
        })?;

        return Ok(Flow::Return({
            if s.get("done")?.truth()? {
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![v("Куплено: "), v("; ").m("join", vec![s.get("done")?])?],
                        )?,
                        v("."),
                    ],
                )?
            } else {
                v("Пока ничего не отмечено купленным.")
            }
        }));
    }
    if op("eq", vec![s.get("req")?.attr("action")?, v("decline")])?.truth()? {
        if op(
            "eq",
            vec![
                s.get("names")?
                    .m("count", vec![s.get("req")?.attr("item")?])?,
                v(1i64),
            ],
        )?
        .truth()?
        {
            let _ = s.get("remember")?.call(vec![])?;
            return Ok(Flow::Return(combine(vec![
                v("«"),
                format_field(s.get("req")?.attr("item")?, "", v(""))?,
                v("» пока в списке. Чтобы убрать, скажи «вычеркни "),
                format_field(s.get("req")?.attr("item")?, "", v(""))?,
                v("»."),
            ])?));
        }
        return Ok(Flow::Return(v("Список не меняла.")));
    }
    if (op("eq", vec![s.get("req")?.attr("action")?, v("contains")])?.truth()?
        || (op("eq", vec![s.get("req")?.attr("action")?, v("bought")])?.truth()?
            && s.get("raw")?.has(v("?"))?))
    {
        let _ = s.get("remember")?.call(vec![])?;
        if s.get("names")?.has(s.get("req")?.attr("item")?)? {
            return Ok(Flow::Return(combine(vec![
                v("«"),
                format_field(s.get("req")?.attr("item")?, "", v(""))?,
                v("» есть в списке покупок."),
            ])?));
        }
        if (op("eq", vec![s.get("req")?.attr("action")?, v("bought")])?.truth()?
            && s.get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s
                        .get("store")?
                        .m("items", vec![s.get("device")?, v("shopping"), v(true)])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("r", item?)?;
                            io.emit({
                                let value = s.get("r")?.at(v("done"))?;
                                if !value.truth()? {
                                    value
                                } else {
                                    op(
                                        "eq",
                                        vec![
                                            s.get("normal")?
                                                .call(vec![s.get("r")?.at(v("title"))?])?,
                                            s.get("req")?.attr("item")?,
                                        ],
                                    )?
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
            return Ok(Flow::Return(combine(vec![
                v("«"),
                format_field(s.get("req")?.attr("item")?, "", v(""))?,
                v("» уже отмечено как купленное."),
            ])?));
        }
        return Ok(Flow::Return(combine(vec![
            v("«"),
            format_field(s.get("req")?.attr("item")?, "", v(""))?,
            v("» нет в списке покупок."),
        ])?));
    }
    if (s
        .get("re")?
        .m("search", vec![v("[«»\"“”]|\\.{2}|…"), s.get("raw")?])?
        .truth()?
        || (s.get("raw")?.has(v("?"))?
            && op("ne", vec![s.get("req")?.attr("action")?, v("add")])?.truth()?))
    {
        return Ok(Flow::Return(v("Список не меняла.")));
    }
    s.set("last", none())?;

    if op("eq", vec![s.get("req")?.attr("action")?, v("clear")])?.truth()? {
        s.set(
            "rows",
            s.get("store")?
                .m("items", vec![s.get("device")?, v("shopping"), v(true)])?,
        )?;

        if !(s.get("rows")?.truth()?) {
            return Ok(Flow::Return(v("Список покупок пуст.")));
        }
        if s.get("dialog")?.truth()? {
            let _ = s
                .get("remember")?
                .kw(vec![], vec![("prompt", v("clear"))])?;
            return Ok(Flow::Return(v(
                "Удалить все покупки, включая отмеченные? Для подтверждения скажи «да, очисти».",
            )));
        }
        s.set(
            "change",
            s.get("dict")?.kw(vec![], vec![("clear", v(true))])?,
        )?;

        s.set("answer", v("Список покупок очищен."))?;
    } else {
        if op("eq", vec![s.get("req")?.attr("action")?, v("add")])?.truth()? {
            if !(s.get("req")?.attr("item")?.truth()?) {
                if s.get("dialog")?.truth()? {
                    let _ = s
                        .get("remember")?
                        .kw(vec![], vec![("prompt", v("items"))])?;
                    return Ok(Flow::Return(v("Что добавить в покупки?")));
                }
                return Ok(Flow::Return(v(
                    "Назови покупки, например «добавь в покупки яблоки и хлеб».",
                )));
            }
            if (s.get("raw")?.has(v("?"))?
                && !(s
                    .get("re")?
                    .m("match", vec![v("(?:добавь|запиши)\\b"), s.get("t")?])?
                    .truth()?))
            {
                return Ok(Flow::Return(v("Список не меняла.")));
            }
            s.set(
                "parts",
                s.get("_addition")?
                    .call(vec![s.get("req")?.attr("item")?])?,
            )?;

            if !(s.get("parts")?.truth()?) {
                return Ok(Flow::Return(s.get("_REFUSE")?));
            }
            if (s.get("req")?.attr("implicit")?.truth()?
                && !(s
                    .get("all")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("parts")?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("s", item?)?;
                                io.emit(s.get("_FOOD")?.m("fullmatch", vec![s.get("s")?])?)
                                    .await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }])?
                    .truth()?))
            {
                return Ok(Flow::Return(none()));
            }
            s.set("added", {
                let source = s.get("parts")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("name", item?)?;
                    if !(!s.get("names")?.has(s.get("name")?)?) {
                        continue;
                    }
                    out.m("append", vec![s.get("name")?])?;
                }
                out
            })?;

            if !(s.get("added")?.truth()?) {
                let _ = s.get("remember")?.call(vec![])?;
                return Ok(Flow::Return(v("Это уже есть в покупках.")));
            }
            s.set(
                "change",
                s.get("dict")?.kw(vec![], vec![("add", s.get("added")?)])?,
            )?;

            s.set(
                "answer",
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![v("Добавила: "), v(", ").m("join", vec![s.get("added")?])?],
                        )?,
                        v("."),
                    ],
                )?,
            )?;
        } else {
            if tuple(vec![v("finish"), v("bought")])?.has(s.get("req")?.attr("action")?)? {
                s.set("parts", {
                    if s.get("names")?.has(s.get("req")?.attr("item")?)? {
                        list(vec![s.get("req")?.attr("item")?])?
                    } else {
                        s.get("_parts")?.call(vec![s.get("req")?.attr("item")?])?
                    }
                })?;

                if (!(s.get("parts")?.truth()?)
                    || s.get("any")?
                        .call(vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("parts")?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("x", item?)?;
                                    io.emit(op(
                                        "ne",
                                        vec![
                                            s.get("names")?.m("count", vec![s.get("x")?])?,
                                            v(1i64),
                                        ],
                                    )?)
                                    .await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }])?
                        .truth()?
                    || s.get("_FORBIDDEN")?
                        .m("search", vec![s.get("req")?.attr("item")?])?
                        .truth()?)
                {
                    return Ok(Flow::Return(v(
                        "Не нашла точного совпадения для всех покупок. Список не меняла.",
                    )));
                }
                s.set(
                    "change",
                    s.get("dict")?.kw(
                        vec![],
                        vec![("complete", {
                            let source = s.get("parts")?;
                            let s = s.child()?;
                            let out = list(vec![])?;
                            for item in source.items()? {
                                s.set("x", item?)?;
                                out.m(
                                    "append",
                                    vec![
                                        s.get("rows")?
                                            .at(s.get("names")?.m("index", vec![s.get("x")?])?)?
                                            .at(v("id"))?,
                                    ],
                                )?;
                            }
                            out
                        })],
                    )?,
                )?;

                s.set(
                    "answer",
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![
                                    v("Убрала из покупок: "),
                                    v(", ").m("join", vec![s.get("parts")?])?,
                                ],
                            )?,
                            v("."),
                        ],
                    )?,
                )?;
            } else {
                if (op("ne", vec![s.get("req")?.attr("action")?, v("rename")])?.truth()?
                    && s.get("_OTHER_TOPIC")?
                        .m("search", vec![s.get("req")?.attr("replacement")?])?
                        .truth()?)
                {
                    return Ok(Flow::Return(s.get("_REFUSE")?));
                }
                if op("eq", vec![s.get("req")?.attr("action")?, v("last")])?.truth()? {
                    s.set("targets", {
                        let source = s.get("rows")?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("r", item?)?;
                            if !(op(
                                "eq",
                                vec![
                                    s.get("r")?.at(v("id"))?,
                                    s.get("prior")?.m("get", vec![v("last_purchase")])?,
                                ],
                            )?
                            .truth()?)
                            {
                                continue;
                            }
                            out.m("append", vec![s.get("r")?])?;
                        }
                        out
                    })?;

                    if !(s
                        .get("_FOOD")?
                        .m("fullmatch", vec![s.get("req")?.attr("replacement")?])?
                        .truth()?)
                    {
                        return Ok(Flow::Return(s.get("_REFUSE")?));
                    }
                } else {
                    s.set("allowed", set(vec![s.get("req")?.attr("item")?])?)?;

                    if op("eq", vec![s.get("req")?.attr("action")?, v("instead")])?.truth()? {
                        let _ = s.get("allowed")?.m(
                            "add",
                            vec![s.get("_GENITIVE")?.m(
                                "get",
                                vec![s.get("req")?.attr("item")?, s.get("req")?.attr("item")?],
                            )?],
                        )?;
                    }
                    s.set("targets", {
                        let source = s.get("rows")?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("r", item?)?;
                            if !(s
                                .get("allowed")?
                                .has(s.get("normal")?.call(vec![s.get("r")?.at(v("title"))?])?)?)
                            {
                                continue;
                            }
                            out.m("append", vec![s.get("r")?])?;
                        }
                        out
                    })?;

                    if op("eq", vec![s.get("req")?.attr("action")?, v("rename")])?.truth()? {
                        s.set(
                            "number",
                            s.get("spoken_numbers")?
                                .call(vec![s.get("req")?.attr("item")?])?,
                        )?;

                        if (s.get("number")?.m("isdecimal", vec![])?.truth()?
                            && op(
                                "lt",
                                vec![s.get("len")?.call(vec![s.get("number")?])?, v(9i64)],
                            )?
                            .truth()?
                            && {
                                let left = v(0i64);
                                let right = s.get("int")?.call(vec![s.get("number")?])?;
                                if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                                    let left = right;
                                    let right = s.get("len")?.call(vec![s.get("rows")?])?;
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
                            s.set(
                                "targets",
                                list(vec![s.get("rows")?.at(op(
                                    "sub",
                                    vec![s.get("int")?.call(vec![s.get("number")?])?, v(1i64)],
                                )?)?])?,
                            )?;
                        }
                    }
                }
                if (op(
                    "ne",
                    vec![s.get("len")?.call(vec![s.get("targets")?])?, v(1i64)],
                )?
                .truth()?
                    || s.get("names")?.has(s.get("req")?.attr("replacement")?)?
                    || op(
                        "ne",
                        vec![
                            s.get("_parts")?
                                .call(vec![s.get("req")?.attr("replacement")?])?,
                            list(vec![s.get("req")?.attr("replacement")?])?,
                        ],
                    )?
                    .truth()?
                    || s.get("_FORBIDDEN")?
                        .m("search", vec![s.get("req")?.attr("item")?])?
                        .truth()?)
                {
                    return Ok(Flow::Return(s.get("_REFUSE")?));
                }
                s.set("last", s.get("targets")?.at(v(0i64))?.at(v("id"))?)?;

                s.set(
                    "change",
                    s.get("dict")?.kw(
                        vec![],
                        vec![(
                            "rename",
                            tuple(vec![s.get("last")?, s.get("req")?.attr("replacement")?])?,
                        )],
                    )?,
                )?;

                s.set(
                    "answer",
                    op(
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
                                                vec![
                                                    v("Заменила «"),
                                                    s.get("targets")?
                                                        .at(v(0i64))?
                                                        .at(v("title"))?,
                                                ],
                                            )?,
                                            v("» на «"),
                                        ],
                                    )?,
                                    s.get("req")?.attr("replacement")?,
                                ],
                            )?,
                            v("»."),
                        ],
                    )?,
                )?;
            }
        }
    }
    s.set(
        "result",
        s.get("store")?.attr("update_shopping")?.kw(
            vec![s.get("device")?, s.get("rows")?],
            vec![("", s.get("change")?)],
        )?,
    )?;

    if s.get("result")?.is(none()) {
        return Ok(Flow::Return(v(
            "Покупки уже изменились. Повтори команду целиком.",
        )));
    }
    s.set("rows", s.get("result")?)?;

    if op(
        "eq",
        vec![
            s.get("len")?.call(vec![
                s.get("change")?.m("get", vec![v("add"), tuple(vec![])?])?,
            ])?,
            v(1i64),
        ],
    )?
    .truth()?
    {
        s.set(
            "last",
            s.get("rows")?.at(op("neg", vec![v(1i64)])?)?.at(v("id"))?,
        )?;
    }
    if op("ne", vec![s.get("req")?.attr("action")?, v("clear")])?.truth()? {
        let _ = s.get("remember")?.call(vec![s.get("last")?])?;
    }
    Ok(Flow::Return(s.get("answer")?))
}
