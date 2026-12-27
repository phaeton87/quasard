use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "asr._SileroVad___init__" => finish(handle_silerovad_init(s)),
        "asr._SileroVad_new_state" => finish(handle_silerovad_new_state(s)),
        "asr._SileroVad_probs" => finish(handle_silerovad_probs(s)),
        "asr._get_silero" => finish(handle_get_silero(s)),
        "asr.EndpointDetector___init__" => finish(handle_endpointdetector_init(s)),
        "asr.EndpointDetector_feed" => finish(handle_endpointdetector_feed(s)),
        "asr.EndpointDetector_mark_spotter_end" => {
            finish(handle_endpointdetector_mark_spotter_end(s))
        }
        "asr.EndpointDetector_has_speech" => finish(handle_endpointdetector_has_speech(s)),
        "asr.EndpointDetector_duration_ms" => finish(handle_endpointdetector_duration_ms(s)),
        "asr.EndpointDetector__last_voice" => finish(handle_endpointdetector_last_voice(s)),
        "asr.EndpointDetector_trailing_quiet_ms" => {
            finish(handle_endpointdetector_trailing_quiet_ms(s))
        }
        "asr.EndpointDetector_pause_marker" => finish(handle_endpointdetector_pause_marker(s)),
        "asr.EndpointDetector_is_end" => finish(handle_endpointdetector_is_end(s)),
        "asr.EndpointDetector__recover_quiet_speech" => {
            finish(handle_endpointdetector_recover_quiet_speech(s))
        }
        "asr.EndpointDetector__windows" => finish(handle_endpointdetector_windows(s)),
        "asr.EndpointDetector_tail_complete" => finish(handle_endpointdetector_tail_complete(s)),
        "asr.EndpointDetector_speech_only" => finish(handle_endpointdetector_speech_only(s)),
        "asr.Recognizer___init__" => finish(handle_recognizer_init(s)),
        "asr.Recognizer__load_cloud_state" => finish(handle_recognizer_load_cloud_state(s)),
        "asr.Recognizer__save_cloud_state" => finish(handle_recognizer_save_cloud_state(s)),
        "asr.Recognizer_load" => finish(handle_recognizer_load(s)),
        "asr.Recognizer__ensure_gigaam" => finish(handle_recognizer_ensure_gigaam(s)),
        "asr.Recognizer__transcribe_gigaam" => finish(handle_recognizer_transcribe_gigaam(s)),
        "asr.Recognizer__transcribe_local" => finish(handle_recognizer_transcribe_local(s)),
        "asr.Recognizer__transcribe_openai" => finish(handle_recognizer_transcribe_openai(s)),
        "asr.Recognizer__normalize" => finish(handle_recognizer_normalize(s)),
        "asr.Recognizer_local_variant" => finish(handle_recognizer_local_variant(s)),
        "asr.Recognizer_note_reply" => finish(handle_recognizer_note_reply(s)),
        "asr.Recognizer__recent_replies" => finish(handle_recognizer_recent_replies(s)),
        "asr.Recognizer_diagnostics" => finish(handle_recognizer_diagnostics(s)),
        "asr.Recognizer__result" => finish(handle_recognizer_result(s)),
        "asr.Recognizer__remote_text" => finish(handle_recognizer_remote_text(s)),
        "asr.Recognizer_transcribe_sync" => finish(handle_recognizer_transcribe_sync(s)),
        "asr.Recognizer__note_cloud_failure" => finish(handle_recognizer_note_cloud_failure(s)),
        "asr.Recognizer_can_prepare" => finish(handle_recognizer_can_prepare(s)),
        "asr.Recognizer_prepare_local" => task(io.clone(), handle_recognizer_prepare_local(s, io)),
        "asr.Recognizer_prepare_question" => {
            task(io.clone(), handle_recognizer_prepare_question(s, io))
        }
        "asr.Recognizer_transcribe" => task(io.clone(), handle_recognizer_transcribe(s, io)),
        "asr._quick_question" => finish(handle_quick_question(s)),
        "asr._clean_hallucinations" => finish(handle_clean_hallucinations(s)),
        "asr._is_russian" => finish(handle_is_russian(s)),
        "asr._usable_transcript" => finish(handle_usable_transcript(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_silerovad_init(s: Scope) -> Body {
    s.set("onnxruntime", s.import("onnxruntime", 0, "")?)?;
    s.set("opts", s.get("onnxruntime")?.m("SessionOptions", vec![])?)?;

    {
        let value = v(1i64);
        {
            let value = value.clone();
            s.get("opts")?.field("inter_op_num_threads", value)?;
        }
        {
            let value = value.clone();
            s.get("opts")?.field("intra_op_num_threads", value)?;
        }
    }
    {
        let value = v(4i64);
        s.get("opts")?.field("log_severity_level", value)?;
    }
    {
        let value = s.get("onnxruntime")?.attr("InferenceSession")?.kw(
            vec![s.get("str")?.call(vec![s.get("self")?.attr("MODEL")?])?],
            vec![
                ("providers", list(vec![v("CPUExecutionProvider")])?),
                ("sess_options", s.get("opts")?),
            ],
        )?;
        s.get("self")?.field("_session", value)?;
    }
    {
        let value = s.get("threading")?.m("Lock", vec![])?;
        s.get("self")?.field("_lock", value)?;
    }
    Ok(Flow::Next)
}

fn handle_silerovad_new_state(s: Scope) -> Body {
    return Ok(Flow::Return(dict(vec![
        (
            v("h"),
            s.get("np")?.attr("zeros")?.kw(
                vec![tuple(vec![v(1i64), v(1i64), v(128i64)])?],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?,
        ),
        (
            v("c"),
            s.get("np")?.attr("zeros")?.kw(
                vec![tuple(vec![v(1i64), v(1i64), v(128i64)])?],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?,
        ),
        (
            v("ctx"),
            s.get("np")?.attr("zeros")?.kw(
                vec![s.get("self")?.attr("CONTEXT")?],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?,
        ),
    ])?));
    Ok(Flow::Next)
}

fn handle_silerovad_probs(s: Scope) -> Body {
    s.set(
        "n",
        op(
            "floordiv",
            vec![
                s.get("len")?.call(vec![s.get("pcm")?])?,
                s.get("self")?.attr("WINDOW")?,
            ],
        )?,
    )?;

    if op("eq", vec![s.get("n")?, v(0i64)])?.truth()? {
        return Ok(Flow::Return(s.get("np")?.attr("zeros")?.kw(
            vec![v(0i64)],
            vec![("dtype", s.get("np")?.attr("float32")?)],
        )?));
    }
    s.set(
        "windows",
        s.get("np")?
            .attr("asarray")?
            .kw(
                vec![s.get("pcm")?.at(slice(
                    none(),
                    op("mul", vec![s.get("n")?, s.get("self")?.attr("WINDOW")?])?,
                    none(),
                )?)?],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?
            .m("reshape", vec![s.get("n")?, s.get("self")?.attr("WINDOW")?])?,
    )?;

    s.set(
        "prev",
        s.get("np")?.attr("concatenate")?.kw(
            vec![list(vec![
                s.get("state")?
                    .at(v("ctx"))?
                    .at(tuple(vec![none(), slice(none(), none(), none())?])?)?,
                s.get("windows")?.at(tuple(vec![
                    slice(none(), op("neg", vec![v(1i64)])?, none())?,
                    slice(
                        op("neg", vec![s.get("self")?.attr("CONTEXT")?])?,
                        none(),
                        none(),
                    )?,
                ])?)?,
            ])?],
            vec![("axis", v(0i64))],
        )?,
    )?;

    s.set(
        "batch",
        s.get("np")?.attr("concatenate")?.kw(
            vec![list(vec![s.get("prev")?, s.get("windows")?])?],
            vec![("axis", v(1i64))],
        )?,
    )?;

    {
        let manager = s.get("self")?.attr("_lock")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            {
                let [part0, part1, part2] = s
                    .get("self")?
                    .attr("_session")?
                    .m(
                        "run",
                        vec![
                            none(),
                            dict(vec![
                                (v("input"), s.get("batch")?),
                                (v("h"), s.get("state")?.at(v("h"))?),
                                (v("c"), s.get("state")?.at(v("c"))?),
                            ])?,
                        ],
                    )?
                    .unpack()?;
                s.set("out", part0)?;
                {
                    let value = part1;
                    s.get("state")?.put(v("h"), value)?;
                }
                {
                    let value = part2;
                    s.get("state")?.put(v("c"), value)?;
                }
            }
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
    {
        let value = s
            .get("windows")?
            .at(tuple(vec![
                op("neg", vec![v(1i64)])?,
                slice(
                    op("neg", vec![s.get("self")?.attr("CONTEXT")?])?,
                    none(),
                    none(),
                )?,
            ])?)?
            .m("copy", vec![])?;
        s.get("state")?.put(v("ctx"), value)?;
    }
    return Ok(Flow::Return(
        s.get("np")?
            .attr("asarray")?
            .kw(
                vec![s.get("out")?],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?
            .m("reshape", vec![op("neg", vec![v(1i64)])?])?
            .at(slice(none(), s.get("n")?, none())?)?,
    ));
    Ok(Flow::Next)
}

fn handle_get_silero(s: Scope) -> Body {
    if (s.get("_silero")?.is(none()) && !(s.get("_silero_failed")?.truth()?)) {
        match (match (|| -> Body {
            s.global("_silero", s.get("_SileroVad")?.call(vec![])?)?;

            Ok(Flow::Next)
        })() {
            Err(failure) if matches(&failure, s.get("Exception")?) => {
                s.set("e", exception(&failure))?;
                (|| -> Body {
                    let _ = s.get("log")?.m(
                        "warning",
                        vec![
                            v("Silero VAD недоступен (%s), использую энергетический VAD"),
                            s.get("e")?,
                        ],
                    )?;
                    s.global("_silero_failed", v(true))?;

                    Ok(Flow::Next)
                })()
            }
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
    }
    Ok(Flow::Return(s.get("_silero")?))
}

fn handle_endpointdetector_init(s: Scope) -> Body {
    {
        let value = s.get("cfg")?;
        s.get("self")?.field("cfg", value)?;
    }
    {
        let value = s.get("_get_silero")?.call(vec![])?;
        s.get("self")?.field("_silero", value)?;
    }
    {
        let value = {
            if s.get("core")?.truth()? {
                s.get("core")?.m("Endpoint", vec![])?
            } else {
                none()
            }
        };
        s.get("self")?.field("_endpoint", value)?;
    }
    {
        let value = list(vec![])?;
        s.get("self")?.field("_flags", value)?;
    }
    {
        let value = s.get("_SileroVad")?.attr("WINDOW")?;
        s.get("self")?.field("_win", value)?;
    }
    {
        let value = s.get("np")?.attr("zeros")?.kw(
            vec![v(0i64)],
            vec![("dtype", s.get("np")?.attr("float32")?)],
        )?;
        s.get("self")?.field("_audio", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("_done", value)?;
    }
    {
        let value = {
            if s.get("self")?.attr("_silero")?.truth()? {
                s.get("self")?.attr("_silero")?.m("new_state", vec![])?
            } else {
                none()
            }
        };
        s.get("self")?.field("_vad_state", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("speech_started", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("_realigned", value)?;
    }
    {
        let value = {
            if s.get("self")?.attr("_silero")?.truth()? {
                s.get("QuietSpeech")?.call(vec![
                    s.get("self")?.attr("_silero")?,
                    s.get("self")?.attr("cfg")?.attr("vad_threshold")?,
                ])?
            } else {
                none()
            }
        };
        s.get("self")?.field("_quiet", value)?;
    }
    Ok(Flow::Next)
}

fn handle_endpointdetector_feed(s: Scope) -> Body {
    if op("eq", vec![s.get("chunk")?.attr("size")?, v(0i64)])?.truth()? {
        return Ok(Flow::Return(none()));
    }
    {
        let value = s.get("np")?.m(
            "concatenate",
            vec![list(vec![s.get("self")?.attr("_audio")?, s.get("chunk")?])?],
        )?;
        s.get("self")?.field("_audio", value)?;
    }
    s.set(
        "n",
        op(
            "floordiv",
            vec![
                op(
                    "sub",
                    vec![
                        s.get("len")?.call(vec![s.get("self")?.attr("_audio")?])?,
                        s.get("self")?.attr("_done")?,
                    ],
                )?,
                s.get("self")?.attr("_win")?,
            ],
        )?,
    )?;

    if op("eq", vec![s.get("n")?, v(0i64)])?.truth()? {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "block",
        s.get("self")?.attr("_audio")?.at(slice(
            s.get("self")?.attr("_done")?,
            op(
                "add",
                vec![
                    s.get("self")?.attr("_done")?,
                    op("mul", vec![s.get("n")?, s.get("self")?.attr("_win")?])?,
                ],
            )?,
            none(),
        )?)?,
    )?;

    if !s.get("self")?.attr("_silero")?.is(none()) {
        s.set(
            "flags",
            op(
                "ge",
                vec![
                    s.get("self")?.attr("_silero")?.m(
                        "probs",
                        vec![s.get("block")?, s.get("self")?.attr("_vad_state")?],
                    )?,
                    s.get("self")?.attr("cfg")?.attr("vad_threshold")?,
                ],
            )?
            .m("tolist", vec![])?,
        )?;

        // Do not let the activation buffer count towards a quiet command.
        s.set(
            "skip",
            s.get("max")?.call(vec![
                v(0i64),
                op(
                    "sub",
                    vec![
                        s.get("self")?.attr("_start_window")?,
                        s.get("len")?.call(vec![s.get("self")?.attr("_flags")?])?,
                    ],
                )?,
            ])?,
        )?;

        if op("lt", vec![s.get("skip")?, s.get("n")?])?.truth()? {
            s.set(
                "extra",
                s.get("self")?.attr("_quiet")?.m(
                    "detect",
                    vec![s.get("block")?.at(slice(
                        op("mul", vec![s.get("skip")?, s.get("self")?.attr("_win")?])?,
                        none(),
                        none(),
                    )?)?],
                )?,
            )?;

            for item in s
                .get("enumerate")?
                .call(vec![s.get("extra")?, s.get("skip")?])?
                .items()?
            {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("i", part0)?;
                    s.set("heard", part1)?;
                }
                {
                    let value = op(
                        "ior",
                        vec![s.get("flags")?.at(s.get("i")?)?, s.get("heard")?],
                    )?;
                    s.get("flags")?.put(s.get("i")?, value)?;
                }
            }
        }
    } else {
        s.set(
            "w",
            s.get("block")?
                .m("reshape", vec![s.get("n")?, s.get("self")?.attr("_win")?])?,
        )?;

        s.set(
            "rms",
            s.get("np")?.m(
                "sqrt",
                vec![op(
                    "add",
                    vec![
                        s.get("np")?.attr("mean")?.kw(
                            vec![op("mul", vec![s.get("w")?, s.get("w")?])?],
                            vec![("axis", v(1i64))],
                        )?,
                        v(1e-12f64),
                    ],
                )?],
            )?,
        )?;

        s.set(
            "flags",
            op(
                "gt",
                vec![
                    op(
                        "mul",
                        vec![v(20i64), s.get("np")?.m("log10", vec![s.get("rms")?])?],
                    )?,
                    s.get("self")?.attr("cfg")?.attr("vad_energy_db")?,
                ],
            )?
            .m("tolist", vec![])?,
        )?;
    }
    {
        let value = op(
            "iadd",
            vec![
                s.get("self")?.attr("_done")?,
                op("mul", vec![s.get("n")?, s.get("self")?.attr("_win")?])?,
            ],
        )?;
        s.get("self")?.field("_done", value)?;
    }
    if !s.get("self")?.attr("_endpoint")?.is(none()) {
        s.set(
            "skip",
            s.get("max")?.call(vec![
                v(0i64),
                op(
                    "sub",
                    vec![
                        s.get("self")?.attr("_start_window")?,
                        s.get("len")?.call(vec![s.get("self")?.attr("_flags")?])?,
                    ],
                )?,
            ])?,
        )?;

        {
            let value = s
                .get("self")?
                .attr("_endpoint")?
                .m("feed", vec![s.get("flags")?, s.get("skip")?])?;
            s.get("self")?.field("speech_started", value)?;
        }
    }
    let _ = s
        .get("self")?
        .attr("_flags")?
        .m("extend", vec![s.get("flags")?])?;
    if !s.get("self")?.attr("_endpoint")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    // речь считается начавшейся после ~100 мс подряд (не считая фразы активации)
    if !(s.get("self")?.attr("speech_started")?.truth()?) {
        s.set("run", v(0i64))?;

        for item in s
            .get("self")?
            .attr("_flags")?
            .at(slice(
                s.get("self")?.attr("_start_window")?,
                none(),
                none(),
            )?)?
            .items()?
        {
            s.set("f", item?)?;
            s.set("run", {
                if s.get("f")?.truth()? {
                    op("add", vec![s.get("run")?, v(1i64)])?
                } else {
                    v(0i64)
                }
            })?;

            if op("ge", vec![s.get("run")?, v(3i64)])?.truth()? {
                {
                    let value = v(true);
                    s.get("self")?.field("speech_started", value)?;
                }
                break;
            }
        }
    }
    Ok(Flow::Next)
}

// Станция прислала streamcontrol action=2: до этого шёл 2-секундный буфер с «Алиса».
fn handle_endpointdetector_mark_spotter_end(s: Scope) -> Body {
    {
        let value = op(
            "add",
            vec![
                op(
                    "neg",
                    vec![op(
                        "floordiv",
                        vec![
                            op(
                                "neg",
                                vec![s.get("len")?.call(vec![s.get("self")?.attr("_audio")?])?],
                            )?,
                            s.get("self")?.attr("_win")?,
                        ],
                    )?],
                )?,
                s.get("self")?.attr("SPOTTER_TAIL")?,
            ],
        )?;
        s.get("self")?.field("_start_window", value)?;
    }
    if s.get("core")?.truth()? {
        {
            let value = s.get("core")?.m("Endpoint", vec![])?;
            s.get("self")?.field("_endpoint", value)?;
        }
    }
    {
        let value = v(false);
        s.get("self")?.field("speech_started", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("_realigned", value)?;
    }
    {
        let value = {
            if s.get("self")?.attr("_silero")?.truth()? {
                s.get("QuietSpeech")?.call(vec![
                    s.get("self")?.attr("_silero")?,
                    s.get("self")?.attr("cfg")?.attr("vad_threshold")?,
                ])?
            } else {
                none()
            }
        };
        s.get("self")?.field("_quiet", value)?;
    }
    Ok(Flow::Next)
}

// Есть ли хоть какие-то окна речи — тихая речь ниже порога не потеряется.
fn handle_endpointdetector_has_speech(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("any")?.call(vec![
        s.get("self")?.attr("_flags")?.at(slice(
            s.get("self")?.attr("_start_window")?,
            none(),
            none(),
        )?)?,
    ])?));
    Ok(Flow::Next)
}

fn handle_endpointdetector_duration_ms(s: Scope) -> Body {
    return Ok(Flow::Return(op(
        "floordiv",
        vec![
            op(
                "mul",
                vec![
                    op(
                        "mul",
                        vec![
                            s.get("max")?.call(vec![
                                v(0i64),
                                op(
                                    "sub",
                                    vec![
                                        s.get("len")?.call(vec![s.get("self")?.attr("_flags")?])?,
                                        s.get("self")?.attr("_start_window")?,
                                    ],
                                )?,
                            ])?,
                            s.get("self")?.attr("_win")?,
                        ],
                    )?,
                    v(1000i64),
                ],
            )?,
            s.get("ASR_RATE")?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_endpointdetector_last_voice(s: Scope) -> Body {
    if !(s.get("self")?.attr("speech_started")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set("hints", {
        if s.get("self")?.attr("_quiet")?.truth()? {
            s.get("self")?.attr("_quiet")?.attr("hints")?
        } else {
            tuple(vec![])?
        }
    })?;

    if s.get("core")?.truth()? {
        return Ok(Flow::Return(s.get("core")?.m(
            "last_voice",
            vec![
                s.get("self")?.attr("_flags")?,
                s.get("self")?.attr("_start_window")?,
                s.get("hints")?,
            ],
        )?));
    }
    for item in s
        .get("range")?
        .call(vec![
            op(
                "sub",
                vec![
                    s.get("len")?.call(vec![s.get("self")?.attr("_flags")?])?,
                    v(1i64),
                ],
            )?,
            op("sub", vec![s.get("self")?.attr("_start_window")?, v(1i64)])?,
            op("neg", vec![v(1i64)])?,
        ])?
        .items()?
    {
        s.set("index", item?)?;
        if (s
            .get("self")?
            .attr("_flags")?
            .at(s.get("index")?)?
            .truth()?
            || (s.get("hints")?.truth()?
                && s.get("hints")?
                    .at(op(
                        "sub",
                        vec![s.get("index")?, s.get("self")?.attr("_start_window")?],
                    )?)?
                    .truth()?))
        {
            return Ok(Flow::Return(s.get("index")?));
        }
    }
    Ok(Flow::Return(none()))
}

// Длительность тишины по разметке звука, без сетевой задержки.
fn handle_endpointdetector_trailing_quiet_ms(s: Scope) -> Body {
    s.set("last", s.get("self")?.m("_last_voice", vec![])?)?;

    if !s.get("last")?.is(none()) {
        return Ok(Flow::Return(op(
            "floordiv",
            vec![
                op(
                    "mul",
                    vec![
                        op(
                            "mul",
                            vec![
                                op(
                                    "sub",
                                    vec![
                                        op(
                                            "sub",
                                            vec![
                                                s.get("len")?
                                                    .call(vec![s.get("self")?.attr("_flags")?])?,
                                                s.get("last")?,
                                            ],
                                        )?,
                                        v(1i64),
                                    ],
                                )?,
                                s.get("self")?.attr("_win")?,
                            ],
                        )?,
                        v(1000i64),
                    ],
                )?,
                s.get("ASR_RATE")?,
            ],
        )?));
    }
    Ok(Flow::Return(none()))
}

// Граница уверенной речи с учётом тихих слогов. Не завершает запись.
fn handle_endpointdetector_pause_marker(s: Scope) -> Body {
    s.set("last", s.get("self")?.m("_last_voice", vec![])?)?;

    if (!s.get("last")?.is(none())
        && op(
            "lt",
            vec![
                s.get("self")?.attr("duration_ms")?,
                s.get("self")?.attr("cfg")?.attr("max_utterance_ms")?,
            ],
        )?
        .truth()?)
    {
        if op(
            "ge",
            vec![
                op(
                    "mul",
                    vec![
                        op(
                            "mul",
                            vec![
                                op(
                                    "sub",
                                    vec![
                                        op(
                                            "sub",
                                            vec![
                                                s.get("len")?
                                                    .call(vec![s.get("self")?.attr("_flags")?])?,
                                                s.get("last")?,
                                            ],
                                        )?,
                                        v(1i64),
                                    ],
                                )?,
                                s.get("self")?.attr("_win")?,
                            ],
                        )?,
                        v(1000i64),
                    ],
                )?,
                op("mul", vec![v(320i64), s.get("ASR_RATE")?])?,
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(tuple(vec![
                s.get("self")?.attr("_start_window")?,
                s.get("last")?,
            ])?));
        }
    }
    Ok(Flow::Return(none()))
}

fn handle_endpointdetector_is_end(s: Scope) -> Body {
    s.set(
        "ms_per",
        op(
            "truediv",
            vec![
                op("mul", vec![s.get("self")?.attr("_win")?, v(1000i64)])?,
                s.get("ASR_RATE")?,
            ],
        )?,
    )?;

    if !s.get("self")?.attr("_endpoint")?.is(none()) {
        return Ok(Flow::Return(s.get("self")?.attr("_endpoint")?.m(
            "finished",
            vec![
                s.get("self")?.attr("duration_ms")?,
                s.get("self")?.attr("cfg")?.attr("max_utterance_ms")?,
                s.get("self")?.attr("cfg")?.attr("no_speech_timeout_ms")?,
                s.get("int")?.call(vec![op(
                    "truediv",
                    vec![
                        s.get("self")?.attr("cfg")?.attr("vad_silence_ms")?,
                        s.get("ms_per")?,
                    ],
                )?])?,
            ],
        )?));
    }
    if op(
        "ge",
        vec![
            s.get("self")?.attr("duration_ms")?,
            s.get("self")?.attr("cfg")?.attr("max_utterance_ms")?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v(true)));
    }
    if !(s.get("self")?.attr("speech_started")?.truth()?) {
        return Ok(Flow::Return(op(
            "ge",
            vec![
                s.get("self")?.attr("duration_ms")?,
                s.get("self")?.attr("cfg")?.attr("no_speech_timeout_ms")?,
            ],
        )?));
    }
    s.set(
        "need",
        s.get("int")?.call(vec![op(
            "truediv",
            vec![
                s.get("self")?.attr("cfg")?.attr("vad_silence_ms")?,
                s.get("ms_per")?,
            ],
        )?])?,
    )?;

    s.set(
        "tail",
        s.get("self")?.attr("_flags")?.at(slice(
            op("neg", vec![s.get("need")?])?,
            none(),
            none(),
        )?)?,
    )?;

    return Ok(Flow::Return({
        let value = op(
            "ge",
            vec![s.get("len")?.call(vec![s.get("tail")?])?, s.get("need")?],
        )?;
        if !value.truth()? {
            value
        } else {
            v(!(s.get("any")?.call(vec![s.get("tail")?])?.truth()?))
        }
    }));
    Ok(Flow::Next)
}

// At finalization only, recheck weak evidence between 32 ms boundaries.
fn handle_endpointdetector_recover_quiet_speech(s: Scope) -> Body {
    if (!(s.get("self")?.attr("_quiet")?.truth()?)
        || s.get("self")?.m("has_speech", vec![])?.truth()?
        || op(
            "lt",
            vec![
                s.get("sum")?
                    .call(vec![s.get("self")?.attr("_quiet")?.attr("hints")?])?,
                v(2i64),
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("start", s.get("self")?.attr("_start_window")?)?;

    s.set(
        "n",
        op(
            "sub",
            vec![
                op(
                    "sub",
                    vec![
                        s.get("len")?.call(vec![s.get("self")?.attr("_flags")?])?,
                        s.get("start")?,
                    ],
                )?,
                v(1i64),
            ],
        )?,
    )?;

    if op("lt", vec![s.get("n")?, v(3i64)])?.truth()? {
        return Ok(Flow::Return(none()));
    }
    // A vowel split across frames can lose its acoustic support before
    // the probability peaks. Retry once with fresh state after the wake
    // tail, moving the boundaries 16 ms. Same PCM, gain and thresholds.
    s.set(
        "offset",
        op(
            "add",
            vec![
                op("mul", vec![s.get("start")?, s.get("self")?.attr("_win")?])?,
                op("floordiv", vec![s.get("self")?.attr("_win")?, v(2i64)])?,
            ],
        )?,
    )?;

    s.set(
        "retry",
        s.get("QuietSpeech")?.call(vec![
            s.get("self")?.attr("_silero")?,
            s.get("self")?.attr("cfg")?.attr("vad_threshold")?,
        ])?,
    )?;

    s.set(
        "matches",
        s.get("retry")?.m(
            "detect",
            vec![s.get("self")?.attr("_audio")?.at(slice(
                s.get("offset")?,
                op(
                    "add",
                    vec![
                        s.get("offset")?,
                        op("mul", vec![s.get("n")?, s.get("self")?.attr("_win")?])?,
                    ],
                )?,
                none(),
            )?)?],
        )?,
    )?;

    if !(s.get("any")?.call(vec![s.get("matches")?])?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    {
        let value = v(true);
        s.get("self")?.field("_realigned", value)?;
    }
    // Each shifted frame overlaps two originals. Preserve both edges,
    // including a quiet negation before a verb, for the existing trimmer.
    for item in s
        .get("enumerate")?
        .call(vec![s.get("zip")?.call(vec![
            s.get("matches")?,
            s.get("retry")?.attr("hints")?,
        ])?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            {
                let [part0, part1] = part1.unpack()?;
                s.set("hit", part0)?;
                s.set("hint", part1)?;
            }
        }
        if s.get("hit")?.truth()? {
            {
                let value = list(vec![v(true), v(true)])?;
                s.get("self")?.attr("_flags")?.put(
                    slice(
                        op("add", vec![s.get("start")?, s.get("i")?])?,
                        op(
                            "add",
                            vec![op("add", vec![s.get("start")?, s.get("i")?])?, v(2i64)],
                        )?,
                        none(),
                    )?,
                    value,
                )?;
            }
        }
        if s.get("hint")?.truth()? {
            {
                let value = list(vec![v(true), v(true)])?;
                s.get("self")?.attr("_quiet")?.attr("hints")?.put(
                    slice(s.get("i")?, op("add", vec![s.get("i")?, v(2i64)])?, none())?,
                    value,
                )?;
            }
        }
    }
    Ok(Flow::Next)
}

fn handle_endpointdetector_windows(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("max")?.call(vec![
        v(1i64),
        op(
            "floordiv",
            vec![
                op(
                    "floordiv",
                    vec![
                        op("mul", vec![s.get("ms")?, s.get("ASR_RATE")?])?,
                        v(1000i64),
                    ],
                )?,
                s.get("self")?.attr("_win")?,
            ],
        )?,
    ])?));
    Ok(Flow::Next)
}

// Further silence won't lengthen speech_only. Still compare all samples at the endpoint.
fn handle_endpointdetector_tail_complete(s: Scope) -> Body {
    s.set(
        "pad",
        s.get("self")?
            .m("_windows", vec![s.get("self")?.attr("PAD_MS")?])?,
    )?;

    s.set(
        "gap",
        s.get("self")?
            .m("_windows", vec![s.get("self")?.attr("MAX_GAP_MS")?])?,
    )?;

    return Ok(Flow::Return(op(
        "ge",
        vec![
            op(
                "sub",
                vec![
                    op(
                        "sub",
                        vec![
                            s.get("len")?.call(vec![s.get("self")?.attr("_flags")?])?,
                            s.get("marker")?.at(v(1i64))?,
                        ],
                    )?,
                    v(1i64),
                ],
            )?,
            op("add", vec![s.get("pad")?, s.get("gap")?])?,
        ],
    )?));
    Ok(Flow::Next)
}

// Вырезает тишину по разметке VAD: обрезает края и сжимает длинные паузы.
//
// Модели меньше работы, а в паузах не появляются «призрачные» слова.
fn handle_endpointdetector_speech_only(s: Scope) -> Body {
    let _ = s.get("self")?.m("_recover_quiet_speech", vec![])?;
    // A stray positive on a continuous electronic tone is insufficient.
    // Never override a sustained detection or include the wake buffer.
    if (s.get("self")?.attr("_quiet")?.truth()?
        && !(s.get("self")?.attr("speech_started")?.truth()?)
        && s.get("self")?.m("has_speech", vec![])?.truth()?)
    {
        s.set(
            "samples",
            s.get("self")?.attr("_audio")?.at(slice(
                op(
                    "mul",
                    vec![
                        s.get("self")?.attr("_start_window")?,
                        s.get("self")?.attr("_win")?,
                    ],
                )?,
                s.get("self")?.attr("_done")?,
                none(),
            )?)?,
        )?;

        if s.get("continuous_tone")?
            .call(vec![s.get("samples")?.m(
                "reshape",
                vec![op("neg", vec![v(1i64)])?, s.get("self")?.attr("_win")?],
            )?])?
            .truth()?
        {
            {
                let value = op(
                    "mul",
                    vec![
                        list(vec![v(false)])?,
                        op(
                            "floordiv",
                            vec![
                                s.get("len")?.call(vec![s.get("samples")?])?,
                                s.get("self")?.attr("_win")?,
                            ],
                        )?,
                    ],
                )?;
                s.get("self")?.attr("_flags")?.put(
                    slice(s.get("self")?.attr("_start_window")?, none(), none())?,
                    value,
                )?;
            }
        }
    }
    // Short replies recovered only by the shifted detector can lose
    // consonants when trimmed. Keep the original short clip intact, but
    // never bypass trimming of the station's wake buffer or long silence.
    if (s.get("self")?.attr("_realigned")?.truth()?
        && !(s.get("self")?.attr("_start_window")?.truth()?)
        && op(
            "le",
            vec![
                s.get("len")?.call(vec![s.get("pcm")?])?,
                op("mul", vec![v(3i64), s.get("ASR_RATE")?])?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(s.get("pcm")?));
    }
    // At low volume, the first confident vowel can follow an entire
    // short word («не»). Keep its lead-in and soft syllables in pauses.
    if s.get("core")?.truth()? {
        s.set("hints", {
            if (s.get("self")?.attr("_quiet")?.truth()?
                && s.get("self")?.m("has_speech", vec![])?.truth()?)
            {
                s.get("self")?.attr("_quiet")?.attr("hints")?
            } else {
                tuple(vec![])?
            }
        })?;

        s.set(
            "ranges",
            s.get("core")?.m(
                "speech_ranges",
                vec![
                    s.get("self")?.attr("_flags")?,
                    s.get("self")?.attr("_start_window")?,
                    s.get("hints")?,
                    s.get("self")?.m("_windows", vec![s.get("pad_ms")?])?,
                    s.get("self")?.m("_windows", vec![s.get("max_gap_ms")?])?,
                    s.get("self")?.attr("_win")?,
                    s.get("len")?.call(vec![s.get("pcm")?])?,
                ],
            )?,
        )?;

        if op(
            "eq",
            vec![
                s.get("ranges")?,
                list(vec![tuple(vec![
                    v(0i64),
                    s.get("len")?.call(vec![s.get("pcm")?])?,
                ])?])?,
            ],
        )?
        .truth()?
        {
            // The preview must never share a mutable buffer with the decoder.
            return Ok(Flow::Return(s.get("pcm")?.m("copy", vec![])?));
        }
        return Ok(Flow::Return(s.get("np")?.m(
            "concatenate",
            vec![{
                let source = s.get("ranges")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    {
                        let [part0, part1] = item?.unpack()?;
                        s.set("a", part0)?;
                        s.set("b", part1)?;
                    }
                    out.m(
                        "append",
                        vec![s.get("pcm")?.at(slice(s.get("a")?, s.get("b")?, none())?)?],
                    )?;
                }
                out
            }],
        )?));
    }
    s.set(
        "flags",
        s.get("np")?.attr("array")?.kw(
            vec![s.get("self")?.attr("_flags")?],
            vec![("dtype", s.get("bool")?)],
        )?,
    )?;

    if !(s.get("flags")?.m("any", vec![])?.truth()?) {
        return Ok(Flow::Return(s.get("pcm")?));
    }
    if (s.get("self")?.attr("_quiet")?.truth()?
        && s.get("self")?.attr("_quiet")?.attr("hints")?.truth()?
        && s.get("self")?.m("has_speech", vec![])?.truth()?)
    {
        // A quiet first word (especially a negation) must survive even when
        // only the second half of a sentence was strong enough to trigger VAD.
        {
            let value = op(
                "ior",
                vec![
                    s.get("flags")?.at(slice(
                        s.get("self")?.attr("_start_window")?,
                        none(),
                        none(),
                    )?)?,
                    s.get("self")?.attr("_quiet")?.attr("hints")?,
                ],
            )?;
            s.get("flags")?.put(
                slice(s.get("self")?.attr("_start_window")?, none(), none())?,
                value,
            )?;
        }
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("self")?.attr("_win")?,
            s.get("self")?.m("_windows", vec![s.get("pad_ms")?])?,
        ])?
        .unpack()?;
        s.set("win", part0)?;
        s.set("pad", part1)?;
    }
    s.set("keep", s.get("flags")?.m("copy", vec![])?)?;

    for item in s
        .get("range")?
        .call(vec![v(1i64), op("add", vec![s.get("pad")?, v(1i64)])?])?
        .items()?
    {
        s.set("shift", item?)?;
        {
            let value = op(
                "ior",
                vec![
                    s.get("keep")?.at(slice(s.get("shift")?, none(), none())?)?,
                    s.get("flags")?.at(slice(
                        none(),
                        op("neg", vec![s.get("shift")?])?,
                        none(),
                    )?)?,
                ],
            )?;
            s.get("keep")?
                .put(slice(s.get("shift")?, none(), none())?, value)?;
        }
        {
            let value = op(
                "ior",
                vec![
                    s.get("keep")?
                        .at(slice(none(), op("neg", vec![s.get("shift")?])?, none())?)?,
                    s.get("flags")?
                        .at(slice(s.get("shift")?, none(), none())?)?,
                ],
            )?;
            s.get("keep")?.put(
                slice(none(), op("neg", vec![s.get("shift")?])?, none())?,
                value,
            )?;
        }
    }
    s.set(
        "max_gap",
        s.get("self")?.m("_windows", vec![s.get("max_gap_ms")?])?,
    )?;

    {
        let [part0, part1] = tuple(vec![list(vec![])?, v(0i64)])?.unpack()?;
        s.set("out", part0)?;
        s.set("gap", part1)?;
    }
    for item in s.get("enumerate")?.call(vec![s.get("keep")?])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("k", part1)?;
        }
        s.set("gap", {
            if s.get("k")?.truth()? {
                v(0i64)
            } else {
                op("add", vec![s.get("gap")?, v(1i64)])?
            }
        })?;

        if (s.get("k")?.truth()? || op("le", vec![s.get("gap")?, s.get("max_gap")?])?.truth()?) {
            let _ = s.get("out")?.m(
                "append",
                vec![s.get("pcm")?.at(slice(
                    op("mul", vec![s.get("i")?, s.get("win")?])?,
                    op(
                        "mul",
                        vec![op("add", vec![s.get("i")?, v(1i64)])?, s.get("win")?],
                    )?,
                    none(),
                )?)?],
            )?;
        }
    }
    let _ = s.get("out")?.m(
        "append",
        vec![{
            if s.get("keep")?.at(op("neg", vec![v(1i64)])?)?.truth()? {
                s.get("pcm")?.at(slice(
                    op(
                        "mul",
                        vec![s.get("len")?.call(vec![s.get("flags")?])?, s.get("win")?],
                    )?,
                    none(),
                    none(),
                )?)?
            } else {
                s.get("pcm")?.at(slice(none(), v(0i64), none())?)?
            }
        }],
    )?;
    return Ok(Flow::Return({
        if s.get("out")?.truth()? {
            s.get("np")?.m("concatenate", vec![s.get("out")?])?
        } else {
            s.get("pcm")?
        }
    }));
    Ok(Flow::Next)
}

fn handle_recognizer_init(s: Scope) -> Body {
    {
        let value = s.get("cfg")?;
        s.get("self")?.field("cfg", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("_model", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("_local_ready", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("last_decode", value)?;
    }
    {
        let value = s.get("deque")?.kw(vec![], vec![("maxlen", v(20i64))])?;
        s.get("self")?.field("_reply_times", value)?;
    }
    {
        let value = s.get("threading")?.m("Lock", vec![])?;
        s.get("self")?.field("_model_load_lock", value)?;
    }
    {
        let value = s.get("threading")?.m("Lock", vec![])?;
        s.get("self")?.field("_lock", value)?;
    }
    {
        let value = v(0.0f64);
        s.get("self")?.field("_cloud_down_until", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("_cloud_429s", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("_cloud_slow", value)?;
    }
    {
        let value = {
            if (s.get("state_dir")?.truth()?
                && op("eq", vec![s.get("cfg")?.attr("engine")?, v("openai")])?.truth()?)
            {
                s.get("os")?
                    .attr("path")?
                    .m("join", vec![s.get("state_dir")?, v("asr_cloud.json")])?
            } else {
                none()
            }
        };
        s.get("self")?.field("_state_path", value)?;
    }
    let _ = s.get("self")?.m("_load_cloud_state", vec![])?;
    Ok(Flow::Next)
}

// Пауза облачного ASR переживает рестарт: иначе после каждого деплоя
// первая же фраза снова долбит выключенный облачный тариф.
fn handle_recognizer_load_cloud_state(s: Scope) -> Body {
    if !(s.get("self")?.attr("_state_path")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    match (match (|| -> Body {
        {
            let manager = s.get("open")?.kw(
                vec![s.get("self")?.attr("_state_path")?],
                vec![("encoding", v("utf-8"))],
            )?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                s.set("f", entered)?;
                s.set("data", s.get("json")?.m("load", vec![s.get("f")?])?)?;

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
        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("OSError")?, s.get("ValueError")?])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(none())) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    s.set(
        "remain",
        op(
            "sub",
            vec![
                s.get("float")?.call(vec![{
                    let value = s.get("data")?.m("get", vec![v("until"), v(0i64)])?;
                    if value.truth()? { value } else { v(0i64) }
                }])?,
                s.get("time")?.m("time", vec![])?,
            ],
        )?,
    )?;

    if op("le", vec![s.get("remain")?, v(0i64)])?.truth()? {
        return Ok(Flow::Return(none()));
    }
    {
        let value = op(
            "add",
            vec![s.get("time")?.m("monotonic", vec![])?, s.get("remain")?],
        )?;
        s.get("self")?.field("_cloud_down_until", value)?;
    }
    {
        let value = s.get("int")?.call(vec![{
            let value = s.get("data")?.m("get", vec![v("n429"), v(0i64)])?;
            if value.truth()? { value } else { v(0i64) }
        }])?;
        s.get("self")?.field("_cloud_429s", value)?;
    }
    {
        let value = s.get("int")?.call(vec![{
            let value = s.get("data")?.m("get", vec![v("nslow"), v(0i64)])?;
            if value.truth()? { value } else { v(0i64) }
        }])?;
        s.get("self")?.field("_cloud_slow", value)?;
    }
    Ok(Flow::Next)
}

fn handle_recognizer_save_cloud_state(s: Scope) -> Body {
    if !(s.get("self")?.attr("_state_path")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "data",
        dict(vec![
            (
                v("until"),
                op(
                    "add",
                    vec![
                        s.get("time")?.m("time", vec![])?,
                        op(
                            "sub",
                            vec![
                                s.get("self")?.attr("_cloud_down_until")?,
                                s.get("time")?.m("monotonic", vec![])?,
                            ],
                        )?,
                    ],
                )?,
            ),
            (v("n429"), s.get("self")?.attr("_cloud_429s")?),
            (v("nslow"), s.get("self")?.attr("_cloud_slow")?),
        ])?,
    )?;

    s.set(
        "tmp",
        op("add", vec![s.get("self")?.attr("_state_path")?, v(".tmp")])?,
    )?;

    match (match (|| -> Body {
        {
            let manager = s
                .get("open")?
                .kw(vec![s.get("tmp")?, v("w")], vec![("encoding", v("utf-8"))])?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                s.set("f", entered)?;
                let _ = s
                    .get("json")?
                    .m("dump", vec![s.get("data")?, s.get("f")?])?;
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
        let _ = s.get("os")?.m(
            "replace",
            vec![s.get("tmp")?, s.get("self")?.attr("_state_path")?],
        )?;
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("OSError")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![v("Состояние облачного ASR не записано: %s"), s.get("exc")?],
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

fn handle_recognizer_load(s: Scope) -> Body {
    let _ = s.get("_get_silero")?.call(vec![])?;
    if (op(
        "eq",
        vec![s.get("self")?.attr("cfg")?.attr("engine")?, v("openai")],
    )?
    .truth()?
        && !(s.get("self")?.attr("cfg")?.attr("preload_local")?.truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    let _ = s.get("self")?.m("_ensure_gigaam", vec![])?;
    Ok(Flow::Next)
}

fn handle_recognizer_ensure_gigaam(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("_model_load_lock")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            if !s.get("self")?.attr("_model")?.is(none()) {
                return Ok(Flow::Return(none()));
            }
            s.set("gigaam", s.import("gigaam", 0, "")?)?;
            s.set("torch", s.import("torch", 0, "")?)?;
            s.set("name", {
                if op(
                    "eq",
                    vec![s.get("self")?.attr("cfg")?.attr("engine")?, v("gigaam")],
                )?
                .truth()?
                {
                    s.get("self")?.attr("cfg")?.attr("model")?
                } else {
                    s.get("self")?.attr("cfg")?.attr("local_model")?
                }
            })?;

            s.set("device", {
                if op(
                    "ne",
                    vec![s.get("self")?.attr("cfg")?.attr("device")?, v("auto")],
                )?
                .truth()?
                {
                    s.get("self")?.attr("cfg")?.attr("device")?
                } else {
                    {
                        if s.get("torch")?
                            .attr("cuda")?
                            .m("is_available", vec![])?
                            .truth()?
                        {
                            v("cuda")
                        } else {
                            v("cpu")
                        }
                    }
                }
            })?;

            let _ = s.get("log")?.m(
                "info",
                vec![
                    v("Загрузка GigaAM '%s' (device=%s)..."),
                    s.get("name")?,
                    s.get("device")?,
                ],
            )?;
            s.set("compact", {
                let value = s.get("self")?.attr("cfg")?.attr("compact_weights")?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = op("eq", vec![s.get("device")?, v("cpu")])?;
                        if !value.truth()? {
                            value
                        } else {
                            op("eq", vec![s.get("name")?, v("v3_e2e_rnnt")])?
                        }
                    }
                }
            })?;

            if (s.get("compact")?.truth()?
                && s.get("self")?
                    .attr("cfg")?
                    .attr("direct_weights")?
                    .truth()?)
            {
                match (match (|| -> Body {
                    s.set("load_direct", s.import("asr_weights", 1, "load_direct")?)?;
                    {
                        let [part0, part1] = s.get("load_direct")?.call(vec![])?.unpack()?;
                        {
                            let value = part0;
                            s.get("self")?.field("_model", value)?;
                        }
                        s.set("saved", part1)?;
                    }
                    let _ = s.get("self")?.m(
                        "_transcribe_gigaam",
                        vec![s.get("np")?.attr("zeros")?.kw(
                            vec![s.get("ASR_RATE")?],
                            vec![("dtype", s.get("np")?.attr("float32")?)],
                        )?],
                    )?;
                    Ok(Flow::Next)
                })() {
                    Err(failure) if matches(&failure, s.get("Exception")?) => {
                        s.set("exc", exception(&failure))?;
                        (|| -> Body {
                            {
                                let value = none();
                                s.get("self")?.field("_model", value)?;
                            }
                            let _ = s.get("log")?.m(
                                "warning",
                                vec![
                                    v("GigaAM: прямое чтение недоступно (%s), штатная загрузка"),
                                    s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                                ],
                            )?;
                            Ok(Flow::Next)
                        })()
                    }
                    Ok(Flow::Next) => (|| -> Body {
                        {
                            let value = v(true);
                            s.get("self")?.field("_local_ready", value)?;
                        }
                        let _ = s.get("log")?.m(
                            "info",
                            vec![
                                v("GigaAM загружен, экономия на хранении весов %.1f МиБ, mmap"),
                                op(
                                    "truediv",
                                    vec![s.get("saved")?, op("pow", vec![v(2i64), v(20i64)])?],
                                )?,
                            ],
                        )?;
                        Ok(Flow::Return(none()))
                    })(),
                    value => value,
                })? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            }
            for item in {
                if s.get("compact")?.truth()? {
                    tuple(vec![v(true), v(false)])?
                } else {
                    tuple(vec![v(false)])?
                }
            }
            .items()?
            {
                s.set("pack", item?)?;
                {
                    let value = s
                        .get("gigaam")?
                        .attr("load_model")?
                        .kw(vec![s.get("name")?], vec![("device", s.get("device")?)])?;
                    s.get("self")?.field("_model", value)?;
                }
                match (match (|| -> Body {
                    s.set("saved", v(0i64))?;

                    if s.get("pack")?.truth()? {
                        s.set(
                            "compact_encoder",
                            s.import("asr_weights", 1, "compact_encoder")?,
                        )?;
                        s.set(
                            "saved",
                            s.get("compact_encoder")?
                                .call(vec![s.get("self")?.attr("_model")?])?,
                        )?;
                    }
                    let _ = s.get("self")?.m(
                        "_transcribe_gigaam",
                        vec![s.get("np")?.attr("zeros")?.kw(
                            vec![s.get("ASR_RATE")?],
                            vec![("dtype", s.get("np")?.attr("float32")?)],
                        )?],
                    )?;
                    Ok(Flow::Next)
                })() {
                    Err(failure) if matches(&failure, s.get("Exception")?) => {
                        s.set("exc", exception(&failure))?;
                        (|| -> Body {
                            {
                                let value = none();
                                s.get("self")?.field("_model", value)?;
                            }
                            if !(s.get("pack")?.truth()?) {
                                return Err(failure);
                            }
                            let _ = s.get("log")?.m("warning",vec![v("GigaAM: сбой упаковки или прогрева (%s), загружаю обычные веса"),s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?])?;
                            return Ok(Flow::Continue);
                            Ok(Flow::Next)
                        })()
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
                {
                    let value = v(true);
                    s.get("self")?.field("_local_ready", value)?;
                }
                let _ = s.get("log")?.m(
                    "info",
                    vec![
                        v("GigaAM загружен, экономия на хранении весов %.1f МиБ"),
                        op(
                            "truediv",
                            vec![s.get("saved")?, op("pow", vec![v(2i64), v(20i64)])?],
                        )?,
                    ],
                )?;
                return Ok(Flow::Return(none()));
            }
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
    Ok(Flow::Next)
}

fn handle_recognizer_transcribe_gigaam(s: Scope) -> Body {
    s.set("torch", s.import("torch", 0, "")?)?;
    s.set("m", s.get("self")?.attr("_model")?)?;

    {
        let manager = s.get("self")?.attr("_lock")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            {
                let manager = s.get("torch")?.m("inference_mode", vec![])?;
                let entered = manager.m("__enter__", vec![])?;
                let pending: Body = (|| -> Body {
                    s.set(
                        "wav",
                        s.get("torch")?
                            .m(
                                "from_numpy",
                                vec![s.get("np")?.attr("ascontiguousarray")?.kw(
                                    vec![s.get("pcm")?],
                                    vec![("dtype", s.get("np")?.attr("float32")?)],
                                )?],
                            )?
                            .m("to", vec![s.get("m")?.attr("_device")?])?
                            .m("to", vec![s.get("m")?.attr("_dtype")?])?
                            .m("unsqueeze", vec![v(0i64)])?,
                    )?;

                    s.set(
                        "length",
                        s.get("torch")?.attr("full")?.kw(
                            vec![
                                list(vec![v(1i64)])?,
                                s.get("wav")?.attr("shape")?.at(op("neg", vec![v(1i64)])?)?,
                            ],
                            vec![("device", s.get("m")?.attr("_device")?)],
                        )?,
                    )?;

                    {
                        let [part0, part1] = s
                            .get("m")?
                            .m("forward", vec![s.get("wav")?, s.get("length")?])?
                            .unpack()?;
                        s.set("encoded", part0)?;
                        s.set("encoded_len", part1)?;
                    }
                    return Ok(Flow::Return(
                        s.get("m")?
                            .m(
                                "_decode",
                                vec![s.get("encoded")?, s.get("encoded_len")?, s.get("length")?],
                            )?
                            .at(v(0i64))?
                            .at(v(0i64))?
                            .m("strip", vec![])?,
                    ));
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
    Ok(Flow::Next)
}

fn handle_recognizer_transcribe_local(s: Scope) -> Body {
    let _ = s.get("self")?.m("_ensure_gigaam", vec![])?;
    return Ok(Flow::Return(s.get("self")?.m(
        "_transcribe_gigaam",
        vec![s.get("pcm")?.at(slice(
            none(),
            op("mul", vec![v(24i64), s.get("ASR_RATE")?])?,
            none(),
        )?)?],
    )?));
    Ok(Flow::Next)
}

fn handle_recognizer_transcribe_openai(s: Scope) -> Body {
    s.set("httpx", s.import("httpx", 0, "")?)?;
    s.set("buf", s.get("io")?.m("BytesIO", vec![])?)?;

    {
        let manager = s.get("wave")?.m("open", vec![s.get("buf")?, v("wb")])?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("w", entered)?;
            let _ = s.get("w")?.m("setnchannels", vec![v(1i64)])?;
            let _ = s.get("w")?.m("setsampwidth", vec![v(2i64)])?;
            let _ = s.get("w")?.m("setframerate", vec![s.get("ASR_RATE")?])?;
            let _ = s.get("w")?.m(
                "writeframes",
                vec![
                    op(
                        "mul",
                        vec![
                            s.get("np")?.m(
                                "clip",
                                vec![s.get("pcm")?, op("neg", vec![v(1i64)])?, v(1i64)],
                            )?,
                            v(32767i64),
                        ],
                    )?
                    .m("astype", vec![s.get("np")?.attr("int16")?])?
                    .m("tobytes", vec![])?,
                ],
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
    s.set(
        "r",
        s.get("httpx")?.attr("post")?.kw(
            vec![op(
                "add",
                vec![
                    s.get("self")?
                        .attr("cfg")?
                        .attr("base_url")?
                        .m("rstrip", vec![v("/")])?,
                    v("/audio/transcriptions"),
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
                    "files",
                    dict(vec![(
                        v("file"),
                        tuple(vec![
                            v("speech.wav"),
                            s.get("buf")?.m("getvalue", vec![])?,
                            v("audio/wav"),
                        ])?,
                    )])?,
                ),
                (
                    "data",
                    dict(vec![
                        (v("model"), s.get("self")?.attr("cfg")?.attr("model")?),
                        (v("language"), s.get("self")?.attr("cfg")?.attr("language")?),
                    ])?,
                ),
                (
                    "timeout",
                    s.get("httpx")?.attr("Timeout")?.kw(
                        vec![s.get("self")?.attr("cfg")?.attr("cloud_timeout_s")?],
                        vec![(
                            "connect",
                            s.get("min")?.call(vec![
                                s.get("self")?.attr("cfg")?.attr("cloud_timeout_s")?,
                                s.get("self")?
                                    .attr("cfg")?
                                    .attr("cloud_connect_timeout_s")?,
                            ])?,
                        )],
                    )?,
                ),
            ],
        )?,
    )?;

    let _ = s.get("r")?.m("raise_for_status", vec![])?;
    return Ok(Flow::Return(
        s.get("r")?
            .m("json", vec![])?
            .m("get", vec![v("text"), v("")])?
            .m("strip", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_recognizer_normalize(s: Scope) -> Body {
    // станция отдаёт очень тихий сигнал после VQE (пик ~ -40 дБ) — нормализуем
    s.set(
        "peak",
        s.get("float")?.call(vec![
            s.get("np")?
                .m("abs", vec![s.get("pcm")?])?
                .m("max", vec![])?,
        ])?,
    )?;

    if op("gt", vec![s.get("peak")?, v(1e-05f64)])?.truth()? {
        s.set(
            "pcm",
            op(
                "mul",
                vec![
                    s.get("pcm")?,
                    s.get("min")?.call(vec![
                        op("truediv", vec![v(0.5f64), s.get("peak")?])?,
                        v(300.0f64),
                    ])?,
                ],
            )?,
        )?;
    }
    Ok(Flow::Return(s.get("pcm")?))
}

// One local decode of the same recording. No cloud requests or shared state changes.
fn handle_recognizer_local_variant(s: Scope) -> Body {
    if s.get("pad")?.truth()? {
        s.set(
            "pcm",
            s.get("np")?.m(
                "pad",
                vec![s.get("pcm")?, tuple(vec![s.get("pad")?, s.get("pad")?])?],
            )?,
        )?;
    }
    if op("ne", vec![s.get("speed")?, v(1.0f64)])?.truth()? {
        s.set(
            "pcm",
            s.get("np")?
                .m(
                    "interp",
                    vec![
                        s.get("np")?.m(
                            "arange",
                            vec![v(0i64), s.get("pcm")?.attr("size")?, s.get("speed")?],
                        )?,
                        s.get("np")?
                            .m("arange", vec![s.get("pcm")?.attr("size")?])?,
                        s.get("pcm")?,
                    ],
                )?
                .m("astype", vec![s.get("np")?.attr("float32")?])?,
        )?;
    }
    return Ok(Flow::Return(s.get("_usable_transcript")?.call(vec![
        s.get("self")?.m(
            "_transcribe_local",
            vec![s.get("self")?.m("_normalize", vec![s.get("pcm")?])?],
        )?,
        s.get("self")?.attr("cfg")?.attr("language")?,
    ])?));
    Ok(Flow::Next)
}

fn handle_recognizer_note_reply(s: Scope) -> Body {
    // Only the first real audio packet counts. Never retain the request here.
    let _ = s.get("self")?.attr("_reply_times")?.m(
        "append",
        vec![tuple(vec![s.get("reply_ms")?, s.get("quiet_ms")?])?],
    )?;
    Ok(Flow::Next)
}

fn handle_recognizer_recent_replies(s: Scope) -> Body {
    s.set(
        "samples",
        s.get("list")?
            .call(vec![s.get("self")?.attr("_reply_times")?])?,
    )?;

    if !(s.get("samples")?.truth()?) {
        return Ok(Flow::Return(dict(vec![(v("count"), v(0i64))])?));
    }
    s.set("after", {
        let source = s.get("samples")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("ms", part0)?;
                s.set("_", part1)?;
            }
            out.m("append", vec![s.get("ms")?])?;
        }
        out
    })?;

    s.set(
        "result",
        dict(vec![
            (v("count"), s.get("len")?.call(vec![s.get("after")?])?),
            (
                v("within_2s"),
                s.get("sum")?.call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("after")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("ms", item?)?;
                            io.emit(op("le", vec![s.get("ms")?, v(2000i64)])?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?,
            ),
            (
                v("median_ms"),
                s.get("round")?
                    .call(vec![s.get("median")?.call(vec![s.get("after")?])?])?,
            ),
            (v("max_ms"), s.get("max")?.call(vec![s.get("after")?])?),
        ])?,
    )?;

    s.set("total", {
        let source = s.get("samples")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("ms", part0)?;
                s.set("quiet", part1)?;
            }
            if !(!s.get("quiet")?.is(none())) {
                continue;
            }
            out.m(
                "append",
                vec![op("add", vec![s.get("ms")?, s.get("quiet")?])?],
            )?;
        }
        out
    })?;

    if s.get("total")?.truth()? {
        {
            let value = dict(vec![
                (v("count"), s.get("len")?.call(vec![s.get("total")?])?),
                (
                    v("median_ms"),
                    s.get("round")?
                        .call(vec![s.get("median")?.call(vec![s.get("total")?])?])?,
                ),
                (
                    v("within_2s"),
                    s.get("sum")?.call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("total")?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("ms", item?)?;
                                io.emit(op("le", vec![s.get("ms")?, v(2000i64)])?).await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }])?,
                ),
            ])?;
            s.get("result")?.put(v("with_pause"), value)?;
        }
    }
    Ok(Flow::Return(s.get("result")?))
}

fn handle_recognizer_diagnostics(s: Scope) -> Body {
    return Ok(Flow::Return(dict(vec![
        (v("local_ready"), s.get("self")?.attr("_local_ready")?),
        (v("last"), s.get("self")?.attr("last_decode")?),
        (v("recent"), s.get("self")?.m("_recent_replies", vec![])?),
        (
            v("cooldown_s"),
            s.get("max")?.call(vec![
                v(0i64),
                s.get("int")?.call(vec![op(
                    "sub",
                    vec![
                        s.get("self")?.attr("_cloud_down_until")?,
                        s.get("time")?.m("monotonic", vec![])?,
                    ],
                )?])?,
            ])?,
        ),
    ])?));
    Ok(Flow::Next)
}

fn handle_recognizer_result(s: Scope) -> Body {
    // The calling session owns this dict, even when two worker threads finish together.
    if s.get("stats")?.is(none()) {
        s.set("stats", dict(vec![])?)?;
    }
    let _ = s.get("stats")?.attr("update")?.kw(
        vec![],
        vec![
            ("backend", s.get("backend")?),
            (
                "ms",
                s.get("round")?.call(vec![op(
                    "mul",
                    vec![
                        op(
                            "sub",
                            vec![s.get("time")?.m("monotonic", vec![])?, s.get("start")?],
                        )?,
                        v(1000i64),
                    ],
                )?])?,
            ),
            ("recognized", s.get("bool")?.call(vec![s.get("text")?])?),
        ],
    )?;
    if s.get("prepared")?.truth()? {
        {
            let value = v(true);
            s.get("stats")?.put(v("prepared"), value)?;
        }
    }
    {
        let value = s.get("stats")?;
        s.get("self")?.field("last_decode", value)?;
    }
    Ok(Flow::Return(s.get("text")?))
}

fn handle_recognizer_remote_text(s: Scope) -> Body {
    // Отмена ожидания в asyncio не останавливает синхронный HTTP-запрос.
    // Запоздавший результат не должен менять паузу после более нового вызова.
    {
        let value = s.get("object")?.call(vec![])?;
        {
            let value = value.clone();
            s.get("self")?.field("_remote_attempt", value)?;
        }
        s.set("attempt", value.clone())?;
    }
    match (match (|| -> Body {
        s.set(
            "text",
            s.get("self")?
                .m("_transcribe_openai", vec![s.get("pcm")?])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                if s.get("self")?
                    .attr("_remote_attempt")?
                    .is(s.get("attempt")?)
                {
                    let _ = s
                        .get("self")?
                        .m("_note_cloud_failure", vec![s.get("exc")?])?;
                }
                Ok(Flow::Return(v("")))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if s.get("self")?
        .attr("_remote_attempt")?
        .is(s.get("attempt")?)
    {
        {
            let value = v(0i64);
            s.get("self")?.field("_cloud_429s", value)?;
        }
        {
            let value = v(0i64);
            s.get("self")?.field("_cloud_slow", value)?;
        }
        {
            let value = v(0.0f64);
            s.get("self")?.field("_cloud_down_until", value)?;
        }
    }
    s.set(
        "text",
        s.get("_usable_transcript")?.call(vec![
            s.get("text")?,
            s.get("self")?.attr("cfg")?.attr("language")?,
        ])?,
    )?;

    if !(s.get("text")?.truth()?) {
        let _ = s.get("log")?.m(
            "info",
            vec![v(
                "Облачное ASR: непригодная транскрипция, пробую GigaAM на этой записи",
            )],
        )?;
    }
    Ok(Flow::Return(s.get("text")?))
}

fn handle_recognizer_transcribe_sync(s: Scope) -> Body {
    if s.get("start")?.is(none()) {
        s.set("start", s.get("time")?.m("monotonic", vec![])?)?;
    }
    if op(
        "lt",
        vec![
            s.get("pcm")?.attr("size")?,
            op("floordiv", vec![s.get("ASR_RATE")?, v(5i64)])?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v("")));
    }
    s.set("pcm", s.get("self")?.m("_normalize", vec![s.get("pcm")?])?)?;

    s.set("engine", s.get("self")?.attr("cfg")?.attr("engine")?)?;

    if (op("eq", vec![s.get("engine")?, v("openai")])?.truth()?
        && op(
            "ge",
            vec![
                s.get("time")?.m("monotonic", vec![])?,
                s.get("self")?.attr("_cloud_down_until")?,
            ],
        )?
        .truth()?)
    {
        if s.bind(
            "text",
            s.get("self")?.m("_remote_text", vec![s.get("pcm")?])?,
        )?
        .truth()?
        {
            return Ok(Flow::Return(s.get("self")?.attr("_result")?.kw(
                vec![s.get("start")?, s.get("engine")?, s.get("text")?],
                vec![("stats", s.get("stats")?)],
            )?));
        }
    }
    match (match (|| -> Body {
        s.set(
            "local",
            s.get("_usable_transcript")?.call(vec![
                s.get("self")?.m("_transcribe_local", vec![s.get("pcm")?])?,
                s.get("self")?.attr("cfg")?.attr("language")?,
            ])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s.get("self")?.attr("_result")?.kw(
                vec![s.get("start")?, v("gigaam"), v("")],
                vec![("stats", s.get("stats")?)],
            )?;
            return Err(failure);
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    return Ok(Flow::Return(s.get("self")?.attr("_result")?.kw(
        vec![s.get("start")?, v("gigaam"), s.get("local")?],
        vec![("stats", s.get("stats")?)],
    )?));
    Ok(Flow::Next)
}

fn handle_recognizer_note_cloud_failure(s: Scope) -> Body {
    // Облако выключается на время, а не ретраится внутри фразы: 429 на бесплатном тарифе
    // держится часами, а зависший вызов стоит cloud_timeout_s на каждой фразе.
    s.set(
        "status",
        s.get("getattr")?.call(vec![
            s.get("getattr")?
                .call(vec![s.get("exc")?, v("response"), none()])?,
            v("status_code"),
            none(),
        ])?,
    )?;

    if op("eq", vec![s.get("status")?, v(429i64)])?.truth()? {
        {
            let value = op("iadd", vec![s.get("self")?.attr("_cloud_429s")?, v(1i64)])?;
            s.get("self")?.field("_cloud_429s", value)?;
        }
        s.set(
            "wait",
            s.get("min")?.call(vec![
                v(3600i64),
                op("mul", vec![v(300i64), s.get("self")?.attr("_cloud_429s")?])?,
            ])?,
        )?;
    } else {
        {
            let value = op("iadd", vec![s.get("self")?.attr("_cloud_slow")?, v(1i64)])?;
            s.get("self")?.field("_cloud_slow", value)?;
        }
        s.set(
            "wait",
            s.get("min")?.call(vec![
                v(600i64),
                op("mul", vec![v(60i64), s.get("self")?.attr("_cloud_slow")?])?,
            ])?,
        )?;
    }
    {
        let value = op(
            "add",
            vec![s.get("time")?.m("monotonic", vec![])?, s.get("wait")?],
        )?;
        s.get("self")?.field("_cloud_down_until", value)?;
    }
    let _ = s.get("self")?.m("_save_cloud_state", vec![])?;
    let _ = s.get("log")?.m(
        "warning",
        vec![
            v("Облачное ASR: %s — локальный резерв GigaAM на %d с"),
            {
                if op("eq", vec![s.get("status")?, v(429i64)])?.truth()? {
                    v("429")
                } else {
                    s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?
                }
            },
            s.get("wait")?,
        ],
    )?;
    Ok(Flow::Next)
}

fn handle_recognizer_can_prepare(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = s.get("self")?.attr("cfg")?.attr("quick_questions")?;
        if !value.truth()? {
            value
        } else {
            {
                let value = s.get("self")?.attr("cfg")?.attr("preview_questions")?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = v(tuple(vec![v("openai"), v("gigaam")])?
                            .has(s.get("self")?.attr("cfg")?.attr("engine")?)?);
                        if !value.truth()? {
                            value
                        } else {
                            {
                                let value = s.get("self")?.attr("_local_ready")?;
                                if !value.truth()? {
                                    value
                                } else {
                                    {
                                        let value = s.get("_is_russian")?.call(vec![
                                            s.get("self")?.attr("cfg")?.attr("language")?,
                                        ])?;
                                        if !value.truth()? {
                                            value
                                        } else {
                                            v(!(s
                                                .get("self")?
                                                .attr("_lock")?
                                                .m("locked", vec![])?
                                                .truth()?))
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }));
    Ok(Flow::Next)
}

// Одно локальное чтение в паузе, без облака, действий и изменений диагностики.
async fn handle_recognizer_prepare_local(s: Scope, io: Events) -> Body {
    match (match async {
        return Ok(Flow::Return(
            io.wait(s.get("asyncio")?.m(
                "to_thread",
                vec![s.get("self")?.attr("local_variant")?, s.get("pcm")?],
            )?)
            .await?,
        ));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "debug",
                    vec![
                        v("Предварительное распознавание пропущено (%s)"),
                        s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                    ],
                )?;
                Ok(Flow::Return(v("")))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_recognizer_prepare_question(s: Scope, io: Events) -> Body {
    s.set(
        "text",
        io.wait(s.get("self")?.m("prepare_local", vec![s.get("pcm")?])?)
            .await?,
    )?;

    return Ok(Flow::Return({
        if s.get("_quick_question")?
            .call(vec![s.get("text")?])?
            .truth()?
        {
            s.get("text")?
        } else {
            v("")
        }
    }));
    Ok(Flow::Next)
}

async fn handle_recognizer_transcribe(s: Scope, io: Events) -> Body {
    s.set("start", s.get("time")?.m("monotonic", vec![])?)?;

    if !(s
        .get("self")?
        .attr("cfg")?
        .attr("quick_questions")?
        .truth()?
        && tuple(vec![v("openai"), v("gigaam")])?
            .has(s.get("self")?.attr("cfg")?.attr("engine")?)?
        && s.get("self")?.attr("_local_ready")?.truth()?
        && s.get("_is_russian")?
            .call(vec![s.get("self")?.attr("cfg")?.attr("language")?])?
            .truth()?
        && {
            let left = op("floordiv", vec![s.get("ASR_RATE")?, v(2i64)])?;
            let right = s.get("pcm")?.attr("size")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = op("mul", vec![v(7i64), s.get("ASR_RATE")?])?;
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
        return Ok(Flow::Return(
            io.wait(s.get("asyncio")?.attr("to_thread")?.kw(
                vec![s.get("self")?.attr("transcribe_sync")?, s.get("pcm")?],
                vec![("stats", s.get("stats")?), ("start", s.get("start")?)],
            )?)
            .await?,
        ));
    }
    if (!s.get("prepared")?.is(none())
        && (!(s
            .get("self")?
            .attr("cfg")?
            .attr("preview_questions")?
            .truth()?)
            || s.get("prepared")?.m("cancelled", vec![])?.truth()?))
    {
        s.set("prepared", none())?;
    }
    s.set("offline", {
        let value = op(
            "eq",
            vec![s.get("self")?.attr("cfg")?.attr("engine")?, v("gigaam")],
        )?;
        if value.truth()? {
            value
        } else {
            op(
                "lt",
                vec![s.get("start")?, s.get("self")?.attr("_cloud_down_until")?],
            )?
        }
    })?;

    if (!s.get("prepared")?.is(none())
        && (s.get("prepared")?.m("done", vec![])?.truth()? || s.get("offline")?.truth()?))
    {
        if s.bind("text", io.wait(s.get("prepared")?).await?)?
            .truth()?
        {
            return Ok(Flow::Return(s.get("self")?.attr("_result")?.kw(
                vec![s.get("start")?, v("gigaam"), s.get("text")?],
                vec![("prepared", v(true)), ("stats", s.get("stats")?)],
            )?));
        }
        // Для команды или сомнительного текста всегда нужна полная запись.
        return Ok(Flow::Return(
            io.wait(s.get("asyncio")?.attr("to_thread")?.kw(
                vec![s.get("self")?.attr("transcribe_sync")?, s.get("pcm")?],
                vec![("stats", s.get("stats")?), ("start", s.get("start")?)],
            )?)
            .await?,
        ));
    }
    if s.get("offline")?.truth()? {
        return Ok(Flow::Return(
            io.wait(s.get("asyncio")?.attr("to_thread")?.kw(
                vec![s.get("self")?.attr("transcribe_sync")?, s.get("pcm")?],
                vec![("stats", s.get("stats")?), ("start", s.get("start")?)],
            )?)
            .await?,
        ));
    }
    s.set(
        "audio",
        s.get("self")?.m("_normalize", vec![s.get("pcm")?])?,
    )?;

    s.set(
        "cloud",
        s.get("asyncio")?.m(
            "create_task",
            vec![s.get("asyncio")?.m(
                "to_thread",
                vec![s.get("self")?.attr("_remote_text")?, s.get("audio")?],
            )?],
        )?,
    )?;

    s.set("local", {
        let value = s.get("prepared")?;
        if value.truth()? {
            value
        } else {
            s.get("asyncio")?.m(
                "create_task",
                vec![s.get("asyncio")?.m(
                    "to_thread",
                    vec![s.get("self")?.attr("_transcribe_local")?, s.get("audio")?],
                )?],
            )?
        }
    })?;

    match ({
        let pending: Body = async {
            {
                let [part0, part1] = io
                    .wait(s.get("asyncio")?.attr("wait")?.kw(
                        vec![tuple(vec![s.get("cloud")?, s.get("local")?])?],
                        vec![("return_when", s.get("asyncio")?.attr("FIRST_COMPLETED")?)],
                    )?)
                    .await?
                    .unpack()?;
                s.set("done", part0)?;
                s.set("_", part1)?;
            }
            if (!s.get("done")?.has(s.get("cloud")?)?
                && !(s.get("local")?.m("exception", vec![])?.truth()?))
            {
                if !s.get("prepared")?.is(none()) {
                    if s.bind("text", s.get("local")?.m("result", vec![])?)?
                        .truth()?
                    {
                        return Ok(Flow::Return(s.get("self")?.attr("_result")?.kw(
                            vec![s.get("start")?, v("gigaam"), s.get("text")?],
                            vec![("prepared", v(true)), ("stats", s.get("stats")?)],
                        )?));
                    }
                } else {
                    s.set(
                        "text",
                        s.get("_usable_transcript")?.call(vec![
                            s.get("local")?.m("result", vec![])?,
                            s.get("self")?.attr("cfg")?.attr("language")?,
                        ])?,
                    )?;

                    if s.get("_quick_question")?
                        .call(vec![s.get("text")?])?
                        .truth()?
                    {
                        return Ok(Flow::Return(s.get("self")?.attr("_result")?.kw(
                            vec![s.get("start")?, v("gigaam"), s.get("text")?],
                            vec![("stats", s.get("stats")?)],
                        )?));
                    }
                }
            }
            if s.bind("text", io.wait(s.get("cloud")?).await?)?.truth()? {
                return Ok(Flow::Return(s.get("self")?.attr("_result")?.kw(
                    vec![s.get("start")?, v("openai"), s.get("text")?],
                    vec![("stats", s.get("stats")?)],
                )?));
            }
            match (match async {
                if !s.get("prepared")?.is(none()) {
                    if s.bind("text", io.wait(s.get("prepared")?).await?)?
                        .truth()?
                    {
                        return Ok(Flow::Return(s.get("self")?.attr("_result")?.kw(
                            vec![s.get("start")?, v("gigaam"), s.get("text")?],
                            vec![("prepared", v(true)), ("stats", s.get("stats")?)],
                        )?));
                    }
                    s.set(
                        "local",
                        s.get("asyncio")?.m(
                            "create_task",
                            vec![s.get("asyncio")?.m(
                                "to_thread",
                                vec![s.get("self")?.attr("_transcribe_local")?, s.get("audio")?],
                            )?],
                        )?,
                    )?;
                }
                return Ok(Flow::Return(s.get("self")?.attr("_result")?.kw(
                    vec![
                        s.get("start")?,
                        v("gigaam"),
                        s.get("_usable_transcript")?.call(vec![
                            io.wait(s.get("local")?).await?,
                            s.get("self")?.attr("cfg")?.attr("language")?,
                        ])?,
                    ],
                    vec![("stats", s.get("stats")?)],
                )?));
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                    let _ = s.get("self")?.attr("_result")?.kw(
                        vec![s.get("start")?, v("gigaam"), v("")],
                        vec![("stats", s.get("stats")?)],
                    )?;
                    return Err(failure);
                    Ok(Flow::Next)
                })(),
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match async {
            let _ = s.get("cloud")?.m("cancel", vec![])?;
            let _ = s.get("local")?.m("cancel", vec![])?;
            let _ = io
                .wait(s.get("asyncio")?.attr("gather")?.kw(
                    vec![s.get("cloud")?, s.get("local")?],
                    vec![("return_exceptions", v(true))],
                )?)
                .await?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await?
        {
            Flow::Next => {}
            other => return Ok(other),
        }
        pending
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

// Узкие формы справочных вопросов. Не ускоряем диктовку, действия и составные фразы.
fn handle_quick_question(s: Scope) -> Body {
    s.set(
        "phrase",
        s.get("text")?
            .m("lower", vec![])?
            .m("replace", vec![v("ё"), v("е")])?
            .m("strip", vec![v(" ?.!")])?,
    )?;

    if s.get("re")?.m("fullmatch",vec![v("(?:который (?:сейчас )?час|сколько (?:сейчас )?врем(?:я|ени)|какое (?:сегодня )?число|какая (?:сегодня )?дата|какой сегодня день(?: недели)?|какая (?:сейчас |сегодня |завтра )?погода(?: сейчас| сегодня| завтра| на завтра)?|(?:привет[!,.]? +)?как (?:у тебя )?дела(?: сегодня)?|привет|доброе утро|добрый (?:день|вечер))"),s.get("phrase")?])?.truth()?{
return Ok(Flow::Return(v(true)));

}
    if s.get("phrase")?
        .m("startswith", vec![v("кто написал ")])?
        .truth()?
    {
        s.set(
            "phrase",
            s.get("re")?
                .m("sub", vec![v("«([а-я -]+)»$"), v("\\1"), s.get("phrase")?])?,
        )?;
    }
    if !(s
        .get("re")?
        .m("fullmatch", vec![v("[а-я -]{6,100}"), s.get("phrase")?])?
        .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    if s.get("re")?.m("search",vec![v("\\b(?:не|нет|или|потом|затем|а еще|отмен\\w*|включ\\w*|выключ\\w*|убер\\w*|помой|постав\\w*|запусти|сделай|прибав\\w*|отправ\\w*|перемота\\w*|продолж\\w*|останов\\w*|хватит|стоп|пауза|напомн\\w*|запомн\\w*|запиш\\w*|удал\\w*|добав\\w*|таймер\\w*|будильник\\w*|пылесос\\w*|лоток|телевизор\\w*|музык\\w*|эмби|фильм\\w*|сериал\\w*)\\b"),s.get("phrase")?])?.truth()?{
return Ok(Flow::Return(v(false)));

}
    Ok(Flow::Return(s.get("bool")?.call(vec![s.get("re")?.m("match",vec![v("^(?:почему|зачем|кто (?:такой|такая|написал|изобрел|открыл|был|придумал)|как (?:называется|работает|устроен\\w*|выглядит|образуется)|что такое|какого цвета|какой прибор|какая (?:столица|планета|река|страна)|из чего (?:состо\\w+|сделан\\w*)|чем отлича\\w+|в чем разница) [а-я]"),s.get("phrase")?])?])?))
}

fn handle_clean_hallucinations(s: Scope) -> Body {
    s.set(
        "low",
        s.get("text")?
            .m("lower", vec![])?
            .m("strip", vec![v(" .!…")])?,
    )?;

    // Whole non-speech markers only. Keep ordinary sentences and dictated text.
    if set(vec![
        v("[тишина]"),
        v("(тишина)"),
        v("[шум]"),
        v("[музыка]"),
        v("[silence]"),
        v("[no speech]"),
        v("речь не обнаружена"),
        v("нет распознанной речи"),
        v("вас не слышно"),
    ])?
    .has(s.get("low")?)?
    {
        return Ok(Flow::Return(v("")));
    }
    if (s
        .get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("_HALLUCINATIONS")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("h", item?)?;
                    io.emit(s.get("low")?.m("startswith", vec![s.get("h")?])?)
                        .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?
        .truth()?
        || s.get("re")?
            .m(
                "match",
                vec![
                    v("^субтитры (?:сделал|сделала|создал|создала)\\b"),
                    s.get("low")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(v("")));
    }
    Ok(Flow::Return(s.get("text")?))
}

fn handle_is_russian(s: Scope) -> Body {
    return Ok(Flow::Return(op(
        "eq",
        vec![
            s.get("language")?
                .m("lower", vec![])?
                .m("replace", vec![v("_"), v("-")])?
                .m("split", vec![v("-"), v(1i64)])?
                .at(v(0i64))?,
            v("ru"),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_usable_transcript(s: Scope) -> Body {
    s.set(
        "text",
        s.get("_clean_hallucinations")?
            .call(vec![s.get("text")?.m("strip", vec![])?])?,
    )?;

    if !(s
        .get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("text")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("ch", item?)?;
                    io.emit(s.get("ch")?.m("isalnum", vec![])?).await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?
        .truth()?)
    {
        return Ok(Flow::Return(v("")));
    }
    if s.get("_is_russian")?
        .call(vec![s.get("language")?])?
        .truth()?
    {
        s.set("letters", {
            let source = s.get("text")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("ch", item?)?;
                if !(s.get("ch")?.m("isalpha", vec![])?.truth()?) {
                    continue;
                }
                out.m(
                    "append",
                    vec![s.get("unicodedata")?.m("name", vec![s.get("ch")?, v("")])?],
                )?;
            }
            out
        })?;

        s.set(
            "unsupported",
            s.get("sum")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("letters")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("name", item?)?;
                        io.emit(v(!(s
                            .get("name")?
                            .m("startswith", vec![tuple(vec![v("CYRILLIC"), v("LATIN")])?])?
                            .truth()?)))
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?,
        )?;

        // English titles and a numeric reply are legitimate. Reject a result that
        // mostly uses a script outside the configured voice dialogue.
        if (s.get("letters")?.truth()?
            && op(
                "ge",
                vec![
                    op("mul", vec![s.get("unsupported")?, v(2i64)])?,
                    s.get("len")?.call(vec![s.get("letters")?])?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(v("")));
        }
    }
    Ok(Flow::Return(s.get("text")?))
}
