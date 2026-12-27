use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    match name {
        "overlap.append_speech" => finish(handle_append_speech(s)),
        "overlap.remove_echo_spectrum_of" => finish(handle_remove_echo_spectrum_of(s)),
        "overlap.remove_echo_energy" => finish(handle_remove_echo_energy(s)),
        "overlap.remove_echo" => finish(handle_remove_echo(s)),
        "overlap.reduce_music" => finish(handle_reduce_music(s)),
        "overlap.clean" => finish(handle_clean(s)),
        _ => Err(unknown(name)),
    }
}

// Keep the beginning of a queued reply, including pauses between sentences.
fn handle_append_speech(s: Scope) -> Body {
    if (!(s
        .get("isinstance")?
        .call(vec![s.get("pcm")?, s.get("np")?.attr("ndarray")?])?
        .truth()?)
        || op("ne", vec![s.get("pcm")?.attr("ndim")?, v(1i64)])?.truth()?
        || op("le", vec![s.get("rate")?, v(0i64)])?.truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("joined", v(!s.get("previous")?.is(none())))?;

    s.set(
        "remaining",
        op(
            "sub",
            vec![s.get("MAX_REFERENCE")?, {
                if s.get("joined")?.truth()? {
                    op(
                        "add",
                        vec![s.get("len")?.call(vec![s.get("previous")?])?, v(1280i64)],
                    )?
                } else {
                    v(0i64)
                }
            }],
        )?,
    )?;

    if op("le", vec![s.get("remaining")?, v(0i64)])?.truth()? {
        return Ok(Flow::Return(s.get("previous")?));
    }
    s.set(
        "size",
        s.get("min")?.call(vec![
            s.get("remaining")?,
            s.get("round")?.call(vec![op(
                "truediv",
                vec![
                    op(
                        "mul",
                        vec![s.get("len")?.call(vec![s.get("pcm")?])?, s.get("RATE")?],
                    )?,
                    s.get("rate")?,
                ],
            )?])?,
        ])?,
    )?;

    s.set(
        "pcm",
        s.get("pcm")?.at(slice(
            none(),
            op("mul", vec![v(20i64), s.get("rate")?])?,
            none(),
        )?)?,
    )?;

    s.set(
        "samples",
        s.get("np")?
            .m(
                "interp",
                vec![
                    op(
                        "mul",
                        vec![
                            s.get("np")?.m("arange", vec![s.get("size")?])?,
                            op("truediv", vec![s.get("rate")?, s.get("RATE")?])?,
                        ],
                    )?,
                    s.get("np")?
                        .m("arange", vec![s.get("len")?.call(vec![s.get("pcm")?])?])?,
                    s.get("pcm")?,
                ],
            )?
            .m("astype", vec![v("f")])?,
    )?;

    if !(s.get("joined")?.truth()?) {
        return Ok(Flow::Return(s.get("samples")?));
    }
    return Ok(Flow::Return(s.get("np")?.m(
        "concatenate",
        vec![tuple(vec![
            s.get("previous")?,
            s.get("np")?.m("zeros", vec![v(1280i64), v("f")])?,
            s.get("samples")?,
        ])?],
    )?));
    Ok(Flow::Next)
}

fn handle_remove_echo_spectrum_of(s: Scope) -> Body {
    s.set(
        "frames",
        s.get("np")?
            .attr("lib")?
            .attr("stride_tricks")?
            .m(
                "sliding_window_view",
                vec![
                    s.get("np")?.m("pad", vec![s.get("a")?, s.get("size")?])?,
                    s.get("size")?,
                ],
            )?
            .at(slice(none(), none(), s.get("hop")?)?)?,
    )?;

    return Ok(Flow::Return(s.get("np")?.attr("fft")?.m(
        "rfft",
        vec![op("mul", vec![s.get("frames")?, s.get("window")?])?],
    )?));
    Ok(Flow::Next)
}

fn handle_remove_echo_energy(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("np")?.attr("sum")?.kw(
        vec![op(
            "pow",
            vec![
                    s.get("np")?
                        .m(
                            "pad",
                            vec![
                                s.get("a")?.at(slice(none(), s.get("end")?, none())?)?,
                                tuple(vec![
                                    v(0i64),
                                    op(
                                        "sub",
                                        vec![
                                            op("mul", vec![s.get("count")?, s.get("block")?])?,
                                            s.get("end")?,
                                        ],
                                    )?,
                                ])?,
                            ],
                        )?
                        .m("reshape", vec![s.get("count")?, s.get("block")?])?,
                    v(2i64),
                ],
        )?],
        vec![("axis", v(1i64))],
    )?));
    Ok(Flow::Next)
}

