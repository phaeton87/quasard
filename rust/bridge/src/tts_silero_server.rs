use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    match name {
        "tts_silero_server._load" => finish(handle_load(s)),
        "tts_silero_server.health" => finish(handle_health(s)),
        "tts_silero_server.speech" => finish(handle_speech(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_load(s: Scope) -> Body {
    if s.get("_model")?.is(none()) {
        {
            let [part0, part1] = s
                .get("torch")?
                .attr("hub")?
                .attr("load")?
                .kw(
                    vec![],
                    vec![
                        ("repo_or_dir", v("snakers4/silero-models")),
                        ("model", v("silero_tts")),
                        ("language", v("ru")),
                        (
                            "speaker",
                            s.get("os")?
                                .attr("environ")?
                                .m("get", vec![v("SILERO_MODEL"), v("v5_6_ru")])?,
                        ),
                        ("trust_repo", v(true)),
                    ],
                )?
                .unpack()?;
            s.set("model", part0)?;
            s.set("_", part1)?;
        }
        let _ = s.get("model")?.m(
            "to",
            vec![s.get("torch")?.m(
                "device",
                vec![{
                    if s.get("torch")?
                        .attr("cuda")?
                        .m("is_available", vec![])?
                        .truth()?
                    {
                        v("cuda")
                    } else {
                        v("cpu")
                    }
                }],
            )?],
        )?;
        s.global("_model", s.get("model")?)?;
    }
    Ok(Flow::Return(s.get("_model")?))
}

fn handle_health(s: Scope) -> Body {
    return Ok(Flow::Return(dict(vec![
        (v("status"), v("ok")),
        (v("speaker"), s.get("SPEAKER")?),
    ])?));
    Ok(Flow::Next)
}

fn handle_speech(s: Scope) -> Body {
    s.set("model", s.get("_load")?.call(vec![])?)?;

    s.set(
        "speakers",
        s.get("list")?.call(vec![{
            let value =
                s.get("getattr")?
                    .call(vec![s.get("model")?, v("speakers"), tuple(vec![])?])?;
            if value.truth()? {
                value
            } else {
                tuple(vec![])?
            }
        }])?,
    )?;

    s.set("requested", {
        let value = s.get("body")?.attr("voice")?;
        if value.truth()? { value } else { v("") }
    })?;

    s.set("speaker", {
        if s.get("speakers")?.has(s.get("requested")?)? {
            s.get("requested")?
        } else {
            s.get("SPEAKER")?
        }
    })?;

    // На проверенной CPU-сборке не удерживаем планы оптимизации TorchScript.
    // Флаг задаётся только для этого сервиса. Состояние рабочего потока
    // восстанавливается даже при ошибке синтеза.
    s.set("simple", {
        let value = op(
            "eq",
            vec![
                s.get("os")?
                    .attr("environ")?
                    .m("get", vec![v("SILERO_CPU_SIMPLE_JIT")])?,
                v("1"),
            ],
        )?;
        if !value.truth()? {
            value
        } else {
            {
                let value = v(!(s
                    .get("torch")?
                    .attr("cuda")?
                    .m("is_available", vec![])?
                    .truth()?));
                if !value.truth()? {
                    value
                } else {
                    s.get("hasattr")?
                        .call(vec![s.get("torch")?.attr("jit")?, v("optimized_execution")])?
                }
            }
        }
    })?;

    {
        let manager = {
            if s.get("simple")?.truth()? {
                s.get("torch")?
                    .attr("jit")?
                    .m("optimized_execution", vec![v(false)])?
            } else {
                s.get("nullcontext")?.call(vec![])?
            }
        };
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "audio",
                s.get("model")?.attr("apply_tts")?.kw(
                    vec![],
                    vec![
                        ("text", s.get("body")?.attr("input")?),
                        ("speaker", s.get("speaker")?),
                        ("sample_rate", s.get("SAMPLE_RATE")?),
                    ],
                )?,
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
    s.set("buf", s.get("io")?.m("BytesIO", vec![])?)?;

    let _ = s.get("sf")?.attr("write")?.kw(
        vec![
            s.get("buf")?,
            s.get("audio")?.m("cpu", vec![])?.m("numpy", vec![])?,
            s.get("SAMPLE_RATE")?,
        ],
        vec![("format", v("WAV"))],
    )?;
    return Ok(Flow::Return(s.get("Response")?.kw(
        vec![],
        vec![
            ("content", s.get("buf")?.m("getvalue", vec![])?),
            ("media_type", v("audio/wav")),
        ],
    )?));
    Ok(Flow::Next)
}
