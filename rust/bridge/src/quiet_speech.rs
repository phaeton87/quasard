use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "quiet_speech.features" => finish(handle_features(s)),
        "quiet_speech.supported" => finish(handle_supported(s)),
        "quiet_speech.continuous_tone" => finish(handle_continuous_tone(s)),
        "quiet_speech.QuietSpeech___init__" => finish(handle_quietspeech_init(s)),
        "quiet_speech.QuietSpeech_detect" => finish(handle_quietspeech_detect(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_features(s: Scope) -> Body {
    s.set(
        "spectrum",
        s.get("np")?.attr("fft")?.m(
            "rfft",
            vec![op("mul", vec![s.get("frames")?, s.get("_WINDOW")?])?],
        )?,
    )?;

    s.set(
        "power",
        op(
            "add",
            vec![
                op("pow", vec![s.get("spectrum")?.attr("real")?, v(2i64)])?,
                op("pow", vec![s.get("spectrum")?.attr("imag")?, v(2i64)])?,
            ],
        )?,
    )?;

    s.set(
        "bands",
        s.get("np")?.attr("add")?.attr("reduceat")?.kw(
            vec![s.get("power")?, s.get("_BINS")?],
            vec![("axis", v(1i64))],
        )?,
    )?;

    s.set(
        "total",
        s.get("np")?.m(
            "maximum",
            vec![
                s.get("bands")?
                    .attr("sum")?
                    .kw(vec![], vec![("axis", v(1i64)), ("keepdims", v(true))])?,
                v(1e-16f64),
            ],
        )?,
    )?;

    s.set(
        "levels",
        s.get("np")?.m(
            "log",
            vec![op(
                "add",
                vec![
                    v(1e-06f64),
                    op("truediv", vec![s.get("bands")?, s.get("total")?])?,
                ],
            )?],
        )?,
    )?;

    // Speech has pitch structure, but a single steady tone is not evidence of speech.
    s.set(
        "corr",
        s.get("np")?
            .attr("fft")?
            .m("irfft", vec![s.get("power")?])?,
    )?;

    s.set(
        "pitch",
        op(
            "truediv",
            vec![
                s.get("corr")?
                    .at(tuple(vec![
                        slice(none(), none(), none())?,
                        slice(v(40i64), v(200i64), none())?,
                    ])?)?
                    .attr("max")?
                    .kw(vec![], vec![("axis", v(1i64))])?,
                s.get("np")?.m(
                    "maximum",
                    vec![
                        s.get("corr")?
                            .at(tuple(vec![slice(none(), none(), none())?, v(0i64)])?)?,
                        v(1e-16f64),
                    ],
                )?,
            ],
        )?,
    )?;

    s.set(
        "tone",
        op(
            "truediv",
            vec![
                s.get("power")?
                    .attr("max")?
                    .kw(vec![], vec![("axis", v(1i64)), ("keepdims", v(true))])?,
                s.get("total")?,
            ],
        )?,
    )?;

    s.set(
        "crest",
        op(
            "truediv",
            vec![
                s.get("np")?.attr("max")?.kw(
                    vec![s.get("np")?.m("abs", vec![s.get("frames")?])?],
                    vec![("axis", v(1i64))],
                )?,
                s.get("np")?.m(
                    "sqrt",
                    vec![op(
                        "add",
                        vec![
                            s.get("np")?.attr("mean")?.kw(
                                vec![op("pow", vec![s.get("frames")?, v(2i64)])?],
                                vec![("axis", v(1i64))],
                            )?,
                            v(1e-16f64),
                        ],
                    )?],
                )?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(s.get("np")?.m(
        "column_stack",
        vec![tuple(vec![
            s.get("levels")?,
            s.get("pitch")?,
            s.get("tone")?,
            s.get("crest")?,
        ])?],
    )?));
    Ok(Flow::Next)
}

// Reject pure tones and clicks before voting for a low-level voice.
fn handle_supported(s: Scope) -> Body {
    s.set("x", s.get("features")?.call(vec![s.get("frames")?])?)?;

    s.set(
        "high",
        s.get("np")?
            .m(
                "exp",
                vec![s.get("x")?.at(tuple(vec![
                    slice(none(), none(), none())?,
                    slice(v(5i64), v(10i64), none())?,
                ])?)?],
            )?
            .attr("sum")?
            .kw(vec![], vec![("axis", v(1i64))])?,
    )?;

    return Ok(Flow::Return(op(
        "and_",
        vec![
            op(
                "and_",
                vec![
                    op("gt", vec![s.get("high")?, v(0.015f64)])?,
                    op(
                        "lt",
                        vec![
                            s.get("x")?.at(tuple(vec![
                                slice(none(), none(), none())?,
                                op("neg", vec![v(1i64)])?,
                            ])?)?,
                            v(12i64),
                        ],
                    )?,
                ],
            )?,
            op(
                "gt",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "matmul",
                                vec![
                                    s.get("x")?,
                                    s.get("_WEIGHTS")?.at(slice(
                                        none(),
                                        op("neg", vec![v(1i64)])?,
                                        none(),
                                    )?)?,
                                ],
                            )?,
                            s.get("_WEIGHTS")?.at(op("neg", vec![v(1i64)])?)?,
                        ],
                    )?,
                    v(0.4f64),
                ],
            )?,
        ],
    )?));
    Ok(Flow::Next)
}

