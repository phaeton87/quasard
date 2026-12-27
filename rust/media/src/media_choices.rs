use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "media_choices.uncertain" => finish(handle_uncertain(s)),
        "media_choices.stop_reply" => finish(handle_stop_reply(s)),
        "media_choices._year" => finish(handle_year(s)),
        "media_choices.describe" => finish(handle_describe(s)),
        "media_choices.repeat" => finish(handle_repeat(s)),
        "media_choices._selector" => finish(handle_selector(s)),
        "media_choices._version_request" => finish(handle_version_request(s)),
        "media_choices.selection_request" => finish(handle_selection_request(s)),
        "media_choices.resolve" => finish(handle_resolve(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_uncertain(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("bool")?.call(vec![
        s.get("_UNCERTAIN")?.m("search", vec![s.get("text")?])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_stop_reply(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("bool")?.call(vec![s.get("re")?.m(
        "fullmatch",
        vec![
            v("(?:(?:нет|ну|пожалуйста) )?(?:стоп|останови|хватит)(?: пожалуйста| не надо)?"),
            s.get("normal")?.call(vec![s.get("text")?])?,
        ],
    )?])?));
    Ok(Flow::Next)
}

fn handle_year(s: Scope) -> Body {
    s.set(
        "value",
        s.get("str")?.call(vec![
            s.get("item")?.m("get", vec![v("ProductionYear"), v("")])?,
        ])?,
    )?;

    return Ok(Flow::Return({
        if s.get("re")?
            .m("fullmatch", vec![v("[12]\\d{3}"), s.get("value")?])?
            .truth()?
        {
            s.get("int")?.call(vec![s.get("value")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_describe(s: Scope) -> Body {
    s.set(
        "item",
        s.get("choices")?
            .at(op("sub", vec![s.get("number")?, v(1i64)])?)?,
    )?;

    s.set("year", s.get("_year")?.call(vec![s.get("item")?])?)?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            combine(vec![
                format_field(s.get("number")?, "", v(""))?,
                v(": "),
                format_field(s.get("item")?.at(v("Name"))?, "", v(""))?,
                v(", "),
            ])?,
            {
                if s.get("year")?.truth()? {
                    combine(vec![format_field(s.get("year")?, "", v(""))?, v(" года")])?
                } else {
                    v("год не указан")
                }
            },
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_repeat(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("bool")?.call(vec![
        s.get("_REPEAT")?.m(
            "fullmatch",
            vec![
                    s.get("normal")?
                        .call(vec![s.get("text")?])?
                        .m("removeprefix", vec![v("а ")])?
                        .m("removesuffix", vec![v(" пожалуйста")])?,
                ],
        )?,
    ])?));
    Ok(Flow::Next)
}

// Recognize only a version or year, never an arbitrary title containing a number.
fn handle_selector(s: Scope) -> Body {
    s.set(
        "after",
        s.get("_VERSION")?
            .attr("sub")?
            .kw(vec![v(""), s.get("phrase")?], vec![("count", v(1i64))])?,
    )?;

    if s.get("re")?
        .m("fullmatch", vec![s.get("_NEW")?, s.get("after")?])?
        .truth()?
    {
        return Ok(Flow::Return(v("new")));
    }
    if s.get("re")?
        .m("fullmatch", vec![s.get("_OLD")?, s.get("after")?])?
        .truth()?
    {
        return Ok(Flow::Return(v("old")));
    }
    s.set("year", s.get("after")?.m("removesuffix", vec![v(" года")])?)?;

    if op("ne", vec![s.get("year")?, s.get("after")?])?.truth()? {
        s.set(
            "year",
            s.get("year")?
                .m("removesuffix", vec![v(" го")])?
                .m("removeprefix", vec![v("фильм ")])?,
        )?;
    }
    if (s
        .get("_YEAR")?
        .m("fullmatch", vec![s.get("year")?])?
        .truth()?
        && (op("ne", vec![s.get("after")?, s.get("phrase")?])?.truth()?
            || op("ne", vec![s.get("after")?, s.get("year")?])?.truth()?))
    {
        return Ok(Flow::Return(s.get("year")?));
    }
    Ok(Flow::Return(v("")))
}

fn handle_version_request(s: Scope) -> Body {
    // A broken selection must not fall through to a fresh song search.
    return Ok(Flow::Return(s.get("bool")?.call(vec![{
let value=s.get("re")?.m("match",vec![v("(?:(?:версию|вариант|тот что|тот который|ту что|ту которая) )?(?:\\d{4} (?:года|го года|или)|(?:тысяча|две тысячи|двухтысячного)\\b.* года\\b|поновее\\b|постарше\\b)"),s.get("phrase")?])?;if value.truth()? {value} else { {
let value=s.get("re")?.m("match",vec![v("(?:версию|вариант) \\d{4}\\b"),s.get("phrase")?])?;if value.truth()? {value} else { s.get("re")?.m("match",vec![v("(?:(?:более|самую|самый) )?(?:новую версию|старую версию|новый вариант|старый вариант)\\b"),s.get("phrase")?])? }
} }
}])?));
    Ok(Flow::Next)
}

// An orphaned selection is not a request to search music for «второй».
fn handle_selection_request(s: Scope) -> Body {
    s.set(
        "phrase",
        s.get("normal")?
            .call(vec![s.get("text")?])?
            .m("removeprefix", vec![v("а ")])?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    if !(s
        .get("_PLAY")?
        .m("match", vec![s.get("phrase")?])?
        .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    s.set(
        "value",
        s.get("_PLAY")?.m("sub", vec![v(""), s.get("phrase")?])?,
    )?;

    s.set(
        "words",
        v(" ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("value")?.m("split", vec![])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("token", item?)?;
                        io.emit(s.get("spoken_numbers")?.call(vec![s.get("token")?])?)
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?,
    )?;

    return Ok(Flow::Return(s.get("bool")?.call(vec![{
let value=s.get("_selector")?.call(vec![s.get("value")?])?;if value.truth()? {value} else { {
let value=s.get("_version_request")?.call(vec![s.get("value")?])?;if value.truth()? {value} else { s.get("re")?.m("fullmatch",vec![v("(?:(?:вариант|номер) )?(?:[1-9]|10)(?: вариант)?(?: (?:стоп|отбой|хотя нет|передумала?|но не сейчас|или \\d+))?"),s.get("words")?])? }
} }
}])?));
    Ok(Flow::Next)
}

// Return a local description or one existing choice number, never invent a new search.
fn handle_resolve(s: Scope) -> Body {
    s.set("choices", s.get("ctx")?.at(v("choices"))?)?;

    s.set(
        "phrase",
        s.get("normal")?
            .call(vec![s.get("text")?])?
            .m("removeprefix", vec![v("а ")])?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    if s.get("repeat")?.call(vec![s.get("text")?])?.truth()? {
        return Ok(Flow::Return(s.get("Choice")?.call(vec![op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("range")?.call(vec![
                                    v(1i64),
                                    op(
                                        "add",
                                        vec![s.get("len")?.call(vec![s.get("choices")?])?, v(1i64)],
                                    )?,
                                ])?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        s.set("i", item?)?;
                                        io.emit(
                                            s.get("describe")?
                                                .call(vec![s.get("choices")?, s.get("i")?])?,
                                        )
                                        .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                        v(". "),
                    ],
                )?,
                s.get("_ASK")?,
            ],
        )?])?));
    }
    s.set(
        "numbered",
        v(" ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("phrase")?.m("split", vec![])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("token", item?)?;
                        io.emit(s.get("spoken_numbers")?.call(vec![s.get("token")?])?)
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?,
    )?;

    if s.bind(
        "detail",
        s.get("_DETAIL")?.m("fullmatch", vec![s.get("numbered")?])?,
    )?
    .truth()?
    {
        s.set(
            "number",
            s.get("int")?.call(vec![{
                let value = s.get("detail")?.at(v(1i64))?;
                if value.truth()? {
                    value
                } else {
                    s.get("detail")?.at(v(2i64))?
                }
            }])?,
        )?;

        if !({
            let left = v(1i64);
            let right = s.get("number")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("len")?.call(vec![s.get("choices")?])?;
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
            return Ok(Flow::Return(s.get("Choice")?.call(vec![op(
                "add",
                vec![v("Такого номера в списке нет. "), s.get("_ASK")?],
            )?])?));
        }
        return Ok(Flow::Return(s.get("Choice")?.call(vec![op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                            s.get("describe")?
                                .call(vec![s.get("choices")?, s.get("number")?])?,
                            v(". "),
                        ],
                )?,
                s.get("_ASK")?,
            ],
        )?])?));
    }
    s.set(
        "explicit",
        s.get("bool")?
            .call(vec![s.get("_PLAY")?.m("match", vec![s.get("phrase")?])?])?,
    )?;

    s.set(
        "body",
        s.get("_PLAY")?.m("sub", vec![v(""), s.get("phrase")?])?,
    )?;

    if !(s.get("explicit")?.truth()?) {
        s.set("body", s.get("body")?.m("removesuffix", vec![v(" есть")])?)?;

        s.set(
            "body",
            s.get("re")?.m(
                "sub",
                vec![
                    v("^(?:какой|какая|который)(?: из них)? "),
                    v(""),
                    s.get("body")?,
                ],
            )?,
        )?;
    }
    s.set("target", s.get("_selector")?.call(vec![s.get("body")?])?)?;

    if !(s.get("target")?.truth()?) {
        if (s.get("explicit")?.truth()?
            && s.get("_version_request")?
                .call(vec![s.get("body")?])?
                .truth()?)
        {
            return Ok(Flow::Return(s.get("Choice")?.call(vec![op(
                "add",
                vec![v("Не поняла, какую версию выбрать. "), s.get("_ASK")?],
            )?])?));
        }
        return Ok(Flow::Return(none()));
    }
    s.set("years", {
        let source = s.get("choices")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("x", item?)?;
            out.m("append", vec![s.get("_year")?.call(vec![s.get("x")?])?])?;
        }
        out
    })?;

    if tuple(vec![v("new"), v("old")])?.has(s.get("target")?)? {
        if (op(
            "lt",
            vec![s.get("len")?.call(vec![s.get("choices")?])?, v(2i64)],
        )?
        .truth()?
            || s.get("years")?.has(none())?
            || op(
                "ne",
                vec![
                    s.get("len")?.call(vec![{
                        let source = s.get("choices")?;
                        let s = s.child()?;
                        let out = set(vec![])?;
                        for item in source.items()? {
                            s.set("x", item?)?;
                            out.m(
                                "add",
                                vec![s.get("normal")?.call(vec![s.get("x")?.at(v("Name"))?])?],
                            )?;
                        }
                        out
                    }])?,
                    v(1i64),
                ],
            )?
            .truth()?
            || op(
                "ne",
                vec![
                    s.get("len")?.call(vec![{
                        let source = s.get("choices")?;
                        let s = s.child()?;
                        let out = set(vec![])?;
                        for item in source.items()? {
                            s.set("x", item?)?;
                            out.m("add", vec![s.get("x")?.m("get", vec![v("Type")])?])?;
                        }
                        out
                    }])?,
                    v(1i64),
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("Choice")?.call(vec![op(
                "add",
                vec![v("Не могу надёжно сравнить эти варианты. "), s.get("_ASK")?],
            )?])?));
        }
        s.set(
            "year",
            {
                if op("eq", vec![s.get("target")?, v("new")])?.truth()? {
                    s.get("max")?
                } else {
                    s.get("min")?
                }
            }
            .call(vec![s.get("years")?])?,
        )?;

        s.set("matches", {
            let source = s.get("enumerate")?.call(vec![s.get("years")?])?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("i", part0)?;
                    s.set("y", part1)?;
                }
                if !(op("eq", vec![s.get("y")?, s.get("year")?])?.truth()?) {
                    continue;
                }
                out.m("append", vec![s.get("i")?])?;
            }
            out
        })?;
    } else {
        s.set("matches", {
            let source = s.get("enumerate")?.call(vec![s.get("years")?])?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("i", part0)?;
                    s.set("y", part1)?;
                }
                if !(s.get("y")?.truth()?
                    && tuple(vec![
                        s.get("str")?.call(vec![s.get("y")?])?,
                        s.get("normal")?
                            .call(vec![s.get("_year_words")?.call(vec![s.get("y")?])?])?,
                    ])?
                    .has(s.get("target")?)?)
                {
                    continue;
                }
                out.m("append", vec![s.get("i")?])?;
            }
            out
        })?;
    }
    if !(s.get("matches")?.truth()?) {
        return Ok(Flow::Return(s.get("Choice")?.call(vec![op(
            "add",
            vec![v("Такой год не найден среди вариантов. "), s.get("_ASK")?],
        )?])?));
    }
    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("matches")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("Choice")?.call(vec![op(
            "add",
            vec![v("Такой год у нескольких вариантов. "), s.get("_ASK")?],
        )?])?));
    }
    s.set("index", s.get("matches")?.at(v(0i64))?)?;

    s.set("cmd", {
        let value = s.get("ctx")?.m("get", vec![v("media_command")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set("item", s.get("choices")?.at(s.get("index")?)?)?;

    if (s.get("explicit")?.truth()?
        && !(s.get("uncertain")?.call(vec![s.get("text")?])?.truth()?)
        && s.get("item")?.m("get", vec![v("Id")])?.truth()?
        && tuple(vec![v("Movie"), v("Series")])?.has(s.get("item")?.m("get", vec![v("Type")])?)?
        && tuple(vec![v("find"), v("play")])?
            .has(s.get("cmd")?.m("get", vec![v("action"), v("play")])?)?
        && !(s.get("cmd")?.m("get", vec![v("item_id")])?.truth()?)
        && op(
            "eq",
            vec![
                s.get("sum")?.call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("choices")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("x", item?)?;
                            io.emit(op(
                                "eq",
                                vec![
                                    s.get("x")?.m("get", vec![v("Id")])?,
                                    s.get("item")?.at(v("Id"))?,
                                ],
                            )?)
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?,
                v(1i64),
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(s.get("Choice")?.kw(
            vec![],
            vec![("number", op("add", vec![s.get("index")?, v(1i64)])?)],
        )?));
    }
    return Ok(Flow::Return(s.get("Choice")?.call(vec![op(
        "add",
        vec![
            op(
                "add",
                vec![
                    s.get("describe")?.call(vec![
                        s.get("choices")?,
                        op("add", vec![s.get("index")?, v(1i64)])?,
                    ])?,
                    v(". "),
                ],
            )?,
            s.get("_ASK")?,
        ],
    )?])?));
    Ok(Flow::Next)
}
