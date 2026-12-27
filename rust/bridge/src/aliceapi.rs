use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "aliceapi._classes_callback" => finish(handle_classes_callback(s)),
        "aliceapi._classes" => finish(handle_classes(s)),
        "aliceapi.decode_client" => finish(handle_decode_client(s)),
        "aliceapi.encode_server" => finish(handle_encode_server(s)),
        "aliceapi.encode_client" => finish(handle_encode_client(s)),
        "aliceapi.decode_server" => finish(handle_decode_server(s)),
        "aliceapi.from_station" => finish(handle_from_station(s)),
        "aliceapi.to_station" => finish(handle_to_station(s)),
        "aliceapi.client_to_json" => finish(handle_client_to_json(s)),
        "aliceapi._directive" => finish(handle_directive(s)),
        "aliceapi.server_to_proto" => finish(handle_server_to_proto(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_classes_callback(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("message_factory")?.m(
        "GetMessageClass",
        vec![s.get("pool")?.m("FindMessageTypeByName",vec![s.get("n")?])?],
    )?));
    Ok(Flow::Next)
}

fn handle_classes(s: Scope) -> Body {
    s.set(
        "fds",
        s.get("descriptor_pb2")?.attr("FileDescriptorSet")?.m(
            "FromString",
            vec![
                op(
                    "truediv",
                    vec![
                        s.get("Path")?
                            .call(vec![s.get("__file__")?])?
                            .attr("parent")?,
                        v("aliceapi.desc"),
                    ],
                )?
                .m("read_bytes", vec![])?,
            ],
        )?,
    )?;

    s.set(
        "pool",
        s.get("descriptor_pool")?.m("DescriptorPool", vec![])?,
    )?;

    for item in s.get("fds")?.attr("file")?.items()? {
        s.set("f", item?)?;
        let _ = s.get("pool")?.m("Add", vec![s.get("f")?])?;
    }
    s.set(
        "get",
        s.get("_make__classes_callback")?
            .call(vec![s.captures()?])?,
    )?;

    return Ok(Flow::Return(tuple(vec![
        s.get("get")?
            .call(vec![v("NAlice.NAliceApi.TServerMessage")])?,
        s.get("get")?
            .call(vec![v("NAlice.NAliceApi.TClientMessage")])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_decode_client(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        return Ok(Flow::Return(s.get("json")?.m(
            "loads",
            vec![s.get("core")?.m("decode", vec![s.get("frame")?, v(true)])?],
        )?));
    }
    {
        let [part0, part1] = s.get("_classes")?.call(vec![])?.unpack()?;
        s.set("_", part0)?;
        s.set("client_cls", part1)?;
    }
    s.set(
        "msg",
        s.get("client_cls")?.m(
            "FromString",
            vec![s.get("frame")?.at(slice(
                s.get("len")?.call(vec![s.get("MAGIC")?])?,
                none(),
                none(),
            )?)?],
        )?,
    )?;

    return Ok(Flow::Return(
        s.get("json_format")?.attr("MessageToDict")?.kw(
            vec![s.get("msg")?],
            vec![("preserving_proto_field_name", v(true))],
        )?,
    ));
    Ok(Flow::Next)
}

fn handle_encode_server(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        return Ok(Flow::Return(s.get("core")?.m(
            "encode",
            vec![
                    s.get("json")?
                        .attr("dumps")?
                        .kw(vec![s.get("msg")?], vec![("ensure_ascii", v(false))])?,
                    v(false),
                ],
        )?));
    }
    {
        let [part0, part1] = s.get("_classes")?.call(vec![])?.unpack()?;
        s.set("server_cls", part0)?;
        s.set("_", part1)?;
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            s.get("MAGIC")?,
            s.get("json_format")?
                .attr("ParseDict")?
                .kw(
                    vec![s.get("msg")?, s.get("server_cls")?.call(vec![])?],
                    vec![("ignore_unknown_fields", v(true))],
                )?
                .m("SerializeToString", vec![])?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_encode_client(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        return Ok(Flow::Return(s.get("core")?.m(
            "encode",
            vec![
                    s.get("json")?
                        .attr("dumps")?
                        .kw(vec![s.get("msg")?], vec![("ensure_ascii", v(false))])?,
                    v(true),
                ],
        )?));
    }
    {
        let [part0, part1] = s.get("_classes")?.call(vec![])?.unpack()?;
        s.set("_", part0)?;
        s.set("client_cls", part1)?;
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            s.get("MAGIC")?,
            s.get("json_format")?
                .attr("ParseDict")?
                .kw(
                    vec![s.get("msg")?, s.get("client_cls")?.call(vec![])?],
                    vec![("ignore_unknown_fields", v(true))],
                )?
                .m("SerializeToString", vec![])?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_decode_server(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        return Ok(Flow::Return(s.get("json")?.m(
            "loads",
            vec![s.get("core")?.m("decode",vec![s.get("frame")?,v(false)])?],
        )?));
    }
    {
        let [part0, part1] = s.get("_classes")?.call(vec![])?.unpack()?;
        s.set("server_cls", part0)?;
        s.set("_", part1)?;
    }
    return Ok(Flow::Return(
        s.get("json_format")?.attr("MessageToDict")?.kw(
            vec![s.get("server_cls")?.m(
                "FromString",
                vec![s.get("frame")?.at(slice(
                    s.get("len")?.call(vec![s.get("MAGIC")?])?,
                    none(),
                    none(),
                )?)?],
            )?],
            vec![("preserving_proto_field_name", v(true))],
        )?,
    ));
    Ok(Flow::Next)
}

fn handle_from_station(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        s.set(
            "msg",
            s.get("core")?.m("from_station", vec![s.get("frame")?])?,
        )?;

        return Ok(Flow::Return({
            if !s.get("msg")?.is(none()) {
                s.get("json")?.m("loads", vec![s.get("msg")?])?
            } else {
                none()
            }
        }));
    }
    return Ok(Flow::Return(s.get("client_to_json")?.call(vec![
        s.get("decode_client")?.call(vec![s.get("frame")?])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_to_station(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        return Ok(Flow::Return(s.get("core")?.m(
            "to_station",
            vec![
                    s.get("json")?
                        .attr("dumps")?
                        .kw(vec![s.get("msg")?], vec![("ensure_ascii", v(false))])?,
                ],
        )?));
    }
    s.set(
        "event",
        s.get("server_to_proto")?.call(vec![s.get("msg")?])?,
    )?;

    return Ok(Flow::Return({
        if !s.get("event")?.is(none()) {
            s.get("encode_server")?.call(vec![s.get("event")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

// TClientMessage (dict) -> JSON-сообщение в формате прошивки 1.56 (event / streamcontrol).
fn handle_client_to_json(s: Scope) -> Body {
    if s.get("m")?.has(v("StreamControl"))? {
        s.set("sc", s.get("m")?.at(v("StreamControl"))?)?;

        if s.get("sc")?.has(v("SpotterEnd"))? {
            {
                let [part0, part1] = tuple(vec![v(2i64), v(0i64)])?.unpack()?;
                s.set("action", part0)?;
                s.set("reason", part1)?;
            }
        } else {
            if s.get("sc")?.has(v("Close"))? {
                {
                    let [part0, part1] = tuple(vec![
                        v(0i64),
                        s.get("_REASON_TO_JSON")?.m(
                            "get",
                            vec![
                                s.get("sc")?
                                    .at(v("Close"))?
                                    .m("get", vec![v("Reason"), v("OK")])?,
                                v(0i64),
                            ],
                        )?,
                    ])?
                    .unpack()?;
                    s.set("action", part0)?;
                    s.set("reason", part1)?;
                }
            } else {
                return Ok(Flow::Return(none()));
            }
        }
        return Ok(Flow::Return(dict(vec![(
            v("streamcontrol"),
            dict(vec![
                (v("action"), s.get("action")?),
                (v("reason"), s.get("reason")?),
                (
                    v("streamId"),
                    s.get("int")?
                        .call(vec![s.get("sc")?.m("get", vec![v("StreamId"), v(0i64)])?])?,
                ),
                (
                    v("messageId"),
                    s.get("sc")?.m("get", vec![v("MessageId"), v("")])?,
                ),
            ])?,
        )])?));
    }
    s.set("ev", s.get("m")?.m("get", vec![v("Event")])?)?;

    if !(s.get("ev")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "h",
        s.get("ev")?.m("get", vec![v("Header"), dict(vec![])?])?,
    )?;

    s.set(
        "header",
        dict(vec![
            (
                v("messageId"),
                s.get("h")?.m("get", vec![v("MessageId"), v("")])?,
            ),
            (
                v("refMessageId"),
                s.get("h")?.m("get", vec![v("RefMessageId"), v("")])?,
            ),
        ])?,
    )?;

    if s.get("h")?.has(v("StreamId"))? {
        {
            let value = s.get("int")?.call(vec![s.get("h")?.at(v("StreamId"))?])?;
            s.get("header")?.put(v("streamId"), value)?;
        }
    }
    s.set(
        "kind",
        s.get("next")?.call(vec![
            {
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("ev")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("k", item?)?;
                        if !(op("ne", vec![s.get("k")?, v("Header")])?.truth()?) {
                            continue;
                        }
                        io.emit(s.get("k")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            },
            none(),
        ])?,
    )?;

    s.set("body", {
        let value = s.get("ev")?.m("get", vec![s.get("kind")?])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set(
        "names",
        dict(vec![
            (
                v("SynchronizeStateRequest"),
                tuple(vec![v("System"), v("SynchronizeState")])?,
            ),
            (v("VoiceInput"), tuple(vec![v("Vins"), v("VoiceInput")])?),
            (v("TextInput"), tuple(vec![v("Vins"), v("TextInput")])?),
            (v("LogSpotter"), tuple(vec![v("Log"), v("Spotter")])?),
            (v("RequestStat"), tuple(vec![v("Log"), v("RequestStat")])?),
            (v("Ack"), tuple(vec![v("System"), v("Ack")])?),
            (v("Ping"), tuple(vec![v("System"), v("Ping")])?),
            (
                v("CancelRequest"),
                tuple(vec![v("Vins"), v("CancelRequest")])?,
            ),
        ])?,
    )?;

    {
        let [part0, part1] = s
            .get("names")?
            .m(
                "get",
                vec![
                    s.get("kind")?,
                    tuple(vec![v("Proto"), {
                        let value = s.get("kind")?;
                        if value.truth()? { value } else { v("Unknown") }
                    }])?,
                ],
            )?
            .unpack()?;
        s.set("ns", part0)?;
        s.set("name", part1)?;
    }
    s.set("payload", dict(vec![(v("proto"), s.get("body")?)])?)?;

    if op("eq", vec![s.get("kind")?, v("RequestStat")])?.truth()? {
        s.set("timestamps", {
            let value = s.get("body")?.m("get", vec![v("Timestamps")])?;
            if value.truth()? { value } else { dict(vec![])? }
        })?;

        {
            let value = dict(vec![(
                v("onSoundPlayerBeginTime"),
                s.get("timestamps")?
                    .m("get", vec![v("OnSoundPlayerBeginTime"), v("")])?,
            )])?;
            s.get("payload")?.put(v("timestamps"), value)?;
        }
        {
            let value = {
                let value = s.get("body")?.m("get", vec![v("RequestMessageId")])?;
                if value.truth()? {
                    value
                } else {
                    s.get("header")?.at(v("refMessageId"))?
                }
            };
            s.get("payload")?.put(v("refMessageId"), value)?;
        }
    }
    if tuple(vec![v("VoiceInput"), v("TextInput")])?.has(s.get("kind")?)? {
        s.set(
            "rh",
            s.get("body")?.m("get", vec![v("Header"), dict(vec![])?])?,
        )?;

        s.set("event", {
            let value = {
                let value = s.get("body")?.m("get", vec![v("Request")])?;
                if value.truth()? { value } else { dict(vec![])? }
            }
            .m("get", vec![v("Event")])?;
            if value.truth()? { value } else { dict(vec![])? }
        })?;

        s.set(
            "payload",
            dict(vec![
                (
                    v("header"),
                    dict(vec![
                        (
                            v("request_id"),
                            s.get("rh")?.m("get", vec![v("RequestId")])?,
                        ),
                        (
                            v("sequence_number"),
                            s.get("rh")?.m("get", vec![v("SequenceNumber"), v(0i64)])?,
                        ),
                    ])?,
                ),
                (
                    v("enable_spotter_validation"),
                    s.get("bool")?.call(vec![
                        s.get("body")?
                            .m("get", vec![v("EnableSpotterValidation")])?,
                    ])?,
                ),
                (
                    v("request"),
                    dict(vec![(
                        v("event"),
                        dict(vec![
                            (v("type"), s.get("event")?.m("get", vec![v("Type")])?),
                            (v("text"), s.get("event")?.m("get", vec![v("Text")])?),
                            (v("name"), s.get("event")?.m("get", vec![v("Name")])?),
                            (v("payload"), {
                                let value = s.get("event")?.m("get", vec![v("Payload")])?;
                                if value.truth()? { value } else { dict(vec![])? }
                            }),
                        ])?,
                    )])?,
                ),
            ])?,
        )?;

        s.set("state", {
            let value = {
                let value = s.get("body")?.m("get", vec![v("Request")])?;
                if value.truth()? { value } else { dict(vec![])? }
            }
            .m("get", vec![v("DeviceState")])?;
            if value.truth()? { value } else { dict(vec![])? }
        })?;

        {
            let value = {
                let value = s.get("state")?.m("get", vec![v("AudioPlayer")])?;
                if value.truth()? { value } else { dict(vec![])? }
            };
            s.get("payload")?.put(v("audio_player_state"), value)?;
        }
        {
            let value = {
                let value = s.get("state")?.m("get", vec![v("Music")])?;
                if value.truth()? { value } else { dict(vec![])? }
            };
            s.get("payload")?.put(v("music_state"), value)?;
        }
        s.set(
            "raw_state",
            {
                let value = s.get("body")?.m("get", vec![v("Request")])?;
                if value.truth()? { value } else { dict(vec![])? }
            }
            .m("get", vec![v("DeviceStateRaw")])?,
        )?;

        if s.get("raw_state")?.truth()? {
            match (match (|| -> Body {
                s.set(
                    "raw",
                    s.get("base64")?.m("b64decode", vec![s.get("raw_state")?])?,
                )?;

                {
                    let [part0, part1] = s.get("_classes")?.call(vec![])?.unpack()?;
                    s.set("_", part0)?;
                    s.set("client_cls", part1)?;
                }
                s.set(
                    "state_descriptor",
                    s.get("client_cls")?
                        .attr("DESCRIPTOR")?
                        .attr("fields_by_name")?
                        .at(v("Event"))?
                        .attr("message_type")?
                        .attr("fields_by_name")?
                        .at(s.get("kind")?)?
                        .attr("message_type")?
                        .attr("fields_by_name")?
                        .at(v("Request"))?
                        .attr("message_type")?
                        .attr("fields_by_name")?
                        .at(v("DeviceState"))?
                        .attr("message_type")?,
                )?;

                s.set(
                    "state_cls",
                    s.get("message_factory")?
                        .m("GetMessageClass", vec![s.get("state_descriptor")?])?,
                )?;

                s.set(
                    "state",
                    s.get("json_format")?.attr("MessageToDict")?.kw(
                        vec![s.get("state_cls")?.m("FromString", vec![s.get("raw")?])?],
                        vec![("preserving_proto_field_name", v(true))],
                    )?,
                )?;

                {
                    let value = {
                        let value = s.get("state")?.m("get", vec![v("AudioPlayer")])?;
                        if value.truth()? { value } else { dict(vec![])? }
                    };
                    s.get("payload")?.put(v("audio_player_state"), value)?;
                }
                {
                    let value = {
                        let value = s.get("state")?.m("get", vec![v("Music")])?;
                        if value.truth()? { value } else { dict(vec![])? }
                    };
                    s.get("payload")?.put(v("music_state"), value)?;
                }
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
        }
        if (op("eq", vec![s.get("kind")?, v("TextInput")])?.truth()?
            && tuple(vec![none(), v("text_input")])?
                .has(s.get("event")?.m("get", vec![v("Type")])?)?)
        {
            {
                let value = v("text_input");
                s.get("payload")?
                    .at(v("request"))?
                    .at(v("event"))?
                    .put(v("type"), value)?;
            }
        }
    }
    return Ok(Flow::Return(dict(vec![(
        v("event"),
        dict(vec![
            (v("header"), {
                let map = dict(vec![])?;
                map.put(v("namespace"), s.get("ns")?)?;
                map.put(v("name"), s.get("name")?)?;
                map.m("update", vec![s.get("header")?])?;
                map
            }),
            (v("payload"), s.get("payload")?),
        ])?,
    )])?));
    Ok(Flow::Next)
}

fn handle_directive(s: Scope) -> Body {
    s.set(
        "out",
        dict(vec![
            (
                v("Type"),
                s.get("d")?.m("get", vec![v("type"), v("client_action")])?,
            ),
            (v("Name"), s.get("d")?.m("get", vec![v("name"), v("")])?),
            (v("AnalyticsType"), {
                let value = s.get("d")?.m("get", vec![v("sub_name")])?;
                if value.truth()? {
                    value
                } else {
                    s.get("d")?.m("get", vec![v("name"), v("")])?
                }
            }),
            (v("Payload"), {
                let value = s.get("d")?.m("get", vec![v("payload")])?;
                if value.truth()? { value } else { dict(vec![])? }
            }),
        ])?,
    )?;

    if s.get("d")?.m("get", vec![v("is_led_silent")])?.truth()? {
        {
            let value = v(true);
            s.get("out")?.put(v("IsLedSilent"), value)?;
        }
    }
    Ok(Flow::Return(s.get("out")?))
}

// JSON-сообщение сервера -> TServerMessage (dict). None — у этого сообщения нет proto-аналога.
fn handle_server_to_proto(s: Scope) -> Body {
    if s.get("msg")?.has(v("streamcontrol"))? {
        s.set("sc", s.get("msg")?.at(v("streamcontrol"))?)?;

        return Ok(Flow::Return(dict(vec![(
            v("StreamControl"),
            dict(vec![
                (v("StreamId"), s.get("sc")?.at(v("streamId"))?),
                (
                    v("MessageId"),
                    s.get("sc")?.m("get", vec![v("messageId"), v("")])?,
                ),
                (
                    v("Close"),
                    dict(vec![(
                        v("Reason"),
                        s.get("_JSON_TO_REASON")?.m(
                            "get",
                            vec![s.get("sc")?.m("get", vec![v("reason"), v(0i64)])?, v("OK")],
                        )?,
                    )])?,
                ),
            ])?,
        )])?));
    }
    s.set("d", s.get("msg")?.at(v("directive"))?)?;

    {
        let [part0, part1] = tuple(vec![
            s.get("d")?.at(v("header"))?,
            s.get("d")?.at(v("payload"))?,
        ])?
        .unpack()?;
        s.set("h", part0)?;
        s.set("p", part1)?;
    }
    s.set(
        "header",
        dict(vec![
            (
                v("MessageId"),
                s.get("h")?.m("get", vec![v("messageId"), v("")])?,
            ),
            (
                v("RefMessageId"),
                s.get("h")?.m("get", vec![v("refMessageId"), v("")])?,
            ),
        ])?,
    )?;

    if s.get("h")?.has(v("streamId"))? {
        {
            let value = s.get("h")?.at(v("streamId"))?;
            s.get("header")?.put(v("StreamId"), value)?;
        }
    }
    s.set(
        "name",
        combine(vec![
            format_field(s.get("h")?.at(v("namespace"))?, "", v(""))?,
            v("."),
            format_field(s.get("h")?.at(v("name"))?, "", v(""))?,
        ])?,
    )?;

    if op(
        "eq",
        vec![s.get("name")?, v("System.SynchronizeStateResponse")],
    )?
    .truth()?
    {
        s.set(
            "body",
            dict(vec![(
                v("SynchronizeStateResponse"),
                dict(vec![(
                    v("SessionId"),
                    s.get("p")?.m("get", vec![v("SessionId"), v("")])?,
                )])?,
            )])?,
        )?;
    } else {
        if op("eq", vec![s.get("name")?, v("System.Push")])?.truth()? {
            {
                let value = s.get("h")?.m("get", vec![v("ack"), v(0i64)])?;
                s.get("header")?.put(v("Ack"), value)?;
            }
            s.set(
                "body",
                dict(vec![(
                    v("Push"),
                    dict(vec![(v("Directives"), {
                        let source = s.get("p")?.m("get", vec![v("directives"), list(vec![])?])?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("x", item?)?;
                            out.m(
                                "append",
                                vec![s.get("_directive")?.call(vec![s.get("x")?])?],
                            )?;
                        }
                        out
                    })])?,
                )])?,
            )?;
        } else {
            if op("eq", vec![s.get("name")?, v("System.InputStartAck")])?.truth()? {
                s.set(
                    "body",
                    dict(vec![(
                        v("InputStartAck"),
                        dict(vec![(
                            v("RequestStartTime"),
                            s.get("p")?
                                .at(v("input_start_ack"))?
                                .at(v("request_start_time"))?,
                        )])?,
                    )])?,
                )?;
            } else {
                if op("eq", vec![s.get("name")?, v("ASR.Result")])?.truth()? {
                    s.set("rec", {
                        let source = s.get("p")?.at(v("recognition"))?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("r", item?)?;
                            if !(s.get("r")?.m("get", vec![v("normalized")])?.truth()?) {
                                continue;
                            }
                            out.m(
                                "append",
                                vec![dict(vec![
                                    (v("Normalized"), s.get("r")?.at(v("normalized"))?),
                                    (v("Confidence"), v(0.999f64)),
                                    (v("Words"), {
                                        let source = s.get("r")?.at(v("words"))?;
                                        let s = s.child()?;
                                        let out = list(vec![])?;
                                        for item in source.items()? {
                                            s.set("w", item?)?;
                                            out.m(
                                                "append",
                                                vec![dict(vec![
                                                    (v("Value"), s.get("w")?.at(v("value"))?),
                                                    (v("Confidence"), v(0.999f64)),
                                                ])?],
                                            )?;
                                        }
                                        out
                                    }),
                                ])?],
                            )?;
                        }
                        out
                    })?;

                    s.set(
                        "body",
                        dict(vec![(
                            v("AsrResult"),
                            dict(vec![
                                (v("EndOfUtt"), s.get("p")?.at(v("endOfUtt"))?),
                                (v("MessagesCount"), v(1i64)),
                                (v("Recognition"), s.get("rec")?),
                            ])?,
                        )])?,
                    )?;
                } else {
                    if op("eq", vec![s.get("name")?, v("Spotter.Validation")])?.truth()? {
                        s.set(
                            "body",
                            dict(vec![(
                                v("SpotterValidation"),
                                dict(vec![(v("Result"), {
                                    if s.get("p")?.m("get", vec![v("valid")])?.truth()? {
                                        v("Ok")
                                    } else {
                                        v("SpottingRejected")
                                    }
                                })])?,
                            )])?,
                        )?;
                    } else {
                        if op("eq", vec![s.get("name")?, v("Log.Ack")])?.truth()? {
                            s.set("body", dict(vec![(v("LogAck"), dict(vec![])?)])?)?;
                        } else {
                            if op("eq", vec![s.get("name")?, v("Log.RequestStatAck")])?.truth()? {
                                s.set("body", dict(vec![(v("RequestStatAck"), dict(vec![])?)])?)?;
                            } else {
                                if op("eq", vec![s.get("name")?, v("TTS.Speak")])?.truth()? {
                                    s.set(
                                        "body",
                                        dict(vec![(
                                            v("TtsSpeak"),
                                            dict(vec![
                                                (
                                                    v("Format"),
                                                    s.get("p")?.m(
                                                        "get",
                                                        vec![v("format"), v("audio/opus")],
                                                    )?,
                                                ),
                                                (v("LazyTtsStreaming"), v(false)),
                                            ])?,
                                        )])?,
                                    )?;
                                } else {
                                    if op("eq", vec![s.get("name")?, v("Vins.VinsResponse")])?
                                        .truth()?
                                    {
                                        {
                                            let [part0, part1, part2] = tuple(vec![
                                                s.get("p")?
                                                    .m("get", vec![v("response"), dict(vec![])?])?,
                                                s.get("p")?.m(
                                                    "get",
                                                    vec![v("voice_response"), dict(vec![])?],
                                                )?,
                                                s.get("p")?
                                                    .m("get", vec![v("header"), dict(vec![])?])?,
                                            ])?
                                            .unpack()?;
                                            s.set("r", part0)?;
                                            s.set("vr", part1)?;
                                            s.set("ph", part2)?;
                                        }
                                        s.set(
                                            "voice",
                                            dict(vec![
                                                (
                                                    v("HasVoiceResponse"),
                                                    s.get("bool")?.call(vec![s.get("vr")?.m(
                                                        "get",
                                                        vec![v("has_voice_response")],
                                                    )?])?,
                                                ),
                                                (
                                                    v("ShouldListen"),
                                                    s.get("bool")?.call(vec![
                                                        s.get("vr")?
                                                            .m("get", vec![v("should_listen")])?,
                                                    ])?,
                                                ),
                                            ])?,
                                        )?;

                                        if s.get("vr")?
                                            .m("get", vec![v("output_speech")])?
                                            .truth()?
                                        {
                                            {
                                                let value = dict(vec![(
                                                    v("Text"),
                                                    s.get("vr")?
                                                        .at(v("output_speech"))?
                                                        .m("get", vec![v("text"), v("")])?,
                                                )])?;
                                                s.get("voice")?.put(v("OutputSpeech"), value)?;
                                            }
                                        }
                                        s.set("body", dict(vec![(v("AliceResponse"),dict(vec![(v("Header"),dict(vec![(v("RequestId"),{
let value=s.get("ph")?.m("get",vec![v("request_id")])?;if value.truth()? {value} else { v("") }
}),(v("ResponseId"),s.get("ph")?.m("get",vec![v("response_id"),v("")])?),(v("SequenceNumber"),{
let value=s.get("ph")?.m("get",vec![v("sequence_number")])?;if value.truth()? {value} else { v(0i64) }
}),(v("ParentRequestId"),{
let value=s.get("ph")?.m("get",vec![v("request_id")])?;if value.truth()? {value} else { v("") }
})])?),(v("Response"),dict(vec![(v("Cards"),{
let source=s.get("r")?.m("get",vec![v("cards"),list(vec![])?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("c", item?)?;
out.m("append",vec![dict(vec![(v("Type"),s.get("c")?.m("get",vec![v("type"),v("simple_text")])?),(v("Text"),s.get("c")?.m("get",vec![v("text"),v("")])?),(v("CardId"),s.get("c")?.m("get",vec![v("card_id"),v("")])?)])?])?;
}out
}),(v("Directives"),{
let source=s.get("r")?.m("get",vec![v("directives"),list(vec![])?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("x", item?)?;
out.m("append",vec![s.get("_directive")?.call(vec![s.get("x")?])?])?;
}out
})])?),(v("VoiceResponse"),s.get("voice")?)])?)])?)?;
                                    } else {
                                        return Ok(Flow::Return(none()));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return Ok(Flow::Return(dict(vec![(v("Event"), {
        let map = dict(vec![])?;
        map.put(v("Header"), s.get("header")?)?;
        map.m("update", vec![s.get("body")?])?;
        map
    })])?));
    Ok(Flow::Next)
}