// Recognize a sustained single carrier even when its frequency drifts.
fn handle_continuous_tone(s: Scope) -> Body {
    if op(
        "lt",
        vec![s.get("len")?.call(vec![s.get("frames")?])?, v(12i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v(false)));
    }
    s.set(
        "power",
        op(
            "pow",
            vec![
                s.get("np")?.m(
                    "abs",
                    vec![s.get("np")?.attr("fft")?.m(
                        "rfft",
                        vec![op("mul", vec![s.get("frames")?, s.get("_WINDOW")?])?],
                    )?],
                )?,
                v(2i64),
            ],
        )?,
    )?;

    s.set(
        "total",
        s.get("power")?
            .attr("sum")?
            .kw(vec![], vec![("axis", v(1i64))])?,
    )?;

    // A pure tone spreads over adjacent bins after windowing and Opus.
    // Allow one partial frame for codec priming. Even a short voice mixed
    // with it should break this pattern over multiple frames.
    s.set(
        "bands",
        s.get("sum")?.call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("range")?.call(vec![v(5i64)])?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("i", item?)?;
                    io.emit(s.get("power")?.at(tuple(vec![
                        slice(none(), none(), none())?,
                        slice(
                            s.get("i")?,
                            op(
                                "sub",
                                vec![
                                    op(
                                        "add",
                                        vec![
                                            s.get("i")?,
                                            s.get("power")?.attr("shape")?.at(v(1i64))?,
                                        ],
                                    )?,
                                    v(4i64),
                                ],
                            )?,
                            none(),
                        )?,
                    ])?)?)
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?,
    )?;

    s.set(
        "narrow",
        op(
            "and_",
            vec![
                op("gt", vec![s.get("total")?, v(1e-08f64)])?,
                op(
                    "gt",
                    vec![
                        s.get("bands")?
                            .attr("max")?
                            .kw(vec![], vec![("axis", v(1i64))])?,
                        op("mul", vec![v(0.98f64), s.get("total")?])?,
                    ],
                )?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(op(
        "le",
        vec![
            s.get("np")?
                .m("count_nonzero", vec![op("invert", vec![s.get("narrow")?])?])?,
            v(1i64),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_quietspeech_init(s: Scope) -> Body {
    {
        let value = s.get("silero")?;
        s.get("self")?.field("model", value)?;
    }
    {
        let value = s.get("silero")?.m("new_state", vec![])?;
        s.get("self")?.field("state", value)?;
    }
    {
        let value = s.get("max")?.call(vec![v(0.76f64), s.get("threshold")?])?;
        s.get("self")?.field("threshold", value)?;
    }
    {
        let value = op("mul", vec![list(vec![v(false)])?, v(15i64)])?;
        s.get("self")?.field("recent", value)?;
    }
    {
        let value = op("mul", vec![list(vec![v(false)])?, v(15i64)])?;
        s.get("self")?.field("confident", value)?;
    }
    {
        let value = op("mul", vec![list(vec![v(false)])?, v(4i64)])?;
        s.get("self")?.field("syllable", value)?;
    }
    {
        let value = list(vec![])?;
        s.get("self")?.field("hints", value)?;
    }
    Ok(Flow::Next)
}

fn handle_quietspeech_detect(s: Scope) -> Body {
    s.set(
        "frames",
        s.get("block")?
            .m("reshape", vec![op("neg", vec![v(1i64)])?, v(512i64)])?,
    )?;

    // Gain is only for the detector. Never alter the recognizer's PCM or
    // reuse the unamplified Silero state. The original path stays authoritative.
    s.set(
        "p",
        s.get("self")?.attr("model")?.m(
            "probs",
            vec![
                s.get("np")?.m(
                    "clip",
                    vec![
                        op("mul", vec![s.get("block")?, v(96i64)])?,
                        op("neg", vec![v(1i64)])?,
                        v(1i64),
                    ],
                )?,
                s.get("self")?.attr("state")?,
            ],
        )?,
    )?;

    // These weaker hints may only protect syllables from trimming AFTER
    // a command is confirmed. They can never start recognition on their own.
    let _ = s.get("self")?.attr("hints")?.m(
        "extend",
        vec![op("ge", vec![s.get("p")?, v(0.5f64)])?.m("tolist", vec![])?],
    )?;
    s.set(
        "rms",
        s.get("np")?.m(
            "sqrt",
            vec![s.get("np")?.attr("mean")?.kw(
                vec![op("pow", vec![s.get("frames")?, v(2i64)])?],
                vec![("axis", v(1i64))],
            )?],
        )?,
    )?;

    s.set(
        "votes",
        op(
            "and_",
            vec![
                op(
                    "and_",
                    vec![
                        op("ge", vec![s.get("p")?, s.get("self")?.attr("threshold")?])?,
                        op("gt", vec![s.get("rms")?, v(1.8e-05f64)])?,
                    ],
                )?,
                op("lt", vec![s.get("rms")?, v(0.004f64)])?,
            ],
        )?,
    )?;

    // A short vowel may have only two strongly voiced frames. Require
    // three speech-like frames in 160 ms, all above the configured
    // confidence floor. Exclude slow hum and broadband crackle using
    // first-difference energy relative to the original signal.
    s.set(
        "syllable",
        s.get("np")?.m("zeros_like", vec![s.get("votes")?])?,
    )?;

    if s.get("votes")?.m("any", vec![])?.truth()? {
        s.set("candidates", s.get("frames")?.at(s.get("votes")?)?)?;

        s.set(
            "change",
            op(
                "truediv",
                vec![
                    s.get("np")?.m(
                        "sqrt",
                        vec![s.get("np")?.attr("mean")?.kw(
                            vec![op(
                                "pow",
                                vec![
                                        s.get("np")?.attr("diff")?.kw(
                                            vec![s.get("candidates")?],
                                            vec![("axis", v(1i64))],
                                        )?,
                                        v(2i64),
                                    ],
                            )?],
                            vec![("axis", v(1i64))],
                        )?],
                    )?,
                    s.get("rms")?.at(s.get("votes")?)?,
                ],
            )?,
        )?;

        {
            let value = op(
                "and_",
                vec![
                    op("gt", vec![s.get("change")?, v(0.12f64)])?,
                    op("lt", vec![s.get("change")?, v(0.95f64)])?,
                ],
            )?;
            s.get("syllable")?.put(s.get("votes")?, value)?;
        }
        {
            let value = s.get("supported")?.call(vec![s.get("candidates")?])?;
            s.get("votes")?.put(s.get("votes")?, value)?;
        }
    }
    // Accept four matches in 224 ms, or in 512 ms for softer voices
    // when Silero also supports at least half the longer interval.
    s.set("extra", list(vec![])?)?;

    for item in s
        .get("zip")?
        .call(vec![
            s.get("votes")?.m("tolist", vec![])?,
            op("ge", vec![s.get("p")?, s.get("self")?.attr("threshold")?])?.m("tolist", vec![])?,
            s.get("syllable")?.m("tolist", vec![])?,
        ])?
        .items()?
    {
        {
            let [part0, part1, part2] = item?.unpack()?;
            s.set("voice", part0)?;
            s.set("confident", part1)?;
            s.set("mid", part2)?;
        }
        let _ = s
            .get("self")?
            .attr("recent")?
            .m("append", vec![s.get("voice")?])?;
        let _ = s
            .get("self")?
            .attr("confident")?
            .m("append", vec![s.get("confident")?])?;
        let _ = s
            .get("self")?
            .attr("syllable")?
            .m("append", vec![s.get("mid")?])?;
        s.set("brief", {
            let value = op(
                "ge",
                vec![
                    s.get("sum")?.call(vec![s.get("self")?.attr("syllable")?])?,
                    v(3i64),
                ],
            )?;
            if !value.truth()? {
                value
            } else {
                op(
                    "ge",
                    vec![
                        s.get("sum")?
                            .call(vec![s.get("self")?.attr("recent")?.at(slice(
                                op("neg", vec![v(5i64)])?,
                                none(),
                                none(),
                            )?)?])?,
                        v(2i64),
                    ],
                )?
            }
        })?;

        let _ = s.get("self")?.attr("syllable")?.m("pop", vec![v(0i64)])?;
        s.set("sustained", {
            let value = op(
                "ge",
                vec![
                    s.get("sum")?.call(vec![s.get("self")?.attr("recent")?])?,
                    v(4i64),
                ],
            )?;
            if !value.truth()? {
                value
            } else {
                op(
                    "ge",
                    vec![
                        s.get("sum")?
                            .call(vec![s.get("self")?.attr("confident")?])?,
                        v(8i64),
                    ],
                )?
            }
        })?;

        let _ = s.get("extra")?.m(
            "append",
            vec![{
                let value = s.get("confident")?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = op(
                            "ge",
                            vec![
                                s.get("sum")?.call(vec![
                                    s.get("self")?.attr("recent")?.at(slice(
                                        op("neg", vec![v(7i64)])?,
                                        none(),
                                        none(),
                                    )?)?,
                                ])?,
                                v(4i64),
                            ],
                        )?;
                        if value.truth()? {
                            value
                        } else {
                            {
                                let value = s.get("sustained")?;
                                if value.truth()? {
                                    value
                                } else {
                                    s.get("brief")?
                                }
                            }
                        }
                    }
                }
            }],
        )?;
        let _ = s.get("self")?.attr("recent")?.m("pop", vec![v(0i64)])?;
        let _ = s.get("self")?.attr("confident")?.m("pop", vec![v(0i64)])?;
    }
    Ok(Flow::Return(s.get("extra")?))
}
