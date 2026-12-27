use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    match name {
        "protocol.mid" => finish(handle_mid(s)),
        "protocol.directive" => finish(handle_directive(s)),
        "protocol.stream_control" => finish(handle_stream_control(s)),
        "protocol.sync_state_response" => finish(handle_sync_state_response(s)),
        "protocol.push_notify" => finish(handle_push_notify(s)),
        "protocol.input_start_ack" => finish(handle_input_start_ack(s)),
        "protocol.asr_result" => finish(handle_asr_result(s)),
        "protocol.spotter_validation" => finish(handle_spotter_validation(s)),
        "protocol.vins_response" => finish(handle_vins_response(s)),
        "protocol.tts_speak" => finish(handle_tts_speak(s)),
        "protocol.client_action" => finish(handle_client_action(s)),
        _ => Err(unknown(name)),
    }
}

// messageId в стиле uniproxy: 4 группы hex через дефис.
fn handle_mid(s: Scope) -> Body {
    s.set("h", s.get("uuid")?.m("uuid4", vec![])?.attr("hex")?)?;

    return Ok(Flow::Return(combine(vec![
        format_field(s.get("h")?.at(slice(v(0i64), v(8i64), none())?)?, "", v(""))?,
        v("-"),
        format_field(
            s.get("h")?.at(slice(v(8i64), v(16i64), none())?)?,
            "",
            v(""),
        )?,
        v("-"),
        format_field(
            s.get("h")?.at(slice(v(16i64), v(24i64), none())?)?,
            "",
            v(""),
        )?,
        v("-"),
        format_field(
            s.get("h")?.at(slice(v(24i64), v(32i64), none())?)?,
            "",
            v(""),
        )?,
    ])?));
    Ok(Flow::Next)
}

fn handle_directive(s: Scope) -> Body {
    s.set(
        "header",
        dict(vec![
            (v("namespace"), s.get("namespace")?),
            (v("name"), s.get("name")?),
            (v("messageId"), s.get("mid")?.call(vec![])?),
        ])?,
    )?;

    if !s.get("ref")?.is(none()) {
        {
            let value = s.get("ref")?;
            s.get("header")?.put(v("refMessageId"), value)?;
        }
    }
    if !s.get("stream_id")?.is(none()) {
        {
            let value = s.get("stream_id")?;
            s.get("header")?.put(v("streamId"), value)?;
        }
    }
    let _ = s.get("header")?.m("update", vec![s.get("header_extra")?])?;
    return Ok(Flow::Return(dict(vec![(
        v("directive"),
        dict(vec![
            (v("header"), s.get("header")?),
            (v("payload"), s.get("payload")?),
        ])?,
    )])?));
    Ok(Flow::Next)
}

fn handle_stream_control(s: Scope) -> Body {
    // action 0 — закрыть поток; reason 0 — штатно
    return Ok(Flow::Return(dict(vec![(
        v("streamcontrol"),
        dict(vec![
            (v("messageId"), s.get("mid")?.call(vec![])?),
            (v("reason"), s.get("reason")?),
            (v("action"), s.get("action")?),
            (v("streamId"), s.get("stream_id")?),
        ])?,
    )])?));
    Ok(Flow::Next)
}

fn handle_sync_state_response(s: Scope) -> Body {
    s.set(
        "d",
        s.get("directive")?.kw(
            vec![
                v("System"),
                v("SynchronizeStateResponse"),
                dict(vec![(v("SessionId"), s.get("session_id")?)])?,
            ],
            vec![("ref", s.get("ref")?)],
        )?,
    )?;

    let _ = s
        .get("d")?
        .at(v("directive"))?
        .at(v("header"))?
        .m("pop", vec![v("messageId")])?;
    Ok(Flow::Return(s.get("d")?))
}

fn handle_push_notify(s: Scope) -> Body {
    s.set(
        "ack",
        s.get("int")?.call(vec![op(
            "mul",
            vec![s.get("time")?.m("time", vec![])?, v(1000i64)],
        )?])?,
    )?;

    return Ok(Flow::Return(s.get("directive")?.kw(
        vec![
            v("System"),
            v("Push"),
            dict(vec![
                (
                    v("analytics_meta_info"),
                    dict(vec![(
                        v("request_id"),
                        combine(vec![
                            format_field(op("mul", vec![s.get("ack")?, v(1000i64)])?, "", v(""))?,
                            v("$"),
                            format_field(s.get("ref")?, "", v(""))?,
                            v("$"),
                            format_field(s.get("mid")?.call(vec![])?, "", v(""))?,
                        ])?,
                    )])?,
                ),
                (
                    v("directives"),
                    list(vec![dict(vec![
                        (v("name"), v("notify")),
                        (v("payload"), dict(vec![(v("version_id"), v("0"))])?),
                    ])?])?,
                ),
            ])?,
        ],
        vec![("ack", s.get("ack")?)],
    )?));
    Ok(Flow::Next)
}

