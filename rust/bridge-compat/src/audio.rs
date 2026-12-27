use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    match name {
        "audio.OggDemuxer_feed" => finish(handle_oggdemuxer_feed(s)),
        "audio.OpusStreamDecoder___init__" => finish(handle_opusstreamdecoder_init(s)),
        "audio.OpusStreamDecoder_feed" => finish(handle_opusstreamdecoder_feed(s)),
        "audio.OpusStreamDecoder_pcm" => finish(handle_opusstreamdecoder_pcm(s)),
        "audio.decode_any" => finish(handle_decode_any(s)),
        "audio.pcm_to_ogg_opus" => finish(handle_pcm_to_ogg_opus(s)),
        "audio.decode_to_pcm" => finish(handle_decode_to_pcm(s)),
        "audio.any_to_ogg_opus" => finish(handle_any_to_ogg_opus(s)),
        "audio._Sink___init__" => finish(handle_sink_init(s)),
        "audio._Sink_writable" => finish(handle_sink_writable(s)),
        "audio._Sink_write" => finish(handle_sink_write(s)),
        "audio.OggOpusStreamEncoder___init__" => finish(handle_oggopusstreamencoder_init(s)),
        "audio.OggOpusStreamEncoder__take" => finish(handle_oggopusstreamencoder_take(s)),
        "audio.OggOpusStreamEncoder__encode" => finish(handle_oggopusstreamencoder_encode(s)),
        "audio.OggOpusStreamEncoder_add" => finish(handle_oggopusstreamencoder_add(s)),
        "audio.OggOpusStreamEncoder_silence" => finish(handle_oggopusstreamencoder_silence(s)),
        "audio.OggOpusStreamEncoder_close" => finish(handle_oggopusstreamencoder_close(s)),
        "audio.split_ogg_pages" => finish(handle_split_ogg_pages(s)),
        "audio.frame_stream" => finish(handle_frame_stream(s)),
        "audio.parse_stream_frame" => finish(handle_parse_stream_frame(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_oggdemuxer_feed(s: Scope) -> Body {
    {
        let value = op("iadd", vec![s.get("self")?.attr("_buf")?, s.get("data")?])?;
        s.get("self")?.field("_buf", value)?;
    }
    s.set("packets", list(vec![])?)?;

    while v(true).truth()? {
        if op(
            "lt",
            vec![
                s.get("len")?.call(vec![s.get("self")?.attr("_buf")?])?,
                v(27i64),
            ],
        )?
        .truth()?
        {
            break;
        }
        s.set(
            "start",
            s.get("self")?
                .attr("_buf")?
                .m("find", vec![bytes(&[79, 103, 103, 83])])?,
        )?;

        if op("lt", vec![s.get("start")?, v(0i64)])?.truth()? {
            let _ = s.get("self")?.attr("_buf")?.m("clear", vec![])?;
            break;
        }
        if s.get("start")?.truth()? {
            s.get("self")?
                .attr("_buf")?
                .remove(slice(none(), s.get("start")?, none())?)?;
        }
        if op(
            "lt",
            vec![
                s.get("len")?.call(vec![s.get("self")?.attr("_buf")?])?,
                v(27i64),
            ],
        )?
        .truth()?
        {
            break;
        }
        s.set("nsegs", s.get("self")?.attr("_buf")?.at(v(26i64))?)?;

        if op(
            "lt",
            vec![
                s.get("len")?.call(vec![s.get("self")?.attr("_buf")?])?,
                op("add", vec![v(27i64), s.get("nsegs")?])?,
            ],
        )?
        .truth()?
        {
            break;
        }
        s.set(
            "lacing",
            s.get("self")?.attr("_buf")?.at(slice(
                v(27i64),
                op("add", vec![v(27i64), s.get("nsegs")?])?,
                none(),
            )?)?,
        )?;

        s.set("body_len", s.get("sum")?.call(vec![s.get("lacing")?])?)?;

        s.set(
            "total",
            op(
                "add",
                vec![
                    op("add", vec![v(27i64), s.get("nsegs")?])?,
                    s.get("body_len")?,
                ],
            )?,
        )?;

        if op(
            "lt",
            vec![
                s.get("len")?.call(vec![s.get("self")?.attr("_buf")?])?,
                s.get("total")?,
            ],
        )?
        .truth()?
        {
            break;
        }
        s.set(
            "body",
            s.get("bytes")?
                .call(vec![s.get("self")?.attr("_buf")?.at(slice(
                    op("add", vec![v(27i64), s.get("nsegs")?])?,
                    s.get("total")?,
                    none(),
                )?)?])?,
        )?;

        s.get("self")?
            .attr("_buf")?
            .remove(slice(none(), s.get("total")?, none())?)?;
        s.set("pos", v(0i64))?;

        for item in s.get("lacing")?.items()? {
            s.set("seg", item?)?;
            {
                let value = op(
                    "iadd",
                    vec![
                        s.get("self")?.attr("_partial")?,
                        s.get("body")?.at(slice(
                            s.get("pos")?,
                            op("add", vec![s.get("pos")?, s.get("seg")?])?,
                            none(),
                        )?)?,
                    ],
                )?;
                s.get("self")?.field("_partial", value)?;
            }
            s.set("pos", op("iadd", vec![s.get("pos")?, s.get("seg")?])?)?;

            if op("lt", vec![s.get("seg")?, v(255i64)])?.truth()? {
                let _ = s.get("packets")?.m(
                    "append",
                    vec![
                        s.get("bytes")?
                            .call(vec![s.get("self")?.attr("_partial")?])?,
                    ],
                )?;
                let _ = s.get("self")?.attr("_partial")?.m("clear", vec![])?;
            }
        }
    }
    Ok(Flow::Return(s.get("packets")?))
}

fn handle_opusstreamdecoder_init(s: Scope) -> Body {
    {
        let value = s.get("OggDemuxer")?.call(vec![])?;
        s.get("self")?.field("_demux", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("_codec", value)?;
    }
    {
        let value = s.get("av")?.attr("AudioResampler")?.kw(
            vec![],
            vec![
                ("format", v("flt")),
                ("layout", v("mono")),
                ("rate", s.get("ASR_RATE")?),
            ],
        )?;
        s.get("self")?.field("_resampler", value)?;
    }
    {
        let value = list(vec![])?;
        s.get("self")?.field("_pcm", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("_pts", value)?;
    }
    Ok(Flow::Next)
}

fn handle_opusstreamdecoder_feed(s: Scope) -> Body {
    s.set("out", list(vec![])?)?;

    for item in s
        .get("self")?
        .attr("_demux")?
        .m("feed", vec![s.get("data")?])?
        .items()?
    {
        s.set("pkt", item?)?;
        if s.get("pkt")?
            .m(
                "startswith",
                vec![bytes(&[79, 112, 117, 115, 72, 101, 97, 100])],
            )?
            .truth()?
        {
            {
                let value = s
                    .get("av")?
                    .attr("CodecContext")?
                    .m("create", vec![v("opus"), v("r")])?;
                s.get("self")?.field("_codec", value)?;
            }
            {
                let value = s.get("pkt")?;
                s.get("self")?.attr("_codec")?.field("extradata", value)?;
            }
            continue;
        }
        if (s
            .get("pkt")?
            .m(
                "startswith",
                vec![bytes(&[79, 112, 117, 115, 84, 97, 103, 115])],
            )?
            .truth()?
            || s.get("self")?.attr("_codec")?.is(none()))
        {
            continue;
        }
        match (match (|| -> Body {
            s.set(
                "frames",
                s.get("self")?.attr("_codec")?.m(
                    "decode",
                    vec![s.get("av")?.m("Packet", vec![s.get("pkt")?])?],
                )?,
            )?;

            Ok(Flow::Next)
        })() {
            Err(failure) if matches(&failure, s.get("av")?.attr("error")?.attr("FFmpegError")?) => {
                (|| -> Body {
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
        for item in s.get("frames")?.items()? {
            s.set("frame", item?)?;
            {
                let value = none();
                s.get("frame")?.field("pts", value)?;
            }
            for item in s
                .get("self")?
                .attr("_resampler")?
                .m("resample", vec![s.get("frame")?])?
                .items()?
            {
                s.set("rf", item?)?;
                let _ = s.get("out")?.m(
                    "append",
                    vec![
                        s.get("rf")?
                            .m("to_ndarray", vec![])?
                            .m("reshape", vec![op("neg", vec![v(1i64)])?])?,
                    ],
                )?;
            }
        }
    }
    s.set("chunk", {
        if s.get("out")?.truth()? {
            s.get("np")?.m("concatenate", vec![s.get("out")?])?
        } else {
            s.get("np")?.attr("zeros")?.kw(
                vec![v(0i64)],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?
        }
    })?;

    if s.get("chunk")?.attr("size")?.truth()? {
        let _ = s
            .get("self")?
            .attr("_pcm")?
            .m("append", vec![s.get("chunk")?])?;
    }
    Ok(Flow::Return(s.get("chunk")?))
}

fn handle_opusstreamdecoder_pcm(s: Scope) -> Body {
    return Ok(Flow::Return({
        if s.get("self")?.attr("_pcm")?.truth()? {
            s.get("np")?
                .m("concatenate", vec![s.get("self")?.attr("_pcm")?])?
        } else {
            s.get("np")?.attr("zeros")?.kw(
                vec![v(0i64)],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?
        }
    }));
    Ok(Flow::Next)
}

// Любой контейнер (wav/mp3/ogg) -> float32 PCM 16 кГц моно.
fn handle_decode_any(s: Scope) -> Body {
    {
        let manager = s.get("av")?.m(
            "open",
            vec![s.get("io")?.m("BytesIO", vec![s.get("data")?])?],
        )?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("container", entered)?;
            s.set(
                "resampler",
                s.get("av")?.attr("AudioResampler")?.kw(
                    vec![],
                    vec![
                        ("format", v("flt")),
                        ("layout", v("mono")),
                        ("rate", s.get("ASR_RATE")?),
                    ],
                )?,
            )?;

            s.set("chunks", list(vec![])?)?;

            for item in s
                .get("container")?
                .attr("decode")?
                .kw(vec![], vec![("audio", v(0i64))])?
                .items()?
            {
                s.set("frame", item?)?;
                {
                    let value = none();
                    s.get("frame")?.field("pts", value)?;
                }
                for item in s
                    .get("resampler")?
                    .m("resample", vec![s.get("frame")?])?
                    .items()?
                {
                    s.set("rf", item?)?;
                    let _ = s.get("chunks")?.m(
                        "append",
                        vec![
                            s.get("rf")?
                                .m("to_ndarray", vec![])?
                                .m("reshape", vec![op("neg", vec![v(1i64)])?])?,
                        ],
                    )?;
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
    return Ok(Flow::Return({
        if s.get("chunks")?.truth()? {
            s.get("np")?.m("concatenate", vec![s.get("chunks")?])?
        } else {
            s.get("np")?.attr("zeros")?.kw(
                vec![v(0i64)],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?
        }
    }));
    Ok(Flow::Next)
}

// float32/int16 PCM моно -> Ogg/Opus 48 кГц моно (формат ответа TTS Яндекса).
fn handle_pcm_to_ogg_opus(s: Scope) -> Body {
    if op(
        "ne",
        vec![s.get("pcm")?.attr("dtype")?, s.get("np")?.attr("int16")?],
    )?
    .truth()?
    {
        s.set(
            "pcm",
            op(
                "mul",
                vec![
                    s.get("np")?.m(
                        "clip",
                        vec![s.get("pcm")?, op("neg", vec![v(1.0f64)])?, v(1.0f64)],
                    )?,
                    v(32767i64),
                ],
            )?
            .m("astype", vec![s.get("np")?.attr("int16")?])?,
        )?;
    }
    s.set("buf", s.get("io")?.m("BytesIO", vec![])?)?;

    {
        let manager = s
            .get("av")?
            .attr("open")?
            .kw(vec![s.get("buf")?, v("w")], vec![("format", v("ogg"))])?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("out", entered)?;
            s.set(
                "stream",
                s.get("out")?
                    .attr("add_stream")?
                    .kw(vec![v("libopus")], vec![("rate", v(48000i64))])?,
            )?;

            {
                let value = v("mono");
                s.get("stream")?.field("layout", value)?;
            }
            {
                let value = s.get("bitrate")?;
                s.get("stream")?.field("bit_rate", value)?;
            }
            s.set(
                "resampler",
                s.get("av")?.attr("AudioResampler")?.kw(
                    vec![],
                    vec![
                        ("format", v("s16")),
                        ("layout", v("mono")),
                        ("rate", v(48000i64)),
                    ],
                )?,
            )?;

            s.set(
                "frame",
                s.get("av")?.attr("AudioFrame")?.attr("from_ndarray")?.kw(
                    vec![
                        s.get("pcm")?
                            .m("reshape", vec![v(1i64), op("neg", vec![v(1i64)])?])?,
                    ],
                    vec![("format", v("s16")), ("layout", v("mono"))],
                )?,
            )?;

            {
                let value = s.get("rate")?;
                s.get("frame")?.field("sample_rate", value)?;
            }
            for item in s
                .get("resampler")?
                .m("resample", vec![s.get("frame")?])?
                .items()?
            {
                s.set("rf", item?)?;
                for item in s.get("stream")?.m("encode", vec![s.get("rf")?])?.items()? {
                    s.set("p", item?)?;
                    let _ = s.get("out")?.m("mux", vec![s.get("p")?])?;
                }
            }
            for item in s.get("resampler")?.m("resample", vec![none()])?.items()? {
                s.set("rf", item?)?;
                for item in s.get("stream")?.m("encode", vec![s.get("rf")?])?.items()? {
                    s.set("p", item?)?;
                    let _ = s.get("out")?.m("mux", vec![s.get("p")?])?;
                }
            }
            for item in s.get("stream")?.m("encode", vec![none()])?.items()? {
                s.set("p", item?)?;
                let _ = s.get("out")?.m("mux", vec![s.get("p")?])?;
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
    Ok(Flow::Return(s.get("buf")?.m("getvalue", vec![])?))
}

// mp3/wav/... -> float32 PCM моно с частотой rate.
fn handle_decode_to_pcm(s: Scope) -> Body {
    {
        let manager = s.get("av")?.m(
            "open",
            vec![s.get("io")?.m("BytesIO", vec![s.get("data")?])?],
        )?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("container", entered)?;
            s.set(
                "resampler",
                s.get("av")?.attr("AudioResampler")?.kw(
                    vec![],
                    vec![
                        ("format", v("flt")),
                        ("layout", v("mono")),
                        ("rate", s.get("rate")?),
                    ],
                )?,
            )?;

            s.set("chunks", list(vec![])?)?;

            for item in s
                .get("container")?
                .attr("decode")?
                .kw(vec![], vec![("audio", v(0i64))])?
                .items()?
            {
                s.set("frame", item?)?;
                {
                    let value = none();
                    s.get("frame")?.field("pts", value)?;
                }
                for item in s
                    .get("resampler")?
                    .m("resample", vec![s.get("frame")?])?
                    .items()?
                {
                    s.set("rf", item?)?;
                    let _ = s.get("chunks")?.m(
                        "append",
                        vec![
                            s.get("rf")?
                                .m("to_ndarray", vec![])?
                                .m("reshape", vec![op("neg", vec![v(1i64)])?])?,
                        ],
                    )?;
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
    return Ok(Flow::Return({
        if s.get("chunks")?.truth()? {
            s.get("np")?.m("concatenate", vec![s.get("chunks")?])?
        } else {
            s.get("np")?.attr("zeros")?.kw(
                vec![v(0i64)],
                vec![("dtype", s.get("np")?.attr("float32")?)],
            )?
        }
    }));
    Ok(Flow::Next)
}

// mp3/wav/... -> Ogg/Opus 48 кГц.
fn handle_any_to_ogg_opus(s: Scope) -> Body {
    s.set("pcm", s.get("decode_to_pcm")?.call(vec![s.get("data")?])?)?;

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
        v(48000i64),
    ])?));
    Ok(Flow::Next)
}

fn handle_sink_init(s: Scope) -> Body {
    {
        let value = s.get("bytearray")?.call(vec![])?;
        s.get("self")?.field("buf", value)?;
    }
    Ok(Flow::Next)
}

fn handle_sink_writable(s: Scope) -> Body {
    Ok(Flow::Return(v(true)))
}

fn handle_sink_write(s: Scope) -> Body {
    {
        let value = op("iadd", vec![s.get("self")?.attr("buf")?, s.get("b")?])?;
        s.get("self")?.field("buf", value)?;
    }
    Ok(Flow::Return(s.get("len")?.call(vec![s.get("b")?])?))
}

fn handle_oggopusstreamencoder_init(s: Scope) -> Body {
    {
        let value = s.get("_Sink")?.call(vec![])?;
        s.get("self")?.field("_sink", value)?;
    }
    // page_duration (мкс) — страницы по ~100 мс, чтобы звук уходил без задержки
    {
        let value = s.get("av")?.attr("open")?.kw(
            vec![s.get("self")?.attr("_sink")?, v("w")],
            vec![
                ("format", v("ogg")),
                ("options", dict(vec![(v("page_duration"), v("100000"))])?),
            ],
        )?;
        s.get("self")?.field("_out", value)?;
    }
    {
        let value = s
            .get("self")?
            .attr("_out")?
            .attr("add_stream")?
            .kw(vec![v("libopus")], vec![("rate", v(48000i64))])?;
        s.get("self")?.field("_stream", value)?;
    }
    {
        let value = v("mono");
        s.get("self")?.attr("_stream")?.field("layout", value)?;
    }
    {
        let value = s.get("bitrate")?;
        s.get("self")?.attr("_stream")?.field("bit_rate", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("_resamplers", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("_pts", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("_sent", value)?;
    }
    Ok(Flow::Next)
}

fn handle_oggopusstreamencoder_take(s: Scope) -> Body {
    s.set(
        "data",
        s.get("bytes")?.call(vec![
            s.get("self")?.attr("_sink")?.attr("buf")?.at(slice(
                s.get("self")?.attr("_sent")?,
                none(),
                none(),
            )?)?,
        ])?,
    )?;

    {
        let value = s
            .get("len")?
            .call(vec![s.get("self")?.attr("_sink")?.attr("buf")?])?;
        s.get("self")?.field("_sent", value)?;
    }
    Ok(Flow::Return(s.get("data")?))
}

fn handle_oggopusstreamencoder_encode(s: Scope) -> Body {
    for item in s
        .get("self")?
        .attr("_stream")?
        .m("encode", vec![s.get("frame")?])?
        .items()?
    {
        s.set("p", item?)?;
        let _ = s.get("self")?.attr("_out")?.m("mux", vec![s.get("p")?])?;
    }
    Ok(Flow::Next)
}

fn handle_oggopusstreamencoder_add(s: Scope) -> Body {
    if op(
        "ne",
        vec![s.get("pcm")?.attr("dtype")?, s.get("np")?.attr("int16")?],
    )?
    .truth()?
    {
        s.set(
            "pcm",
            op(
                "mul",
                vec![
                    s.get("np")?.m(
                        "clip",
                        vec![s.get("pcm")?, op("neg", vec![v(1.0f64)])?, v(1.0f64)],
                    )?,
                    v(32767i64),
                ],
            )?
            .m("astype", vec![s.get("np")?.attr("int16")?])?,
        )?;
    }
    s.set(
        "rs",
        s.get("self")?.attr("_resamplers")?.m(
            "setdefault",
            vec![
                s.get("rate")?,
                s.get("av")?.attr("AudioResampler")?.kw(
                    vec![],
                    vec![
                        ("format", v("s16")),
                        ("layout", v("mono")),
                        ("rate", v(48000i64)),
                        ("frame_size", v(960i64)),
                    ],
                )?,
            ],
        )?,
    )?;

    s.set(
        "frame",
        s.get("av")?.attr("AudioFrame")?.attr("from_ndarray")?.kw(
            vec![
                s.get("pcm")?
                    .m("reshape", vec![v(1i64), op("neg", vec![v(1i64)])?])?,
            ],
            vec![("format", v("s16")), ("layout", v("mono"))],
        )?,
    )?;

    {
        let value = s.get("rate")?;
        s.get("frame")?.field("sample_rate", value)?;
    }
    for item in s.get("rs")?.m("resample", vec![s.get("frame")?])?.items()? {
        s.set("rf", item?)?;
        {
            let value = s.get("self")?.attr("_pts")?;
            s.get("rf")?.field("pts", value)?;
        }
        {
            let value = op(
                "iadd",
                vec![s.get("self")?.attr("_pts")?, s.get("rf")?.attr("samples")?],
            )?;
            s.get("self")?.field("_pts", value)?;
        }
        let _ = s.get("self")?.m("_encode", vec![s.get("rf")?])?;
    }
    Ok(Flow::Return(s.get("self")?.m("_take", vec![])?))
}

fn handle_oggopusstreamencoder_silence(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("self")?.m(
        "add",
        vec![
            s.get("np")?.attr("zeros")?.kw(
                vec![s.get("int")?.call(vec![op("mul",vec![v(48000i64),s.get("seconds")?])?])?],
                vec![("dtype", s.get("np")?.attr("int16")?)],
            )?,
            v(48000i64),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_oggopusstreamencoder_close(s: Scope) -> Body {
    for item in s
        .get("self")?
        .attr("_resamplers")?
        .m("values", vec![])?
        .items()?
    {
        s.set("rs", item?)?;
        for item in s.get("rs")?.m("resample", vec![none()])?.items()? {
            s.set("rf", item?)?;
            {
                let value = s.get("self")?.attr("_pts")?;
                s.get("rf")?.field("pts", value)?;
            }
            {
                let value = op(
                    "iadd",
                    vec![s.get("self")?.attr("_pts")?, s.get("rf")?.attr("samples")?],
                )?;
                s.get("self")?.field("_pts", value)?;
            }
            let _ = s.get("self")?.m("_encode", vec![s.get("rf")?])?;
        }
    }
    let _ = s.get("self")?.m("_encode", vec![none()])?;
    let _ = s.get("self")?.attr("_out")?.m("close", vec![])?;
    Ok(Flow::Return(s.get("self")?.m("_take", vec![])?))
}

// Режет Ogg по границам страниц на куски не больше max_chunk (для стриминга).
fn handle_split_ogg_pages(s: Scope) -> Body {
    s.set("pages", list(vec![])?)?;

    s.set("pos", v(0i64))?;

    while (op(
        "le",
        vec![
            op("add", vec![s.get("pos")?, v(27i64)])?,
            s.get("len")?.call(vec![s.get("data")?])?,
        ],
    )?
    .truth()?
        && op(
            "eq",
            vec![
                s.get("data")?.at(slice(
                    s.get("pos")?,
                    op("add", vec![s.get("pos")?, v(4i64)])?,
                    none(),
                )?)?,
                bytes(&[79, 103, 103, 83]),
            ],
        )?
        .truth()?)
    {
        s.set(
            "nsegs",
            s.get("data")?
                .at(op("add", vec![s.get("pos")?, v(26i64)])?)?,
        )?;

        s.set(
            "total",
            op(
                "add",
                vec![
                    op("add", vec![v(27i64), s.get("nsegs")?])?,
                    s.get("sum")?.call(vec![s.get("data")?.at(slice(
                        op("add", vec![s.get("pos")?, v(27i64)])?,
                        op(
                            "add",
                            vec![op("add", vec![s.get("pos")?, v(27i64)])?, s.get("nsegs")?],
                        )?,
                        none(),
                    )?)?])?,
                ],
            )?,
        )?;

        let _ = s.get("pages")?.m(
            "append",
            vec![s.get("data")?.at(slice(
                s.get("pos")?,
                op("add", vec![s.get("pos")?, s.get("total")?])?,
                none(),
            )?)?],
        )?;
        s.set("pos", op("iadd", vec![s.get("pos")?, s.get("total")?])?)?;
    }
    if op(
        "lt",
        vec![s.get("pos")?, s.get("len")?.call(vec![s.get("data")?])?],
    )?
    .truth()?
    {
        let _ = s.get("pages")?.m(
            "append",
            vec![s.get("data")?.at(slice(s.get("pos")?, none(), none())?)?],
        )?;
    }
    s.set("chunks", list(vec![])?)?;

    s.set("cur", bytes(&[]))?;

    for item in s.get("pages")?.items()? {
        s.set("p", item?)?;
        if (s.get("cur")?.truth()?
            && op(
                "gt",
                vec![
                    op(
                        "add",
                        vec![
                            s.get("len")?.call(vec![s.get("cur")?])?,
                            s.get("len")?.call(vec![s.get("p")?])?,
                        ],
                    )?,
                    s.get("max_chunk")?,
                ],
            )?
            .truth()?)
        {
            let _ = s.get("chunks")?.m("append", vec![s.get("cur")?])?;
            s.set("cur", bytes(&[]))?;
        }
        s.set("cur", op("iadd", vec![s.get("cur")?, s.get("p")?])?)?;
    }
    if s.get("cur")?.truth()? {
        let _ = s.get("chunks")?.m("append", vec![s.get("cur")?])?;
    }
    Ok(Flow::Return(s.get("chunks")?))
}

// Бинарный WS-фрейм uniproxy: 4 байта streamId (big-endian) + данные.
fn handle_frame_stream(s: Scope) -> Body {
    return Ok(Flow::Return(op(
        "add",
        vec![
            s.get("struct")?
                .m("pack", vec![v(">I"), s.get("stream_id")?])?,
            s.get("payload")?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_parse_stream_frame(s: Scope) -> Body {
    return Ok(Flow::Return(tuple(vec![
        s.get("struct")?
            .m(
                "unpack",
                vec![v(">I"), s.get("data")?.at(slice(none(), v(4i64), none())?)?],
            )?
            .at(v(0i64))?,
        s.get("data")?.at(slice(v(4i64), none(), none())?)?,
    ])?));
    Ok(Flow::Next)
}
