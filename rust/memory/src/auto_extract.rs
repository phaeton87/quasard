use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "auto_extract._topics" => finish(handle_topics(s)),
        "auto_extract._fold" => finish(handle_fold(s)),
        "auto_extract._favorite" => finish(handle_favorite(s)),
        "auto_extract.movie_preference" => finish(handle_movie_preference(s)),
        "auto_extract._identify" => finish(handle_identify(s)),
        "auto_extract.extract" => finish(handle_extract(s)),
        "auto_extract.safe_turn" => finish(handle_safe_turn(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_topics(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source = {
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("groups")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("g", item?)?;
                    io.emit(s.get("g")?.m("split", vec![v("|")])?).await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        };
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            s.set("forms", item?)?;
            for item in s.get("forms")?.items()? {
                s.set("word", item?)?;
                out.put(s.get("word")?, s.get("forms")?.at(v(0i64))?)?;
            }
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_fold(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("re")?.m(
        "sub",
        vec![
                v(" *[—–:] *| +- +"),
                v(" "),
                s.get("phrase")?
                    .m("lower", vec![])?
                    .m("replace", vec![v("ё"), v("е")])?,
            ],
    )?));
    Ok(Flow::Next)
}

fn handle_favorite(s: Scope) -> Body {
    for item in s.get("_FAVORITES")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("prefix", part0)?;
            {
                let [part0, part1] = part1.unpack()?;
                s.set("name", part0)?;
                s.set("values", part1)?;
            }
        }
        if s.get("t")?
            .m(
                "startswith",
                vec![op("add", vec![s.get("prefix")?, v(" ")])?],
            )?
            .truth()?
        {
            s.set(
                "value",
                s.get("t")?
                    .at(slice(
                        op(
                            "add",
                            vec![s.get("len")?.call(vec![s.get("prefix")?])?, v(1i64)],
                        )?,
                        none(),
                        none(),
                    )?)?
                    .m("removeprefix", vec![v("теперь ")])?
                    .m("removeprefix", vec![v("это ")])?,
            )?;

            if s.get("values")?.has(s.get("value")?)? {
                return Ok(Flow::Return(tuple(vec![s.get("name")?, s.get("value")?])?));
            }
        }
    }
    Ok(Flow::Return(none()))
}