fn handle_input_start_ack(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("directive")?.kw(
        vec![
            v("System"),
            v("InputStartAck"),
            dict(vec![(
                v("input_start_ack"),
                dict(vec![(
                    v("request_start_time"),
                    s.get("int")?.call(vec![op(
                        "mul",
                        vec![s.get("time")?.m("time", vec![])?, v(1000000i64)],
                    )?])?,
                )])?,
            )])?,
        ],
        vec![("ref", s.get("ref")?)],
    )?));
    Ok(Flow::Next)
}

fn handle_asr_result(s: Scope) -> Body {
    s.set("words", {
        let source = s.get("text")?.m("split", vec![])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("w", item?)?;
            out.m(
                "append",
                vec![dict(vec![
                    (v("value"), s.get("w")?),
                    (v("confidence"), v(1i64)),
                ])?],
            )?;
        }
        out
    })?;

    s.set(
        "recognition",
        list(vec![dict(vec![
            (v("normalized"), s.get("text")?),
            (v("words"), s.get("words")?),
            (v("confidence"), {
                if s.get("text")?.truth()? {
                    op("neg", vec![v(0.5f64)])?
                } else {
                    op("neg", vec![v(0.001f64)])?
                }
            }),
            (v("parentModel"), v("")),
        ])?])?,
    )?;

    s.set(
        "payload",
        dict(vec![
            (v("recognition"), s.get("recognition")?),
            (v("messagesCount"), v(1i64)),
            (v("metainfo"), dict(vec![])?),
            (v("responseCode"), v("OK")),
            (v("doNotSendToClient"), v(false)),
            (v("asr_partial_number"), s.get("partial_number")?),
            (v("endOfUtt"), s.get("end_of_utt")?),
            (v("bioResult"), list(vec![])?),
            (v("contextRef"), list(vec![])?),
            (
                v("durationProcessedAudio"),
                s.get("str")?.call(vec![s.get("duration_ms")?])?,
            ),
            (v("whisperInfo"), dict(vec![(v("isWhisper"), v(false))])?),
        ])?,
    )?;

    if s.get("end_of_utt")?.truth()? {
        {
            let value = dict(vec![
                (v("version"), v("aqw")),
                (v("topic"), v("gigaam")),
                (v("serverHostname"), v("local")),
                (v("serverVersion"), v("1")),
            ])?;
            s.get("payload")?.put(v("metainfo"), value)?;
        }
    }
    return Ok(Flow::Return(s.get("directive")?.kw(
        vec![v("ASR"), v("Result"), s.get("payload")?],
        vec![("ref", s.get("ref")?), ("eventId", s.get("ref")?)],
    )?));
    Ok(Flow::Next)
}

fn handle_spotter_validation(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("directive")?.kw(
        vec![
            v("Spotter"),
            v("Validation"),
            dict(vec![
                (v("allow_activation_by_unvalidated_spotter"), v(0i64)),
                (
                    v("multiactivation_id"),
                    combine(vec![
                        format_field(
                            s.get("int")?.call(vec![op(
                                "mul",
                                vec![s.get("time")?.m("time", vec![])?, v(1000i64)],
                            )?])?,
                            "",
                            v(""),
                        )?,
                        format_field(s.get("device_id")?, "", v(""))?,
                    ])?,
                ),
                (v("valid"), s.get("int")?.call(vec![s.get("valid")?])?),
                (v("result"), s.get("int")?.call(vec![s.get("valid")?])?),
                (v("canceled_cause_of_multiactivation"), v(0i64)),
            ])?,
        ],
        vec![("ref", s.get("ref")?)],
    )?));
    Ok(Flow::Next)
}

