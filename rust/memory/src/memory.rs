use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "memory.normalize" => finish(handle_normalize(s)),
        "memory.tokens" => finish(handle_tokens(s)),
        "memory._stem" => finish(handle_stem(s)),
        "memory._terms" => finish(handle_terms(s)),
        "memory._score" => finish(handle_score(s)),
        "memory.lexical_score" => finish(handle_lexical_score(s)),
        "memory._rank_callback" => finish(handle_rank_callback(s)),
        "memory._rank" => finish(handle_rank(s)),
        "memory._lexical" => finish(handle_lexical(s)),
        "memory._vectors" => finish(handle_vectors(s)),
        "memory._cosine" => finish(handle_cosine(s)),
        "memory.Embedder___init__" => finish(handle_embedder_init(s)),
        "memory.Embedder_local" => finish(handle_embedder_local(s)),
        "memory.Embedder_embed" => task(io.clone(), handle_embedder_embed(s, io)),
        "memory.Memory___init__" => finish(handle_memory_init(s)),
        "memory.Memory_add" => finish(handle_memory_add(s)),
        "memory.Memory_active" => finish(handle_memory_active(s)),
        "memory.Memory_explicit" => finish(handle_memory_explicit(s)),
        "memory.Memory_embed_row" => task(io.clone(), handle_memory_embed_row(s, io)),
        "memory.Memory_repair_enabled" => finish(handle_memory_repair_enabled(s)),
        "memory.Memory_repair_one" => task(io.clone(), handle_memory_repair_one(s, io)),
        "memory.Memory_rebuild" => task(io.clone(), handle_memory_rebuild(s, io)),
        "memory.Memory__embed_batch" => task(io.clone(), handle_memory_embed_batch(s, io)),
        "memory.Memory_lexical" => finish(handle_memory_lexical(s)),
        "memory.Memory_exact" => finish(handle_memory_exact(s)),
        "memory.Memory_search_items" => finish(handle_memory_search_items(s)),
        "memory.Memory__stored" => finish(handle_memory_stored(s)),
        "memory.Memory_search" => task(io.clone(), handle_memory_search(s, io)),
        "memory.Memory_supersede" => finish(handle_memory_supersede(s)),
        "memory.Memory_forget" => finish(handle_memory_forget(s)),
        "memory.handle_voice" => task(io.clone(), handle_handle_voice(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_normalize(s: Scope) -> Body {
    return Ok(Flow::Return(v(" ").m(
        "join",
        vec![s.get("_WORD")?.m(
            "findall",
            vec![s.get("text")?.m("lower",vec![])?.m("replace",vec![v("ё"),v("е")])?],
        )?],
    )?));
    Ok(Flow::Next)
}

fn handle_tokens(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source = s.get("_WORD")?.m(
            "findall",
            vec![
                s.get("text")?
                    .m("lower", vec![])?
                    .m("replace", vec![v("ё"), v("е")])?,
            ],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("w", item?)?;
            if !(!s.get("_STOP")?.has(s.get("w")?)?
                && (op("gt", vec![s.get("len")?.call(vec![s.get("w")?])?, v(1i64)])?.truth()?
                    || s.get("w")?.m("isdecimal", vec![])?.truth()?))
            {
                continue;
            }
            out.m("append", vec![s.get("w")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_stem(s: Scope) -> Body {
    s.set(
        "match",
        s.get("_ENDING")?.m("fullmatch", vec![s.get("word")?])?,
    )?;

    return Ok(Flow::Return({
        if s.get("match")?.truth()? {
            s.get("match")?.at(v(1i64))?
        } else {
            s.get("word")?
        }
    }));
    Ok(Flow::Next)
}

fn handle_terms(s: Scope) -> Body {
    // Repetition in an ASR transcript must not increase relevance.
    if s.get("_SMALL_TALK")?
        .m(
            "fullmatch",
            vec![s.get("normalize")?.call(vec![s.get("query")?])?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(dict(vec![])?));
    }
    s.set("terms", {
        let source = s.get("tokens")?.call(vec![s.get("query")?])?;
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            s.set("word", item?)?;
            out.put(s.get("word")?, s.get("_stem")?.call(vec![s.get("word")?])?)?;
        }
        out
    })?;

    return Ok(Flow::Return({
        if op(
            "sub",
            vec![
                s.get("terms")?.m("keys", vec![])?,
                set(vec![v("не"), v("без")])?,
            ],
        )?
        .truth()?
        {
            s.get("terms")?
        } else {
            dict(vec![])?
        }
    }));
    Ok(Flow::Next)
}

// Return a negative sentinel for a conflicting constraint, e.g. shelf size.
fn handle_score(s: Scope) -> Body {
    s.set("title", s.get("row")?.at(v("title"))?)?;

    s.set("body", {
        let value = s.get("row")?.m("get", vec![v("body")])?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("row")?.m("get", vec![v("value")])?;
                if value.truth()? { value } else { v("") }
            }
        }
    })?;

    s.set("text", {
        if s.get("body")?
            .m("startswith", vec![s.get("title")?])?
            .truth()?
        {
            s.get("body")?
        } else {
            {
                if !(s.get("body")?.truth()?) {
                    s.get("title")?
                } else {
                    op(
                        "add",
                        vec![op("add", vec![s.get("title")?, v(" ")])?, s.get("body")?],
                    )?
                }
            }
        }
    })?;

    s.set(
        "words",
        s.get("set")?
            .call(vec![s.get("tokens")?.call(vec![s.get("text")?])?])?,
    )?;

    if op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("terms")?])?, v(1i64)],
    )?
    .truth()?
    {
        // «Зелёный чай» can match «зелёный чай без сахара», but
        // «чай с сахаром» must not. Check the negated word, not the whole row.
        if s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = tuple(vec![v("без"), v("не")])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("word", item?)?;
                        io.emit({
                            let value = v(s.get("terms")?.has(s.get("word")?)?);
                            if !value.truth()? {
                                value
                            } else {
                                v(!s.get("words")?.has(s.get("word")?)?)
                            }
                        })
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
        {
            return Ok(Flow::Return(op("neg", vec![v(1.0f64)])?));
        }
        if (s.get("words")?.has(v("без"))? || s.get("words")?.has(v("не"))?) {
            for item in s
                .get("re")?
                .m(
                    "findall",
                    vec![
                        v("\\b(без|не) ([а-яa-z0-9]+)"),
                        s.get("normalize")?.call(vec![s.get("text")?])?,
                    ],
                )?
                .items()?
            {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("marker", part0)?;
                    s.set("noun", part1)?;
                }
                if (!s.get("terms")?.has(s.get("marker")?)?
                    && s.get("terms")?
                        .m("values", vec![])?
                        .has(s.get("_stem")?.call(vec![s.get("noun")?])?)?)
                {
                    return Ok(Flow::Return(op("neg", vec![v(1.0f64)])?));
                }
            }
        }
    }
    if op(
        "le",
        vec![s.get("terms")?.m("keys", vec![])?, s.get("words")?],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v(1.0f64)));
    }
    if s.get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("terms")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("word", item?)?;
                    io.emit({
                        let value = s.get("word")?.m("isdecimal", vec![])?;
                        if !value.truth()? {
                            value
                        } else {
                            v(!s.get("words")?.has(s.get("word")?)?)
                        }
                    })
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?
        .truth()?
    {
        return Ok(Flow::Return(op("neg", vec![v(1.0f64)])?));
    }
    s.set("stems", {
        let source = s.get("words")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("w", item?)?;
            out.m("add", vec![s.get("_stem")?.call(vec![s.get("w")?])?])?;
        }
        out
    })?;

    if s.get("exact")?.truth()? {
        return Ok(Flow::Return({
            if s.get("all")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("terms")?.m("values", vec![])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("stem", item?)?;
                            io.emit(v(s.get("stems")?.has(s.get("stem")?)?)).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?
            {
                v(0.94f64)
            } else {
                v(0.0f64)
            }
        }));
    }
    s.set("aliases", {
        let source = s.get("stems")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            if !(s.get("_ALIASES")?.has(s.get("s")?)?) {
                continue;
            }
            out.m("add", vec![s.get("_ALIASES")?.at(s.get("s")?)?])?;
        }
        out
    })?;

    {
        let value = v(0i64);
        s.set("weight", value.clone())?;
        s.set("matches", value.clone())?;
    }
    for item in s.get("terms")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("word", part0)?;
            s.set("stem", part1)?;
        }
        if s.get("words")?.has(s.get("word")?)? {
            s.set("weight", op("iadd", vec![s.get("weight")?, v(1i64)])?)?;
        } else {
            if s.get("stems")?.has(s.get("stem")?)? {
                s.set("weight", op("iadd", vec![s.get("weight")?, v(0.94f64)])?)?;
            } else {
                if (s.get("_ALIASES")?.has(s.get("stem")?)?
                    && s.get("aliases")?
                        .has(s.get("_ALIASES")?.at(s.get("stem")?)?)?)
                {
                    s.set("weight", op("iadd", vec![s.get("weight")?, v(0.83f64)])?)?;
                } else {
                    continue;
                }
            }
        }
        s.set("matches", op("iadd", vec![s.get("matches")?, v(1i64)])?)?;
    }
    // A common noun alone must not match «ключи от машины» with «ключи
    // от квартиры», including in callers with a lower cutoff (panel search).
    if op(
        "le",
        vec![
            op("mul", vec![s.get("matches")?, v(2i64)])?,
            s.get("len")?.call(vec![s.get("terms")?])?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return({
            if s.get("matches")?.truth()? {
                v(0.25f64)
            } else {
                v(0.0f64)
            }
        }));
    }
    return Ok(Flow::Return(op(
        "truediv",
        vec![s.get("weight")?, s.get("len")?.call(vec![s.get("terms")?])?],
    )?));
    Ok(Flow::Next)
}

