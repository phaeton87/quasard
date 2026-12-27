use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "auto_relevance._aliases" => finish(handle_aliases(s)),
        "auto_relevance._root" => finish(handle_root(s)),
        "auto_relevance._roots" => finish(handle_roots(s)),
        "auto_relevance._related" => finish(handle_related(s)),
        "auto_relevance._negated" => finish(handle_negated(s)),
        "auto_relevance._lookup_callback" => finish(handle_lookup_callback(s)),
        "auto_relevance._lookup" => finish(handle_lookup(s)),
        "auto_relevance.select" => finish(handle_select(s)),
        "auto_relevance.matches" => finish(handle_matches(s)),
        "auto_relevance._genres" => finish(handle_genres(s)),
        "auto_relevance.ranked_movies" => finish(handle_ranked_movies(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_aliases(s: Scope) -> Body {
    s.set("result", dict(vec![])?)?;

    for item in s.get("groups")?.items()? {
        s.set("group", item?)?;
        {
            let mut parts = s.get("group")?.m("split", vec![])?.items()?;
            s.set(
                "first",
                parts
                    .next()
                    .ok_or_else(|| error(builtin("ValueError").unwrap()))??,
            )?;
            s.set("others", list(parts.collect::<PyResult<_>>()?)?)?;
        }
        for item in s.get("others")?.items()? {
            s.set("word", item?)?;
            if s.get("stem")?.truth()? {
                {
                    let value = s.get("_stem")?.call(vec![s.get("first")?])?;
                    s.get("result")?
                        .put(s.get("_stem")?.call(vec![s.get("word")?])?, value)?;
                }
            } else {
                {
                    let value = s.get("first")?;
                    s.get("result")?.put(s.get("word")?, value)?;
                }
            }
        }
    }
    Ok(Flow::Return(s.get("result")?))
}

fn handle_root(s: Scope) -> Body {
    s.set(
        "stem",
        s.get("_stem")?.call(vec![
            s.get("_FORMS")?
                .m("get", vec![s.get("word")?, s.get("word")?])?,
        ])?,
    )?;

    return Ok(Flow::Return(
        s.get("_SYNONYMS")?
            .m("get", vec![s.get("stem")?, s.get("stem")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_roots(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("frozenset")?.call(vec![
        s.get("map")?.call(vec![
            s.get("_root")?,
            s.get("tokens")?.call(vec![s.get("phrase")?])?,
        ])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_related(s: Scope) -> Body {
    if op("eq", vec![s.get("theme")?, v("project")])?.truth()? {
        return Ok(Flow::Return({
            let value = v(s
                .get("roots")?
                .has(s.get("_root")?.call(vec![v("проект")])?)?);
            if value.truth()? {
                value
            } else {
                {
                    let value =
                        v(tuple(vec![v("idea"), v("decision")])?
                            .has(s.get("row")?.at(v("kind"))?)?);
                    if !value.truth()? {
                        value
                    } else {
                        s.get("bool")?.call(vec![op(
                            "and_",
                            vec![s.get("roots")?, s.get("_THEMES")?.at(s.get("theme")?)?],
                        )?])?
                    }
                }
            }
        }));
    }
    if (tuple(vec![v("watch"), v("read"), v("food")])?.has(s.get("theme")?)?
        && op("ne", vec![s.get("row")?.at(v("kind"))?, v("preference")])?.truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    if (op("eq", vec![s.get("theme")?, v("watch")])?.truth()?
        && op("and_", vec![s.get("roots")?, s.get("_BOOKS")?])?.truth()?
        && !(op("and_", vec![s.get("roots")?, s.get("_SCREEN")?])?.truth()?))
    {
        return Ok(Flow::Return(v(false)));
    }
    if (op("eq", vec![s.get("theme")?, v("read")])?.truth()?
        && op("and_", vec![s.get("roots")?, s.get("_SCREEN")?])?.truth()?
        && !(op("and_", vec![s.get("roots")?, s.get("_BOOKS")?])?.truth()?))
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return(s.get("bool")?.call(vec![op(
        "and_",
        vec![s.get("roots")?, s.get("_THEMES")?.at(s.get("theme")?)?],
    )?])?));
    Ok(Flow::Next)
}

fn handle_negated(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source = s.get("re")?.m(
            "findall",
            vec![
                v("\\b(без|не) ([а-яa-z0-9]+)"),
                s.get("normalize")?.call(vec![s.get("text")?])?,
            ],
        )?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("marker", part0)?;
                s.set("noun", part1)?;
            }
            out.m(
                "add",
                vec![tuple(vec![
                    s.get("marker")?,
                    s.get("_root")?.call(vec![s.get("noun")?])?,
                ])?],
            )?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_lookup_callback(s: Scope) -> Body {
    return Ok(Flow::Return(tuple(vec![
        s.get("item")?.at(v(0i64))?,
        s.get("item")?.at(v(1i64))?.at(v("created"))?,
        s.get("item")?.at(v(1i64))?.at(v("id"))?,
    ])?));
    Ok(Flow::Next)
}

fn handle_lookup(s: Scope) -> Body {
    if (!(s.get("rows")?.truth()?)
        || !(s.get("text")?.truth()?)
        || op("le", vec![s.get("limit")?, v(0i64)])?.truth()?)
    {
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set(
        "words",
        op(
            "sub",
            vec![
                s.get("set")?
                    .call(vec![s.get("tokens")?.call(vec![s.get("text")?])?])?,
                s.get("_FILLERS")?,
            ],
        )?,
    )?;

    s.set("general", {
        if s.get("explicit")?.truth()? {
            none()
        } else {
            s.get("_GENERAL")?.m(
                "fullmatch",
                vec![s.get("normalize")?.call(vec![s.get("text")?])?],
            )?
        }
    })?;

    if !(s.get("explicit")?.truth()?) {
        s.set(
            "words",
            op("isub", vec![s.get("words")?, s.get("_ADVICE")?])?,
        )?;
    }
    s.set("subject", {
        let source = s.get("words")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("word", item?)?;
            out.m("add", vec![s.get("_root")?.call(vec![s.get("word")?])?])?;
        }
        out
    })?;

    if (!(s.get("general")?.truth()?)
        && !(s
            .get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("subject")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("root", item?)?;
                        io.emit({
                            let value = v(!s.get("_WEAK")?.has(s.get("root")?)?);
                            if !value.truth()? {
                                value
                            } else {
                                v(!(s.get("root")?.m("isdecimal", vec![])?.truth()?))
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
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set("negated", {
        if op("and_", vec![set(vec![v("не"), v("без")])?, s.get("words")?])?.truth()? {
            s.get("_negated")?.call(vec![s.get("text")?])?
        } else {
            s.get("set")?.call(vec![])?
        }
    })?;

    s.set("candidates", list(vec![])?)?;

    for item in s.get("rows")?.items()? {
        s.set("row", item?)?;
        if op(
            "ne",
            vec![
                s.get("row")?.at(v("device"))?,
                s.get("rows")?.at(v(0i64))?.at(v("device"))?,
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(list(vec![])?));
        }
        s.set("raw", s.get("row")?.at(v("text"))?)?;

        if !(s.get("raw")?.truth()?) {
            continue;
        }
        if s.get("general")?.truth()? {
            if !(s
                .get("_related")?
                .call(vec![
                    s.get("general")?.attr("lastgroup")?,
                    s.get("row")?,
                    s.get("_roots")?.call(vec![s.get("raw")?])?,
                ])?
                .truth()?)
            {
                continue;
            }
            s.set("score", v(1i64))?;
        } else {
            s.set(
                "source",
                s.get("set")?
                    .call(vec![s.get("tokens")?.call(vec![s.get("raw")?])?])?,
            )?;

            s.set("roots", {
                let source = s.get("source")?;
                let s = s.child()?;
                let out = set(vec![])?;
                for item in source.items()? {
                    s.set("word", item?)?;
                    out.m("add", vec![s.get("_root")?.call(vec![s.get("word")?])?])?;
                }
                out
            })?;

            if (!(s.get("explicit")?.truth()?)
                && tuple(vec![v("idea"), v("decision")])?.has(s.get("row")?.at(v("kind"))?)?
                && op(
                    "and_",
                    vec![s.get("roots")?, s.get("_THEMES")?.at(v("project"))?],
                )?
                .truth()?)
            {
                let _ = s
                    .get("roots")?
                    .m("add", vec![s.get("_root")?.call(vec![v("проект")])?])?;
            }
            if !(op("le", vec![s.get("subject")?, s.get("roots")?])?.truth()?) {
                continue;
            }
            // A bare «кофе» may retrieve «без сахара». A specific request
            // for «кофе с сахаром» must not reverse that constraint.
            if op(
                "and_",
                vec![set(vec![v("не"), v("без")])?, s.get("source")?],
            )?
            .truth()?
            {
                s.set("excluded", s.get("_negated")?.call(vec![s.get("raw")?])?)?;

                if (!(op("le", vec![s.get("negated")?, s.get("excluded")?])?.truth()?)
                    || s.get("any")?
                        .call(vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = op("sub", vec![s.get("excluded")?, s.get("negated")?])?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    {
                                        let [part0, part1] = item?.unpack()?;
                                        s.set("_", part0)?;
                                        s.set("noun", part1)?;
                                    }
                                    io.emit(v(s.get("subject")?.has(s.get("noun")?)?)).await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }])?
                        .truth()?)
                {
                    continue;
                }
            }
            s.set(
                "score",
                op(
                    "add",
                    vec![
                        v(2i64),
                        s.get("len")?
                            .call(vec![op("and_", vec![s.get("words")?, s.get("source")?])?])?,
                    ],
                )?,
            )?;
        }
        let _ = s
            .get("candidates")?
            .m("append", vec![tuple(vec![s.get("score")?, s.get("row")?])?])?;
    }
    let _ = s.get("candidates")?.attr("sort")?.kw(
        vec![],
        vec![
            (
                "key",
                s.get("_make__lookup_callback")?.call(vec![s.captures()?])?,
            ),
            ("reverse", v(true)),
        ],
    )?;
    return Ok(Flow::Return({
        let source = s
            .get("candidates")?
            .at(slice(none(), s.get("limit")?, none())?)?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("_", part0)?;
                s.set("row", part1)?;
            }
            out.m("append", vec![s.get("row")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

// Relevant material for a new utterance, including general recommendation requests.
fn handle_select(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("_lookup")?.kw(
        vec![s.get("rows")?, s.get("text")?, s.get("limit")?],
        vec![("explicit", v(false))],
    )?));
    Ok(Flow::Next)
}

// Read-only search for a named subject. Never infer matches from an unrelated shared category.
fn handle_matches(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("_lookup")?.kw(
        vec![s.get("rows")?, s.get("topic")?, s.get("limit")?],
        vec![("explicit", v(true))],
    )?));
    Ok(Flow::Next)
}

fn handle_genres(s: Scope) -> Body {
    s.set("tags", {
        let value = s.get("item")?.m("get", vec![v("Genres")])?;
        if value.truth()? {
            value
        } else {
            tuple(vec![])?
        }
    })?;

    if s.get("isinstance")?
        .call(vec![s.get("tags")?, s.get("str")?])?
        .truth()?
    {
        s.set("tags", tuple(vec![s.get("tags")?])?)?;
    }
    return Ok(Flow::Return({
        let source = s.get("tags")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("tag", item?)?;
            if !(s
                .get("isinstance")?
                .call(vec![s.get("tag")?, s.get("str")?])?
                .truth()?)
            {
                continue;
            }
            for item in s
                .get("tag")?
                .m("lower", vec![])?
                .m("split", vec![v(" & ")])?
                .items()?
            {
                s.set("name", item?)?;
                if !(s
                    .bind(
                        "genre",
                        s.get("_GENRES")?
                            .m("get", vec![s.get("name")?.m("strip", vec![])?])?,
                    )?
                    .truth()?)
                {
                    continue;
                }
                out.m("add", vec![s.get("genre")?])?;
            }
        }
        out
    }));
    Ok(Flow::Next)
}

// Stable partition by stated genre preferences after manual title exclusions.
fn handle_ranked_movies(s: Scope) -> Body {
    if s.get("requested")?.truth()? {
        s.set(
            "genre",
            s.get("_GENRES")?
                .m("get", vec![s.get("requested")?.m("lower", vec![])?])?,
        )?;

        return Ok(Flow::Return({
            let source = s.get("items")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("item", item?)?;
                if !(s
                    .get("_genres")?
                    .call(vec![s.get("item")?])?
                    .has(s.get("genre")?)?)
                {
                    continue;
                }
                out.m("append", vec![s.get("item")?])?;
            }
            out
        }));
    }
    s.set(
        "movie_preference",
        s.import("auto_extract", 1, "movie_preference")?,
    )?;
    {
        let [part0, part1] = tuple(vec![
            s.get("set")?.call(vec![])?,
            s.get("set")?.call(vec![])?,
        ])?
        .unpack()?;
        s.set("good", part0)?;
        s.set("bad", part1)?;
    }
    for item in s.get("rows")?.items()? {
        s.set("row", item?)?;
        if (op("eq", vec![s.get("row")?.at(v("kind"))?, v("preference")])?.truth()?
            && s.bind(
                "taste",
                s.get("movie_preference")?
                    .call(vec![s.get("row")?.at(v("text"))?])?,
            )?
            .truth()?)
        {
            if s.bind(
                "genre",
                s.get("_GENRES")?
                    .m("get", vec![s.get("taste")?.at(v(0i64))?])?,
            )?
            .truth()?
            {
                let _ = {
                    if s.get("taste")?.at(v(1i64))?.truth()? {
                        s.get("good")?
                    } else {
                        s.get("bad")?
                    }
                }
                .m("add", vec![s.get("genre")?])?;
            }
        }
    }
    if (!(s.get("good")?.truth()?) && !(s.get("bad")?.truth()?)) {
        return Ok(Flow::Return(s.get("items")?));
    }
    {
        let [part0, part1] = tuple(vec![list(vec![])?, list(vec![])?])?.unpack()?;
        s.set("preferred", part0)?;
        s.set("neutral", part1)?;
    }
    for item in s.get("items")?.items()? {
        s.set("item", item?)?;
        s.set("genres", s.get("_genres")?.call(vec![s.get("item")?])?)?;

        if !(op("and_", vec![s.get("genres")?, s.get("bad")?])?.truth()?) {
            let _ = {
                if op("and_", vec![s.get("genres")?, s.get("good")?])?.truth()? {
                    s.get("preferred")?
                } else {
                    s.get("neutral")?
                }
            }
            .m("append", vec![s.get("item")?])?;
        }
    }
    return Ok(Flow::Return(op(
        "add",
        vec![s.get("preferred")?, s.get("neutral")?],
    )?));
    Ok(Flow::Next)
}