// Read a single saved taste, without inferring cinema preferences from books.
fn handle_movie_preference(s: Scope) -> Body {
    if (!(s
        .get("isinstance")?
        .call(vec![s.get("text")?, s.get("str")?])?
        .truth()?)
        || !({
            let left = v(1i64);
            let right = s.get("len")?.call(vec![s.get("text")?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(160i64);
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
        .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    s.set("t", s.get("_fold")?.call(vec![s.get("text")?])?)?;

    if s.bind("m", s.get("_TASTE")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        s.set(
            "genre",
            s.get("_GENRES")?.m(
                "get",
                vec![
                    s.get("m")?
                        .at(v(1i64))?
                        .m("removeprefix", vec![v("смотреть ")])?,
                ],
            )?,
        )?;

        s.set(
            "positive",
            v(!(s
                .get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:не|ненавижу)\\b"),
                        s.get("t")?.at(slice(
                            none(),
                            s.get("m")?.m("start", vec![v(1i64)])?,
                            none(),
                        )?)?,
                    ],
                )?
                .truth()?)),
        )?;
    } else {
        if (s
            .bind("favorite", s.get("_favorite")?.call(vec![s.get("t")?])?)?
            .truth()?
            && tuple(vec![v("жанр"), v("жанр кино")])?.has(s.get("favorite")?.at(v(0i64))?)?)
        {
            s.set(
                "genre",
                s.get("_GENRES")?
                    .m("get", vec![s.get("favorite")?.at(v(1i64))?])?,
            )?;

            s.set("positive", v(true))?;
        } else {
            return Ok(Flow::Return(none()));
        }
    }
    if (!(s.get("genre")?.truth()?)
        || tuple(vec![
            v("книги"),
            v("аудиокниги"),
            v("кино"),
            v("сериалы"),
            v("научпоп"),
        ])?
        .has(s.get("genre")?)?)
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(tuple(vec![
        s.get("genre")?,
        s.get("positive")?,
    ])?));
    Ok(Flow::Next)
}

// Classify an entire folded clause. No search for facts embedded in prose.
fn handle_identify(s: Scope) -> Body {
    if s.bind("favorite", s.get("_favorite")?.call(vec![s.get("t")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![
            v("preference"),
            op("add", vec![v("favorite:"), s.get("favorite")?.at(v(0i64))?])?,
        ])?));
    }
    if s.bind("m", s.get("_TASTE")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        s.set("subject", s.get("m")?.at(v(1i64))?)?;

        if s.bind(
            "drink",
            s.get("_DRINK")?.m(
                "fullmatch",
                vec![s.get("subject")?.m("removeprefix", vec![v("пить ")])?],
            )?,
        )?
        .truth()?
        {
            return Ok(Flow::Return(tuple(vec![
                v("preference"),
                op("add", vec![v("taste:"), s.get("drink")?.at(v(1i64))?])?,
            ])?));
        }
        {
            let [part0, part1, part2] = s.get("subject")?.m("partition", vec![v(" ")])?.unpack()?;
            s.set("verb", part0)?;
            s.set("_", part1)?;
            s.set("obj", part2)?;
        }
        s.set("key", {
            let value = s.get("_SUBJECTS")?.m("get", vec![s.get("subject")?])?;
            if value.truth()? {
                value
            } else {
                s.get("_ACTIVITIES")?
                    .m("get", vec![s.get("verb")?, dict(vec![])?])?
                    .m("get", vec![s.get("obj")?])?
            }
        })?;

        if s.get("key")?.truth()? {
            // A taste in books need not carry over to films of the same genre.
            return Ok(Flow::Return(tuple(vec![
                v("preference"),
                op(
                    "add",
                    vec![
                        {
                            if op("eq", vec![s.get("verb")?, v("читать")])?.truth()? {
                                v("taste:читать:")
                            } else {
                                v("taste:")
                            }
                        },
                        s.get("key")?,
                    ],
                )?,
            ])?));
        }
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(я (?:всегда |обычно |теперь |по утрам )?|по утрам я )пью (.+)"),
                s.get("t")?,
            ],
        )?,
    )?
    .truth()?
    {
        if (s
            .bind(
                "drink",
                s.get("_DRINK")?
                    .m("fullmatch", vec![s.get("m")?.at(v(2i64))?])?,
            )?
            .truth()?
            && (op("ne", vec![s.get("m")?.at(v(1i64))?, v("я ")])?.truth()?
                || s.get("m")?.at(v(2i64))?.has(v(" "))?))
        {
            return Ok(Flow::Return(tuple(vec![
                v("preference"),
                op("add", vec![v("taste:"), s.get("drink")?.at(v(1i64))?])?,
            ])?));
        }
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:моего|мою) (кота|кошку|пса|собаку|попугая|хомяка|кролика) зовут ([а-я]+)"),
                s.get("t")?,
            ],
        )?,
    )?
    .truth()?
    {
        if s.get("_PET_NAMES")?.has(s.get("m")?.at(v(2i64))?)? {
            s.set(
                "noun",
                dict(vec![
                    (v("кошку"), v("кошка")),
                    (v("пса"), v("пес")),
                    (v("собаку"), v("собака")),
                    (v("попугая"), v("попугай")),
                ])?
                .m(
                    "get",
                    vec![
                        s.get("m")?.at(v(1i64))?,
                        s.get("m")?.at(v(1i64))?.at(slice(
                            none(),
                            op("neg", vec![v(1i64)])?,
                            none(),
                        )?)?,
                    ],
                )?,
            )?;

            return Ok(Flow::Return(tuple(vec![
                v("fact"),
                combine(vec![
                    v("pet:"),
                    format_field(s.get("noun")?, "", v(""))?,
                    v(":"),
                    format_field(s.get("m")?.at(v(2i64))?, "", v(""))?,
                ])?,
            ])?));
        }
    }
    if s.bind("m", s.get("_PET")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        if (!(s.get("m")?.at(v(2i64))?.truth()?)
            || s.get("_PET_NAMES")?.has(s.get("m")?.at(v(2i64))?)?)
        {
            return Ok(Flow::Return(tuple(vec![
                v("fact"),
                op(
                    "add",
                    vec![op("add", vec![v("pet:"), s.get("m")?.at(v(1i64))?])?, {
                        if s.get("m")?.at(v(2i64))?.truth()? {
                            op("add", vec![v(":"), s.get("m")?.at(v(2i64))?])?
                        } else {
                            v("")
                        }
                    }],
                )?,
            ])?));
        }
    }
    if (s
        .bind("m", s.get("_HOBBY")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
        && s.get("_HOBBIES")?.has(s.get("m")?.at(v(1i64))?)?)
    {
        return Ok(Flow::Return(tuple(vec![
            v("fact"),
            op(
                "add",
                vec![
                    v("hobby:"),
                    s.get("_HOBBIES")?.at(s.get("m")?.at(v(1i64))?)?,
                ],
            )?,
        ])?));
    }
    if s.get("t")?.m("startswith", vec![v("я играю ")])?.truth()? {
        s.set(
            "activity",
            op(
                "add",
                vec![
                    v("играть "),
                    s.get("t")?.m("removeprefix", vec![v("я играю ")])?,
                ],
            )?,
        )?;

        if s.get("_HOBBIES")?.has(s.get("activity")?)? {
            return Ok(Flow::Return(tuple(vec![
                v("fact"),
                op(
                    "add",
                    vec![v("hobby:"), s.get("_HOBBIES")?.at(s.get("activity")?)?],
                )?,
            ])?));
        }
    }
    s.set("goal", s.get("t")?.m("removeprefix", vec![v("я хочу ")])?)?;

    if (op("ne", vec![s.get("goal")?, s.get("t")?])?.truth()?
        && s.get("_GOAL")?
            .m("fullmatch", vec![s.get("goal")?])?
            .truth()?)
    {
        return Ok(Flow::Return(tuple(vec![
            v("idea"),
            op("add", vec![v("idea:"), s.get("goal")?])?,
        ])?));
    }
    s.set("idea", s.get("_IDEA")?.m("fullmatch", vec![s.get("t")?])?)?;

    if s.bind("m", {
        let value = s.get("idea")?;
        if value.truth()? {
            value
        } else {
            s.get("_DECIDED")?.m("fullmatch", vec![s.get("t")?])?
        }
    })?
    .truth()?
    {
        s.set(
            "action",
            s.get("re")?.attr("sub")?.kw(
                vec![
                    combine(vec![
                        v("^"),
                        format_field(s.get("_PERIOD")?, "", v(""))?,
                        v(" | "),
                        format_field(s.get("_PERIOD")?, "", v(""))?,
                        v("$"),
                    ])?,
                    v(""),
                    s.get("m")?.at(v(1i64))?,
                ],
                vec![("count", v(1i64))],
            )?,
        )?;

        s.set("kind", {
            if s.get("idea")?.truth()? {
                v("idea")
            } else {
                v("decision")
            }
        })?;

        if (s
            .get("_PROJECT")?
            .m("fullmatch", vec![s.get("action")?])?
            .truth()?
            || s.get("_GOAL")?
                .m("fullmatch", vec![s.get("action")?])?
                .truth()?
            || s.get("_TRAVEL")?
                .m("fullmatch", vec![s.get("action")?])?
                .truth()?)
        {
            return Ok(Flow::Return(tuple(vec![
                s.get("kind")?,
                op(
                    "add",
                    vec![op("add", vec![s.get("kind")?, v(":")])?, {
                        if s.get("action")?.has(v("отпуск"))? {
                            v("отпуск")
                        } else {
                            s.get("action")?
                        }
                    }],
                )?,
            ])?));
        }
    }
    Ok(Flow::Return(none()))
}