// Word coverage in [0, 1], including Russian declensions and known synonyms.
fn handle_lexical_score(s: Scope) -> Body {
    s.set("terms", s.get("_terms")?.call(vec![s.get("query")?])?)?;

    return Ok(Flow::Return({
        if s.get("terms")?.truth()? {
            s.get("max")?.call(vec![
                v(0.0f64),
                s.get("_score")?
                    .call(vec![s.get("terms")?, s.get("row")?])?,
            ])?
        } else {
            v(0.0f64)
        }
    }));
    Ok(Flow::Next)
}

fn handle_rank_callback(s: Scope) -> Body {
    // Time breaks ties, but can never qualify a weak match.
    return Ok(Flow::Return(tuple(vec![
        op("neg", vec![s.get("item")?.at(v("score"))?])?,
        op("neg", vec![s.get("item")?.at(v("row"))?.at(v("created"))?])?,
        op("neg", vec![s.get("item")?.at(v("row"))?.at(v("id"))?])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_rank(s: Scope) -> Body {
    // Time breaks ties, but can never qualify a weak match.
    let _ = s.get("scored")?.attr("sort")?.kw(
        vec![],
        vec![(
            "key",
            s.get("_make__rank_callback")?.call(vec![s.captures()?])?,
        )],
    )?;
    return Ok(Flow::Return(s.get("scored")?.at(slice(
        none(),
        s.get("max")?.call(vec![v(0i64), s.get("limit")?])?,
        none(),
    )?)?));
    Ok(Flow::Next)
}

fn handle_lexical(s: Scope) -> Body {
    if (!(s.get("terms")?.truth()?) || op("le", vec![s.get("limit")?, v(0i64)])?.truth()?) {
        return Ok(Flow::Return(list(vec![])?));
    }
    return Ok(Flow::Return(s.get("_rank")?.call(vec![
        {
            let source = s.get("rows")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("row", item?)?;
                if !(op(
                    "ge",
                    vec![
                        s.bind(
                            "score",
                            s.get("_score")?.kw(
                                vec![s.get("terms")?, s.get("row")?],
                                vec![("exact", s.get("exact")?)],
                            )?,
                        )?,
                        s.get("LEXICAL_MIN")?,
                    ],
                )?
                .truth()?)
                {
                    continue;
                }
                out.m(
                    "append",
                    vec![dict(vec![
                        (v("row"), s.get("row")?),
                        (v("score"), s.get("score")?),
                        (v("method"), v("lexical")),
                    ])?],
                )?;
            }
            out
        },
        s.get("limit")?,
    ])?));
    Ok(Flow::Next)
}

fn handle_vectors(s: Scope) -> Body {
    if s.get("data")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    match (match (|| -> Body {
        s.set(
            "array",
            s.get("np")?.attr("asarray")?.kw(
                vec![s.get("data")?],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("TypeError")?,
                    s.get("ValueError")?,
                    s.get("OverflowError")?,
                ])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(none())) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if (op("ne", vec![s.get("array")?.attr("ndim")?, v(2i64)])?.truth()?
        || op(
            "ne",
            vec![s.get("array")?.attr("shape")?.at(v(0i64))?, s.get("count")?],
        )?
        .truth()?
        || !(s.get("array")?.attr("shape")?.at(v(1i64))?.truth()?)
        || !(s
            .get("np")?
            .m("isfinite", vec![s.get("array")?])?
            .m("all", vec![])?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    Ok(Flow::Return(s.get("array")?))
}

fn handle_cosine(s: Scope) -> Body {
    match (match (|| -> Body {
        s.set(
            "stored",
            s.get("np")?.attr("frombuffer")?.kw(
                vec![s.get("blob")?],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("TypeError")?,
                    s.get("ValueError")?,
                    s.get("BufferError")?,
                ])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(none())) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if op(
        "ne",
        vec![
            s.get("stored")?.attr("size")?,
            s.get("query")?.attr("size")?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    // The query is already normalised. Upcast before squaring large float32 values.
    s.set(
        "values",
        s.get("stored")?
            .m("astype", vec![s.get("np")?.attr("float64")?])?,
    )?;

    s.set(
        "norm",
        s.get("float")?.call(vec![
            s.get("np")?
                .attr("linalg")?
                .m("norm", vec![s.get("values")?])?,
        ])?,
    )?;

    if (!(s.get("norm")?.truth()?)
        || !(s.get("np")?.m("isfinite", vec![s.get("norm")?])?.truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(s.get("min")?.call(vec![
        v(1.0f64),
        op(
            "truediv",
            vec![
                    s.get("float")?.call(
                        vec![s.get("np")?.m("dot",vec![s.get("query")?,s.get("values")?])?],
                    )?,
                    s.get("norm")?,
                ],
        )?,
    ])?));
    Ok(Flow::Next)
}

fn handle_embedder_init(s: Scope) -> Body {
    {
        let value = s.get("base_url")?.m("rstrip", vec![v("/")])?;
        s.get("self")?.field("base_url", value)?;
    }
    {
        let value = s.get("model")?;
        s.get("self")?.field("model", value)?;
    }
    {
        let value = s.get("timeout")?;
        s.get("self")?.field("timeout", value)?;
    }
    {
        let value = v(0.0f64);
        s.get("self")?.field("_fail_until", value)?;
    }
    Ok(Flow::Next)
}

fn handle_embedder_local(s: Scope) -> Body {
    return Ok(Flow::Return(v(set(vec![
        v("http://127.0.0.1:11434"),
        v("http://localhost:11434"),
        v("http://[::1]:11434"),
    ])?
    .has(s.get("self")?.attr("base_url")?)?)));
    Ok(Flow::Next)
}

async fn handle_embedder_embed(s: Scope, io: Events) -> Body {
    if !(s.get("texts")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    if op(
        "lt",
        vec![
            s.get("time")?.m("monotonic", vec![])?,
            s.get("self")?.attr("_fail_until")?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    match (match async {
        // Loading the local model can take longer than a normal query.
        // This allowance only applies to the single background writer.
        s.set("timeout", {
            if (s.get("background")?.truth()? && s.get("self")?.attr("local")?.truth()?) {
                s.get("max")?
                    .call(vec![s.get("self")?.attr("timeout")?, v(45i64)])?
            } else {
                s.get("self")?.attr("timeout")?
            }
        })?;

        {
            let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
                vec![],
                vec![
                    ("timeout", s.get("timeout")?),
                    ("trust_env", v(!(s.get("self")?.attr("local")?.truth()?))),
                ],
            )?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("client", entered)?;
                s.set(
                    "r",
                    io.wait(s.get("client")?.attr("post")?.kw(
                        vec![op(
                            "add",
                            vec![s.get("self")?.attr("base_url")?, v("/api/embed")],
                        )?],
                        vec![(
                            "json",
                            dict(vec![
                                (v("model"), s.get("self")?.attr("model")?),
                                (v("input"), s.get("texts")?),
                            ])?,
                        )],
                    )?)
                    .await?,
                )?;

                let _ = s.get("r")?.m("raise_for_status", vec![])?;
                s.set(
                    "data",
                    s.get("r")?
                        .m("json", vec![])?
                        .m("get", vec![v("embeddings")])?,
                )?;

                if (!(s
                    .get("isinstance")?
                    .call(vec![s.get("data")?, s.get("list")?])?
                    .truth()?)
                    || op(
                        "ne",
                        vec![
                            s.get("len")?.call(vec![s.get("data")?])?,
                            s.get("len")?.call(vec![s.get("texts")?])?,
                        ],
                    )?
                    .truth()?)
                {
                    return Err(error(
                        s.get("ValueError")?
                            .call(vec![v("unexpected embeddings response")])?,
                    ));
                }
                return Ok(Flow::Return(s.get("np")?.attr("asarray")?.kw(
                    vec![s.get("data")?],
                    vec![("dtype", s.get("np")?.attr("float32")?)],
                )?));
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await;
            let suppress = io
                .wait(manager.m("__aexit__", exit_args(&pending))?)
                .await?;
            if pending.is_ok() || !suppress.truth()? {
                match pending? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            }
        }
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            {
                let value = op(
                    "add",
                    vec![s.get("time")?.m("monotonic", vec![])?, v(60i64)],
                )?;
                s.get("self")?.field("_fail_until", value)?;
            }
            let _ = s.get("log")?.attr("warning")?.kw(
                vec![v("эмбеддинги недоступны, поиск по словам")],
                vec![("exc_info", exception(&failure))],
            )?;
            Ok(Flow::Return(none()))
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_memory_init(s: Scope) -> Body {
    {
        let value = s.get("store")?;
        s.get("self")?.field("store", value)?;
    }
    {
        let value = s.get("embedder")?;
        s.get("self")?.field("embedder", value)?;
    }
    {
        let value = v(0.0f64);
        s.get("self")?.field("_retry_query_at", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("_repair_cursor", value)?;
    }
    Ok(Flow::Next)
}

fn handle_memory_add(s: Scope) -> Body {
    if !s.get("KINDS")?.has(s.get("kind")?)? {
        s.set("kind", v("other"))?;
    }
    return Ok(Flow::Return(s.get("self")?.attr("store")?.m(
        "add_memory",
        vec![
            s.get("device")?,
            s.get("kind")?,
            s.get("title")?,
            s.get("body")?,
            s.get("source")?,
            s.get("provenance")?,
            s.get("meta")?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_memory_active(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("self")?
            .attr("store")?
            .m("memories", vec![s.get("device")?, s.get("kinds")?])?,
    ));
    Ok(Flow::Next)
}

// Only household records deliberately saved via a known input channel.
fn handle_memory_explicit(s: Scope) -> Body {
    return Ok(Flow::Return({
        let s_gen = s.get("_rust_iter")?;
        let source = s
            .get("self")?
            .m("active", vec![s.get("device")?, s.get("kinds")?])?;
        let s = s.child()?;
        let io = Events::default();
        let job = task(io.clone(), async move {
            for item in source.items()? {
                s.set("row", item?)?;
                if !(op(
                    "eq",
                    vec![
                        s.get("row")?.m("get", vec![v("provenance")])?,
                        v("explicit"),
                    ],
                )?
                .truth()?
                    && s.get("SOURCE_LABELS")?
                        .has(s.get("row")?.m("get", vec![v("source")])?)?)
                {
                    continue;
                }
                io.emit(s.get("row")?).await?;
            }
            Ok(Flow::Next)
        })?;
        s_gen.call(vec![job])?
    }));
    Ok(Flow::Next)
}

async fn handle_memory_embed_row(s: Scope, io: Events) -> Body {
    if (s.get("self")?.attr("embedder")?.is(none())
        || op("ne", vec![s.get("row")?.at(v("status"))?, v("active")])?.truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    s.set(
        "text",
        combine(vec![
            format_field(s.get("row")?.at(v("title"))?, "", v(""))?,
            v(". "),
            format_field(s.get("row")?.m("get", vec![v("body"), v("")])?, "", v(""))?,
        ])?
        .m("strip", vec![])?,
    )?;

    return Ok(Flow::Return(s.get("bool")?.call(vec![
            io.wait(s.get("self")?.m(
                "_embed_batch",
                vec![list(vec![s.get("text")?])?, list(vec![s.get("row")?])?],
            )?)
            .await?,
        ])?));
    Ok(Flow::Next)
}

fn handle_memory_repair_enabled(s: Scope) -> Body {
    // No automatic replay of stored text to any remote provider.
    return Ok(Flow::Return({
        let value = s
            .get("isinstance")?
            .call(vec![s.get("self")?.attr("embedder")?, s.get("Embedder")?])?;
        if !value.truth()? {
            value
        } else {
            s.get("self")?.attr("embedder")?.attr("local")?
        }
    }));
    Ok(Flow::Next)
}

// Use the absence of a matching vector as the durable work queue.
async fn handle_memory_repair_one(s: Scope, io: Events) -> Body {
    if (!(s.get("self")?.attr("repair_enabled")?.truth()?)
        || op(
            "gt",
            vec![
                s.get("self")?.attr("embedder")?.attr("_fail_until")?,
                s.get("time")?.m("monotonic", vec![])?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    s.set("row", s.get("self")?.attr("store")?.attr("db")?.m("execute",vec![v("SELECT m.* FROM memory m\n               LEFT JOIN memory_vec v ON v.id=m.id AND v.model=? AND v.dim>0 AND length(v.vec)=4*v.dim\n               WHERE m.status='active' AND v.id IS NULL\n               ORDER BY (m.id=?) DESC, (m.id>?) DESC, m.id LIMIT 1"),tuple(vec![s.get("self")?.attr("embedder")?.attr("model")?,{
let value=s.get("preferred")?;if value.truth()? {value} else { v(0i64) }
},s.get("self")?.attr("_repair_cursor")?])?])?.m("fetchone",vec![])?)?;

    if !(s.get("row")?.truth()?) {
        return Ok(Flow::Return(v(false)));
    }
    s.set("row", s.get("dict")?.call(vec![s.get("row")?])?)?;

    {
        let value = s.get("row")?.at(v("id"))?;
        s.get("self")?.field("_repair_cursor", value)?;
    }
    s.set("body", {
        let value = s.get("row")?.at(v("body"))?;
        if value.truth()? { value } else { v("") }
    })?;

    s.set("text", {
        if s.get("body")?
            .m("startswith", vec![s.get("row")?.at(v("title"))?])?
            .truth()?
        {
            s.get("body")?
        } else {
            combine(vec![
                format_field(s.get("row")?.at(v("title"))?, "", v(""))?,
                v(". "),
                format_field(s.get("body")?, "", v(""))?,
            ])?
            .m("strip", vec![])?
        }
    })?;

    return Ok(Flow::Return(s.get("bool")?.call(vec![
            io.wait(s.get("self")?.attr("_embed_batch")?.kw(
                vec![list(vec![s.get("text")?])?, list(vec![s.get("row")?])?],
                vec![("background", v(true))],
            )?)
            .await?,
        ])?));
    Ok(Flow::Next)
}

// Перестроить индекс и сверить с исходными записями.
async fn handle_memory_rebuild(s: Scope, io: Events) -> Body {
    if s.get("self")?.attr("embedder")?.is(none()) {
        return Ok(Flow::Return(dict(vec![
            (v("indexed"), v(0i64)),
            (v("rows"), v(0i64)),
            (v("mismatch"), v(0i64)),
            (v("reason"), v("эмбеддинги выключены")),
        ])?));
    }
    s.set("rows", {
        if s.get("device")?.truth()? {
            s.get("self")?
                .attr("store")?
                .m("memories", vec![s.get("device")?])?
        } else {
            {
                let source = s.get("self")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![v("SELECT * FROM memory WHERE status='active'")],
                )?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("r", item?)?;
                    out.m("append", vec![s.get("dict")?.call(vec![s.get("r")?])?])?;
                }
                out
            }
        }
    })?;

    s.set("indexed", v(0i64))?;

    {
        let [part0, part1] = tuple(vec![list(vec![])?, list(vec![])?])?.unpack()?;
        s.set("batch", part0)?;
        s.set("batch_rows", part1)?;
    }
    for item in s.get("rows")?.items()? {
        s.set("row", item?)?;
        let _ = s.get("batch")?.m(
            "append",
            vec![
                combine(vec![
                    format_field(s.get("row")?.at(v("title"))?, "", v(""))?,
                    v(". "),
                    format_field(s.get("row")?.m("get", vec![v("body"), v("")])?, "", v(""))?,
                ])?
                .m("strip", vec![])?,
            ],
        )?;
        let _ = s.get("batch_rows")?.m("append", vec![s.get("row")?])?;
        if op(
            "ge",
            vec![s.get("len")?.call(vec![s.get("batch")?])?, v(32i64)],
        )?
        .truth()?
        {
            s.set(
                "indexed",
                op(
                    "iadd",
                    vec![
                        s.get("indexed")?,
                        io.wait(
                            s.get("self")?
                                .m("_embed_batch", vec![s.get("batch")?, s.get("batch_rows")?])?,
                        )
                        .await?,
                    ],
                )?,
            )?;

            {
                let [part0, part1] = tuple(vec![list(vec![])?, list(vec![])?])?.unpack()?;
                s.set("batch", part0)?;
                s.set("batch_rows", part1)?;
            }
        }
    }
    if s.get("batch")?.truth()? {
        s.set(
            "indexed",
            op(
                "iadd",
                vec![
                    s.get("indexed")?,
                    io.wait(
                        s.get("self")?
                            .m("_embed_batch", vec![s.get("batch")?, s.get("batch_rows")?])?,
                    )
                    .await?,
                ],
            )?,
        )?;
    }
    s.set(
        "total_active",
        s.get("self")?
            .attr("store")?
            .attr("db")?
            .m(
                "execute",
                vec![v("SELECT COUNT(*) FROM memory WHERE status='active'")],
            )?
            .m("fetchone", vec![])?
            .at(v(0i64))?,
    )?;

    s.set(
        "vec_count",
        s.get("self")?.attr("store")?.m(
            "memory_vec_count",
            vec![s.get("self")?.attr("embedder")?.attr("model")?],
        )?,
    )?;

    return Ok(Flow::Return(dict(vec![
        (v("indexed"), s.get("indexed")?),
        (v("rows"), s.get("total_active")?),
        (v("vec_count"), s.get("vec_count")?),
        (
            v("mismatch"),
            s.get("max")?.call(vec![
                v(0i64),
                op("sub", vec![s.get("total_active")?, s.get("vec_count")?])?,
            ])?,
        ),
    ])?));
    Ok(Flow::Next)
}

async fn handle_memory_embed_batch(s: Scope, io: Events) -> Body {
    s.set("embedder", s.get("self")?.attr("embedder")?)?;

    s.set("model", s.get("embedder")?.attr("model")?)?;

    s.set("response", {
        if s.get("background")?.truth()? {
            io.wait(
                s.get("embedder")?
                    .attr("embed")?
                    .kw(vec![s.get("texts")?], vec![("background", v(true))])?,
            )
            .await?
        } else {
            io.wait(s.get("embedder")?.m("embed", vec![s.get("texts")?])?)
                .await?
        }
    })?;

    s.set(
        "vecs",
        s.get("_vectors")?.call(vec![
            s.get("response")?,
            s.get("len")?.call(vec![s.get("rows")?])?,
        ])?,
    )?;

    if (s.get("vecs")?.is(none())
        || !s.get("embedder")?.is(s.get("self")?.attr("embedder")?)
        || op(
            "ne",
            vec![s.get("embedder")?.attr("model")?, s.get("model")?],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(v(0i64)));
    }
    s.set("done", v(0i64))?;

    for item in s
        .get("zip")?
        .call(vec![s.get("rows")?, s.get("vecs")?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("row", part0)?;
            s.set("vec", part1)?;
        }
        if (op("ne", vec![s.get("row")?.at(v("status"))?, v("active")])?.truth()?
            || op(
                "ne",
                vec![
                    s.get("self")?
                        .attr("store")?
                        .m("memory_row", vec![s.get("row")?.at(v("id"))?])?,
                    s.get("row")?,
                ],
            )?
            .truth()?)
        {
            continue;
        }
        let _ = s.get("self")?.attr("store")?.m(
            "set_memory_vec",
            vec![
                s.get("row")?.at(v("id"))?,
                s.get("model")?,
                s.get("int")?
                    .call(vec![s.get("vec")?.attr("shape")?.at(v(0i64))?])?,
                s.get("vec")?.m("tobytes", vec![])?,
            ],
        )?;
        s.set("done", op("iadd", vec![s.get("done")?, v(1i64)])?)?;
    }
    Ok(Flow::Return(s.get("done")?))
}

// Immediate, local-only lookup for automatic conversation context.
fn handle_memory_lexical(s: Scope) -> Body {
    s.set("terms", s.get("_terms")?.call(vec![s.get("query")?])?)?;

    return Ok(Flow::Return({
        if s.get("terms")?.truth()? {
            s.get("_lexical")?.call(vec![
                s.get("terms")?,
                s.get("self")?
                    .m("explicit", vec![s.get("device")?, s.get("kinds")?])?,
                s.get("limit")?,
            ])?
        } else {
            list(vec![])?
        }
    }));
    Ok(Flow::Next)
}

// Require all content words, without synonyms or vector expansion.
fn handle_memory_exact(s: Scope) -> Body {
    s.set("terms", s.get("_terms")?.call(vec![s.get("query")?])?)?;

    return Ok(Flow::Return({
        if s.get("terms")?.truth()? {
            s.get("_lexical")?.kw(
                vec![
                    s.get("terms")?,
                    s.get("self")?
                        .m("active", vec![s.get("device")?, s.get("kinds")?])?,
                    s.get("limit")?,
                ],
                vec![("exact", v(true))],
            )?
        } else {
            list(vec![])?
        }
    }));
    Ok(Flow::Next)
}

// Read active household notes and tasks separately from the memory index.
fn handle_memory_search_items(s: Scope) -> Body {
    s.set("terms", s.get("_terms")?.call(vec![s.get("query")?])?)?;

    if (!(s.get("terms")?.truth()?) || op("le", vec![s.get("limit")?, v(0i64)])?.truth()?) {
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set(
        "allowed",
        set(vec![v("note"), v("todo")])?.m(
            "intersection",
            vec![{
                if s.get("isinstance")?
                    .call(vec![s.get("kinds")?, s.get("str")?])?
                    .truth()?
                {
                    tuple(vec![s.get("kinds")?])?
                } else {
                    {
                        let value = s.get("kinds")?;
                        if value.truth()? {
                            value
                        } else {
                            tuple(vec![v("note"), v("todo")])?
                        }
                    }
                }
            }],
        )?,
    )?;

    s.set("rows", {
        let s_gen = s.get("_rust_iter")?;
        let source = s.get("allowed")?;
        let s = s.child()?;
        let io = Events::default();
        let job = task(io.clone(), async move {
            for item in source.items()? {
                s.set("kind", item?)?;
                for item in s
                    .get("self")?
                    .attr("store")?
                    .m("items", vec![s.get("device")?, s.get("kind")?])?
                    .items()?
                {
                    s.set("row", item?)?;
                    io.emit(s.get("row")?).await?;
                }
            }
            Ok(Flow::Next)
        })?;
        s_gen.call(vec![job])?
    })?;

    return Ok(Flow::Return(s.get("_lexical")?.call(vec![
        s.get("terms")?,
        s.get("rows")?,
        s.get("limit")?,
    ])?));
    Ok(Flow::Next)
}

fn handle_memory_stored(s: Scope) -> Body {
    // IDs have already passed household, active revision and kind checks.
    // Never read another household's vectors or issue a query per result.
    s.set("stored", dict(vec![])?)?;

    for item in s
        .get("range")?
        .call(vec![
            v(0i64),
            s.get("len")?.call(vec![s.get("candidates")?])?,
            v(500i64),
        ])?
        .items()?
    {
        s.set("i", item?)?;
        s.set(
            "ids",
            s.get("candidates")?.at(slice(
                s.get("i")?,
                op("add", vec![s.get("i")?, v(500i64)])?,
                none(),
            )?)?,
        )?;

        s.set(
            "params",
            v(",").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("ids")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("_", item?)?;
                            io.emit(v("?")).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?,
        )?;

        for item in s
            .get("self")?
            .attr("store")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    combine(vec![
                        v("SELECT id,dim,vec FROM memory_vec WHERE model=? AND id IN ("),
                        format_field(s.get("params")?, "", v(""))?,
                        v(")"),
                    ])?,
                    tuple({
                        let mut args = Vec::new();
                        args.push(s.get("model")?);
                        for item in s.get("ids")?.items()? {
                            args.push(item?);
                        }
                        args
                    })?,
                ],
            )?
            .items()?
        {
            {
                let [part0, part1, part2] = item?.unpack()?;
                s.set("mid", part0)?;
                s.set("dim", part1)?;
                s.set("blob", part2)?;
            }
            if (s
                .get("isinstance")?
                .call(vec![s.get("blob")?, s.get("bytes")?])?
                .truth()?
                && s.get("isinstance")?
                    .call(vec![s.get("dim")?, s.get("int")?])?
                    .truth()?
                && op("gt", vec![s.get("dim")?, v(0i64)])?.truth()?
                && op(
                    "eq",
                    vec![
                        s.get("len")?.call(vec![s.get("blob")?])?,
                        op("mul", vec![s.get("dim")?, v(4i64)])?,
                    ],
                )?
                .truth()?)
            {
                {
                    let value = s.get("blob")?;
                    s.get("stored")?.put(s.get("mid")?, value)?;
                }
            }
        }
    }
    Ok(Flow::Return(s.get("stored")?))
}

// Rank visible active records. A slow or unavailable model never loses lexical matches.
async fn handle_memory_search(s: Scope, io: Events) -> Body {
    s.set("terms", s.get("_terms")?.call(vec![s.get("query")?])?)?;

    if (!(s.get("terms")?.truth()?) || op("le", vec![s.get("limit")?, v(0i64)])?.truth()?) {
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set(
        "rows",
        s.get("self")?
            .m("active", vec![s.get("device")?, s.get("kinds")?])?,
    )?;

    if !(s.get("rows")?.truth()?) {
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set("scores", {
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            s.set("row", item?)?;
            out.put(
                s.get("row")?.at(v("id"))?,
                s.get("_score")?
                    .call(vec![s.get("terms")?, s.get("row")?])?,
            )?;
        }
        out
    })?;

    s.set("vectors", dict(vec![])?)?;

    s.set("vector", none())?;

    s.set("embedder", s.get("self")?.attr("embedder")?)?;

    if (!s.get("embedder")?.is(none())
        && op(
            "lt",
            vec![
                s.get("max")?
                    .call(vec![s.get("scores")?.m("values", vec![])?])?,
                v(0.94f64),
            ],
        )?
        .truth()?
        && op(
            "ge",
            vec![
                s.get("time")?.m("monotonic", vec![])?,
                s.get("self")?.attr("_retry_query_at")?,
            ],
        )?
        .truth()?)
    {
        s.set("model", s.get("embedder")?.attr("model")?)?;

        s.set(
            "vectors",
            s.get("self")?.m(
                "_stored",
                vec![
                    {
                        let source = s.get("scores")?.m("items", vec![])?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            {
                                let [part0, part1] = item?.unpack()?;
                                s.set("mid", part0)?;
                                s.set("score", part1)?;
                            }
                            if !(op("ge", vec![s.get("score")?, v(0i64)])?.truth()?) {
                                continue;
                            }
                            out.m("append", vec![s.get("mid")?])?;
                        }
                        out
                    },
                    s.get("model")?,
                ],
            )?,
        )?;

        if s.get("vectors")?.truth()? {
            match (match async {
                {
                    let manager = s
                        .get("asyncio")?
                        .m("timeout", vec![s.get("SEARCH_EMBED_TIMEOUT")?])?;
                    let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
                    let pending: Body = async {
                        s.set(
                            "result",
                            s.get("_vectors")?.call(vec![
                                io.wait(
                                    s.get("embedder")?
                                        .m("embed", vec![list(vec![s.get("query")?])?])?,
                                )
                                .await?,
                                v(1i64),
                            ])?,
                        )?;

                        Ok::<Flow, PyErr>(Flow::Next)
                    }
                    .await;
                    let suppress = io
                        .wait(manager.m("__aexit__", exit_args(&pending))?)
                        .await?;
                    if pending.is_ok() || !suppress.truth()? {
                        match pending? {
                            Flow::Next => {}
                            other => return Ok(other),
                        }
                    }
                }
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure) if matches(&failure, s.get("Exception")?) => {
                    (|| -> Body {
                        // A timeout cancels the HTTP coroutine before Embedder's
                        // own backoff. Avoid repeating the same delay every turn.
                        {
                            let value =
                                op("add", vec![s.get("time")?.m("monotonic", vec![])?, v(5i64)])?;
                            s.get("self")?.field("_retry_query_at", value)?;
                        }
                        s.set("result", none())?;

                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            if (!s.get("result")?.is(none())
                && s.get("embedder")?.is(s.get("self")?.attr("embedder")?)
                && op(
                    "eq",
                    vec![s.get("model")?, s.get("embedder")?.attr("model")?],
                )?
                .truth()?)
            {
                s.set(
                    "values",
                    s.get("result")?
                        .at(v(0i64))?
                        .m("astype", vec![s.get("np")?.attr("float64")?])?,
                )?;

                s.set(
                    "norm",
                    s.get("float")?.call(vec![
                        s.get("np")?
                            .attr("linalg")?
                            .m("norm", vec![s.get("values")?])?,
                    ])?,
                )?;

                if s.get("norm")?.truth()? {
                    s.set(
                        "vector",
                        op("truediv", vec![s.get("values")?, s.get("norm")?])?,
                    )?;
                }
            }
            // A delete, revision or household change can race even a
            // failed request. No awaits after this visibility check.
            s.set("current", {
                let source = s
                    .get("self")?
                    .m("active", vec![s.get("device")?, s.get("kinds")?])?;
                let s = s.child()?;
                let out = dict(vec![])?;
                for item in source.items()? {
                    s.set("row", item?)?;
                    out.put(s.get("row")?.at(v("id"))?, s.get("row")?)?;
                }
                out
            })?;

            s.set("rows", {
                let source = s.get("rows")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("row", item?)?;
                    if !(op(
                        "eq",
                        vec![
                            s.get("current")?
                                .m("get", vec![s.get("row")?.at(v("id"))?])?,
                            s.get("row")?,
                        ],
                    )?
                    .truth()?)
                    {
                        continue;
                    }
                    out.m("append", vec![s.get("row")?])?;
                }
                out
            })?;
        }
    }
    s.set("matches", list(vec![])?)?;

    for item in s.get("rows")?.items()? {
        s.set("row", item?)?;
        s.set("mid", s.get("row")?.at(v("id"))?)?;

        s.set("score", s.get("scores")?.at(s.get("mid")?)?)?;

        s.set("method", v("lexical"))?;

        if (!s.get("vector")?.is(none()) && s.get("vectors")?.has(s.get("mid")?)?) {
            s.set(
                "cos",
                s.get("_cosine")?
                    .call(vec![s.get("vector")?, s.get("vectors")?.at(s.get("mid")?)?])?,
            )?;

            if (!s.get("cos")?.is(none())
                && op(
                    "ge",
                    vec![s.get("cos")?, {
                        if op("ge", vec![s.get("score")?, s.get("LEXICAL_MIN")?])?.truth()? {
                            s.get("SUPPORTED_MIN")?
                        } else {
                            s.get("SEMANTIC_MIN")?
                        }
                    }],
                )?
                .truth()?)
            {
                // An absent, stale, or weak vector cannot demote a
                // precise word hit. Semantic-only hits stay below it.
                s.set(
                    "score",
                    s.get("max")?.call(vec![
                        s.get("score")?,
                        op(
                            "add",
                            vec![
                                op("mul", vec![v(0.8f64), s.get("cos")?])?,
                                op("mul", vec![v(0.2f64), s.get("score")?])?,
                            ],
                        )?,
                    ])?,
                )?;

                s.set("method", v("semantic"))?;
            }
        }
        if (op("eq", vec![s.get("method")?, v("semantic")])?.truth()?
            || op("ge", vec![s.get("score")?, s.get("LEXICAL_MIN")?])?.truth()?)
        {
            let _ = s.get("matches")?.m(
                "append",
                vec![dict(vec![
                    (v("row"), s.get("row")?),
                    (v("score"), s.get("score")?),
                    (v("method"), s.get("method")?),
                ])?],
            )?;
        }
    }
    return Ok(Flow::Return(
        s.get("_rank")?
            .call(vec![s.get("matches")?, s.get("limit")?])?,
    ));
    Ok(Flow::Next)
}

// Replace the exact version selected by this household, retaining its provenance.
fn handle_memory_supersede(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("self")?.attr("store")?.m(
        "replace_memory",
        vec![
            s.get("device")?,
            s.get("old_row")?,
            {
                if s.get("KINDS")?.has(s.get("kind")?)? {
                    s.get("kind")?
                } else {
                    v("other")
                }
            },
            s.get("title")?,
            s.get("body")?,
            s.get("source")?,
            s.get("meta")?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_memory_forget(s: Scope) -> Body {
    s.set(
        "row",
        s.get("self")?
            .attr("store")?
            .m("memory", vec![s.get("row_id")?, s.get("device")?])?,
    )?;

    if (!(s.get("row")?.truth()?)
        || op("ne", vec![s.get("row")?.at(v("status"))?, v("active")])?.truth()?
        || (s.get("expected")?.truth()?
            && op("ne", vec![s.get("row")?, s.get("expected")?])?.truth()?))
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return(
        s.get("self")?.attr("store")?.attr("delete_memory")?.kw(
            vec![s.get("row_id")?, s.get("device")?],
            vec![("expected", s.get("row")?)],
        )?,
    ));
    Ok(Flow::Next)
}

// Голосовые команды памяти. t — нормализованная фраза; None — фраза не про память.
async fn handle_handle_voice(s: Scope, io: Events) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set("memory_edits", s.import("", 1, "memory_edits")?)?;
    s.set(
        "result",
        s.get("memory_edits")?.m(
            "handle",
            vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("t")?,
                {
                    let value = s.get("ctx")?;
                    if value.truth()? { value } else { dict(vec![])? }
                },
                s.get("dialog")?,
                s.get("raw")?,
            ],
        )?,
    )?;

    if !s.get("result")?.is(none()) {
        return Ok(Flow::Return(s.get("result")?));
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:перестрой|проверь|обнови)\\s+(?:индекс\\s+)?памяти|перестрой память|проверь память"),s.get("t")?])?.truth()?{
s.set("report", io.wait(s.get("assistant")?.attr("memory")?.m("rebuild",vec![s.get("device")?])?).await?)?;

if s.get("report")?.m("get",vec![v("reason")])?.truth()?{
return Ok(Flow::Return(s.get("Reply")?.call(vec![op("add",vec![op("add",vec![v("Индекс памяти сейчас не перестроить: "),s.get("report")?.at(v("reason"))?])?,v(". Записи целы, поиск работает по словам.")])?])?));

}
if s.get("report")?.at(v("mismatch"))?.truth()?{
return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![v("Перестроила индекс: "),format_field(s.get("report")?.at(v("indexed"))?,"",v(""))?,v(" записей, но "),format_field(s.get("report")?.at(v("mismatch"))?,"",v(""))?,v(" без эмбеддинга. Повтори команду позже.")])?])?));

}
return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![v("Индекс памяти проверен: "),format_field(s.get("report")?.at(v("rows"))?,"",v(""))?,v(" записей, расхождений нет.")])?])?));

}
    Ok(Flow::Return(none()))
}
