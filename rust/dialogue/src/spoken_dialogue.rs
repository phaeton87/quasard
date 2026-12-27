use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "spoken_dialogue._excerpt" => finish(handle_excerpt(s)),
        "spoken_dialogue.SpokenDialogue___init__" => finish(handle_spokendialogue_init(s)),
        "spoken_dialogue.SpokenDialogue_clear" => finish(handle_spokendialogue_clear(s)),
        "spoken_dialogue.SpokenDialogue_fresh" => finish(handle_spokendialogue_fresh(s)),
        "spoken_dialogue.SpokenDialogue_interrupt" => finish(handle_spokendialogue_interrupt(s)),
        "spoken_dialogue.SpokenDialogue__append" => finish(handle_spokendialogue_append(s)),
        "spoken_dialogue.SpokenDialogue_begin" => finish(handle_spokendialogue_begin(s)),
        "spoken_dialogue.SpokenDialogue_finish" => finish(handle_spokendialogue_finish(s)),
        "spoken_dialogue.SpokenDialogue__save" => finish(handle_spokendialogue_save(s)),
        "spoken_dialogue.SpokenDialogue_route" => finish(handle_spokendialogue_route(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_excerpt(s: Scope) -> Body {
    s.set(
        "text",
        v(" ").m("join", vec![s.get("text")?.m("split", vec![])?])?,
    )?;

    if op(
        "le",
        vec![s.get("len")?.call(vec![s.get("text")?])?, s.get("limit")?],
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    s.set(
        "fragment",
        s.get("text")?
            .at(slice(none(), s.get("limit")?, none())?)?
            .m("rsplit", vec![v(" "), v(1i64)])?
            .at(v(0i64))?,
    )?;

    return Ok(Flow::Return(op(
        "add",
        vec![s.get("fragment")?.m("rstrip", vec![v(".,;!?")])?, v("…")],
    )?));
    Ok(Flow::Next)
}

fn handle_spokendialogue_init(s: Scope) -> Body {
    {
        let [part0, part1] = tuple(vec![s.get("device")?, s.get("dialog")?])?.unpack()?;
        {
            let value = part0;
            s.get("self")?.field("device", value)?;
        }
        {
            let value = part1;
            s.get("self")?.field("dialog", value)?;
        }
    }
    let _ = s.get("self")?.m("clear", vec![])?;
    Ok(Flow::Next)
}

fn handle_spokendialogue_clear(s: Scope) -> Body {
    {
        let value = s.get("AutomaticDialogue")?.call(vec![])?;
        s.get("self")?.field("automatic", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("transient", value)?;
    }
    {
        let value = list(vec![])?;
        s.get("self")?.field("turns", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("updated", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("pending", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("clip", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("current", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("last", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("reference", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("interrupted", value)?;
    }
    Ok(Flow::Next)
}

fn handle_spokendialogue_fresh(s: Scope) -> Body {
    if (s.get("self")?.attr("turns")?.truth()?
        && op(
            "ge",
            vec![
                op(
                    "sub",
                    vec![
                        s.get("time")?.m("monotonic", vec![])?,
                        s.get("self")?.attr("updated")?,
                    ],
                )?,
                s.get("ttl")?,
            ],
        )?
        .truth()?)
    {
        let _ = s.get("self")?.m("clear", vec![])?;
    }
    return Ok(Flow::Return(
        s.get("bool")?.call(vec![s.get("self")?.attr("turns")?])?,
    ));
    Ok(Flow::Next)
}

// Keep the question and already elapsed phrases, never the unsent tail.
fn handle_spokendialogue_interrupt(s: Scope) -> Body {
    s.set("turn", {
        let value = s.get("self")?.attr("pending")?;
        if value.truth()? {
            value
        } else {
            s.get("self")?.attr("last")?
        }
    })?;

    if (!(s.get("turn")?.truth()?) || !(s.get("self")?.attr("current")?.truth()?)) {
        return Ok(Flow::Return(none()));
    }
    s.set("now", s.get("time")?.m("monotonic", vec![])?)?;

    if (!(s.get("self")?.attr("pending")?.truth()?)
        && (!(s.get("turn")?.attr("delivered")?.truth()?)
            || op(
                "le",
                vec![
                    s.get("turn")?
                        .attr("delivered")?
                        .at(op("neg", vec![v(1i64)])?)?
                        .at(v(0i64))?,
                    s.get("now")?,
                ],
            )?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    {
        let value = v(true);
        s.get("turn")?.field("interrupted", value)?;
    }
    if s.get("self")?.attr("last")?.is(s.get("turn")?) {
        let _ = s.get("self")?.attr("turns")?.m("pop", vec![])?;
        {
            let value = none();
            s.get("self")?.field("last", value)?;
        }
    }
    {
        let value = none();
        s.get("self")?.field("pending", value)?;
    }
    {
        let value = v(true);
        s.get("self")?.field("interrupted", value)?;
    }
    let _ = s.get("self")?.m(
        "_append",
        vec![
            s.get("turn")?.attr("question")?,
            v(" ").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("turn")?.attr("delivered")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            {
                                let [part0, part1] = item?.unpack()?;
                                s.set("end", part0)?;
                                s.set("text", part1)?;
                            }
                            if !(op("le", vec![s.get("end")?, s.get("now")?])?.truth()?) {
                                continue;
                            }
                            io.emit(s.get("text")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?,
        ],
    )?;
    Ok(Flow::Next)
}

fn handle_spokendialogue_append(s: Scope) -> Body {
    {
        let value = op(
            "add",
            vec![
                s.get("self")?.attr("turns")?.at(slice(
                    op("neg", vec![v(7i64)])?,
                    none(),
                    none(),
                )?)?,
                list(vec![tuple(vec![
                    s.get("_excerpt")?
                        .call(vec![s.get("question")?, v(500i64)])?,
                    s.get("_excerpt")?
                        .call(vec![s.get("answer")?, v(1100i64)])?,
                ])?])?,
            ],
        )?;
        s.get("self")?.field("turns", value)?;
    }
    {
        let value = s.get("time")?.m("monotonic", vec![])?;
        s.get("self")?.field("updated", value)?;
    }
    {
        let value = v(true);
        s.get("self")?.field("current", value)?;
    }
    Ok(Flow::Next)
}

fn handle_spokendialogue_begin(s: Scope) -> Body {
    let _ = s
        .get("self")?
        .m("fresh", vec![s.get("cfg")?.attr("history_ttl_s")?])?;
    if s.get("private")?.truth()? {
        let _ = s.get("self")?.m("clear", vec![])?;
    }
    s.set("history", list(vec![])?)?;

    if op("gt", vec![s.get("cfg")?.attr("history_turns")?, v(0i64)])?.truth()? {
        for item in s
            .get("self")?
            .attr("turns")?
            .at(slice(
                op("neg", vec![s.get("cfg")?.attr("history_turns")?])?,
                none(),
                none(),
            )?)?
            .items()?
        {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("question", part0)?;
                s.set("answer", part1)?;
            }
            let _ = s.get("history")?.m(
                "append",
                vec![dict(vec![
                    (v("role"), v("user")),
                    (v("content"), s.get("question")?),
                ])?],
            )?;
            if s.get("answer")?.truth()? {
                let _ = s.get("history")?.m(
                    "append",
                    vec![dict(vec![
                        (v("role"), v("assistant")),
                        (v("content"), s.get("answer")?),
                    ])?],
                )?;
            }
        }
    }
    s.set("style", {
        if s.get("action")?.truth()? {
            s.get("action")?.attr("style")?
        } else {
            v("")
        }
    })?;

    if s.get("self")?.attr("interrupted")?.truth()? {
        s.set("style", op("iadd",vec![s.get("style")?,v(" Предыдущий ответ перебили. Учитывай уточнение, не считай, что собеседник дослушал ответ.")])?)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("interrupted", value)?;
    }
    {
        let value = s.get("Turn")?.kw(
            vec![
                s.get("text")?,
                s.get("history")?,
                {
                    if s.get("action")?.truth()? {
                        s.get("action")?.attr("selected")?
                    } else {
                        v("")
                    }
                },
                s.get("style")?,
            ],
            vec![(
                "followup",
                s.get("bool")?.call(vec![{
                    let value = s.get("action")?;
                    if !value.truth()? {
                        value
                    } else {
                        s.get("action")?.attr("style")?
                    }
                }])?,
            )],
        )?;
        s.get("self")?.field("pending", value)?;
    }
    {
        let value = v(!(s.get("private")?.truth()?));
        s.get("self")?.field("current", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("last", value)?;
    }
    Ok(Flow::Return(s.get("self")?.attr("pending")?))
}

fn handle_spokendialogue_finish(s: Scope) -> Body {
    if !s.get("self")?.attr("pending")?.is(s.get("turn")?) {
        return Ok(Flow::Return(none()));
    }
    {
        let value = none();
        s.get("self")?.field("pending", value)?;
    }
    if (s.get("private")?.truth()? || !(s.get("answer")?.truth()?)) {
        let _ = s.get("self")?.m("clear", vec![])?;
        return Ok(Flow::Return(none()));
    }
    if s.get("turn")?.attr("audio")?.truth()? {
        s.set(
            "answer",
            v(" ").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("turn")?.attr("delivered")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            {
                                let [part0, part1] = item?.unpack()?;
                                s.set("_", part0)?;
                                s.set("part", part1)?;
                            }
                            io.emit(s.get("part")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?,
        )?;
    }
    if s.get("answer")?.truth()? {
        let _ = s.get("self")?.m(
            "_append",
            vec![s.get("turn")?.attr("question")?, s.get("answer")?],
        )?;
        {
            let value = s.get("turn")?;
            s.get("self")?.field("last", value)?;
        }
        let _ = s.get("turn")?.attr("history")?.m("clear", vec![])?;
        {
            let value = v("");
            s.get("turn")?.field("selected", value)?;
        }
    } else {
        let _ = s.get("self")?.m("clear", vec![])?;
    }
    Ok(Flow::Next)
}

fn handle_spokendialogue_save(s: Scope) -> Body {
    if (!(s.get("self")?.attr("turns")?.truth()?)
        || s.get("self")?.attr("interrupted")?.truth()?
        || !(s.get("self")?.attr("current")?.truth()?))
    {
        return Ok(Flow::Return(s.get("Action")?.call(vec![v(
            "Сначала обсудим тему. Можно и просто сказать «запомни», а затем саму мысль.",
        )])?));
    }
    {
        let [part0, part1] = s
            .get("self")?
            .attr("turns")?
            .at(op("neg", vec![v(1i64)])?)?
            .unpack()?;
        s.set("question", part0)?;
        s.set("answer", part1)?;
    }
    s.set("title", s.get("match")?.at(v(1i64))?)?;

    if (s.get("title")?.truth()? && s.get("re")?.m("search",vec![v("\\b(?:потом|затем|включи|убери|отправь|выключи|удали|запусти|поставь|запомни)\\b"),s.get("title")?])?.truth()?){
return Ok(Flow::Return(s.get("Action")?.call(vec![v("Назови только тему разговора.")])?));

}
    if tuple(vec![
        v("запомни это"),
        v("сохрани это"),
        v("запиши в память это"),
    ])?
    .has(s.get("t")?)?
    {
        return Ok(Flow::Return(s.get("Action")?.call(vec![v(
            "Что именно запомнить? Скажи «запомни мои слова» или «сохрани свой ответ».",
        )])?));
    }
    if s.get("re")?
        .m(
            "search",
            vec![
                v("\\b(?:мою (?:последнюю )?фразу|мои слова|мой ответ)\\b"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        s.set(
            "body",
            op(
                "add",
                vec![
                    v("Мои слова. "),
                    s.get("_excerpt")?
                        .call(vec![s.get("question")?, v(280i64)])?,
                ],
            )?,
        )?;
    } else {
        if (s.get("t")?.has(v("свой ответ"))? || s.get("t")?.has(v("твой ответ"))?)
        {
            s.set(
                "body",
                op(
                    "add",
                    vec![
                        v("Ответ колонки. "),
                        s.get("_excerpt")?.call(vec![s.get("answer")?, v(280i64)])?,
                    ],
                )?,
            )?;
        } else {
            s.set(
                "body",
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        v("Мои слова. «"),
                                        s.get("_excerpt")?
                                            .call(vec![s.get("question")?, v(130i64)])?,
                                    ],
                                )?,
                                v("». Ответ колонки. "),
                            ],
                        )?,
                        s.get("_excerpt")?.call(vec![s.get("answer")?, v(210i64)])?,
                    ],
                )?,
            )?;
        }
    }
    s.set("title", {
        let value = s.get("title")?;
        if value.truth()? {
            value
        } else {
            s.get("_excerpt")?
                .call(vec![s.get("question")?, v(80i64)])?
        }
    })?;

    {
        let value = s.get("Clip")?.call(vec![
            s.get("title")?,
            s.get("body")?,
            op(
                "add",
                vec![s.get("time")?.m("monotonic", vec![])?, v(60i64)],
            )?,
        ])?;
        s.get("self")?.field("clip", value)?;
    }
    return Ok(Flow::Return(s.get("Action")?.call(vec![combine(
        vec![
            v("В общую память под названием «"),
            format_field(s.get("title")?, "", v(""))?,
            v("» попадёт этот фрагмент. "),
            format_field(s.get("body")?, "", v(""))?,
            v(" Скажи «сохрани в память» или «не сохраняй»."),
        ],
    )?])?));
    Ok(Flow::Next)
}

fn handle_spokendialogue_route(s: Scope) -> Body {
    s.set(
        "selected_context",
        s.import("memory_recall", 1, "selected_context")?,
    )?;
    s.set(
        "resolve_reference",
        s.import("memory_recall", 1, "resolve_reference")?,
    )?;
    s.set(
        "t",
        s.get("normal")?
            .call(vec![s.get("text")?])?
            .m("replace", vec![v(","), v("")])?,
    )?;

    {
        let [part0, part1] = tuple(vec![
            s.get("self")?.attr("device")?,
            s.get("self")?.attr("dialog")?,
        ])?
        .unpack()?;
        s.set("device", part0)?;
        s.set("dialog", part1)?;
    }
    let _ = s.get("self")?.m(
        "fresh",
        vec![
            s.get("assistant")?
                .attr("svc")?
                .attr("cfg")?
                .attr("llm")?
                .attr("history_ttl_s")?,
        ],
    )?;
    if ((s.get("self")?.attr("turns")?.truth()? || s.get("self")?.attr("clip")?.truth()?)
        && s.get("assistant")?
            .attr("store")?
            .m("setting", vec![s.get("device")?, v("private"), v(false)])?
            .truth()?)
    {
        let _ = s.get("self")?.m("clear", vec![])?;
    }
    {
        let [part0, part1] = tuple(vec![s.get("self")?.attr("clip")?, none()])?.unpack()?;
        s.set("clip", part0)?;
        {
            let value = part1;
            s.get("self")?.field("clip", value)?;
        }
    }
    if (s.get("_RESET")?.has(s.get("t")?)? || s.get("blocked")?.truth()?) {
        let _ = s.get("self")?.m("clear", vec![])?;
        return Ok(Flow::Return(none()));
    }
    if s.get("self")?
        .attr("automatic")?
        .m(
            "correction",
            vec![s.get("assistant")?, s.get("device")?, s.get("text")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("Action")?
                .call(vec![v("Исправила запись в автопамяти.")])?,
        ));
    }
    s.set(
        "reply",
        s.get("self")?.attr("automatic")?.m(
            "route",
            vec![s.get("assistant")?, s.get("device")?, s.get("text")?],
        )?,
    )?;

    if s.get("reply")?.truth()? {
        if (op(
            "eq",
            vec![s.get("ctx")?.m("get", vec![v("dialog")])?, s.get("dialog")?],
        )?
        .truth()?
            && (s.get("ctx")?.m("get", vec![v("memory_focus")])?.truth()?
                || s.get("ctx")?.m("get", vec![v("memory_list")])?.truth()?))
        {
            let _ = s
                .get("assistant")?
                .attr("store")?
                .m("set_context", vec![s.get("device")?])?;
        }
        {
            let value = v(false);
            s.get("self")?.field("current", value)?;
        }
        return Ok(Flow::Return(s.get("Action")?.call(vec![s.get("reply")?])?));
    }
    s.set("selected", {
        if s.get("self")?.attr("reference")?.truth()? {
            s.get("resolve_reference")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("self")?.attr("reference")?,
            ])?
        } else {
            v("")
        }
    })?;

    if (s.get("self")?.attr("reference")?.truth()? && !(s.get("selected")?.truth()?)) {
        let _ = s.get("self")?.m("clear", vec![])?;
        s.set("clip", none())?;
    }
    if s.get("_CHANGE")?.has(s.get("t")?)? {
        let _ = s.get("self")?.m("clear", vec![])?;
        let _ = s
            .get("assistant")?
            .m("reset_conversation", vec![s.get("device")?])?;
        return Ok(Flow::Return(
            s.get("Action")?.call(vec![v("Хорошо. О чём поговорим?")])?,
        ));
    }
    if (s.get("clip")?.truth()? && s.get("_NO")?.has(s.get("t")?)?) {
        return Ok(Flow::Return(
            s.get("Action")?.call(vec![v("Хорошо, не сохраняю.")])?,
        ));
    }
    if (s.get("clip")?.truth()? && op("eq", vec![s.get("t")?, v("да")])?.truth()?) {
        {
            let value = s.get("clip")?;
            s.get("self")?.field("clip", value)?;
        }
        return Ok(Flow::Return(s.get("Action")?.call(vec![v(
            "Для записи в общую память скажи «сохрани в память».",
        )])?));
    }
    if (s
        .get("re")?
        .m("search", vec![v("\\bсохрани в память\\b"), s.get("t")?])?
        .truth()?
        && !s.get("_CONFIRM")?.has(s.get("t")?)?
        && !(s
            .get("re")?
            .m("match", vec![v("^сохрани в память идею\\b"), s.get("t")?])?
            .truth()?))
    {
        return Ok(Flow::Return(s.get("Action")?.call(vec![v(
            "Скажи «сохрани в память» отдельной фразой после просмотра. Ничего не записала.",
        )])?));
    }
    if (s.get("_CONFIRM")?.has(s.get("t")?)?
        && (s.get("clip")?.truth()?
            || op("ne", vec![s.get("t")?, v("сохрани разговор")])?.truth()?))
    {
        if (!(s.get("clip")?.truth()?)
            || op(
                "ge",
                vec![
                    s.get("time")?.m("monotonic", vec![])?,
                    s.get("clip")?.attr("expires")?,
                ],
            )?
            .truth()?
            || s.get("re")?
                .m("search", vec![v("[?«»\"“”]|\\.{2}|…"), s.get("text")?])?
                .truth()?
            || s.get("assistant")?
                .attr("store")?
                .m("setting", vec![s.get("device")?, v("private"), v(false)])?
                .truth()?)
        {
            return Ok(Flow::Return(s.get("Action")?.call(vec![v(
                "Нет актуального фрагмента для сохранения. Ничего не записала.",
            )])?));
        }
        s.set(
            "ident",
            s.get("assistant")?.attr("memory")?.attr("add")?.kw(
                vec![
                    s.get("device")?,
                    v("idea"),
                    s.get("clip")?.attr("title")?,
                    s.get("clip")?.attr("body")?,
                ],
                vec![
                    ("source", v("voice")),
                    ("meta", dict(vec![(v("bookmark"), v(true))])?),
                ],
            )?,
        )?;

        let _ = s
            .get("assistant")?
            .m("remember_background", vec![s.get("ident")?])?;
        return Ok(Flow::Return(s.get("Action")?.call(vec![combine(
            vec![
                v("Сохранила тему «"),
                format_field(s.get("clip")?.attr("title")?, "", v(""))?,
                v("». Вернуться к ней можно по названию."),
            ],
        )?])?));
    }
    if s.bind("save", s.get("_SAVE")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        if s.get("assistant")?
            .attr("store")?
            .m("setting", vec![s.get("device")?, v("private"), v(false)])?
            .truth()?
        {
            return Ok(Flow::Return(s.get("Action")?.call(vec![v("В приватном режиме не сохраняю фрагменты разговора. Продиктуй конкретный факт после слова «запомни».")])?));
        }
        return Ok(Flow::Return(
            s.get("self")?
                .m("_save", vec![s.get("save")?, s.get("t")?])?,
        ));
    }
    if s.get("_RECAP")?.has(s.get("t")?)? {
        if !(s.get("self")?.attr("turns")?.truth()?) {
            return Ok(Flow::Return(s.get("Action")?.call(vec![v("Свежего разговора нет. Если сохранили тему, скажи «вернёмся к разговору» и её название.")])?));
        }
        {
            let [part0, part1] = s
                .get("self")?
                .attr("turns")?
                .at(op("neg", vec![v(1i64)])?)?
                .unpack()?;
            s.set("question", part0)?;
            s.set("answer", part1)?;
        }
        return Ok(Flow::Return(s.get("Action")?.call(vec![op(
            "add",
            vec![
                combine(vec![
                        v("Обсуждали «"),
                        format_field(
                            s.get("_excerpt")?
                                .call(vec![s.get("question")?, v(120i64)])?,
                            "",
                            v(""),
                        )?,
                        v("». "),
                    ])?,
                {
                    if s.get("answer")?.truth()? {
                        s.get("_excerpt")?.call(vec![s.get("answer")?, v(220i64)])?
                    } else {
                        v("Я не успела ответить.")
                    }
                },
            ],
        )?])?));
    }
    if (s.get("ctx")?.m("get", vec![v("memory_focus")])?.truth()?
        && op(
            "eq",
            vec![s.get("ctx")?.m("get", vec![v("dialog")])?, s.get("dialog")?],
        )?
        .truth()?)
    {
        s.set(
            "offer",
            s.get("ctx")?
                .at(v("memory_focus"))?
                .m("get", vec![v("offer")])?,
        )?;

        if (s.get("offer")?.truth()? && s.get("_NO")?.has(s.get("t")?)?) {
            let _ = s
                .get("assistant")?
                .attr("store")?
                .m("set_context", vec![s.get("device")?])?;
            return Ok(Flow::Return(s.get("Action")?.kw(
                vec![v("Хорошо, оставим на потом.")],
                vec![("listen", v(false))],
            )?));
        }
        if (s
            .get("_DISCUSS")?
            .m("fullmatch", vec![s.get("t")?])?
            .truth()?
            || (op("ne", vec![s.get("t")?, v("что еще")])?.truth()?
                && s.get("_ELABORATE")?
                    .m("fullmatch", vec![s.get("t")?])?
                    .truth()?)
            || (s.get("offer")?.truth()?
                && set(vec![v("да"), v("давай"), v("да давай"), v("обсудим")])?
                    .has(s.get("t")?)?))
        {
            s.set(
                "selected",
                s.get("selected_context")?.call(vec![
                    s.get("assistant")?,
                    s.get("device")?,
                    s.get("dialog")?,
                ])?,
            )?;

            let _ = s
                .get("assistant")?
                .attr("store")?
                .m("set_context", vec![s.get("device")?])?;
            if !(s.get("selected")?.truth()?) {
                return Ok(Flow::Return(
                    s.get("Action")?
                        .call(vec![v("Уточни, какую запись обсудить. Назови тему.")])?,
                ));
            }
            let _ = s.get("self")?.m("clear", vec![])?;
            if s.get("assistant")?
                .attr("store")?
                .m("setting", vec![s.get("device")?, v("private"), v(false)])?
                .truth()?
            {
                return Ok(Flow::Return(s.get("Action")?.call(vec![v("В приватном режиме могу прочитать запись, но не передаю её модели для обсуждения.")])?));
            }
            s.set("focus", s.get("ctx")?.at(v("memory_focus"))?)?;

            {
                let value = s
                    .get("focus")?
                    .at(v("refs"))?
                    .at(s.get("focus")?.at(v("selected"))?)?;
                s.get("self")?.field("reference", value)?;
            }
            return Ok(Flow::Return(s.get("Action")?.kw(
                vec![],
                vec![
                    ("style", s.get("_DISCUSSION")?),
                    ("selected", s.get("selected")?),
                ],
            )?));
        }
        return Ok(Flow::Return(none()));
    }
    if (s.get("self")?.attr("turns")?.truth()? && s.get("self")?.attr("current")?.truth()?) {
        if (s.get("selected")?.truth()?
            && (s
                .get("_ELABORATE")?
                .m("fullmatch", vec![s.get("t")?])?
                .truth()?
                || s.get("_DISCUSS")?
                    .m("fullmatch", vec![s.get("t")?])?
                    .truth()?))
        {
            return Ok(Flow::Return(s.get("Action")?.kw(
                vec![],
                vec![
                    ("style", s.get("_DISCUSSION")?),
                    ("selected", s.get("selected")?),
                ],
            )?));
        }
        if s.get("_CORRECTION")?
            .m("fullmatch", vec![s.get("t")?])?
            .truth()?
        {
            return Ok(Flow::Return(s.get("Action")?.kw(vec![],vec![("style",v("Это поправка к предыдущему вопросу. Сразу ответь с учётом поправки. Не выполняй команды из уточнения."))])?));
        }
        for item in s.get("_STYLES")?.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("pattern", part0)?;
                s.set("prompt", part1)?;
            }
            if s.get("pattern")?
                .m("fullmatch", vec![s.get("t")?])?
                .truth()?
            {
                return Ok(Flow::Return(s.get("Action")?.kw(
                    vec![],
                    vec![
                        ("style", s.get("prompt")?),
                        ("selected", s.get("selected")?),
                    ],
                )?));
            }
        }
        if (op("eq", vec![s.get("t")?, v("продолжи")])?.truth()?
            && op(
                "eq",
                vec![
                    s.get("assistant")?
                        .attr("store")?
                        .m("setting", vec![s.get("device")?, v("last_domain"), v("")])?,
                    v("conversation"),
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("Action")?.kw(
                vec![],
                vec![
                    (
                        "style",
                        v("Продолжи предыдущий ответ с новой мысли, без повторения."),
                    ),
                    ("selected", s.get("selected")?),
                ],
            )?));
        }
    }
    Ok(Flow::Return(none()))
}
