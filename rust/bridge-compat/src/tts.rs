use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "tts._prune_tts_cache" => finish(handle_prune_tts_cache(s)),
        "tts._cache_prune_due" => finish(handle_cache_prune_due(s)),
        "tts.Synthesizer___init__" => finish(handle_synthesizer_init(s)),
        "tts.Synthesizer_load" => finish(handle_synthesizer_load(s)),
        "tts.Synthesizer_warm_local" => task(io.clone(), handle_synthesizer_warm_local(s, io)),
        "tts.Synthesizer_synth_pcm" => task(io.clone(), handle_synthesizer_synth_pcm(s, io)),
        "tts.Synthesizer_synth" => task(io.clone(), handle_synthesizer_synth(s, io)),
        "tts.Synthesizer__voice_id" => finish(handle_synthesizer_voice_id(s)),
        "tts.Synthesizer__edge" => task(io.clone(), handle_synthesizer_edge(s, io)),
        "tts.Synthesizer__openai" => task(io.clone(), handle_synthesizer_openai(s, io)),
        "tts._prepare" => finish(handle_prepare(s)),
        _ => Err(unknown(name)),
    }
}

// Удаляет *.npz кэша синтеза старше keep_days; возвращает число удалённых.
fn handle_prune_tts_cache(s: Scope) -> Body {
    s.set(
        "cutoff",
        op(
            "sub",
            vec![
                {
                    if s.get("now")?.is(none()) {
                        s.get("time")?.m("time", vec![])?
                    } else {
                        s.get("now")?
                    }
                },
                op("mul", vec![s.get("keep_days")?, v(86400i64)])?,
            ],
        )?,
    )?;

    s.set("removed", v(0i64))?;

    for item in s.get("cache_dir")?.m("glob", vec![v("*.npz")])?.items()? {
        s.set("p", item?)?;
        match (match (|| -> Body {
            if (s.get("p")?.m("is_file", vec![])?.truth()?
                && op(
                    "lt",
                    vec![
                        s.get("p")?.m("stat", vec![])?.attr("st_mtime")?,
                        s.get("cutoff")?,
                    ],
                )?
                .truth()?)
            {
                let _ = s.get("p")?.m("unlink", vec![])?;
                s.set("removed", op("iadd", vec![s.get("removed")?, v(1i64)])?)?;
            }
            Ok(Flow::Next)
        })() {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                return Ok(Flow::Continue);
                Ok(Flow::Next)
            })(),
            value => value,
        })? {
            Flow::Next => {}
            Flow::Continue => continue,
            Flow::Break => {
                break;
            }
            other => return Ok(other),
        }
    }
    Ok(Flow::Return(s.get("removed")?))
}

// Пора ли чистить кэш: каждые every записей (0 - не пора).
fn handle_cache_prune_due(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = op("gt", vec![s.get("writes")?, v(0i64)])?;
        if !value.truth()? {
            value
        } else {
            op(
                "eq",
                vec![op("mod", vec![s.get("writes")?, s.get("every")?])?, v(0i64)],
            )?
        }
    }));
    Ok(Flow::Next)
}