// Match an arbitrary playback offset before VAD trimming. None means no match.
fn handle_remove_echo(s: Scope) -> Body {
    s.set("n", s.get("len")?.call(vec![s.get("pcm")?])?)?;

    if (s.get("reference")?.is(none())
        || op(
            "lt",
            vec![
                s.get("min")?.call(vec![
                    s.get("len")?.call(vec![s.get("reference")?])?,
                    s.get("n")?,
                ])?,
                op("floordiv", vec![s.get("RATE")?, v(4i64)])?,
            ],
        )?
        .truth()?
        || op("gt", vec![s.get("n")?, s.get("MAX_INPUT")?])?.truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    // Ignore trailing digital silence when the station has cut off playback.
    s.set(
        "active",
        s.get("np")?.m(
            "flatnonzero",
            vec![op(
                "gt",
                vec![
                    s.get("abs")?.call(vec![s.get("pcm")?])?,
                    s.get("max")?.call(vec![
                        v(1e-07f64),
                        op(
                            "mul",
                            vec![
                                s.get("abs")?.call(vec![s.get("pcm")?])?.m("max", vec![])?,
                                v(0.004f64),
                            ],
                        )?,
                    ])?,
                ],
            )?],
        )?,
    )?;

    if !(s.get("len")?.call(vec![s.get("active")?])?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "end",
        op(
            "add",
            vec![
                s.get("int")?
                    .call(vec![s.get("active")?.at(op("neg", vec![v(1i64)])?)?])?,
                v(1i64),
            ],
        )?,
    )?;

    s.set(
        "fft_size",
        op(
            "lshift",
            vec![
                v(1i64),
                op(
                    "sub",
                    vec![
                        op(
                            "add",
                            vec![
                                s.get("len")?.call(vec![s.get("reference")?])?,
                                s.get("end")?,
                            ],
                        )?,
                        v(1i64),
                    ],
                )?
                .m("bit_length", vec![])?,
            ],
        )?,
    )?;

    s.set(
        "spectrum",
        s.get("np")?
            .attr("fft")?
            .m("rfft", vec![s.get("reference")?, s.get("fft_size")?])?,
    )?;

    s.set(
        "x",
        s.get("pcm")?.at(slice(none(), s.get("end")?, none())?)?,
    )?;

    s.set(
        "corr",
        s.get("np")?.attr("fft")?.m(
            "irfft",
            vec![op(
                "mul",
                vec![
                    s.get("spectrum")?,
                    s.get("np")?.attr("fft")?.m(
                        "rfft",
                        vec![
                            s.get("x")?
                                .at(slice(none(), none(), op("neg", vec![v(1i64)])?)?)?,
                            s.get("fft_size")?,
                        ],
                    )?,
                ],
            )?],
        )?,
    )?;

    s.set(
        "lag",
        op(
            "add",
            vec![
                op(
                    "sub",
                    vec![
                        s.get("int")?.call(vec![
                            s.get("abs")?
                                .call(vec![s.get("corr")?])?
                                .m("argmax", vec![])?,
                        ])?,
                        s.get("end")?,
                    ],
                )?,
                v(1i64),
            ],
        )?,
    )?;

    {
        let [part0, part1] = tuple(vec![
            s.get("max")?
                .call(vec![v(0i64), op("neg", vec![s.get("lag")?])?])?,
            s.get("min")?.call(vec![
                s.get("end")?,
                op(
                    "sub",
                    vec![
                        s.get("len")?.call(vec![s.get("reference")?])?,
                        s.get("lag")?,
                    ],
                )?,
            ])?,
        ])?
        .unpack()?;
        s.set("start", part0)?;
        s.set("stop", part1)?;
    }
    if op(
        "lt",
        vec![
            op("sub", vec![s.get("stop")?, s.get("start")?])?,
            op("floordiv", vec![s.get("RATE")?, v(4i64)])?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set("r", s.get("np")?.m("zeros", vec![s.get("end")?, v("f")])?)?;

    {
        let value = s.get("reference")?.at(slice(
            op("add", vec![s.get("start")?, s.get("lag")?])?,
            op("add", vec![s.get("stop")?, s.get("lag")?])?,
            none(),
        )?)?;
        s.get("r")?
            .put(slice(s.get("start")?, s.get("stop")?, none())?, value)?;
    }
    s.set(
        "power",
        s.get("np")?
            .m("sum", vec![op("mul", vec![s.get("x")?, s.get("x")?])?])?,
    )?;

    if (op(
        "lt",
        vec![
            s.get("abs")?.call(vec![
                s.get("np")?
                    .m("sum", vec![op("mul", vec![s.get("x")?, s.get("r")?])?])?,
            ])?,
            op(
                "mul",
                vec![
                    v(0.38f64),
                    s.get("np")?.m(
                        "sqrt",
                        vec![op(
                            "mul",
                            vec![
                                s.get("power")?,
                                s.get("np")?
                                    .m("sum", vec![op("mul", vec![s.get("r")?, s.get("r")?])?])?,
                            ],
                        )?],
                    )?,
                ],
            )?,
        ],
    )?
    .truth()?
        || op("lt", vec![s.get("power")?, v(1e-10f64)])?.truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    // A short regularized filter for the speaker and microphone response.
    s.set(
        "taps",
        s.get("np")?.attr("lib")?.attr("stride_tricks")?.m(
            "sliding_window_view",
            vec![s.get("np")?.m("pad", vec![s.get("r")?, v(8i64)])?, v(17i64)],
        )?,
    )?;

    s.set(
        "gram",
        s.get("np")?.attr("einsum")?.kw(
            vec![v("ij,ik->jk"), s.get("taps")?, s.get("taps")?],
            vec![("dtype", s.get("np")?.attr("float64")?)],
        )?,
    )?;

    if op(
        "lt",
        vec![
            s.get("gram")?.at(tuple(vec![v(8i64), v(8i64)])?)?,
            v(1e-10f64),
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "weights",
        s.get("np")?.attr("linalg")?.m(
            "solve",
            vec![
                op(
                    "add",
                    vec![
                        s.get("gram")?,
                        op(
                            "mul",
                            vec![
                                op(
                                    "mul",
                                    vec![
                                        s.get("np")?.m("eye", vec![v(17i64)])?,
                                        s.get("gram")?.at(tuple(vec![v(8i64), v(8i64)])?)?,
                                    ],
                                )?,
                                v(0.001f64),
                            ],
                        )?,
                    ],
                )?,
                s.get("np")?
                    .m("einsum", vec![v("ij,i->j"), s.get("taps")?, s.get("x")?])?,
            ],
        )?,
    )?;

    s.set(
        "predicted",
        s.get("np")?
            .m(
                "einsum",
                vec![v("ij,j->i"), s.get("taps")?, s.get("weights")?],
            )?
            .m("astype", vec![v("f")])?,
    )?;

    s.set(
        "residual",
        op("sub", vec![s.get("x")?, s.get("predicted")?])?,
    )?;

    // Fit only strong, delayed copies of this same waveform (early reflections).
    for item in s.get("range")?.call(vec![v(2i64)])?.items()? {
        s.set("_", item?)?;
        s.set(
            "corr",
            s.get("np")?.attr("fft")?.m(
                "irfft",
                vec![op(
                    "mul",
                    vec![
                        s.get("np")?
                            .attr("fft")?
                            .m("rfft", vec![s.get("residual")?, s.get("fft_size")?])?,
                        s.get("np")?
                            .attr("fft")?
                            .m("rfft", vec![s.get("predicted")?, s.get("fft_size")?])?
                            .m("conj", vec![])?,
                    ],
                )?],
            )?,
        )?;

        s.set(
            "delay",
            op(
                "add",
                vec![
                    v(16i64),
                    s.get("int")?.call(vec![
                        s.get("abs")?
                            .call(vec![s.get("corr")?.at(slice(
                                v(16i64),
                                v(800i64),
                                none(),
                            )?)?])?
                            .m("argmax", vec![])?,
                    ])?,
                ],
            )?,
        )?;

        s.set(
            "gain",
            op(
                "truediv",
                vec![
                    s.get("corr")?.at(s.get("delay")?)?,
                    s.get("max")?.call(vec![
                        v(1e-12f64),
                        s.get("np")?.m(
                            "sum",
                            vec![op(
                                "pow",
                                vec![
                                    s.get("predicted")?.at(slice(
                                        none(),
                                        op("neg", vec![s.get("delay")?])?,
                                        none(),
                                    )?)?,
                                    v(2i64),
                                ],
                            )?],
                        )?,
                    ])?,
                ],
            )?,
        )?;

        if !({
            let left = v(0.05f64);
            let right = s.get("abs")?.call(vec![s.get("gain")?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(0.6f64);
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
        .truth()?)
        {
            break;
        }
        {
            let value = op(
                "isub",
                vec![
                    s.get("residual")?
                        .at(slice(s.get("delay")?, none(), none())?)?,
                    op(
                        "mul",
                        vec![
                            s.get("gain")?,
                            s.get("predicted")?.at(slice(
                                none(),
                                op("neg", vec![s.get("delay")?])?,
                                none(),
                            )?)?,
                        ],
                    )?,
                ],
            )?;
            s.get("residual")?
                .put(slice(s.get("delay")?, none(), none())?, value)?;
        }
    }
    // A nearly exact linear path needs no further spectral attenuation.
    // Require at least one strong interval with a very small residual.
    s.set(
        "whole",
        op(
            "mul",
            vec![op("floordiv", vec![s.get("end")?, v(3200i64)])?, v(3200i64)],
        )?,
    )?;

    s.set(
        "signal",
        s.get("np")?.attr("sum")?.kw(
            vec![op(
                "pow",
                vec![
                    s.get("x")?
                        .at(slice(none(), s.get("whole")?, none())?)?
                        .m("reshape", vec![op("neg", vec![v(1i64)])?, v(3200i64)])?,
                    v(2i64),
                ],
            )?],
            vec![("axis", v(1i64))],
        )?,
    )?;

    s.set(
        "noise",
        s.get("np")?.attr("sum")?.kw(
            vec![op(
                "pow",
                vec![
                    s.get("residual")?
                        .at(slice(none(), s.get("whole")?, none())?)?
                        .m("reshape", vec![op("neg", vec![v(1i64)])?, v(3200i64)])?,
                    v(2i64),
                ],
            )?],
            vec![("axis", v(1i64))],
        )?,
    )?;

    if s.get("np")?
        .m(
            "any",
            vec![op(
                "and_",
                vec![
                    op(
                        "gt",
                        vec![
                            s.get("signal")?,
                            op("mul", vec![v(0.04f64), s.get("power")?])?,
                        ],
                    )?,
                    op(
                        "lt",
                        vec![
                            s.get("noise")?,
                            op("mul", vec![v(0.001f64), s.get("signal")?])?,
                        ],
                    )?,
                ],
            )?],
        )?
        .truth()?
    {
        s.set("clean", s.get("np")?.m("zeros_like", vec![s.get("pcm")?])?)?;

        if op(
            "gt",
            vec![
                s.get("np")?
                    .m("sum", vec![op("pow", vec![s.get("residual")?, v(2i64)])?])?,
                op("mul", vec![v(0.0001f64), s.get("power")?])?,
            ],
        )?
        .truth()?
        {
            {
                let value = s.get("residual")?;
                s.get("clean")?
                    .put(slice(none(), s.get("end")?, none())?, value)?;
            }
        }
        return Ok(Flow::Return(s.get("clean")?));
    }
    // Opus and the station's dynamics leave audible fragments even when the
    // delay is exact. Suppress bins dominated by the aligned far-end voice.
    {
        let [part0, part1] = tuple(vec![v(512i64), v(128i64)])?.unpack()?;
        s.set("size", part0)?;
        s.set("hop", part1)?;
    }
    s.set("window", s.get("np")?.m("hanning", vec![s.get("size")?])?)?;

    s.set(
        "spectrum_of",
        s.get("_make_remove_echo_spectrum_of")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "near",
        s.get("spectrum_of")?.call(vec![s.get("residual")?])?,
    )?;

    s.set(
        "far",
        s.get("abs")?
            .call(vec![s.get("spectrum_of")?.call(vec![s.get("predicted")?])?])?,
    )?;

    s.set(
        "envelope",
        s.get("np")?.attr("maximum")?.m(
            "reduce",
            vec![list(vec![
                s.get("far")?,
                s.get("np")?
                    .m("roll", vec![s.get("far")?, v(1i64), v(0i64)])?,
                s.get("np")?.m(
                    "roll",
                    vec![s.get("far")?, op("neg", vec![v(1i64)])?, v(0i64)],
                )?,
            ])?],
        )?,
    )?;

    s.set(
        "weight",
        op(
            "truediv",
            vec![
                op(
                    "pow",
                    vec![s.get("abs")?.call(vec![s.get("near")?])?, v(2i64)],
                )?,
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                op(
                                    "pow",
                                    vec![s.get("abs")?.call(vec![s.get("near")?])?, v(2i64)],
                                )?,
                                op(
                                    "mul",
                                    vec![v(0.75f64), op("pow", vec![s.get("envelope")?, v(2i64)])?],
                                )?,
                            ],
                        )?,
                        v(1e-14f64),
                    ],
                )?,
            ],
        )?,
    )?;

    s.set(
        "out",
        s.get("np")?.m(
            "zeros",
            vec![
                op(
                    "add",
                    vec![s.get("end")?, op("mul", vec![s.get("size")?, v(2i64)])?],
                )?,
                v("f"),
            ],
        )?,
    )?;

    for item in s
        .get("enumerate")?
        .call(vec![op(
            "mul",
            vec![
                s.get("np")?.attr("fft")?.m(
                    "irfft",
                    vec![op(
                        "mul",
                        vec![s.get("near")?, op("pow", vec![s.get("weight")?, v(2i64)])?],
                    )?],
                )?,
                s.get("window")?,
            ],
        )?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("frame", part1)?;
        }
        {
            let value = op(
                "iadd",
                vec![
                    s.get("out")?.at(slice(
                        op("mul", vec![s.get("i")?, s.get("hop")?])?,
                        op(
                            "add",
                            vec![op("mul", vec![s.get("i")?, s.get("hop")?])?, s.get("size")?],
                        )?,
                        none(),
                    )?)?,
                    op("truediv", vec![s.get("frame")?, v(1.5f64)])?,
                ],
            )?;
            s.get("out")?.put(
                slice(
                    op("mul", vec![s.get("i")?, s.get("hop")?])?,
                    op(
                        "add",
                        vec![op("mul", vec![s.get("i")?, s.get("hop")?])?, s.get("size")?],
                    )?,
                    none(),
                )?,
                value,
            )?;
        }
    }
    s.set("clean", s.get("np")?.m("zeros_like", vec![s.get("pcm")?])?)?;

    {
        let value = s.get("out")?.at(slice(
            s.get("size")?,
            op("neg", vec![s.get("size")?])?,
            none(),
        )?)?;
        s.get("clean")?
            .put(slice(none(), s.get("end")?, none())?, value)?;
    }
    // A quiet command after a loud echo still has independent energy in
    // local windows. Avoid normalizing the codec residue into a new command.
    s.set("block", v(1600i64))?;

    s.set(
        "count",
        op(
            "floordiv",
            vec![
                op(
                    "sub",
                    vec![op("add", vec![s.get("end")?, s.get("block")?])?, v(1i64)],
                )?,
                s.get("block")?,
            ],
        )?,
    )?;

    s.set(
        "energy",
        s.get("_make_remove_echo_energy")?
            .call(vec![s.captures()?])?,
    )?;
    {
        let [part0, part1] = tuple(vec![
            s.get("energy")?.call(vec![s.get("x")?])?,
            s.get("energy")?.call(vec![s.get("clean")?])?,
        ])?
        .unpack()?;
        s.set("original", part0)?;
        s.set("remaining", part1)?;
    }
    s.set(
        "speech",
        op(
            "gt",
            vec![
                s.get("remaining")?,
                op(
                    "add",
                    vec![
                        op("mul", vec![v(0.045f64), s.get("original")?])?,
                        op("mul", vec![v(0.00025f64), s.get("power")?])?,
                    ],
                )?,
            ],
        )?,
    )?;

    // Isolated transients from a hard playback cut must not sound like
    // a one-word confirmation. Keep a quiet but independent late syllable.
    if (!(s.get("speech")?.m("any", vec![])?.truth()?)
        || (op("eq", vec![s.get("speech")?.m("sum", vec![])?, v(1i64)])?.truth()?
            && op(
                "lt",
                vec![
                    s.get("remaining")?.at(s.get("speech")?)?.m("sum", vec![])?,
                    op("mul", vec![s.get("power")?, v(0.015f64)])?,
                ],
            )?
            .truth()?
            && op(
                "gt",
                vec![
                    s.get("original")?.at(s.get("speech")?)?.m("sum", vec![])?,
                    op(
                        "mul",
                        vec![
                            s.get("remaining")?.at(s.get("speech")?)?.m("sum", vec![])?,
                            v(1.25f64),
                        ],
                    )?,
                ],
            )?
            .truth()?))
    {
        let _ = s.get("clean")?.m("fill", vec![v(0i64)])?;
    } else {
        s.set(
            "keep",
            op(
                "gt",
                vec![
                    s.get("np")?.attr("convolve")?.kw(
                        vec![s.get("speech")?, list(vec![v(1i64), v(1i64), v(1i64)])?],
                        vec![("mode", v("same"))],
                    )?,
                    v(0i64),
                ],
            )?,
        )?;

        {
            let value = op(
                "imul",
                vec![
                    s.get("clean")?.at(slice(none(), s.get("end")?, none())?)?,
                    s.get("np")?
                        .m("repeat", vec![s.get("keep")?, s.get("block")?])?
                        .at(slice(none(), s.get("end")?, none())?)?,
                ],
            )?;
            s.get("clean")?
                .put(slice(none(), s.get("end")?, none())?, value)?;
        }
    }
    Ok(Flow::Return(s.get("clean")?))
}

// Attenuate sustained notes, preserving short consonants and onset timing.
fn handle_reduce_music(s: Scope) -> Body {
    if !({
        let left = op("floordiv", vec![s.get("RATE")?, v(2i64)])?;
        let right = s.get("len")?.call(vec![s.get("pcm")?])?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = s.get("MAX_INPUT")?;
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
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1] = tuple(vec![v(1024i64), v(256i64)])?.unpack()?;
        s.set("size", part0)?;
        s.set("hop", part1)?;
    }
    s.set(
        "padded",
        s.get("np")?.m("pad", vec![s.get("pcm")?, s.get("size")?])?,
    )?;

    s.set(
        "frames",
        s.get("np")?
            .attr("lib")?
            .attr("stride_tricks")?
            .m(
                "sliding_window_view",
                vec![s.get("padded")?, s.get("size")?],
            )?
            .at(slice(none(), none(), s.get("hop")?)?)?,
    )?;

    s.set("window", s.get("np")?.m("hanning", vec![s.get("size")?])?)?;

    s.set(
        "spec",
        s.get("np")?.attr("fft")?.m(
            "rfft",
            vec![op("mul", vec![s.get("frames")?, s.get("window")?])?],
        )?,
    )?;

    s.set("mag", s.get("abs")?.call(vec![s.get("spec")?])?)?;

    // Require a persistent bass or chord component before filtering.
    s.set(
        "low",
        s.get("mag")?
            .at(tuple(vec![
                slice(none(), none(), none())?,
                slice(v(2i64), v(30i64), none())?,
            ])?)?
            .attr("max")?
            .kw(vec![], vec![("axis", v(1i64))])?,
    )?;

    if op(
        "lt",
        vec![
            s.get("np")?.m("median", vec![s.get("low")?])?,
            s.get("max")?.call(vec![
                v(0.0001f64),
                op("mul", vec![v(0.14f64), s.get("mag")?.m("max", vec![])?])?,
            ])?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    // About 300 ms of local context, so a change of chord follows the music.
    s.set(
        "context",
        s.get("np")?
            .attr("lib")?
            .attr("stride_tricks")?
            .attr("sliding_window_view")?
            .kw(
                vec![
                    s.get("np")?.m(
                        "pad",
                        vec![
                            s.get("mag")?,
                            tuple(vec![
                                tuple(vec![v(9i64), v(9i64)])?,
                                tuple(vec![v(0i64), v(0i64)])?,
                            ])?,
                        ],
                    )?,
                    v(19i64),
                ],
                vec![("axis", v(0i64))],
            )?,
    )?;

    s.set(
        "floor",
        s.get("np")?.attr("median")?.kw(
            vec![s.get("context")?],
            vec![("axis", op("neg", vec![v(1i64)])?)],
        )?,
    )?;

    s.set(
        "mask",
        s.get("np")?.m(
            "clip",
            vec![
                op(
                    "sub",
                    vec![
                        v(1i64),
                        op(
                            "truediv",
                            vec![
                                op("mul", vec![v(1.35f64), s.get("floor")?])?,
                                op("add", vec![s.get("mag")?, v(1e-10f64)])?,
                            ],
                        )?,
                    ],
                )?,
                v(0.06f64),
                v(1i64),
            ],
        )?,
    )?;

    {
        let value = op(
            "imul",
            vec![
                s.get("mask")?.at(tuple(vec![
                    slice(none(), none(), none())?,
                    slice(none(), v(6i64), none())?,
                ])?)?,
                v(0.1f64),
            ],
        )?;
        s.get("mask")?.put(
            tuple(vec![
                slice(none(), none(), none())?,
                slice(none(), v(6i64), none())?,
            ])?,
            value,
        )?;
    }
    s.set("out", s.get("np")?.m("zeros_like", vec![s.get("padded")?])?)?;

    for item in s
        .get("enumerate")?
        .call(vec![op(
            "mul",
            vec![
                s.get("np")?.attr("fft")?.m(
                    "irfft",
                    vec![op("mul", vec![s.get("spec")?, s.get("mask")?])?],
                )?,
                s.get("window")?,
            ],
        )?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("frame", part1)?;
        }
        {
            let value = op(
                "iadd",
                vec![
                    s.get("out")?.at(slice(
                        op("mul", vec![s.get("i")?, s.get("hop")?])?,
                        op(
                            "add",
                            vec![op("mul", vec![s.get("i")?, s.get("hop")?])?, s.get("size")?],
                        )?,
                        none(),
                    )?)?,
                    op("truediv", vec![s.get("frame")?, v(1.5f64)])?,
                ],
            )?;
            s.get("out")?.put(
                slice(
                    op("mul", vec![s.get("i")?, s.get("hop")?])?,
                    op(
                        "add",
                        vec![op("mul", vec![s.get("i")?, s.get("hop")?])?, s.get("size")?],
                    )?,
                    none(),
                )?,
                value,
            )?;
        }
    }
    return Ok(Flow::Return(s.get("out")?.at(slice(
        s.get("size")?,
        op("neg", vec![s.get("size")?])?,
        none(),
    )?)?));
    Ok(Flow::Next)
}

fn handle_clean(s: Scope) -> Body {
    s.set(
        "result",
        s.get("remove_echo")?
            .call(vec![s.get("pcm")?, s.get("reference")?])?,
    )?;

    if s.get("playing")?.truth()? {
        s.set(
            "filtered",
            s.get("reduce_music")?.call(vec![{
                if s.get("result")?.is(none()) {
                    s.get("pcm")?
                } else {
                    s.get("result")?
                }
            }])?,
        )?;

        if !s.get("filtered")?.is(none()) {
            return Ok(Flow::Return(tuple(vec![
                s.get("filtered")?,
                v(!s.get("result")?.is(none())),
            ])?));
        }
    }
    return Ok(Flow::Return(tuple(vec![
        s.get("result")?,
        v(!s.get("result")?.is(none())),
    ])?));
    Ok(Flow::Next)
}