// Return at most two independent, short statements from one raw user turn.
fn handle_extract(s: Scope) -> Body {
    if (!(s
        .get("isinstance")?
        .call(vec![s.get("text")?, s.get("str")?])?
        .truth()?)
        || !({
            let left = v(1i64);
            let right = s.get("len")?.call(vec![s.get("text")?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(400i64);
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
        || !(s
            .get("_ALPHABET")?
            .m("fullmatch", vec![s.get("text")?])?
            .truth()?))
    {
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set(
        "raw",
        v(" ").m("join", vec![s.get("text")?.m("split", vec![])?])?,
    )?;

    s.set(
        "folded",
        s.get("raw")?
            .m("lower", vec![])?
            .m("replace", vec![v("ё"), v("е")])?,
    )?;

    // Only Russian letters are admitted above. Folding preserves string offsets.
    if s.bind(
        "advice",
        s.get("_ADVICE")?.m("search", vec![s.get("folded")?])?,
    )?
    .truth()?
    {
        s.set(
            "tail",
            s.get("folded")?
                .at(slice(s.get("advice")?.m("end", vec![])?, none(), none())?)?
                .m("removesuffix", vec![v("?")])?
                .m("rstrip", vec![v(".!")])?,
        )?;

        if !(op(
            "le",
            vec![
                s.get("set")?.call(vec![
                    s.get("tail")?
                        .m("replace", vec![v(","), v(" ")])?
                        .m("split", vec![])?,
                ])?,
                s.get("_ADVICE_WORDS")?,
            ],
        )?
        .truth()?)
        {
            return Ok(Flow::Return(list(vec![])?));
        }
        {
            let [part0, part1] = tuple(vec![
                s.get("raw")?
                    .at(slice(none(), s.get("advice")?.m("start", vec![])?, none())?)?,
                s.get("folded")?.at(slice(
                    none(),
                    s.get("advice")?.m("start", vec![])?,
                    none(),
                )?)?,
            ])?
            .unpack()?;
            s.set("raw", part0)?;
            s.set("folded", part1)?;
        }
    }
    for item in s.get("range")?.call(vec![v(3i64)])?.items()? {
        s.set("_", item?)?;
        s.set(
            "intro",
            s.get("_INTRO")?.m("match", vec![s.get("folded")?])?,
        )?;

        if !(s.get("intro")?.truth()?) {
            break;
        }
        {
            let [part0, part1] = tuple(vec![
                s.get("raw")?
                    .at(slice(s.get("intro")?.m("end", vec![])?, none(), none())?)?,
                s.get("folded")?
                    .at(slice(s.get("intro")?.m("end", vec![])?, none(), none())?)?,
            ])?
            .unpack()?;
            s.set("raw", part0)?;
            s.set("folded", part1)?;
        }
    }
    s.set(
        "raw",
        s.get("raw")?
            .m("removesuffix", vec![v(".")])?
            .m("removesuffix", vec![v("!")])?
            .m("strip", vec![])?,
    )?;

    s.set("rows", dict(vec![])?)?;

    s.set("start", v(0i64))?;

    s.set("boundaries", {
        let source = s.get("_NEXT")?.m(
            "finditer",
            vec![
                s.get("raw")?
                    .m("lower", vec![])?
                    .m("replace", vec![v("ё"), v("е")])?,
            ],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("m", item?)?;
            out.m(
                "append",
                vec![tuple(vec![
                    s.get("m")?.m("start", vec![])?,
                    s.get("m")?.m("end", vec![])?,
                ])?],
            )?;
        }
        out
    })?;

    for item in list({
        let mut args = Vec::new();
        for item in s.get("boundaries")?.items()? {
            args.push(item?);
        }
        args.push(tuple(vec![
            s.get("len")?.call(vec![s.get("raw")?])?,
            s.get("len")?.call(vec![s.get("raw")?])?,
        ])?);
        args
    })?
    .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("end", part0)?;
            s.set("following", part1)?;
        }
        s.set(
            "phrase",
            s.get("raw")?
                .at(slice(s.get("start")?, s.get("end")?, none())?)?
                .m("strip", vec![])?,
        )?;

        s.set("start", s.get("following")?)?;

        if !({
            let left = v(1i64);
            let right = s.get("len")?.call(vec![s.get("phrase")?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(160i64);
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
            return Ok(Flow::Return(list(vec![])?));
        }
        s.set(
            "match",
            s.get("_identify")?
                .call(vec![s.get("_fold")?.call(vec![s.get("phrase")?])?])?,
        )?;

        if !(s.get("match")?.truth()?) {
            return Ok(Flow::Return(list(vec![])?));
        }
        {
            let [part0, part1] = s.get("match")?.unpack()?;
            s.set("kind", part0)?;
            s.set("slot", part1)?;
        }
        if (op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("slot")?])?, v(80i64)],
        )?
        .truth()?
            || s.get("rows")?.has(s.get("slot")?)?)
        {
            return Ok(Flow::Return(list(vec![])?));
        }
        {
            let value = dict(vec![
                (v("kind"), s.get("kind")?),
                (v("text"), s.get("phrase")?),
                (v("slot"), s.get("slot")?),
            ])?;
            s.get("rows")?.put(s.get("slot")?, value)?;
        }
    }
    return Ok(Flow::Return(
        s.get("list")?
            .call(vec![s.get("rows")?.m("values", vec![])?])?
            .at(slice(none(), v(2i64), none())?)?,
    ));
    Ok(Flow::Next)
}

// Only known, unambiguous user statements are eligible for automatic memory.
fn handle_safe_turn(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("bool")?
            .call(vec![s.get("extract")?.call(vec![s.get("text")?])?])?,
    ));
    Ok(Flow::Next)
}