fn handle_synthesizer_init(s: Scope) -> Body {
    {
        let value = s.get("cfg")?;
        s.get("self")?.field("cfg", value)?;
    }
    {
        let value = op("truediv", vec![s.get("cache_dir")?, v("tts_cache")])?;
        s.get("self")?.field("cache_dir", value)?;
    }
    match (match (|| -> Body {
        let _ = s
            .get("self")?
            .attr("cache_dir")?
            .attr("mkdir")?
            .kw(vec![], vec![("parents", v(true)), ("exist_ok", v(true))])?;
        let _ = s
            .get("_prune_tts_cache")?
            .call(vec![s.get("self")?.attr("cache_dir")?])?;
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body { Ok(Flow::Next) })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    {
        let value = s.get("threading")?.m("Lock", vec![])?;
        s.get("self")?.field("_lock", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("_client", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("_cache_writes", value)?;
    }
    {
        let value = v(0.0f64);
        s.get("self")?.field("_warm_after", value)?;
    }
    Ok(Flow::Next)
}

// Движки сетевые (f5/edge/openai), грузить при старте нечего.
fn handle_synthesizer_load(s: Scope) -> Body {
    Ok(Flow::Next)
}

// После простоя загружаем голос без проигрывания, кэша фраз и облачного резерва.
async fn handle_synthesizer_warm_local(s: Scope, io: Events) -> Body {
    if (!(s.get("self")?.attr("cfg")?.attr("preload_local")?.truth()?)
        || op(
            "ne",
            vec![s.get("self")?.attr("cfg")?.attr("engine")?, v("openai")],
        )?
        .truth()?
        || op(
            "lt",
            vec![
                s.get("time")?.m("monotonic", vec![])?,
                s.get("self")?.attr("_warm_after")?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "url",
        s.get("urlsplit")?
            .call(vec![s.get("self")?.attr("cfg")?.attr("base_url")?])?,
    )?;

    if (op("ne", vec![s.get("url")?.attr("scheme")?, v("http")])?.truth()?
        || !tuple(vec![v("127.0.0.1"), v("::1")])?.has(s.get("url")?.attr("hostname")?)?
        || !s.get("url")?.attr("username")?.is(none())
        || s.get("url")?.attr("query")?.truth()?
        || s.get("url")?.attr("fragment")?.truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    match (match async {
        {
            let manager = s.get("asyncio")?.m("timeout", vec![v(8i64)])?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                return Ok(Flow::Return(
                    io.wait(s.get("self")?.m(
                        "_openai",
                        vec![v("Да."), s.get("self")?.attr("cfg")?.attr("base_url")?],
                    )?)
                    .await?,
                ));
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
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Прогрев локального голоса отложен (%s)"),
                        s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                    ],
                )?;
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_synthesizer_synth_pcm(s: Scope, io: Events) -> Body {
    s.set("text", s.get("_prepare")?.call(vec![s.get("text")?])?)?;

    if !(s.get("text")?.truth()?) {
        return Ok(Flow::Return(tuple(vec![
            s.get("np")?.attr("zeros")?.kw(
                vec![v(0i64)],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?,
            v(48000i64),
        ])?));
    }
    s.set(
        "key",
        s.get("hashlib")?
            .m(
                "sha1",
                vec![
                    combine(vec![
                        format_field(s.get("self")?.attr("cfg")?.attr("engine")?, "", v(""))?,
                        v("|"),
                        format_field(s.get("self")?.m("_voice_id", vec![])?, "", v(""))?,
                        v("|"),
                        format_field(s.get("text")?, "", v(""))?,
                    ])?
                    .m("encode", vec![])?,
                ],
            )?
            .m("hexdigest", vec![])?,
    )?;

    s.set(
        "cached",
        op(
            "truediv",
            vec![
                s.get("self")?.attr("cache_dir")?,
                combine(vec![format_field(s.get("key")?, "", v(""))?, v(".npz")])?,
            ],
        )?,
    )?;

    if (s.get("self")?.attr("cfg")?.attr("cache")?.truth()?
        && s.get("cached")?.m("exists", vec![])?.truth()?)
    {
        s.set("z", s.get("np")?.m("load", vec![s.get("cached")?])?)?;

        return Ok(Flow::Return(tuple(vec![
            s.get("z")?
                .at(v("pcm"))?
                .m("astype", vec![s.get("np")?.attr("float32")?])?,
            s.get("int")?.call(vec![s.get("z")?.at(v("rate"))?])?,
        ])?));
    }
    s.set("t0", s.get("time")?.m("monotonic", vec![])?)?;

    if op(
        "eq",
        vec![s.get("self")?.attr("cfg")?.attr("engine")?, v("edge")],
    )?
    .truth()?
    {
        {
            let [part0, part1] = io
                .wait(s.get("self")?.m("_edge", vec![s.get("text")?])?)
                .await?
                .unpack()?;
            s.set("pcm", part0)?;
            s.set("rate", part1)?;
        }
    } else {
        if op(
            "eq",
            vec![s.get("self")?.attr("cfg")?.attr("engine")?, v("openai")],
        )?
        .truth()?
        {
            match (match async {
                {
                    let [part0, part1] = io
                        .wait(s.get("self")?.m(
                            "_openai",
                            vec![
                                s.get("text")?,
                                s.get("self")?.attr("cfg")?.attr("base_url")?,
                            ],
                        )?)
                        .await?
                        .unpack()?;
                    s.set("pcm", part0)?;
                    s.set("rate", part1)?;
                }
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure) if matches(&failure, s.get("Exception")?) => {
                    async {
                        if !(s
                            .get("self")?
                            .attr("cfg")?
                            .attr("fallback_base_url")?
                            .truth()?)
                        {
                            return Err(failure);
                        }
                        let _ = s.get("log")?.attr("warning")?.kw(
                            vec![v("Основной TTS недоступен, беру резервный")],
                            vec![("exc_info", exception(&failure))],
                        )?;
                        {
                            let [part0, part1] = io
                                .wait(s.get("self")?.m(
                                    "_openai",
                                    vec![
                                        s.get("text")?,
                                        s.get("self")?.attr("cfg")?.attr("fallback_base_url")?,
                                    ],
                                )?)
                                .await?
                                .unpack()?;
                            s.set("pcm", part0)?;
                            s.set("rate", part1)?;
                        }
                        Ok::<Flow, PyErr>(Flow::Next)
                    }
                    .await
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
        } else {
            if op(
                "eq",
                vec![s.get("self")?.attr("cfg")?.attr("engine")?, v("f5")],
            )?
            .truth()?
            {
                {
                    let [part0, part1] = io
                        .wait(s.get("self")?.m(
                            "_openai",
                            vec![s.get("text")?, s.get("self")?.attr("cfg")?.attr("f5_url")?],
                        )?)
                        .await?
                        .unpack()?;
                    s.set("pcm", part0)?;
                    s.set("rate", part1)?;
                }
            } else {
                return Err(error(s.get("ValueError")?.call(vec![combine(vec![
                    v("Неизвестный TTS engine: "),
                    format_field(s.get("self")?.attr("cfg")?.attr("engine")?, "", v(""))?,
                ])?])?));
            }
        }
    }
    let _ = s.get("log")?.m(
        "info",
        vec![
            v("TTS %.2fs (%.1fs аудио): %r"),
            op(
                "sub",
                vec![s.get("time")?.m("monotonic", vec![])?, s.get("t0")?],
            )?,
            op(
                "truediv",
                vec![s.get("len")?.call(vec![s.get("pcm")?])?, s.get("rate")?],
            )?,
            s.get("text")?.at(slice(none(), v(60i64), none())?)?,
        ],
    )?;
    if s.get("self")?.attr("cfg")?.attr("cache")?.truth()? {
        let _ = s
            .get("self")?
            .attr("cache_dir")?
            .attr("mkdir")?
            .kw(vec![], vec![("parents", v(true)), ("exist_ok", v(true))])?;
        let _ = s.get("np")?.attr("savez")?.kw(
            vec![s.get("cached")?],
            vec![
                (
                    "pcm",
                    s.get("pcm")?
                        .m("astype", vec![s.get("np")?.attr("float16")?])?,
                ),
                ("rate", s.get("rate")?),
            ],
        )?;
        {
            let value = op(
                "add",
                vec![
                    s.get("getattr")?
                        .call(vec![s.get("self")?, v("_cache_writes"), v(0i64)])?,
                    v(1i64),
                ],
            )?;
            s.get("self")?.field("_cache_writes", value)?;
        }
        if s.get("_cache_prune_due")?
            .call(vec![s.get("self")?.attr("_cache_writes")?])?
            .truth()?
        {
            let _ = s
                .get("_prune_tts_cache")?
                .call(vec![s.get("self")?.attr("cache_dir")?])?;
        }
    }
    Ok(Flow::Return(tuple(vec![s.get("pcm")?, s.get("rate")?])?))
}

// Целиком в Ogg/Opus (для TTS.Generate и /_say).
async fn handle_synthesizer_synth(s: Scope, io: Events) -> Body {
    {
        let [part0, part1] = io
            .wait(s.get("self")?.m("synth_pcm", vec![s.get("text")?])?)
            .await?
            .unpack()?;
        s.set("pcm", part0)?;
        s.set("rate", part1)?;
    }
    return Ok(Flow::Return(s.get("pcm_to_ogg_opus")?.call(vec![
        {
            if s.get("pcm")?.attr("size")?.truth()? {
                s.get("pcm")?
            } else {
                s.get("np")?.attr("zeros")?.kw(
                    vec![v(4800i64)],
                    vec![("dtype", s.get("np")?.attr("float32")?)],
                )?
            }
        },
        s.get("rate")?,
    ])?));
    Ok(Flow::Next)
}

fn handle_synthesizer_voice_id(s: Scope) -> Body {
    s.set("c", s.get("self")?.attr("cfg")?)?;

    return Ok(Flow::Return(
        dict(vec![
            (
                v("edge"),
                combine(vec![
                    format_field(s.get("c")?.attr("voice")?, "", v(""))?,
                    format_field(s.get("c")?.attr("rate")?, "", v(""))?,
                ])?,
            ),
            (v("f5"), s.get("c")?.attr("f5_voice_id")?),
        ])?
        .m(
            "get",
            vec![s.get("c")?.attr("engine")?, s.get("c")?.attr("voice")?],
        )?,
    ));
    Ok(Flow::Next)
}

async fn handle_synthesizer_edge(s: Scope, io: Events) -> Body {
    s.set("edge_tts", s.import("edge_tts", 0, "")?)?;
    s.set(
        "comm",
        s.get("edge_tts")?.attr("Communicate")?.kw(
            vec![s.get("text")?, s.get("self")?.attr("cfg")?.attr("voice")?],
            vec![("rate", s.get("self")?.attr("cfg")?.attr("rate")?)],
        )?,
    )?;

    s.set("mp3", s.get("bytearray")?.call(vec![])?)?;

    let stream = builtin("aiter")?.call(vec![s.get("comm")?.m("stream", vec![])?])?;
    while let Some(item) = stream.next_async(&io).await? {
        s.set("chunk", item)?;
        if op("eq", vec![s.get("chunk")?.at(v("type"))?, v("audio")])?.truth()? {
            s.set(
                "mp3",
                op("iadd", vec![s.get("mp3")?, s.get("chunk")?.at(v("data"))?])?,
            )?;
        }
    }
    return Ok(Flow::Return(tuple(vec![
        io.wait(s.get("asyncio")?.m(
            "to_thread",
            vec![
                s.get("decode_to_pcm")?,
                s.get("bytes")?.call(vec![s.get("mp3")?])?,
            ],
        )?)
        .await?,
        v(48000i64),
    ])?));
    Ok(Flow::Next)
}

async fn handle_synthesizer_openai(s: Scope, io: Events) -> Body {
    if s.get("self")?.attr("_client")?.is(none()) {
        s.set("httpx", s.import("httpx", 0, "")?)?;
        {
            let value = s
                .get("httpx")?
                .attr("AsyncClient")?
                .kw(vec![], vec![("timeout", v(60i64))])?;
            s.get("self")?.field("_client", value)?;
        }
    }
    {
        let value = op(
            "add",
            vec![s.get("time")?.m("monotonic", vec![])?, v(120i64)],
        )?;
        s.get("self")?.field("_warm_after", value)?;
    }
    s.set(
        "r",
        io.wait(s.get("self")?.attr("_client")?.attr("post")?.kw(
            vec![op(
                "add",
                vec![
                    s.get("base_url")?.m("rstrip", vec![v("/")])?,
                    v("/audio/speech"),
                ],
            )?],
            vec![
                (
                    "headers",
                    dict(vec![(
                        v("Authorization"),
                        combine(vec![
                            v("Bearer "),
                            format_field(s.get("self")?.attr("cfg")?.attr("api_key")?, "", v(""))?,
                        ])?,
                    )])?,
                ),
                (
                    "json",
                    dict(vec![
                        (
                            v("model"),
                            s.get("self")?.attr("cfg")?.attr("openai_model")?,
                        ),
                        (v("voice"), s.get("self")?.attr("cfg")?.attr("voice")?),
                        (v("input"), s.get("text")?),
                        (v("response_format"), v("wav")),
                    ])?,
                ),
            ],
        )?)
        .await?,
    )?;

    let _ = s.get("r")?.m("raise_for_status", vec![])?;
    return Ok(Flow::Return(tuple(vec![
        io.wait(s.get("asyncio")?.m(
            "to_thread",
            vec![s.get("decode_to_pcm")?, s.get("r")?.attr("content")?],
        )?)
        .await?,
        v(48000i64),
    ])?));
    Ok(Flow::Next)
}

fn handle_prepare(s: Scope) -> Body {
    s.set("text", s.get("text")?.m("strip", vec![])?)?;

    for item in s.get("_UNITS")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("k", part0)?;
            s.set("v", part1)?;
        }
        s.set(
            "text",
            s.get("text")?
                .m("replace", vec![s.get("k")?, s.get("v")?])?,
        )?;
    }
    s.set(
        "text",
        s.get("re")?
            .m("sub", vec![v("[«»\\\"“”„*_#]"), v(""), s.get("text")?])?,
    )?;

    return Ok(Flow::Return(
        s.get("re")?
            .m("sub", vec![v("\\s+"), v(" "), s.get("text")?])?
            .m("strip", vec![])?,
    ));
    Ok(Flow::Next)
}
