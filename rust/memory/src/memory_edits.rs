use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "memory_edits._number" => finish(handle_number(s)),
        "memory_edits._number_word" => finish(handle_number_word(s)),
        "memory_edits._stamp" => finish(handle_stamp(s)),
        "memory_edits._snapshot" => finish(handle_snapshot(s)),
        "memory_edits.bind_rows" => finish(handle_bind_rows(s)),
        "memory_edits._fresh" => finish(handle_fresh(s)),
        "memory_edits._listed" => finish(handle_listed(s)),
        "memory_edits._followup" => finish(handle_followup(s)),
        "memory_edits.is_memory_write" => finish(handle_is_memory_write(s)),
        "memory_edits.release_unrelated" => finish(handle_release_unrelated(s)),
        "memory_edits._location" => finish(handle_location(s)),
        "memory_edits._entry" => finish(handle_entry(s)),
        "memory_edits._parse" => finish(handle_parse(s)),
        "memory_edits._replace" => finish(handle_replace(s)),
        "memory_edits._same" => finish(handle_same(s)),
        "memory_edits._source" => finish(handle_source(s)),
        "memory_edits._remember" => finish(handle_remember(s)),
        "memory_edits._save" => finish(handle_save(s)),
        "memory_edits._rewrite" => finish(handle_rewrite(s)),
        "memory_edits._apply" => finish(handle_apply(s)),
        "memory_edits._safe_dialog" => finish(handle_safe_dialog(s)),
        "memory_edits._target" => finish(handle_target(s)),
        "memory_edits.handle" => finish(handle_handle(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_number(s: Scope) -> Body {
    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![v("^(?:(?:запись|вариант|номер) )+"), v(""), s.get("text")?],
        )?,
    )?;

    // A choice is one cardinal or ordinal. General speech normalization
    // adds adjacent numerals, so «один два» would otherwise delete item 3.
    s.set(
        "words",
        s.get("normalize")?
            .call(vec![s.get("text")?])?
            .m("split", vec![])?,
    )?;

    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("words")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return({
            if (s.get("words")?.truth()?
                && s.get("all")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("words")?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("word", item?)?;
                                io.emit(v(!s
                                    .get("_number_word")?
                                    .call(vec![s.get("word")?])?
                                    .is(none())))
                                    .await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }])?
                    .truth()?)
            {
                v(0i64)
            } else {
                none()
            }
        }));
    }
    return Ok(Flow::Return(
        s.get("_number_word")?.call(vec![s.get("text")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_number_word(s: Scope) -> Body {
    s.set(
        "number",
        s.get("spoken_numbers")?.call(vec![s.get("text")?])?,
    )?;

    if s.get("number")?.m("isdecimal", vec![])?.truth()? {
        return Ok(Flow::Return({
            if op(
                "le",
                vec![s.get("len")?.call(vec![s.get("number")?])?, v(4i64)],
            )?
            .truth()?
            {
                s.get("int")?.call(vec![s.get("number")?])?
            } else {
                v(0i64)
            }
        }));
    }
    for item in s
        .get("enumerate")?
        .call(vec![s.get("_ORDINAL")?, v(1i64)])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("stem", part1)?;
        }
        if s.get("re")?
            .m(
                "fullmatch",
                vec![
                    op(
                        "add",
                        vec![s.get("stem")?, v("(?:ый|ой|ий|ая|яя|ую|ью|ое|ье)")],
                    )?,
                    s.get("text")?,
                ],
            )?
            .truth()?
        {
            return Ok(Flow::Return(s.get("i")?));
        }
    }
    Ok(Flow::Return(none()))
}

fn handle_stamp(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("json")?
                        .attr("dumps")?
                        .kw(
                            vec![s.get("rows")?],
                            vec![("ensure_ascii", v(false)), ("sort_keys", v(true))],
                        )?
                        .m("encode", vec![])?,
                ],
            )?
            .m("hexdigest", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_snapshot(s: Scope) -> Body {
    return Ok(Flow::Return(dict(vec![
        (v("ids"), {
            let source = s.get("rows")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("r", item?)?;
                out.m("append", vec![s.get("r")?.at(v("id"))?])?;
            }
            out
        }),
        (v("version"), s.get("_stamp")?.call(vec![s.get("rows")?])?),
    ])?));
    Ok(Flow::Next)
}

// Bind only the displayed, ordered subset. Other recall metadata remains top-level.
fn handle_bind_rows(s: Scope) -> Body {
    if (s.get("dialog")?.truth()? && s.get("rows")?.truth()?) {
        let _ = s.get("store")?.attr("set_context")?.kw(
            vec![s.get("device")?],
            vec![(
                "",
                s.get("dict")?.kw(
                    vec![s.get("extras")?],
                    vec![
                        ("dialog", s.get("dialog")?),
                        ("ts", s.get("time")?.m("time", vec![])?),
                        (
                            "memory_list",
                            s.get("_snapshot")?.call(vec![s.get("rows")?])?,
                        ),
                    ],
                )?,
            )],
        )?;
    }
    Ok(Flow::Next)
}

fn handle_fresh(s: Scope) -> Body {
    s.set("ts", s.get("ctx")?.m("get", vec![v("ts")])?)?;

    return Ok(Flow::Return(s.get("bool")?.call(vec![{
        let value = s.get("dialog")?;
        if !value.truth()? {
            value
        } else {
            {
                let value = op(
                    "eq",
                    vec![s.get("dialog")?, s.get("ctx")?.m("get", vec![v("dialog")])?],
                )?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = s.get("isinstance")?.call(vec![
                            s.get("ts")?,
                            tuple(vec![s.get("float")?, s.get("int")?])?,
                        ])?;
                        if !value.truth()? {
                            value
                        } else {
                            {
                                let left = v(0i64);
                                let right = op(
                                    "sub",
                                    vec![s.get("time")?.m("time", vec![])?, s.get("ts")?],
                                )?;
                                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                                    let left = right;
                                    let right = s.get("CHOICE_TTL")?;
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
                        }
                    }
                }
            }
        }
    }])?));
    Ok(Flow::Next)
}

