use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "phrases._mini_wake_words" => finish(handle_mini_wake_words(s)),
        "phrases._mini_wake_pattern" => finish(handle_mini_wake_pattern(s)),
        "phrases._numbered_reply" => finish(handle_numbered_reply(s)),
        "phrases.strip_wake_word" => finish(handle_strip_wake_word(s)),
        "phrases.normal" => finish(handle_normal(s)),
        "phrases.spoken_list_label_say" => finish(handle_spoken_list_label_say(s)),
        "phrases.spoken_list_label" => finish(handle_spoken_list_label(s)),
        "phrases.tts_list_parts_number" => finish(handle_tts_list_parts_number(s)),
        "phrases.tts_list_parts" => finish(handle_tts_list_parts(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_mini_wake_words(s: Scope) -> Body {
    s.set(
        "env",
        s.get("os")?
            .attr("environ")?
            .m("get", vec![v("WAKE_WORDS"), v("")])?,
    )?;

    s.set("words", {
        if s.get("env")?.truth()? {
            {
                let source = s.get("env")?.m("split", vec![v(",")])?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("w", item?)?;
                    if !(s.get("w")?.m("strip", vec![])?.truth()?) {
                        continue;
                    }
                    out.m(
                        "append",
                        vec![s.get("w")?.m("strip", vec![])?.m("lower", vec![])?],
                    )?;
                }
                out
            }
        } else {
            list(vec![])?
        }
    })?;

    return Ok(Flow::Return({
        let value = s.get("words")?;
        if value.truth()? {
            value
        } else {
            list(vec![
                v("говно"),
                v("гавно"),
                v("говна"),
                v("говне"),
                v("гoвно"),
            ])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_mini_wake_pattern(s: Scope) -> Body {
    s.set(
        "alt",
        v("|").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("sorted")?.kw(
                    vec![s.get("_mini_wake_words")?.call(vec![])?],
                    vec![("key", s.get("len")?), ("reverse", v(true))],
                )?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("w", item?)?;
                        io.emit(s.get("re")?.m("escape", vec![s.get("w")?])?)
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?,
    )?;

    return Ok(Flow::Return(s.get("re")?.m(
        "compile",
        vec![
            op(
                "add",
                vec![
                    op(
                        "add",
                        vec![
                            v("^\\s*(?:(?:эй|ну|слушай|да)[\\s,]+)?(?<![\\w])(?:"),
                            s.get("alt")?,
                        ],
                    )?,
                    v(")\\b[\\s,.!?;:—-]+"),
                ],
            )?,
            s.get("re")?.attr("I")?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_numbered_reply(s: Scope) -> Body {
    // Используем тот же словарь порядковых числительных, что и при выборе.
    s.set(
        "spoken_numbers",
        s.import("emby_commands", 1, "spoken_numbers")?,
    )?;
    s.set(
        "option",
        v("(?:(?:номер|вариант) )?\\d+(?: вариант| фильм| дорожку| песню| трек)?"),
    )?;

    return Ok(Flow::Return(s.get("bool")?.call(vec![s.get("re")?.m(
        "fullmatch",
        vec![
                    combine(vec![
                        v("(?:(?:давай )?не "),
                        format_field(s.get("option")?, "", v(""))?,
                        v(" а |(?:включи|поставь|запусти|выбери|давай) )?"),
                        format_field(s.get("option")?, "", v(""))?,
                        v("(?: пожалуйста)?"),
                    ])?,
                    s.get("spoken_numbers")?
                        .call(vec![s.get("normal")?.call(vec![s.get("text")?])?])?,
                ],
    )?])?));
    Ok(Flow::Next)
}

fn handle_strip_wake_word(s: Scope) -> Body {
    s.set(
        "text",
        s.get("_mini_wake_pattern")?
            .call(vec![])?
            .attr("sub")?
            .kw(vec![v(""), s.get("text")?], vec![("count", v(1i64))])?,
    )?;

    s.set("question", v(s.get("text")?.has(v("?"))?))?;

    for item in s.get("range")?.call(vec![v(2i64)])?.items()? {
        s.set("_", item?)?;
        s.set(
            "rest",
            s.get("_WAKE")?
                .attr("sub")?
                .kw(vec![v(""), s.get("text")?], vec![("count", v(1i64))])?,
        )?;

        if op("eq", vec![s.get("rest")?, s.get("text")?])?.truth()? {
            break;
        }
        s.set("text", s.get("rest")?)?;
    }
    s.set("text", s.get("text")?.m("strip", vec![])?)?;

    // В надиктованном тексте Алиса и Яндекс могут быть именем или названием.
    s.set(
        "cleaned",
        s.get("_WAKE_MID")?
            .m("sub", vec![v(""), s.get("text")?])?
            .m("strip", vec![])?,
    )?;

    s.set("lost_question", {
        let value = s.get("question")?;
        if !value.truth()? {
            value
        } else {
            {
                let value = v(!s.get("cleaned")?.has(v("?"))?);
                if !value.truth()? {
                    value
                } else {
                    s.get("bool")?.call(vec![s.get("cleaned")?])?
                }
            }
        }
    })?;

    if (op("ne", vec![s.get("cleaned")?, s.get("text")?])?.truth()?
        || s.get("lost_question")?.truth()?)
    {
        s.set("request_body", s.import("voice_intent", 1, "request_body")?)?;
        if op("ne", vec![s.get("cleaned")?, s.get("text")?])?.truth()? {
            s.set(
                "request",
                s.get("request_body")?.call(vec![s.get("text")?])?,
            )?;

            if (s
                .get("DICTATED_REMINDER")?
                .m("fullmatch", vec![s.get("request")?])?
                .truth()?
                || s.get("re")?
                    .m(
                        "match",
                        vec![
                            v("(?:запиши|сохрани|создай) (?:в )?заметк\\w*\\b"),
                            s.get("request")?,
                            s.get("re")?.attr("I")?,
                        ],
                    )?
                    .truth()?)
            {
                return Ok(Flow::Return(s.get("text")?));
            }
        }
        // «Не второй, Алиса? А первый» остаётся вопросом и после удаления обращения.
        if s.get("lost_question")?.truth()? {
            s.set(
                "selection_request",
                s.import("media_choices", 1, "selection_request")?,
            )?;
            s.set("media_reply", s.import("voice_repairs", 1, "media_reply")?)?;
            s.set(
                "body",
                s.get("request_body")?.call(vec![s.get("cleaned")?])?,
            )?;

            if (s
                .get("_numbered_reply")?
                .call(vec![s.get("body")?])?
                .truth()?
                || s.get("selection_request")?
                    .call(vec![s.get("body")?])?
                    .truth()?
                || s.get("media_reply")?.call(vec![s.get("body")?])?.truth()?)
            {
                return Ok(Flow::Return(op("add", vec![s.get("cleaned")?, v("?")])?));
            }
        }
    }
    Ok(Flow::Return(s.get("cleaned")?))
}

fn handle_normal(s: Scope) -> Body {
    return Ok(Flow::Return(v(" ").m(
        "join",
        vec![
                s.get("re")?
                    .m(
                        "sub",
                        vec![
                            v("[^\\w\\s]"),
                            v(" "),
                            s.get("text")?
                                .m("lower", vec![])?
                                .m("replace", vec![v("ё"), v("е")])?,
                        ],
                    )?
                    .m("split", vec![])?,
            ],
    )?));
    Ok(Flow::Next)
}

fn handle_spoken_list_label_say(s: Scope) -> Body {
    s.set("value", s.get("match")?.at(v(0i64))?.m("lower", vec![])?)?;

    return Ok(Flow::Return(s.get("_SPOKEN_LATIN")?.m(
        "get",
        vec![s.get("value")?,s.get("value")?.m("translate",vec![s.get("_LATIN_TO_RUSSIAN")?])?],
    )?));
    Ok(Flow::Next)
}

// Keep Latin titles intelligible in the Russian voice used for lists.
fn handle_spoken_list_label(s: Scope) -> Body {
    s.set(
        "say",
        s.get("_make_spoken_list_label_say")?
            .call(vec![s.captures()?])?,
    )?;
    return Ok(Flow::Return(s.get("re")?.attr("sub")?.kw(
        vec![
            v("\\bred head sound\\b|[a-z]+"),
            s.get("say")?,
            s.get("text")?,
        ],
        vec![("flags", s.get("re")?.attr("IGNORECASE")?)],
    )?));
    Ok(Flow::Next)
}

fn handle_tts_list_parts_number(s: Scope) -> Body {
    s.set(
        "index",
        s.get("int")?.call(vec![s.get("match")?.at(v(1i64))?])?,
    )?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![v("Номер "), {
                    if op(
                        "lt",
                        vec![
                            s.get("index")?,
                            s.get("len")?.call(vec![s.get("_SPOKEN_NUMBERS")?])?,
                        ],
                    )?
                    .truth()?
                    {
                        s.get("_SPOKEN_NUMBERS")?.at(s.get("index")?)?
                    } else {
                        s.get("str")?.call(vec![s.get("index")?])?
                    }
                }],
            )?,
            v(". "),
        ],
    )?));
    Ok(Flow::Next)
}

// Read compact semicolon lists as separate phrases; preserve the display text.
fn handle_tts_list_parts(s: Scope) -> Body {
    if !(s
        .get("re")?
        .m("search", vec![v(";\\s+\\S"), s.get("text")?])?
        .truth()?)
    {
        return Ok(Flow::Return(list(vec![s.get("text")?])?));
    }
    s.set(
        "parts",
        s.get("re")?.m("split", vec![v(";\\s+"), s.get("text")?])?,
    )?;

    s.set(
        "lead",
        s.get("re")?.m(
            "match",
            vec![
                v("^(.+?[?!])\\s+(\\d{1,3}[:)]\\s+.+)$"),
                s.get("parts")?.at(v(0i64))?,
            ],
        )?,
    )?;

    if s.get("lead")?.truth()? {
        {
            let value = list(vec![
                s.get("lead")?.at(v(1i64))?,
                s.get("lead")?.at(v(2i64))?,
            ])?;
            s.get("parts")?
                .put(slice(none(), v(1i64), none())?, value)?;
        }
    } else {
        {
            let [part0, part1, part2] = s
                .get("parts")?
                .at(v(0i64))?
                .m("partition", vec![v(": ")])?
                .unpack()?;
            s.set("heading", part0)?;
            s.set("separator", part1)?;
            s.set("first_item", part2)?;
        }
        if (s.get("separator")?.truth()?
            && s.get("heading")?.truth()?
            && !(s
                .get("heading")?
                .at(op("neg", vec![v(1i64)])?)?
                .m("isdigit", vec![])?
                .truth()?))
        {
            {
                let value = list(vec![s.get("heading")?, s.get("first_item")?])?;
                s.get("parts")?
                    .put(slice(none(), v(1i64), none())?, value)?;
            }
        }
    }
    s.set(
        "number",
        s.get("_make_tts_list_parts_number")?
            .call(vec![s.captures()?])?,
    )?;
    s.set("sentences", list(vec![])?)?;

    for item in s.get("parts")?.items()? {
        s.set("part", item?)?;
        s.set("part", s.get("part")?.m("strip", vec![])?)?;

        if s.get("part")?.truth()? {
            s.set(
                "phrase",
                s.get("spoken_list_label")?.call(vec![
                    s.get("re")?
                        .m(
                            "sub",
                            vec![v("^(\\d{1,3})[:)]\\s+"), s.get("number")?, s.get("part")?],
                        )?
                        .m("replace", vec![v(": "), v(". ")])?,
                ])?,
            )?;

            let _ = s.get("sentences")?.m(
                "append",
                vec![{
                    if s.get("phrase")?
                        .m("endswith", vec![tuple(vec![v("?"), v("!"), v(".")])?])?
                        .truth()?
                    {
                        s.get("phrase")?
                    } else {
                        op("add", vec![s.get("phrase")?, v(".")])?
                    }
                }],
            )?;
        }
    }
    Ok(Flow::Return(s.get("sentences")?))
}
