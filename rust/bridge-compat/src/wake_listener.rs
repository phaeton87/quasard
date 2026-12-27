use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "wake_listener._safe_int" => finish(handle_safe_int(s)),
        "wake_listener.fix_hypothesis" => finish(handle_fix_hypothesis(s)),
        "wake_listener._token" => finish(handle_token(s)),
        "wake_listener.wake_allowed" => finish(handle_wake_allowed(s)),
        "wake_listener.speaker_active" => finish(handle_speaker_active(s)),
        "wake_listener.control_for" => finish(handle_control_for(s)),
        "wake_listener.foreground" => finish(handle_foreground(s)),
        "wake_listener.recover_interruption" => finish(handle_recover_interruption(s)),
        "wake_listener.send_cancel" => finish(handle_send_cancel(s)),
        "wake_listener.device_id" => finish(handle_device_id(s)),
        "wake_listener._heap_trim" => finish(handle_heap_trim(s)),
        "wake_listener.main_process__run_cancel" => {
            task(io.clone(), handle_main_process_run_cancel(s, io))
        }
        "wake_listener.main_process" => task(io.clone(), handle_main_process(s, io)),
        "wake_listener.main_endpoint" => task(io.clone(), handle_main_endpoint(s, io)),
        "wake_listener.main" => task(io.clone(), handle_main(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_safe_int(s: Scope) -> Body {
    match (match (|| -> Body {
        s.set(
            "value",
            s.get("int")?.call(vec![{
                let value = s
                    .get("os")?
                    .attr("environ")?
                    .m("get", vec![s.get("name")?, v("")])?;
                if value.truth()? {
                    value
                } else {
                    s.get("default")?
                }
            }])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
            ) =>
        {
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Плохой env %s, беру дефолт %d"),
                        s.get("name")?,
                        s.get("default")?,
                    ],
                )?;
                Ok(Flow::Return(s.get("default")?))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    return Ok(Flow::Return(s.get("min")?.call(vec![
        s.get("hi")?,
        s.get("max")?.call(vec![s.get("lo")?, s.get("value")?])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_fix_hypothesis(s: Scope) -> Body {
    return Ok(Flow::Return(v(" ").m(
        "join",
        vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("text")?.m("split", vec![])?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("w", item?)?;
                    io.emit({
                        if op(
                            "eq",
                            vec![s.get("w")?.m("strip", vec![v(".,!?")])?, v("stop")],
                        )?
                        .truth()?
                        {
                            s.get("w")?
                        } else {
                            s.get("w")?.m("translate", vec![s.get("_LATIN")?])?
                        }
                    })
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }],
    )?));
    Ok(Flow::Next)
}

fn handle_token(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("word")?.m("strip", vec![v(".,!?;:—-")])?,
    ));
    Ok(Flow::Next)
}

// Короткая речь с wake-словом — активация; длинная (фон) — нет.
fn handle_wake_allowed(s: Scope) -> Body {
    s.set(
        "t",
        s.get("fix_hypothesis")?
            .call(vec![s.get("text")?.m("lower", vec![])?])?,
    )?;

    if op(
        "gt",
        vec![
            s.get("len")?.call(vec![s.get("t")?.m("split", vec![])?])?,
            s.get("MAX_WAKE_WORDS")?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return(s.get("any")?.call(vec![{
        let s_gen = s.get("_rust_iter")?;
        let source = s.get("t")?.m("split", vec![])?;
        let s = s.child()?;
        let io = Events::default();
        let job = task(io.clone(), async move {
            for item in source.items()? {
                s.set("w", item?)?;
                io.emit(v(s
                    .get("WAKE_WORDS")?
                    .has(s.get("_token")?.call(vec![s.get("w")?])?)?))
                    .await?;
            }
            Ok(Flow::Next)
        })?;
        s_gen.call(vec![job])?
    }])?));
    Ok(Flow::Next)
}

// Колонка говорит: состояние из файла (until/reason), сломанное = свободна.
fn handle_speaker_active(s: Scope) -> Body {
    match (match (|| -> Body {
        if !(s.get("SPEAKER_STATE")?.truth()?) {
            return Ok(Flow::Return(v(false)));
        }
        s.set(
            "data",
            s.get("json")?.m(
                "load",
                vec![s.get("open")?.kw(
                    vec![s.get("SPEAKER_STATE")?],
                    vec![("encoding", v("utf-8"))],
                )?],
            )?,
        )?;

        return Ok(Flow::Return(op(
            "lt",
            vec![
                s.get("time")?.m("time", vec![])?,
                s.get("data")?.m("get", vec![v("until"), v(0i64)])?,
            ],
        )?));
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(v(false))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_control_for(s: Scope) -> Body {
    s.set(
        "t",
        s.get("fix_hypothesis")?
            .call(vec![s.get("text")?.m("lower", vec![])?])?,
    )?;

    s.set("words", s.get("t")?.m("split", vec![])?)?;

    // «заткнись»/конец — отмена, даже если слово встретилось не первым.
    if (s.get("final")?.truth()?
        && (s
            .get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("words")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("w", item?)?;
                        io.emit(op(
                            "eq",
                            vec![s.get("_token")?.call(vec![s.get("w")?])?, v("заткнись")],
                        )?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
            || s.get("is_end_dialog")?.call(vec![s.get("t")?])?.truth()?))
    {
        return Ok(Flow::Return(v("cancel")));
    }
    if !(s.get("words")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "first",
        s.get("_token")?.call(vec![s.get("words")?.at(v(0i64))?])?,
    )?;

    if s.get("WAKE_WORDS")?.has(s.get("first")?)? {
        return Ok(Flow::Return(v("listen")));
    }
    if (tuple(vec![v("эй"), v("ну"), v("слушай"), v("да")])?.has(s.get("first")?)?
        && op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("words")?])?, v(1i64)],
        )?
        .truth()?
        && s.get("WAKE_WORDS")?
            .has(s.get("_token")?.call(vec![s.get("words")?.at(v(1i64))?])?)?)
    {
        return Ok(Flow::Return(v("listen")));
    }
    Ok(Flow::Return(none()))
}

// Retry a masked short command only if quieter speech surrounds it.
fn handle_foreground(s: Scope) -> Body {
    s.set("np", s.import("numpy", 0, "")?)?;
    if (!({
        let left = v(9600i64);
        let right = s.get("len")?.call(vec![s.get("pcm")?])?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = op("mul", vec![v(6i64), v(32000i64)])?;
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
        || op(
            "mod",
            vec![s.get("len")?.call(vec![s.get("pcm")?])?, v(2i64)],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "words",
        s.get("fix_hypothesis")?
            .call(vec![s.get("text")?.m("lower", vec![])?])?
            .m("split", vec![])?,
    )?;

    if (!s.get("words")?.has(v("заткнись"))?
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("words")?])?, v(12i64)],
        )?
        .truth()?
        || s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("words")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("w", item?)?;
                        io.emit(v(set(vec![
                            v("не"),
                            v("ни"),
                            v("сказал"),
                            v("сказала"),
                            v("скажи"),
                            v("песня"),
                            v("песню"),
                            v("фильм"),
                            v("произнеси"),
                            v("слово"),
                            v("фраза"),
                            v("включи"),
                            v("запиши"),
                            v("заметку"),
                            v("дело"),
                            v("добавь"),
                            v("переведи"),
                            v("означает"),
                            v("значит"),
                            v("повтори"),
                            v("называется"),
                        ])?
                        .has(s.get("w")?)?))
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    // Use 20 ms frames, keeping consonants at either edge. A single loud
    // transient must not decide the gain or create a synthetic word.
    s.set(
        "samples",
        s.get("np")?
            .attr("frombuffer")?
            .kw(vec![s.get("pcm")?], vec![("dtype", v("<i2"))])?
            .m("astype", vec![s.get("np")?.attr("float32")?])?,
    )?;

    s.set(
        "frames",
        s.get("samples")?
            .at(slice(
                none(),
                op(
                    "mul",
                    vec![
                        op(
                            "floordiv",
                            vec![s.get("len")?.call(vec![s.get("samples")?])?, v(320i64)],
                        )?,
                        v(320i64),
                    ],
                )?,
                none(),
            )?)?
            .m("reshape", vec![op("neg", vec![v(1i64)])?, v(320i64)])?,
    )?;

    s.set(
        "level",
        s.get("np")?.m(
            "sqrt",
            vec![s.get("np")?.attr("mean")?.kw(
                vec![op("mul", vec![s.get("frames")?, s.get("frames")?])?],
                vec![("axis", v(1i64))],
            )?],
        )?,
    )?;

    s.set(
        "strong",
        s.get("np")?.m(
            "flatnonzero",
            vec![op(
                "gt",
                vec![
                    s.get("level")?,
                    op(
                        "mul",
                        vec![
                            s.get("np")?
                                .m(
                                    "partition",
                                    vec![s.get("level")?, op("neg", vec![v(4i64)])?],
                                )?
                                .at(op("neg", vec![v(4i64)])?)?,
                            v(0.3f64),
                        ],
                    )?,
                ],
            )?],
        )?,
    )?;

    if op(
        "lt",
        vec![s.get("len")?.call(vec![s.get("strong")?])?, v(6i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("max")?.call(vec![
                v(0i64),
                op("sub", vec![s.get("strong")?.at(v(0i64))?, v(4i64)])?,
            ])?,
            s.get("min")?.call(vec![
                s.get("len")?.call(vec![s.get("level")?])?,
                op(
                    "add",
                    vec![s.get("strong")?.at(op("neg", vec![v(1i64)])?)?, v(8i64)],
                )?,
            ])?,
        ])?
        .unpack()?;
        s.set("start", part0)?;
        s.set("end", part1)?;
    }
    if (op(
        "gt",
        vec![op("sub", vec![s.get("end")?, s.get("start")?])?, v(120i64)],
    )?
    .truth()?
        || (op("eq", vec![s.get("start")?, v(0i64)])?.truth()?
            && op(
                "eq",
                vec![s.get("end")?, s.get("len")?.call(vec![s.get("level")?])?],
            )?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    s.get("bytes")?.call(vec![v(6400i64)])?,
                    s.get("pcm")?.at(slice(
                        op("mul", vec![s.get("start")?, v(640i64)])?,
                        op("mul", vec![s.get("end")?, v(640i64)])?,
                        none(),
                    )?)?,
                ],
            )?,
            s.get("bytes")?.call(vec![v(9600i64)])?,
        ],
    )?));
    Ok(Flow::Next)
}

// Only a second complete recognition can turn mixed speech into a stop.
fn handle_recover_interruption(s: Scope) -> Body {
    if (!s.get("text")?.has(v("заткнись"))?
        || s.get("control_for")?.call(vec![s.get("text")?])?.truth()?)
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    s.set(
        "clip",
        s.get("foreground")?
            .call(vec![s.get("pcm")?, s.get("text")?])?,
    )?;

    if s.get("clip")?.truth()? {
        s.set("KaldiRecognizer", s.import("vosk", 0, "KaldiRecognizer")?)?;
        s.set(
            "check",
            s.get("KaldiRecognizer")?
                .call(vec![s.get("model")?, v(16000i64)])?,
        )?;

        let _ = s.get("check")?.m("AcceptWaveform", vec![s.get("clip")?])?;
        s.set("heard", {
            let value = s
                .get("json")?
                .m("loads", vec![s.get("check")?.m("FinalResult", vec![])?])?
                .m("get", vec![v("text")])?;
            if value.truth()? { value } else { v("") }
        })?;

        if (s
            .get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("heard")?.m("split", vec![])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("w", item?)?;
                        io.emit(op(
                            "eq",
                            vec![s.get("_token")?.call(vec![s.get("w")?])?, v("заткнись")],
                        )?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
            && s.get("control_for")?.call(vec![s.get("heard")?])?.truth()?)
        {
            return Ok(Flow::Return(s.get("heard")?));
        }
    }
    Ok(Flow::Return(s.get("text")?))
}

fn handle_send_cancel(s: Scope) -> Body {
    match (match (|| -> Body {
        s.set(
            "req",
            s.get("urllib")?.attr("request")?.attr("Request")?.kw(
                vec![combine(vec![
                    format_field(s.get("BRIDGE")?, "", v(""))?,
                    v("/_cancel/"),
                    format_field(s.get("device_id")?, "", v(""))?,
                ])?],
                vec![
                    ("data", bytes(&[123, 125])),
                    (
                        "headers",
                        dict(vec![(v("Content-Type"), v("application/json"))])?,
                    ),
                ],
            )?,
        )?;

        {
            let manager = s
                .get("urllib")?
                .attr("request")?
                .attr("urlopen")?
                .kw(vec![s.get("req")?], vec![("timeout", v(15i64))])?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                s.set("response", entered)?;
                s.set(
                    "result",
                    s.get("json")?.m("load", vec![s.get("response")?])?,
                )?;

                Ok(Flow::Next)
            })();
            let suppress = manager.m("__exit__", exit_args(&pending))?;
            if pending.is_ok() || !suppress.truth()? {
                match pending? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            }
        }
        if op(
            "ne",
            vec![s.get("result")?.m("get", vec![v("status")])?, v("ok")],
        )?
        .truth()?
        {
            return Err(error(s.get("RuntimeError")?.call(vec![{
                let value = s.get("result")?.m("get", vec![v("error")])?;
                if value.truth()? {
                    value
                } else {
                    v("команда не выполнена")
                }
            }])?));
        }
        let _ = s.get("log")?.m(
            "info",
            vec![
                v("Диалог прерван по %r"),
                s.get("text")?.at(slice(none(), v(80i64), none())?)?,
            ],
        )?;
        Ok(Flow::Return(v(true)))
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("e", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![v("Не удалось прервать диалог: %r"), s.get("e")?],
                )?;
                Ok(Flow::Return(v(false)))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_device_id(s: Scope) -> Body {
    match (match (|| -> Body {
        {
            let manager = s.get("urllib")?.attr("request")?.attr("urlopen")?.kw(
                vec![combine(vec![
                    format_field(s.get("BRIDGE")?, "", v(""))?,
                    v("/_status"),
                ])?],
                vec![("timeout", v(5i64))],
            )?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                s.set("r", entered)?;
                s.set(
                    "st",
                    s.get("json")?
                        .m("loads", vec![s.get("r")?.m("read", vec![])?])?,
                )?;

                Ok(Flow::Next)
            })();
            let suppress = manager.m("__exit__", exit_args(&pending))?;
            if pending.is_ok() || !suppress.truth()? {
                match pending? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            }
        }
        s.set("devs", {
            let value = s.get("st")?.m("get", vec![v("devices")])?;
            if value.truth()? { value } else { list(vec![])? }
        })?;

        if s.get("devs")?.truth()? {
            return Ok(Flow::Return(s.get("devs")?.at(v(0i64))?.at(v("id"))?));
        }
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body { Ok(Flow::Next) })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    return Ok(Flow::Return(
        s.get("os")?
            .attr("environ")?
            .m("get", vec![v("DEVICE_ID"), v("")])?,
    ));
    Ok(Flow::Next)
}

// Return unused glibc pages without resetting the decoder or changing its history.
fn handle_heap_trim(s: Scope) -> Body {
    if (op("ne", vec![s.get("sys")?.attr("platform")?, v("linux")])?.truth()?
        || op(
            "ne",
            vec![
                s.get("os")?
                    .attr("environ")?
                    .m("get", vec![v("VOSK_TRIM_IDLE")])?,
                v("1"),
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    match (match (|| -> Body {
        s.set("ctypes", s.import("ctypes", 0, "")?)?;
        s.set(
            "trim",
            s.get("ctypes")?
                .m("CDLL", vec![none()])?
                .attr("malloc_trim")?,
        )?;

        {
            let value = list(vec![s.get("ctypes")?.attr("c_size_t")?])?;
            s.get("trim")?.field("argtypes", value)?;
        }
        {
            let value = s.get("ctypes")?.attr("c_int")?;
            s.get("trim")?.field("restype", value)?;
        }
        Ok(Flow::Return(s.get("trim")?))
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("ImportError")?,
                    s.get("OSError")?,
                    s.get("AttributeError")?,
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
    Ok(Flow::Next)
}

async fn handle_main_process_run_cancel(s: Scope, io: Events) -> Body {
    if io
        .wait(s.get("asyncio")?.m(
            "to_thread",
            vec![s.get("send_cancel")?, s.get("dev")?, s.get("text")?],
        )?)
        .await?
        .truth()?
    {
        s.outer("last_fire", s.get("time")?.m("monotonic", vec![])?)?;

        s.outer("fail_gap", v(1.0f64))?;
    } else {
        s.outer(
            "fail_until",
            op(
                "add",
                vec![s.get("time")?.m("monotonic", vec![])?, s.get("fail_gap")?],
            )?,
        )?;

        s.outer(
            "fail_gap",
            s.get("min")?.call(vec![
                v(30.0f64),
                op("mul", vec![s.get("fail_gap")?, v(2i64)])?,
            ])?,
        )?;
    }
    Ok(Flow::Next)
}

async fn handle_main_process(s: Scope, io: Events) -> Body {
    if (s.get("text")?.has(v("заткнись"))?
        && !(s.get("control_for")?.call(vec![s.get("text")?])?.truth()?))
    {
        match (match async {
            s.set(
                "text",
                io.wait(s.get("asyncio")?.m(
                    "to_thread",
                    vec![
                        s.get("recover_interruption")?,
                        s.get("bytes")?.call(vec![s.get("segment")?])?,
                        s.get("text")?,
                        s.get("model")?,
                    ],
                )?)
                .await?,
            )?;

            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![v("Не удалось перепроверить команду прерывания")],
                )?;
                Ok(Flow::Next)
            })(),
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
    }
    let _ = s.get("segment")?.m("clear", vec![])?;
    if (op(
        "ne",
        vec![
            s.get("control_for")?.call(vec![s.get("text")?])?,
            v("cancel"),
        ],
    )?
    .truth()?
        || op(
            "lt",
            vec![
                op(
                    "sub",
                    vec![s.get("time")?.m("monotonic", vec![])?, s.get("last_fire")?],
                )?,
                s.get("CANCEL_COOLDOWN_S")?,
            ],
        )?
        .truth()?
        || op(
            "lt",
            vec![s.get("time")?.m("monotonic", vec![])?, s.get("fail_until")?],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if !(s.get("dev")?.truth()?) {
        s.outer(
            "dev",
            io.wait(
                s.get("asyncio")?
                    .m("to_thread", vec![s.get("device_id")?])?,
            )
            .await?,
        )?;
    }
    if !(s.get("dev")?.truth()?) {
        let _ = s.get("log")?.m(
            "warning",
            vec![v("ID устройства неизвестен, отмена пропущена")],
        )?;
        return Ok(Flow::Return(none()));
    }
    s.set(
        "_run_cancel",
        s.get("_make_main_process__run_cancel")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "job",
        s.get("asyncio")?
            .m("create_task", vec![s.get("_run_cancel")?.call(vec![])?])?,
    )?;

    let _ = s.get("jobs")?.m("add", vec![s.get("job")?])?;
    let _ = s
        .get("job")?
        .m("add_done_callback", vec![s.get("jobs")?.attr("discard")?])?;
    Ok(Flow::Next)
}

async fn handle_main_endpoint(s: Scope, io: Events) -> Body {
    let _ = io
        .wait(s.get("process")?.call(vec![s.get("text")?])?)
        .await?;
    // Только на естественной границе и уже после обработки команды.
    // Никакого принудительного окончания фразы или пересоздания модели.
    if (!s.get("trim")?.is(none())
        && op(
            "ge",
            vec![s.get("loop")?.m("time", vec![])?, s.get("next_trim")?],
        )?
        .truth()?)
    {
        s.outer(
            "next_trim",
            op("add", vec![s.get("loop")?.m("time", vec![])?, v(300i64)])?,
        )?;

        match (match async {
            let _ = io
                .wait(
                    s.get("asyncio")?
                        .m("to_thread", vec![s.get("trim")?, v(0i64)])?,
                )
                .await?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                s.outer("trim", none())?;

                let _ = s.get("log")?.attr("warning")?.kw(
                    vec![v("Освобождение свободных страниц Vosk отключено")],
                    vec![("exc_info", exception(&failure))],
                )?;
                Ok(Flow::Next)
            })(),
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
    }
    Ok(Flow::Next)
}

async fn handle_main(s: Scope, io: Events) -> Body {
    s.set("KaldiRecognizer", s.import("vosk", 0, "KaldiRecognizer")?)?;
    s.set("Model", s.import("vosk", 0, "Model")?)?;
    s.set("SetLogLevel", s.import("vosk", 0, "SetLogLevel")?)?;
    let _ = s
        .get("SetLogLevel")?
        .call(vec![op("neg", vec![v(1i64)])?])?;
    let _ = s
        .get("log")?
        .m("info", vec![v("загружаю Vosk из %s"), s.get("MODEL_DIR")?])?;
    s.set("model", s.get("Model")?.call(vec![s.get("MODEL_DIR")?])?)?;

    s.set(
        "rec",
        s.get("KaldiRecognizer")?
            .call(vec![s.get("model")?, v(16000i64)])?,
    )?;

    s.set(
        "sock",
        s.get("socket")?.m(
            "socket",
            vec![
                s.get("socket")?.attr("AF_INET")?,
                s.get("socket")?.attr("SOCK_DGRAM")?,
            ],
        )?,
    )?;

    let _ = s.get("sock")?.m(
        "setsockopt",
        vec![
            s.get("socket")?.attr("SOL_SOCKET")?,
            s.get("socket")?.attr("SO_REUSEADDR")?,
            v(1i64),
        ],
    )?;
    let _ = s.get("sock")?.m(
        "setsockopt",
        vec![
            s.get("socket")?.attr("SOL_SOCKET")?,
            s.get("socket")?.attr("SO_RCVBUF")?,
            op("mul", vec![v(512i64), v(1024i64)])?,
        ],
    )?;
    let _ = s
        .get("sock")?
        .m("bind", vec![tuple(vec![v("0.0.0.0"), s.get("PORT")?])?])?;
    let _ = s.get("sock")?.m("setblocking", vec![v(false)])?;
    let _ = s.get("log")?.m(
        "info",
        vec![
            v("Слушаю UDP :%d только для прерывания ответа"),
            s.get("PORT")?,
        ],
    )?;
    s.set("loop", s.get("asyncio")?.m("get_running_loop", vec![])?)?;

    s.set("dev", {
        let value = s
            .get("os")?
            .attr("environ")?
            .m("get", vec![v("DEVICE_ID")])?;
        if value.truth()? {
            value
        } else {
            io.wait(
                s.get("asyncio")?
                    .m("to_thread", vec![s.get("device_id")?])?,
            )
            .await?
        }
    })?;

    s.set("last_fire", op("neg", vec![s.get("CANCEL_COOLDOWN_S")?])?)?;

    s.set("fail_until", v(0.0f64))?;

    s.set("fail_gap", v(1.0f64))?;

    s.set("recv_errors", v(0i64))?;

    s.set("drops", v(0i64))?;

    s.set("jobs", s.get("set")?.call(vec![])?)?;

    s.set("last_packet", s.get("loop")?.m("time", vec![])?)?;

    s.set("gap_reported", v(false))?;

    s.set("flushed", v(false))?;

    // Bounded in-memory audio, cleared on every Vosk endpoint. Never
    // reinterpret a cropped tail of a long utterance as a separate command.
    s.set("segment", s.get("bytearray")?.call(vec![])?)?;

    s.set("max_bytes", op("mul", vec![v(6i64), v(32000i64)])?)?;

    s.set("trim", s.get("_heap_trim")?.call(vec![])?)?;

    s.set(
        "next_trim",
        op("add", vec![s.get("loop")?.m("time", vec![])?, v(300i64)])?,
    )?;

    s.set(
        "process",
        s.get("_make_main_process")?.call(vec![s.captures()?])?,
    )?;
    s.set(
        "endpoint",
        s.get("_make_main_endpoint")?.call(vec![s.captures()?])?,
    )?;
    while v(true).truth()? {
        match (match async {
            {
                let [part0, part1] = io
                    .wait(s.get("asyncio")?.attr("wait_for")?.kw(
                        vec![s.get("loop")?.m("sock_recvfrom",vec![s.get("sock")?,v(65536i64)])?],
                        vec![("timeout", v(0.25f64))],
                    )?)
                    .await?
                    .unpack()?;
                s.set("data", part0)?;
                s.set("addr", part1)?;
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("TimeoutError")?) => {
                async {
                    s.set(
                        "idle",
                        op(
                            "sub",
                            vec![s.get("loop")?.m("time", vec![])?, s.get("last_packet")?],
                        )?,
                    )?;

                    // Тап станции обрывается вместе с речью — хвоста тишины нет и конечная
                    // точка Vosk не наступает; без финализации теряется команда.
                    if (op("gt", vec![s.get("idle")?, v(0.8f64)])?.truth()?
                        && !(s.get("flushed")?.truth()?))
                    {
                        s.set("flushed", v(true))?;

                        match (match async {
                            s.set(
                                "text",
                                {
                                    let value = s
                                        .get("json")?
                                        .m("loads", vec![s.get("rec")?.m("FinalResult", vec![])?])?
                                        .m("get", vec![v("text")])?;
                                    if value.truth()? { value } else { v("") }
                                }
                                .m("lower", vec![])?,
                            )?;

                            let _ = s.get("rec")?.m("Reset", vec![])?;
                            let _ = io
                                .wait(s.get("endpoint")?.call(vec![s.get("text")?])?)
                                .await?;
                            Ok::<Flow, PyErr>(Flow::Next)
                        }
                        .await
                        {
                            Err(failure) if matches(&failure, s.get("Exception")?) => {
                                (|| -> Body {
                                    let _ = s.get("log")?.attr("warning")?.kw(
                                        vec![v("Vosk flush упал, recognizer сброшен")],
                                        vec![("exc_info", exception(&failure))],
                                    )?;
                                    match (match (|| -> Body {
                                        let _ = s.get("rec")?.m("Reset", vec![])?;
                                        Ok(Flow::Next)
                                    })() {
                                        Err(failure) if matches(&failure, s.get("Exception")?) => {
                                            (|| -> Body { Ok(Flow::Next) })()
                                        }
                                        value => value,
                                    })? {
                                        Flow::Next => {}
                                        other => return Ok(other),
                                    }
                                    return Ok(Flow::Continue);
                                    Ok(Flow::Next)
                                })()
                            }
                            value => value,
                        })? {
                            Flow::Next => {}
                            other => return Ok(other),
                        }
                    }
                    if (!(s.get("gap_reported")?.truth()?)
                        && op("gt", vec![s.get("idle")?, v(30i64)])?.truth()?)
                    {
                        s.set("gap_reported", v(true))?;

                        let _ = s.get("log")?.m(
                            "warning",
                            vec![
                                v("Нет аудио с колонки уже %.0f с — проверь mictap и сеть"),
                                s.get("idle")?,
                            ],
                        )?;
                    }
                    return Ok(Flow::Continue);
                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await
            }
            Err(failure) if matches(&failure, s.get("Exception")?) => {
                async {
                    s.set(
                        "recv_errors",
                        op("iadd", vec![s.get("recv_errors")?, v(1i64)])?,
                    )?;

                    if op("ge", vec![s.get("recv_errors")?, v(100i64)])?.truth()? {
                        let _ = s.get("log")?.m(
                            "error",
                            vec![
                                v("UDP recv мёртв: %d ошибок подряд, перезапуск по systemd"),
                                s.get("recv_errors")?,
                            ],
                        )?;
                        return Err(error(s.get("SystemExit")?.call(vec![v(1i64)])?));
                    }
                    let _ = io
                        .wait(s.get("asyncio")?.m("sleep", vec![v(0.05f64)])?)
                        .await?;
                    return Ok(Flow::Continue);
                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await
            }
            value => value,
        })? {
            Flow::Next => {}
            Flow::Continue => continue,
            Flow::Break => {
                break;
            }
            other => return Ok(other),
        }
        s.set("recv_errors", v(0i64))?;

        if (!(s.get("data")?.truth()?)
            || op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("data")?])?, v(4096i64)],
            )?
            .truth()?
            || (s.get("WAKE_SENDER_PREFIX")?.truth()?
                && !(s
                    .get("addr")?
                    .at(v(0i64))?
                    .m("startswith", vec![s.get("WAKE_SENDER_PREFIX")?])?
                    .truth()?)))
        {
            s.set("drops", op("iadd", vec![s.get("drops")?, v(1i64)])?)?;

            if op(
                "eq",
                vec![op("mod", vec![s.get("drops")?, v(1000i64)])?, v(1i64)],
            )?
            .truth()?
            {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Отброшено пакетов с микрофона: %d (последний от %s, %d байт)"),
                        s.get("drops")?,
                        s.get("addr")?.at(v(0i64))?,
                        s.get("len")?.call(vec![s.get("data")?])?,
                    ],
                )?;
            }
            continue;
        }
        s.set("now", s.get("loop")?.m("time", vec![])?)?;

        s.set("gap_reported", v(false))?;

        s.set("flushed", v(false))?;

        if op(
            "gt",
            vec![
                op("sub", vec![s.get("now")?, s.get("last_packet")?])?,
                v(1i64),
            ],
        )?
        .truth()?
        {
            let _ = s.get("log")?.m(
                "warning",
                vec![
                    v("перерыв поступления микрофона: %.2f с"),
                    op("sub", vec![s.get("now")?, s.get("last_packet")?])?,
                ],
            )?;
        }
        s.set("last_packet", s.get("now")?)?;

        if op(
            "le",
            vec![
                s.get("len")?.call(vec![s.get("segment")?])?,
                s.get("max_bytes")?,
            ],
        )?
        .truth()?
        {
            let _ = s.get("segment")?.m(
                "extend",
                vec![s.get("data")?.at(slice(
                    none(),
                    op(
                        "sub",
                        vec![
                            op("add", vec![s.get("max_bytes")?, v(1i64)])?,
                            s.get("len")?.call(vec![s.get("segment")?])?,
                        ],
                    )?,
                    none(),
                )?)?],
            )?;
        }
        match (match async {
            if s.get("rec")?
                .m("AcceptWaveform", vec![s.get("data")?])?
                .truth()?
            {
                let _ = io
                    .wait(s.get("endpoint")?.call(vec![{
                        let value = s
                            .get("json")?
                            .m("loads", vec![s.get("rec")?.m("Result", vec![])?])?
                            .m("get", vec![v("text")])?;
                        if value.truth()? { value } else { v("") }
                    }])?)
                    .await?;
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                let _ = s.get("log")?.attr("warning")?.kw(
                    vec![v("Vosk decode упал, recognizer сброшен")],
                    vec![("exc_info", exception(&failure))],
                )?;
                let _ = s.get("segment")?.m("clear", vec![])?;
                match (match (|| -> Body {
                    let _ = s.get("rec")?.m("Reset", vec![])?;
                    Ok(Flow::Next)
                })() {
                    Err(failure) if matches(&failure, s.get("Exception")?) => {
                        (|| -> Body { Ok(Flow::Next) })()
                    }
                    value => value,
                })? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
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
    Ok(Flow::Next)
}