fn handle_listed(s: Scope) -> Body {
    s.set("rows", {
        let source = s
            .get("snapshot")?
            .m("get", vec![v("ids"), tuple(vec![])?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("i", item?)?;
            out.m(
                "append",
                vec![
                    s.get("store")?
                        .m("memory", vec![s.get("i")?, s.get("device")?])?,
                ],
            )?;
        }
        out
    })?;

    if (s
        .get("all")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("rows")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("r", item?)?;
                    io.emit({
                        let value = s.get("r")?;
                        if !value.truth()? {
                            value
                        } else {
                            op("eq", vec![s.get("r")?.at(v("status"))?, v("active")])?
                        }
                    })
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?
        .truth()?
        && op(
            "eq",
            vec![
                s.get("_stamp")?.call(vec![s.get("rows")?])?,
                s.get("snapshot")?.m("get", vec![v("version")])?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(s.get("rows")?));
    }
    Ok(Flow::Return(list(vec![])?))
}

fn handle_followup(s: Scope) -> Body {
    s.set("pending", s.get("ctx")?.m("get", vec![v("pending")])?)?;

    if op("eq", vec![s.get("pending")?, v("memory_fresh")])?.truth()? {
        return Ok(Flow::Return(s.get("bool")?.call(vec![
            s.get("_FRESH")?.m("fullmatch", vec![s.get("t")?])?,
        ])?));
    }
    if tuple(vec![v("memory_fix"), v("memory_forget")])?.has(s.get("pending")?)? {
        return Ok(Flow::Return({
            let value = v(s.get("_CANCEL")?.has(s.get("t")?)?);
            if value.truth()? {
                value
            } else {
                v(!s.get("_number")?
                    .call(vec![s.get("re")?.m(
                        "sub",
                        vec![v("^(?:удали|исправь|забудь) "), v(""), s.get("t")?],
                    )?])?
                    .is(none()))
            }
        }));
    }
    if op("eq", vec![s.get("pending")?, v("memory_clear")])?.truth()? {
        return Ok(Flow::Return(v(op(
            "or_",
            vec![
                op("or_", vec![s.get("_CANCEL")?, s.get("_CONFIRM")?])?,
                set(vec![v("да"), v("подтверждаю")])?,
            ],
        )?
        .has(s.get("t")?)?)));
    }
    Ok(Flow::Return(v(false)))
}

// Recognize the complete memory turn before general voice normalization.
fn handle_is_memory_write(s: Scope) -> Body {
    s.set("t", s.get("normal")?.call(vec![s.get("text")?])?)?;

    if tuple(vec![
        v("забудь наш разговор"),
        v("забудь"),
        v("не предлагай это"),
        v("не предлагай мне это"),
    ])?
    .has(s.get("t")?)?
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return(s.get("bool")?.call(vec![{
let value=s.get("_followup")?.call(vec![s.get("t")?,{
let value=s.get("ctx")?;if value.truth()? {value} else { dict(vec![])? }
}])?;if value.truth()? {value} else { {
let value=v(op("or_",vec![op("or_",vec![s.get("_CLEAR")?,s.get("_CONFIRM")?])?,s.get("_SHOW")?])?.has(s.get("t")?)?);if value.truth()? {value} else { {
let value=s.get("_CORRECT")?.m("fullmatch",vec![s.get("t")?])?;if value.truth()? {value} else { {
let value=s.get("_FORGET")?.m("fullmatch",vec![s.get("t")?])?;if value.truth()? {value} else { {
let value=s.get("_EXPLICIT")?.m("fullmatch",vec![s.get("t")?])?;if value.truth()? {value} else { {
let value=s.get("_DECISION")?.m("fullmatch",vec![s.get("t")?])?;if value.truth()? {value} else { {
let value=s.get("_PUT")?.m("fullmatch",vec![s.get("t")?])?;if value.truth()? {value} else { {
let value=s.get("_IDEA")?.m("fullmatch",vec![s.get("t")?])?;if value.truth()? {value} else { {
let value=s.get("_MOVIE_BAD")?.m("fullmatch",vec![s.get("t")?])?;if value.truth()? {value} else { {
let value=s.get("_MOVIE_GOOD")?.m("fullmatch",vec![s.get("t")?])?;if value.truth()? {value} else { s.get("_NEGATIVE")?.m("fullmatch",vec![s.get("t")?])? }
} }
} }
} }
} }
} }
} }
} }
} }
} }
}])?));
    Ok(Flow::Next)
}

// Disarm a pending answer before an unrelated utterance leaves the voice router.
fn handle_release_unrelated(s: Scope) -> Body {
    s.set("ctx", {
        if s.get("ctx")?.is(none()) {
            s.get("store")?.m("context", vec![s.get("device")?])?
        } else {
            s.get("ctx")?
        }
    })?;

    if (s.get("ctx")?.m("get", vec![v("dialog")])?.truth()?
        && op("ne", vec![s.get("ctx")?.at(v("dialog"))?, s.get("dialog")?])?.truth()?
        && (s
            .get("_MEMORY_PENDING")?
            .has(s.get("ctx")?.m("get", vec![v("pending")])?)?
            || s.get("ctx")?.m("get", vec![v("memory_list")])?.truth()?))
    {
        // Preserve the offer for its owner. An attempted answer must reach
        // the guard below, but other commands can route independently.
        return Ok(Flow::Return({
            if s.get("_followup")?
                .call(vec![
                    s.get("normal")?.call(vec![s.get("text")?])?,
                    s.get("ctx")?,
                ])?
                .truth()?
            {
                s.get("ctx")?
            } else {
                dict(vec![])?
            }
        }));
    }
    if (s.get("ctx")?.m("get", vec![v("memory_list")])?.truth()?
        && !(s.get("ctx")?.m("get", vec![v("memory_focus")])?.truth()?)
        && !(s.get("ctx")?.m("get", vec![v("pending")])?.truth()?))
    {
        if !(s
            .get("is_memory_write")?
            .call(vec![s.get("text")?, s.get("ctx")?])?
            .truth()?)
        {
            let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
            return Ok(Flow::Return(dict(vec![])?));
        }
    }
    if s.get("_MEMORY_PENDING")?
        .has(s.get("ctx")?.m("get", vec![v("pending")])?)?
    {
        s.set("t", s.get("normal")?.call(vec![s.get("text")?])?)?;

        if (!(s
            .get("_followup")?
            .call(vec![s.get("t")?, s.get("ctx")?])?
            .truth()?)
            && !(op("eq", vec![s.get("t")?, v("не записывай")])?.truth()?
                && op(
                    "eq",
                    vec![s.get("ctx")?.at(v("pending"))?, v("memory_fresh")],
                )?
                .truth()?))
        {
            let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
            return Ok(Flow::Return(dict(vec![])?));
        }
    }
    Ok(Flow::Return(s.get("ctx")?))
}

// Split the stored subject from its destination, including pre-upgrade records.
fn handle_location(s: Scope) -> Body {
    if tuple(vec![v("place"), v("fact")])?.has(s.get("row")?.at(v("kind"))?)? {
        for item in tuple(vec![
            {
                let value = s.get("row")?.at(v("body"))?;
                if value.truth()? { value } else { v("") }
            },
            s.get("row")?.at(v("title"))?,
        ])?
        .items()?
        {
            s.set("value", item?)?;
            s.set(
                "match",
                s.get("_LOCATION")?.m(
                    "fullmatch",
                    vec![
                        s.get("value")?
                            .m("replace", vec![v(" лежит/стоит "), v(" ")])?,
                    ],
                )?,
            )?;

            if (s.get("match")?.truth()?
                && !s.get("VAGUE_OBJECTS")?.has(
                    s.get("normalize")?
                        .call(vec![s.get("match")?.at(v(1i64))?])?,
                )?)
            {
                return Ok(Flow::Return(tuple(vec![
                    s.get("match")?.at(v(1i64))?.m("strip", vec![v(" ,.—")])?,
                    s.get("match")?.at(v(2i64))?,
                ])?));
            }
        }
    }
    Ok(Flow::Return(none()))
}

fn handle_entry(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("dict")?.kw(
        vec![],
        vec![("kind",s.get("kind")?),("title",{
let value=s.get("title")?;if value.truth()? {value} else { s.get("body")? }
}.at(slice(none(),v(300i64),none())?)?),("body",s.get("body")?),("meta",{
let value=s.get("meta")?;if value.truth()? {value} else { dict(vec![])? }
})],
    )?));
    Ok(Flow::Next)
}