// Vins.VinsResponse. text — карточка (отображение), speech — что озвучиваем.
fn handle_vins_response(s: Scope) -> Body {
    s.set(
        "has_voice",
        s.get("bool")?.call(vec![{
            if !s.get("speech")?.is(none()) {
                s.get("speech")?
            } else {
                s.get("text")?
            }
        }])?,
    )?;

    s.set(
        "response",
        dict(vec![
            (v("experiments"), dict(vec![])?),
            (v("directives_execution_policy"), v("BeforeSpeech")),
            (
                v("directives"),
                s.get("list")?.call(vec![{
                    let value = s.get("directives")?;
                    if value.truth()? { value } else { list(vec![])? }
                }])?,
            ),
        ])?,
    )?;

    if s.get("text")?.truth()? {
        s.set("card_id", s.get("mid")?.call(vec![])?)?;

        {
            let value = dict(vec![
                (v("card_id"), s.get("card_id")?),
                (v("type"), v("simple_text")),
                (v("text"), s.get("text")?),
            ])?;
            s.get("response")?.put(v("card"), value)?;
        }
        {
            let value = list(vec![dict(vec![
                (v("card_id"), s.get("card_id")?),
                (v("type"), v("simple_text")),
                (v("text"), s.get("text")?),
            ])?])?;
            s.get("response")?.put(v("cards"), value)?;
        }
    }
    if s.get("has_voice")?.truth()? {
        // отмечает в последовательности директив место, где играет TTS
        let _ = s.get("response")?.at(v("directives"))?.m(
            "insert",
            vec![
                v(0i64),
                dict(vec![
                    (v("name"), v("tts_play_placeholder")),
                    (v("payload"), dict(vec![(v("channel"), v("Dialog"))])?),
                    (v("sub_name"), v("tts_play_placeholder")),
                    (v("type"), v("client_action")),
                    (v("is_led_silent"), v(true)),
                ])?,
            ],
        )?;
    }
    s.set(
        "voice_response",
        dict(vec![
            (v("has_voice_response"), s.get("has_voice")?),
            (
                v("tts_voice_settings"),
                dict(vec![
                    (v("effective_language"), v("L_RUS")),
                    (v("main_request_language"), v("L_RUS")),
                ])?,
            ),
            (v("should_listen"), s.get("should_listen")?),
        ])?,
    )?;

    if s.get("has_voice")?.truth()? {
        {
            let value = dict(vec![
                (v("type"), v("simple")),
                (v("text"), {
                    if !s.get("speech")?.is(none()) {
                        s.get("speech")?
                    } else {
                        s.get("text")?
                    }
                }),
            ])?;
            s.get("voice_response")?.put(v("output_speech"), value)?;
        }
    }
    s.set(
        "payload",
        dict(vec![
            (v("version"), v("aqw")),
            (
                v("header"),
                dict(vec![
                    (v("response_id"), s.get("mid")?.call(vec![])?),
                    (v("ref_message_id"), s.get("ref")?),
                    (v("request_id"), s.get("request_id")?),
                    (v("sequence_number"), s.get("sequence_number")?),
                    (v("parent_request_id"), s.get("request_id")?),
                    (v("session_id"), s.get("session_id")?),
                    (v("dialog_id"), none()),
                ])?,
            ),
            (v("response"), s.get("response")?),
            (v("voice_response"), s.get("voice_response")?),
        ])?,
    )?;

    return Ok(Flow::Return(s.get("directive")?.kw(
        vec![v("Vins"), v("VinsResponse"), s.get("payload")?],
        vec![("ref", s.get("ref")?)],
    )?));
    Ok(Flow::Next)
}

fn handle_tts_speak(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("directive")?.kw(
        vec![
            v("TTS"),
            v("Speak"),
            dict(vec![
                (v("from_cache"), v(false)),
                (v("enable_bargin"), v(false)),
                (v("lazy_tts_streaming"), v(false)),
                (v("disableInterruptionSpotter"), v(false)),
                (v("format"), v("audio/opus")),
            ])?,
        ],
        vec![("ref", s.get("ref")?), ("stream_id", s.get("stream_id")?)],
    )?));
    Ok(Flow::Next)
}

fn handle_client_action(s: Scope) -> Body {
    s.set(
        "d",
        dict(vec![
            (v("name"), s.get("name")?),
            (v("payload"), {
                let value = s.get("payload")?;
                if value.truth()? { value } else { dict(vec![])? }
            }),
            (v("type"), v("client_action")),
        ])?,
    )?;

    if s.get("sub_name")?.truth()? {
        {
            let value = s.get("sub_name")?;
            s.get("d")?.put(v("sub_name"), value)?;
        }
    }
    Ok(Flow::Return(s.get("d")?))
}