fn handle_parse(s: Scope) -> Body {
    s.set(
        "match",
        s.get("_EXPLICIT")?.m("fullmatch", vec![s.get("t")?])?,
    )?;

    s.set("value", {
        if s.get("match")?.truth()? {
            s.get("match")?.at(v(1i64))?.m("strip", vec![v(" ,.")])?
        } else {
            s.get("t")?
        }
    })?;

    if (s
        .bind("m", s.get("_IDEA")?.m("fullmatch", vec![s.get("value")?])?)?
        .truth()?
        && (s.get("match")?.truth()?
            || s.get("value")?
                .m(
                    "startswith",
                    vec![tuple(vec![
                        v("моя идея"),
                        v("идея:"),
                        v("добавь идею"),
                        v("сохрани в память идею"),
                    ])?],
                )?
                .truth()?))
    {
        return Ok(Flow::Return(
            s.get("_entry")?
                .call(vec![v("idea"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind(
        "m",
        s.get("_DECISION")?.m("fullmatch", vec![s.get("value")?])?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("_entry")?
                .call(vec![v("decision"), s.get("m")?.at(v(1i64))?])?,
        ));
    }
    if s.bind(
        "m",
        s.get("_MOVIE_BAD")?.m("fullmatch", vec![s.get("value")?])?,
    )?
    .truth()?
    {
        s.set("movie", {
            let value = s.get("m")?.at(v(1i64))?;
            if value.truth()? {
                value
            } else {
                s.get("m")?.at(v(2i64))?
            }
        })?;

        return Ok(Flow::Return(s.get("_entry")?.call(vec![
            v("movie"),
            combine(vec![
                v("забракован: "),
                format_field(s.get("movie")?, "", v(""))?,
            ])?,
            dict(vec![(v("rating"), v("bad"))])?,
            combine(vec![
                v("фильм «"),
                format_field(s.get("movie")?, "", v(""))?,
                v("»"),
            ])?,
        ])?));
    }
    if s.bind(
        "m",
        s.get("_MOVIE_GOOD")?
            .m("fullmatch", vec![s.get("value")?])?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("_entry")?.call(vec![
            v("movie"),
            combine(vec![
                v("понравился: "),
                format_field(s.get("m")?.at(v(1i64))?, "", v(""))?,
            ])?,
            dict(vec![(v("rating"), v("good"))])?,
            combine(vec![
                v("фильм «"),
                format_field(s.get("m")?.at(v(1i64))?, "", v(""))?,
                v("»"),
            ])?,
        ])?));
    }
    if s.bind(
        "m",
        s.get("_NEGATIVE")?.m("fullmatch", vec![s.get("value")?])?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("_entry")?.call(vec![
            v("preference"),
            op("add", vec![v("не предлагать: "), s.get("m")?.at(v(1i64))?])?,
            dict(vec![(v("negative"), v(true))])?,
        ])?));
    }
    if (s
        .bind("m", s.get("_PUT")?.m("fullmatch", vec![s.get("value")?])?)?
        .truth()?
        && !(s
            .get("re")?
            .m(
                "match",
                vec![
                    v("(?:таймер|будильник|музыку|фильм|сериал|видео)\\b"),
                    s.get("m")?.at(v(1i64))?,
                ],
            )?
            .truth()?))
    {
        s.set(
            "place",
            s.get("_LOCATION")?
                .m("fullmatch", vec![s.get("m")?.at(v(1i64))?])?,
        )?;

        if (s.get("place")?.truth()?
            && !s.get("VAGUE_OBJECTS")?.has(
                s.get("normalize")?
                    .call(vec![s.get("place")?.at(v(1i64))?])?,
            )?)
        {
            return Ok(Flow::Return(s.get("_entry")?.call(vec![
                v("place"),
                combine(vec![
                    format_field(s.get("place")?.at(v(1i64))?, "", v(""))?,
                    v(" — "),
                    format_field(s.get("place")?.at(v(2i64))?, "", v(""))?,
                ])?,
                dict(vec![(v("subject"), s.get("place")?.at(v(1i64))?)])?,
            ])?));
        }
    }
    if s.get("match")?.truth()? {
        if s.bind(
            "m",
            s.get("re")?.m(
                "fullmatch",
                vec![v("(?:мое )?предпочтение[:, ]+(.+)"), s.get("value")?],
            )?,
        )?
        .truth()?
        {
            return Ok(Flow::Return(
                s.get("_entry")?
                    .call(vec![v("preference"), s.get("m")?.at(v(1i64))?])?,
            ));
        }
        if s.get("re")?.m("match",vec![v("(?:я (?:не )?(?:люблю|предпочитаю|терпеть не могу)|мне (?:не )?нравится|мой любимый|моя любимая)\\b"),s.get("value")?])?.truth()?{
return Ok(Flow::Return(s.get("_entry")?.call(vec![v("preference"),s.get("value")?])?));

}
        return Ok(Flow::Return(
            s.get("_entry")?.call(vec![v("fact"), s.get("value")?])?,
        ));
    }
    Ok(Flow::Next)
}

// A location fragment replaces only the destination, never the whole subject.
fn handle_replace(s: Scope) -> Body {
    s.set("old", s.get("_location")?.call(vec![s.get("row")?])?)?;

    if (s.get("old")?.truth()?
        && s.get("re")?
            .m("fullmatch", vec![s.get("_WHERE")?, s.get("new")?])?
            .truth()?)
    {
        s.set("subject", s.get("old")?.at(v(0i64))?)?;

        if op("eq", vec![s.get("row")?.at(v("kind"))?, v("place")])?.truth()? {
            return Ok(Flow::Return(s.get("_entry")?.call(vec![
                v("place"),
                combine(vec![
                    format_field(s.get("subject")?, "", v(""))?,
                    v(" — "),
                    format_field(s.get("new")?, "", v(""))?,
                ])?,
                dict(vec![(v("subject"), s.get("subject")?)])?,
            ])?));
        }
        return Ok(Flow::Return(s.get("_entry")?.call(vec![
            v("fact"),
            combine(vec![
                format_field(s.get("subject")?, "", v(""))?,
                v(" "),
                format_field(s.get("new")?, "", v(""))?,
            ])?,
        ])?));
    }
    if op("eq", vec![s.get("row")?.at(v("kind"))?, v("movie")])?.truth()? {
        s.set("title", s.get("new")?.m("removeprefix", vec![v("фильм ")])?)?;

        s.set(
            "bad",
            op(
                "eq",
                vec![
                    s.get("json")?
                        .m("loads", vec![s.get("row")?.at(v("meta"))?])?
                        .m("get", vec![v("rating")])?,
                    v("bad"),
                ],
            )?,
        )?;

        return Ok(Flow::Return(s.get("_entry")?.kw(
            vec![
                v("movie"),
                op(
                    "add",
                    vec![
                        {
                            if s.get("bad")?.truth()? {
                                v("забракован: ")
                            } else {
                                v("понравился: ")
                            }
                        },
                        s.get("title")?,
                    ],
                )?,
            ],
            vec![(
                "title",
                combine(vec![
                    v("фильм «"),
                    format_field(s.get("title")?, "", v(""))?,
                    v("»"),
                ])?,
            )],
        )?));
    }
    if (op("eq", vec![s.get("row")?.at(v("kind"))?, v("preference")])?.truth()?
        && s.get("json")?
            .m("loads", vec![s.get("row")?.at(v("meta"))?])?
            .m("get", vec![v("negative")])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("_entry")?.call(vec![
            v("preference"),
            op(
                "add",
                vec![
                        v("не предлагать: "),
                        s.get("new")?
                            .m("removeprefix", vec![v("не предлагать: ")])?,
                    ],
            )?,
        ])?));
    }
    if op("eq", vec![s.get("row")?.at(v("kind"))?, v("place")])?.truth()? {
        s.set(
            "match",
            s.get("_LOCATION")?.m("fullmatch", vec![s.get("new")?])?,
        )?;

        if !(s.get("match")?.truth()?) {
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(s.get("_entry")?.call(vec![
            v("place"),
            combine(vec![
                format_field(s.get("match")?.at(v(1i64))?, "", v(""))?,
                v(" — "),
                format_field(s.get("match")?.at(v(2i64))?, "", v(""))?,
            ])?,
            dict(vec![(v("subject"), s.get("match")?.at(v(1i64))?)])?,
        ])?));
    }
    if (s.get("fresh")?.truth()?
        && op("eq", vec![s.get("row")?.at(v("kind"))?, v("fact")])?.truth()?)
    {
        if (s.get("old")?.truth()?
            && !(s
                .get("normalize")?
                .call(vec![s.get("new")?])?
                .m(
                    "startswith",
                    vec![op(
                        "add",
                        vec![
                            s.get("normalize")?.call(vec![s.get("old")?.at(v(0i64))?])?,
                            v(" "),
                        ],
                    )?],
                )?
                .truth()?))
        {
            return Ok(Flow::Return(none()));
        }
        if (!(s.get("old")?.truth()?)
            && !(s
                .get("set")?
                .call(vec![
                    s.get("normalize")?
                        .call(vec![s.get("new")?])?
                        .m("split", vec![])?,
                ])?
                .m(
                    "intersection",
                    vec![
                        s.get("normalize")?
                            .call(vec![s.get("row")?.at(v("title"))?])?
                            .m("split", vec![])?,
                    ],
                )?
                .truth()?))
        {
            return Ok(Flow::Return(none()));
        }
    }
    return Ok(Flow::Return(
        s.get("_entry")?
            .call(vec![s.get("row")?.at(v("kind"))?, s.get("new")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_same(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = op(
            "eq",
            vec![s.get("row")?.at(v("kind"))?, s.get("entry")?.at(v("kind"))?],
        )?;
        if !value.truth()? {
            value
        } else {
            s.get("all")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = tuple(vec![v("title"), v("body")])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("key", item?)?;
                        io.emit(op(
                            "eq",
                            vec![
                                v(" ").m(
                                    "join",
                                    vec![
                                        s.get("row")?
                                            .at(s.get("key")?)?
                                            .m("lower", vec![])?
                                            .m("replace", vec![v("ё"), v("е")])?
                                            .m("split", vec![])?,
                                    ],
                                )?,
                                v(" ").m(
                                    "join",
                                    vec![
                                        s.get("entry")?
                                            .at(s.get("key")?)?
                                            .m("lower", vec![])?
                                            .m("replace", vec![v("ё"), v("е")])?
                                            .m("split", vec![])?,
                                    ],
                                )?,
                            ],
                        )?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_source(s: Scope) -> Body {
    // The panel may also operate with the station identity. Use the session
    // marker in that case, without writing its identifier into the record.
    return Ok(Flow::Return({
        if (s.get("device")?.m("startswith", vec![v("acc:")])?.truth()? || {
            let value = s.get("dialog")?;
            if value.truth()? { value } else { v("") }
        }
        .m("startswith", vec![v("panel-")])?
        .truth()?)
        {
            v("panel")
        } else {
            v("voice")
        }
    }));
    Ok(Flow::Next)
}

fn handle_remember(s: Scope) -> Body {
    if s.get("_safe_dialog")?
        .call(vec![s.get("device")?, s.get("dialog")?])?
        .truth()?
    {
        s.set(
            "row",
            s.get("assistant")?
                .attr("store")?
                .m("memory", vec![s.get("row_id")?, s.get("device")?])?,
        )?;

        let _ = s.get("assistant")?.attr("store")?.attr("set_context")?.kw(
            vec![s.get("device")?],
            vec![
                ("pending", v("memory_fresh")),
                ("dialog", s.get("dialog")?),
                ("ts", s.get("time")?.m("time", vec![])?),
                ("id", s.get("row_id")?),
                (
                    "version",
                    s.get("_stamp")?.call(vec![list(vec![s.get("row")?])?])?,
                ),
            ],
        )?;
    }
    Ok(Flow::Next)
}

fn handle_save(s: Scope) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set("memory", s.get("assistant")?.attr("memory")?)?;

    if (!(s.get("entry")?.at(v("body"))?.truth()?)
        || s.get("VAGUE_OBJECTS")?.has(
            s.get("normalize")?
                .call(vec![s.get("entry")?.at(v("body"))?])?,
        )?
        || op(
            "gt",
            vec![
                s.get("len")?.call(vec![s.get("entry")?.at(v("body"))?])?,
                v(4000i64),
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(
            s.get("Reply")?
                .call(vec![v("Назови, что именно запомнить."), v(true)])?,
        ));
    }
    s.set(
        "rows",
        s.get("memory")?.m("active", vec![s.get("device")?])?,
    )?;

    for item in s.get("rows")?.items()? {
        s.set("row", item?)?;
        if s.get("_same")?
            .call(vec![s.get("row")?, s.get("entry")?])?
            .truth()?
        {
            let _ = s.get("_remember")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("dialog")?,
                s.get("row")?.at(v("id"))?,
            ])?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![op(
                "add",
                vec![
                    op(
                        "add",
                        vec![v("Это уже записано. "), s.get("row")?.at(v("title"))?],
                    )?,
                    v("."),
                ],
            )?])?));
        }
    }
    // Only move the very same named object. A related word, an embedding or
    // an unqualified fact ("отпуск в сентябре") is not a safe replacement key.
    s.set("previous", list(vec![])?)?;

    s.set("target", s.get("_location")?.call(vec![s.get("entry")?])?)?;

    if s.get("target")?.truth()? {
        for item in s.get("rows")?.items()? {
            s.set("row", item?)?;
            s.set("prior", s.get("_location")?.call(vec![s.get("row")?])?)?;

            if (!(s.get("prior")?.truth()?)
                || op(
                    "ne",
                    vec![
                        s.get("normalize")?
                            .call(vec![s.get("prior")?.at(v(0i64))?])?,
                        s.get("normalize")?
                            .call(vec![s.get("target")?.at(v(0i64))?])?,
                    ],
                )?
                .truth()?)
            {
                continue;
            }
            s.set("physical", s.get("re")?.m("search",vec![v("\\b(?:ключи|кошелек|паспорт|документы|очки|пульт|телефон|зарядка|корм|лекарства|наушники)\\b"),s.get("target")?.at(v(0i64))?])?)?;

            if (s.get("physical")?.truth()?
                || tuple(vec![
                    s.get("entry")?.at(v("kind"))?,
                    s.get("row")?.at(v("kind"))?,
                ])?
                .has(v("place"))?
                || s.get("re")?
                    .m(
                        "search",
                        vec![
                            v("\\b(?:теперь|лежит|лежат|стоит|хранится|находится)\\b"),
                            s.get("entry")?.at(v("body"))?,
                        ],
                    )?
                    .truth()?)
            {
                let _ = s.get("previous")?.m("append", vec![s.get("row")?])?;
            }
        }
    } else {
        if op("eq", vec![s.get("entry")?.at(v("kind"))?, v("movie")])?.truth()? {
            s.set("previous", {
                let source = s.get("rows")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("r", item?)?;
                    if !(op("eq", vec![s.get("r")?.at(v("kind"))?, v("movie")])?.truth()?
                        && op(
                            "eq",
                            vec![s.get("r")?.at(v("title"))?, s.get("entry")?.at(v("title"))?],
                        )?
                        .truth()?)
                    {
                        continue;
                    }
                    out.m("append", vec![s.get("r")?])?;
                }
                out
            })?;
        }
    }
    if op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("previous")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![
            v("Есть несколько записей. Скажи «покажи память», затем уточни номер записи."),
            v(true),
        ])?));
    }
    if s.get("previous")?.truth()? {
        s.set("old", s.get("previous")?.at(v(0i64))?)?;

        if (s.get("target")?.truth()?
            && op(
                "eq",
                vec![
                    s.get("_location")?.call(vec![s.get("old")?])?.at(v(1i64))?,
                    s.get("target")?.at(v(1i64))?,
                ],
            )?
            .truth()?)
        {
            let _ = s.get("_remember")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("dialog")?,
                s.get("old")?.at(v("id"))?,
            ])?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![op(
                "add",
                vec![
                    op(
                        "add",
                        vec![v("Это уже записано. "), s.get("old")?.at(v("title"))?],
                    )?,
                    v("."),
                ],
            )?])?));
        }
        if (op("eq", vec![s.get("old")?.at(v("kind"))?, v("place")])?.truth()?
            && op("ne", vec![s.get("entry")?.at(v("kind"))?, v("place")])?.truth()?)
        {
            s.set(
                "entry",
                s.get("_replace")?
                    .call(vec![s.get("old")?, s.get("target")?.at(v(1i64))?])?,
            )?;
        }
        s.set(
            "row_id",
            s.get("memory")?.attr("supersede")?.kw(
                vec![s.get("old")?, s.get("device")?],
                vec![
                    (
                        "source",
                        s.get("_source")?
                            .call(vec![s.get("device")?, s.get("dialog")?])?,
                    ),
                    ("", s.get("entry")?),
                ],
            )?,
        )?;

        if !(s.get("row_id")?.truth()?) {
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![v("Запись изменилась. Сначала проверь её.")])?,
            ));
        }
    } else {
        s.set(
            "row_id",
            s.get("memory")?.attr("add")?.kw(
                vec![s.get("device")?],
                vec![
                    (
                        "source",
                        s.get("_source")?
                            .call(vec![s.get("device")?, s.get("dialog")?])?,
                    ),
                    ("", s.get("entry")?),
                ],
            )?,
        )?;
    }
    let _ = s
        .get("assistant")?
        .m("remember_background", vec![s.get("row_id")?])?;
    let _ = s.get("_remember")?.call(vec![
        s.get("assistant")?,
        s.get("device")?,
        s.get("dialog")?,
        s.get("row_id")?,
    ])?;
    s.set(
        "prefix",
        dict(vec![
            (v("decision"), v("Записала решение")),
            (v("idea"), v("Записала идею")),
            (v("place"), v("Записала")),
            (v("preference"), v("Записала предпочтение")),
            (v("movie"), v("Записала")),
        ])?
        .m("get", vec![s.get("entry")?.at(v("kind"))?, v("Запомнила")])?,
    )?;

    return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
        format_field(s.get("prefix")?, "", v(""))?,
        v(": "),
        format_field(s.get("entry")?.at(v("body"))?, "", v(""))?,
        v("."),
    ])?])?));
    Ok(Flow::Next)
}

fn handle_rewrite(s: Scope) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    if (!(s.get("new")?.truth()?)
        || s.get("VAGUE_OBJECTS")?
            .has(s.get("normalize")?.call(vec![s.get("new")?])?)?
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("new")?])?, v(3800i64)],
        )?
        .truth()?
        || s.get("_MULTI")?.m("search", vec![s.get("new")?])?.truth()?)
    {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Скажи одну поправку без других команд. Запись не меняла.",
        )])?));
    }
    s.set(
        "entry",
        s.get("_replace")?.kw(
            vec![s.get("row")?, s.get("new")?],
            vec![("fresh", s.get("fresh")?)],
        )?,
    )?;

    if !(s.get("entry")?.truth()?) {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Скажи целиком, что исправить. Запись не меняла.",
        )])?));
    }
    if s.get("_same")?
        .call(vec![s.get("row")?, s.get("entry")?])?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("Reply")?.call(vec![v("Так уже записано.")])?,
        ));
    }
    s.set(
        "row_id",
        s.get("assistant")?.attr("memory")?.attr("supersede")?.kw(
            vec![s.get("row")?, s.get("device")?],
            vec![
                (
                    "source",
                    s.get("_source")?
                        .call(vec![s.get("device")?, s.get("dialog")?])?,
                ),
                ("", s.get("entry")?),
            ],
        )?,
    )?;

    if !(s.get("row_id")?.truth()?) {
        return Ok(Flow::Return(
            s.get("Reply")?
                .call(vec![v("Запись изменилась. Покажи список заново.")])?,
        ));
    }
    let _ = s
        .get("assistant")?
        .m("remember_background", vec![s.get("row_id")?])?;
    let _ = s.get("_remember")?.call(vec![
        s.get("assistant")?,
        s.get("device")?,
        s.get("dialog")?,
        s.get("row_id")?,
    ])?;
    return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
        v("Исправила: было «"),
        format_field(s.get("row")?.at(v("title"))?, "", v(""))?,
        v("», теперь «"),
        format_field(s.get("entry")?.at(v("body"))?, "", v(""))?,
        v("»."),
    ])?])?));
    Ok(Flow::Next)
}

fn handle_apply(s: Scope) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    if !s.get("new")?.is(none()) {
        return Ok(Flow::Return(s.get("_rewrite")?.call(vec![
            s.get("assistant")?,
            s.get("device")?,
            s.get("dialog")?,
            s.get("row")?,
            s.get("new")?,
        ])?));
    }
    if !(s
        .get("assistant")?
        .attr("memory")?
        .attr("forget")?
        .kw(
            vec![s.get("device")?, s.get("row")?.at(v("id"))?],
            vec![("expected", s.get("row")?)],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(
            s.get("Reply")?
                .call(vec![v("Запись уже изменилась. Ничего не удалила.")])?,
        ));
    }
    return Ok(Flow::Return(s.get("Reply")?.call(vec![op(
        "add",
        vec![
            op(
                "add",
                vec![v("Забыла запись «"), s.get("row")?.at(v("title"))?],
            )?,
            v("»."),
        ],
    )?])?));
    Ok(Flow::Next)
}

fn handle_safe_dialog(s: Scope) -> Body {
    // An account name alone may be shared by several browser sessions.
    return Ok(Flow::Return(s.get("bool")?.call(vec![{
        let value = s.get("dialog")?;
        if !value.truth()? {
            value
        } else {
            v(
                !(s.get("device")?.m("startswith", vec![v("acc:")])?.truth()?
                    && op("eq", vec![s.get("dialog")?, s.get("device")?])?.truth()?),
            )
        }
    }])?));
    Ok(Flow::Next)
}

fn handle_target(s: Scope) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    {
        let [part0, part1] = tuple(vec![
            s.get("assistant")?.attr("store")?,
            s.get("assistant")?.attr("memory")?,
        ])?
        .unpack()?;
        s.set("store", part0)?;
        s.set("memory", part1)?;
    }
    s.set("query", s.get("query")?.m("strip", vec![v(" ,.")])?)?;

    if (s
        .get("VAGUE_OBJECTS")?
        .has(s.get("normalize")?.call(vec![s.get("query")?])?)?
        || s.get("_MULTI")?
            .m("search", vec![s.get("query")?])?
            .truth()?
        || s.get("re")?
            .m("search", vec![v("\\b(?:и|не|все|всю)\\b"), s.get("query")?])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![
            v("Назови одну запись или её номер. Ничего не меняла."),
            v(true),
        ])?));
    }
    s.set("number", s.get("_number")?.call(vec![s.get("query")?])?)?;

    if !s.get("number")?.is(none()) {
        s.set("rows", {
            if (s
                .get("_fresh")?
                .call(vec![s.get("ctx")?, s.get("dialog")?])?
                .truth()?
                && s.get("_safe_dialog")?
                    .call(vec![s.get("device")?, s.get("dialog")?])?
                    .truth()?)
            {
                s.get("_listed")?.call(vec![
                    s.get("store")?,
                    s.get("device")?,
                    s.get("ctx")?
                        .m("get", vec![v("memory_list"), dict(vec![])?])?,
                ])?
            } else {
                list(vec![])?
            }
        })?;

        // Legacy single-turn callers can name the sole record explicitly,
        // but cannot delete by an unbound number.
        if (!(s.get("dialog")?.truth()?)
            && !(s.get("ctx")?.truth()?)
            && op("eq", vec![s.get("number")?, v(1i64)])?.truth()?
            && !s.get("new")?.is(none()))
        {
            s.set(
                "active",
                s.get("memory")?.m("active", vec![s.get("device")?])?,
            )?;

            if (op(
                "eq",
                vec![s.get("len")?.call(vec![s.get("active")?])?, v(1i64)],
            )?
            .truth()?
                && s.get("_location")?
                    .call(vec![s.get("active")?.at(v(0i64))?])?
                    .truth()?
                && s.get("normalize")?
                    .call(vec![s.get("new")?])?
                    .m(
                        "startswith",
                        vec![op(
                            "add",
                            vec![
                                s.get("normalize")?.call(vec![
                                    s.get("_location")?
                                        .call(vec![s.get("active")?.at(v(0i64))?])?
                                        .at(v(0i64))?,
                                ])?,
                                v(" "),
                            ],
                        )?],
                    )?
                    .truth()?)
            {
                s.set("rows", s.get("active")?)?;
            }
        }
        if !({
            let left = v(1i64);
            let right = s.get("number")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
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
            return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                "Сначала скажи «покажи память» и назови номер из свежего списка.",
            )])?));
        }
        return Ok(Flow::Return(s.get("_apply")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("dialog")?,
                s.get("rows")?
                    .at(op("sub", vec![s.get("number")?, v(1i64)])?)?,
                s.get("new")?,
            ])?));
    }
    if s.get("re")?
        .m(
            "match",
            vec![v("^(?:номер|вариант|запись номер)\\b"), s.get("query")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("Reply")?
                .call(vec![v("Назови один номер из свежего списка.")])?,
        ));
    }
    // Mutations never use semantic or fuzzy ranking. A declined action cannot
    // silently become a newly saved fact.
    s.set("rows", {
        let source = s.get("memory")?.attr("exact")?.kw(
            vec![s.get("device")?, s.get("query")?],
            vec![("limit", v(6i64))],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("result", item?)?;
            out.m("append", vec![s.get("result")?.at(v("row"))?])?;
        }
        out
    })?;

    if !(s.get("rows")?.truth()?) {
        return Ok(Flow::Return(
            s.get("Reply")?
                .call(vec![v("Такой записи не нашла. Ничего не меняла.")])?,
        ));
    }
    if op(
        "eq",
        vec![s.get("len")?.call(vec![s.get("rows")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("_apply")?.call(vec![
            s.get("assistant")?,
            s.get("device")?,
            s.get("dialog")?,
            s.get("rows")?.at(v(0i64))?,
            s.get("new")?,
        ])?));
    }
    if (op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("rows")?])?, v(5i64)],
    )?
    .truth()?
        || !(s
            .get("_safe_dialog")?
            .call(vec![s.get("device")?, s.get("dialog")?])?
            .truth()?))
    {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Подходят несколько записей. Уточни название или выбери запись в панели.",
        )])?));
    }
    s.set("pending", {
        if s.get("new")?.is(none()) {
            v("memory_forget")
        } else {
            v("memory_fix")
        }
    })?;

    let _ = s.get("store")?.attr("set_context")?.kw(
        vec![s.get("device")?],
        vec![
            ("pending", s.get("pending")?),
            ("dialog", s.get("dialog")?),
            ("ts", s.get("time")?.m("time", vec![])?),
            (
                "memory_list",
                s.get("_snapshot")?.call(vec![s.get("rows")?])?,
            ),
            ("new", s.get("new")?),
        ],
    )?;
    s.set(
        "options",
        v("; ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("enumerate")?.call(vec![s.get("rows")?, v(1i64)])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        {
                            let [part0, part1] = item?.unpack()?;
                            s.set("i", part0)?;
                            s.set("r", part1)?;
                        }
                        io.emit(combine(vec![
                            format_field(s.get("i")?, "", v(""))?,
                            v(": "),
                            format_field(s.get("r")?.at(v("title"))?, "", v(""))?,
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
        op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        {
                            if s.get("new")?.is(none()) {
                                v("Какую запись забыть? ")
                            } else {
                                v("Какую запись исправить? ")
                            }
                        },
                        s.get("options")?,
                    ],
                )?,
                v(". Назови номер."),
            ],
        )?,
        v(true),
    ])?));
    Ok(Flow::Next)
}

fn handle_handle(s: Scope) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set("store", s.get("assistant")?.attr("store")?)?;

    s.set("pending", s.get("ctx")?.m("get", vec![v("pending")])?)?;

    if (s
        .get("re")?
        .m(
            "search",
            vec![v("[?«»\"“”]|\\.{2}|…"), {
                let value = s.get("raw")?;
                if value.truth()? { value } else { v("") }
            }],
        )?
        .truth()?
        && (s
            .get("_followup")?
            .call(vec![s.get("t")?, s.get("ctx")?])?
            .truth()?
            || op("or_", vec![s.get("_CONFIRM")?, s.get("_CLEAR")?])?.has(s.get("t")?)?
            || s.get("_FORGET")?
                .m("fullmatch", vec![s.get("t")?])?
                .truth()?
            || s.get("_CORRECT")?
                .m("fullmatch", vec![s.get("t")?])?
                .truth()?))
    {
        if s.get("_MEMORY_PENDING")?.has(s.get("pending")?)? {
            let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
        }
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Для изменения памяти нужна однозначная команда. Ничего не меняла.",
        )])?));
    }
    if s.get("_followup")?
        .call(vec![s.get("t")?, s.get("ctx")?])?
        .truth()?
    {
        if op("eq", vec![s.get("pending")?, v("memory_fresh")])?.truth()? {
            s.set(
                "correction",
                {
                    let value = s
                        .get("_FRESH")?
                        .m("fullmatch", vec![s.get("t")?])?
                        .at(v(1i64))?;
                    if value.truth()? { value } else { v("") }
                }
                .m("strip", vec![v(" ,.")])?,
            )?;

            if (!(s.get("correction")?.truth()?)
                || s.get("_CORRECTION_DECLINE_RE")?
                    .m("fullmatch", vec![s.get("correction")?])?
                    .truth()?)
            {
                let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
                return Ok(Flow::Return(none()));
            }
            if (!(s
                .get("_safe_dialog")?
                .call(vec![s.get("device")?, s.get("dialog")?])?
                .truth()?)
                || op(
                    "ne",
                    vec![s.get("ctx")?.m("get", vec![v("dialog")])?, s.get("dialog")?],
                )?
                .truth()?)
            {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                    "Запись из другого разговора. Скажи целиком, что исправить.",
                )])?));
            }
            let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
            if !(s
                .get("_fresh")?
                .call(vec![s.get("ctx")?, s.get("dialog")?])?
                .truth()?)
            {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                    "Запись устарела. Скажи целиком, что исправить.",
                )])?));
            }
            s.set(
                "row",
                s.get("store")?.m(
                    "memory",
                    vec![s.get("ctx")?.m("get", vec![v("id")])?, s.get("device")?],
                )?,
            )?;

            if (!(s.get("row")?.truth()?)
                || op("ne", vec![s.get("row")?.at(v("status"))?, v("active")])?.truth()?
                || op(
                    "ne",
                    vec![
                        s.get("_stamp")?.call(vec![list(vec![s.get("row")?])?])?,
                        s.get("ctx")?.m("get", vec![v("version")])?,
                    ],
                )?
                .truth()?)
            {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                    "Свежая запись уже изменилась. Ничего не меняла.",
                )])?));
            }
            return Ok(Flow::Return(s.get("_rewrite")?.kw(
                vec![
                    s.get("assistant")?,
                    s.get("device")?,
                    s.get("dialog")?,
                    s.get("row")?,
                    s.get("correction")?,
                ],
                vec![("fresh", v(true))],
            )?));
        }
        if (!(s
            .get("_fresh")?
            .call(vec![s.get("ctx")?, s.get("dialog")?])?
            .truth()?)
            || !(s
                .get("_safe_dialog")?
                .call(vec![s.get("device")?, s.get("dialog")?])?
                .truth()?))
        {
            if op(
                "eq",
                vec![s.get("dialog")?, s.get("ctx")?.m("get", vec![v("dialog")])?],
            )?
            .truth()?
            {
                let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
            }
            return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                "Выбор устарел или сделан в другом разговоре. Повтори запрос.",
            )])?));
        }
        let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
        if s.get("_CANCEL")?.has(s.get("t")?)? {
            return Ok(Flow::Return(
                s.get("Reply")?.call(vec![v("Ничего не меняла.")])?,
            ));
        }
        if op("eq", vec![s.get("pending")?, v("memory_clear")])?.truth()? {
            if !s.get("_CONFIRM")?.has(s.get("t")?)? {
                return Ok(Flow::Return(
                    s.get("Reply")?
                        .call(vec![v("Очистку не подтверждали. Память сохранена.")])?,
                ));
            }
            s.set(
                "rows",
                s.get("store")?.attr("memories")?.kw(
                    vec![s.get("device")?],
                    vec![("statuses", tuple(vec![v("active"), v("superseded")])?)],
                )?,
            )?;

            if (op(
                "ne",
                vec![
                    s.get("_stamp")?.call(vec![s.get("rows")?])?,
                    s.get("ctx")?.m("get", vec![v("version")])?,
                ],
            )?
            .truth()?
                || !(s
                    .get("store")?
                    .m("clear_memory", vec![s.get("device")?, s.get("rows")?])?
                    .truth()?))
            {
                return Ok(Flow::Return(
                    s.get("Reply")?
                        .call(vec![v("Список изменился. Ничего не удалила.")])?,
                ));
            }
            return Ok(Flow::Return(
                s.get("Reply")?.call(vec![v("Общая память очищена.")])?,
            ));
        }
        s.set(
            "rows",
            s.get("_listed")?.call(vec![
                s.get("store")?,
                s.get("device")?,
                s.get("ctx")?
                    .m("get", vec![v("memory_list"), dict(vec![])?])?,
            ])?,
        )?;

        s.set("verbs", {
            if op("eq", vec![s.get("pending")?, v("memory_forget")])?.truth()? {
                v("^(?:удали|забудь) ")
            } else {
                v("^исправь ")
            }
        })?;

        s.set(
            "n",
            s.get("_number")?.call(vec![
                s.get("re")?
                    .m("sub", vec![s.get("verbs")?, v(""), s.get("t")?])?,
            ])?,
        )?;

        if (!(s.get("rows")?.truth()?)
            || !(s.get("n")?.truth()?)
            || op(
                "gt",
                vec![s.get("n")?, s.get("len")?.call(vec![s.get("rows")?])?],
            )?
            .truth()?
            || op(
                "ne",
                vec![
                    op("eq", vec![s.get("pending")?, v("memory_fix")])?,
                    v(!s.get("ctx")?.m("get", vec![v("new")])?.is(none())),
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                "Номер не подходит или список изменился. Повтори запрос.",
            )])?));
        }
        return Ok(Flow::Return(s.get("_apply")?.call(vec![
            s.get("assistant")?,
            s.get("device")?,
            s.get("dialog")?,
            s.get("rows")?.at(op("sub", vec![s.get("n")?, v(1i64)])?)?,
            s.get("ctx")?.m("get", vec![v("new")])?,
        ])?));
    }
    if (s.get("_MEMORY_PENDING")?.has(s.get("pending")?)?
        && op("ne", vec![s.get("t")?, v("не записывай")])?.truth()?)
    {
        if op(
            "eq",
            vec![s.get("ctx")?.m("get", vec![v("dialog")])?, s.get("dialog")?],
        )?
        .truth()?
        {
            let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
        }
        s.set("ctx", dict(vec![])?)?;
    }
    if s.get("_CONFIRM")?.has(s.get("t")?)? {
        return Ok(Flow::Return(
            s.get("Reply")?
                .call(vec![v("Нет актуального запроса на очистку памяти.")])?,
        ));
    }
    if s.get("_CLEAR")?.has(s.get("t")?)? {
        s.set(
            "rows",
            s.get("store")?.attr("memories")?.kw(
                vec![s.get("device")?],
                vec![("statuses", tuple(vec![v("active"), v("superseded")])?)],
            )?,
        )?;

        if !(s.get("rows")?.truth()?) {
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![v("В долговременной памяти нет записей.")])?,
            ));
        }
        if !(s
            .get("_safe_dialog")?
            .call(vec![s.get("device")?, s.get("dialog")?])?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                "Общую память можно очистить только с подтверждением в одном разговоре.",
            )])?));
        }
        let _ = s.get("store")?.attr("set_context")?.kw(
            vec![s.get("device")?],
            vec![
                ("pending", v("memory_clear")),
                ("dialog", s.get("dialog")?),
                ("ts", s.get("time")?.m("time", vec![])?),
                ("version", s.get("_stamp")?.call(vec![s.get("rows")?])?),
            ],
        )?;
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v("Это удалит все записи общей памяти и их прошлые версии. Для подтверждения скажи «подтверждаю очистку памяти»."),v(true)])?));
    }
    if s.get("_SHOW")?.has(s.get("t")?)? {
        s.set(
            "rows",
            s.get("assistant")?
                .attr("memory")?
                .m("active", vec![s.get("device")?])?
                .at(slice(op("neg", vec![v(12i64)])?, none(), none())?)?,
        )?;

        if !(s.get("rows")?.truth()?) {
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![v("В долговременной памяти пока ничего нет.")])?,
            ));
        }
        let _ = s.get("bind_rows")?.call(vec![
            s.get("store")?,
            s.get("device")?,
            s.get("dialog")?,
            s.get("rows")?,
        ])?;
        return Ok(Flow::Return(s.get("Reply")?.call(vec![op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        v("Я помню: "),
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source =
                                    s.get("enumerate")?.call(vec![s.get("rows")?, v(1i64)])?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        {
                                            let [part0, part1] = item?.unpack()?;
                                            s.set("i", part0)?;
                                            s.set("r", part1)?;
                                        }
                                        io.emit(combine(vec![
                                            format_field(s.get("i")?, "", v(""))?,
                                            v(": ["),
                                            format_field(
                                                s.get("KIND_LABELS")?.m(
                                                    "get",
                                                    vec![
                                                        s.get("r")?.at(v("kind"))?,
                                                        s.get("r")?.at(v("kind"))?,
                                                    ],
                                                )?,
                                                "",
                                                v(""),
                                            )?,
                                            v("] "),
                                            format_field(s.get("r")?.at(v("title"))?, "", v(""))?,
                                        ])?)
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
        )?])?));
    }
    if s.bind("m", s.get("_CORRECT")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(s.get("_target")?.call(vec![
            s.get("assistant")?,
            s.get("device")?,
            s.get("dialog")?,
            s.get("ctx")?,
            s.get("m")?.at(v(1i64))?,
            s.get("m")?.at(v(2i64))?.m("strip", vec![v(" ,.")])?,
        ])?));
    }
    if (s
        .bind("m", s.get("_FORGET")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
        && !tuple(vec![v("забудь наш разговор"), v("забудь")])?.has(s.get("t")?)?)
    {
        s.set(
            "topic",
            {
                let value = s.get("m")?.at(v(2i64))?;
                if value.truth()? { value } else { v("") }
            }
            .m("strip", vec![v(" ,.")])?,
        )?;

        if s.get("VAGUE_OBJECTS")?.has(s.get("topic")?)? {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                {
                    if op("eq", vec![s.get("m")?.at(v(1i64))?, v("забудь")])?.truth()? {
                        v("Что именно забыть? Назови запись.")
                    } else {
                        v("Что именно удалить? Назови запись.")
                    }
                },
                v(true),
            ])?));
        }
        return Ok(Flow::Return(s.get("_target")?.call(vec![
            s.get("assistant")?,
            s.get("device")?,
            s.get("dialog")?,
            s.get("ctx")?,
            s.get("topic")?,
            none(),
        ])?));
    }
    if (!(s.get("ctx")?.m("get", vec![v("pending")])?.truth()?)
        || op(
            "eq",
            vec![
                s.get("ctx")?.m("get", vec![v("pending")])?,
                v("memory_fresh"),
            ],
        )?
        .truth()?)
    {
        s.set("entry", s.get("_parse")?.call(vec![s.get("t")?])?)?;

        if s.get("entry")?.truth()? {
            if {
                let value = s.get("raw")?;
                if value.truth()? { value } else { v("") }
            }
            .m("rstrip", vec![])?
            .m("endswith", vec![v("?")])?
            .truth()?
            {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                    "Это вопрос или просьба запомнить? Ничего не записала.",
                )])?));
            }
            return Ok(Flow::Return(s.get("_save")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("dialog")?,
                s.get("entry")?,
            ])?));
        }
    }
    Ok(Flow::Return(none()))
}
