use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "store.Store___init__" => finish(handle_store_init(s)),
        "store.Store_captured_json" => finish(handle_store_captured_json(s)),
        "store.Store__device_file" => finish(handle_store_device_file(s)),
        "store.Store_device" => finish(handle_store_device(s)),
        "store.Store_save_device" => finish(handle_store_save_device(s)),
        "store.Store_update_device" => finish(handle_store_update_device(s)),
        "store.Store_known_devices" => finish(handle_store_known_devices(s)),
        "store.Store_glagol_security" => finish(handle_store_glagol_security(s)),
        "store.Store_sync_info" => finish(handle_store_sync_info(s)),
        "store.Store__default_sync_info" => finish(handle_store_default_sync_info(s)),
        "store.Store_device_list" => finish(handle_store_device_list(s)),
        "store.Store__device_entry" => finish(handle_store_device_entry(s)),
        "store._self_signed_localhost" => finish(handle_self_signed_localhost(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_store_init(s: Scope) -> Body {
    {
        let value = s.get("cfg")?;
        s.get("self")?.field("cfg", value)?;
    }
    {
        let value = op(
            "truediv",
            vec![s.get("cfg")?.attr("data_path")?, v("captured")],
        )?;
        s.get("self")?.field("captured", value)?;
    }
    {
        let value = op(
            "truediv",
            vec![s.get("cfg")?.attr("data_path")?, v("devices")],
        )?;
        s.get("self")?.field("devices", value)?;
    }
    let _ = s
        .get("self")?
        .attr("devices")?
        .attr("mkdir")?
        .kw(vec![], vec![("parents", v(true)), ("exist_ok", v(true))])?;
    Ok(Flow::Next)
}

fn handle_store_captured_json(s: Scope) -> Body {
    s.set(
        "p",
        op(
            "truediv",
            vec![
                s.get("self")?.attr("captured")?,
                combine(vec![format_field(s.get("name")?, "", v(""))?, v(".json")])?,
            ],
        )?,
    )?;

    if s.get("p")?.m("exists", vec![])?.truth()? {
        return Ok(Flow::Return(s.get("json")?.m(
            "loads",
            vec![s.get("p")?.attr("read_text")?.kw(vec![],vec![("encoding",v("utf-8"))])?],
        )?));
    }
    Ok(Flow::Return(none()))
}

fn handle_store_device_file(s: Scope) -> Body {
    s.set("safe", {
        let value = v("").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("device_id")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("c", item?)?;
                        if !(s.get("c")?.m("isalnum", vec![])?.truth()?
                            || v("-_").has(s.get("c")?)?)
                        {
                            continue;
                        }
                        io.emit(s.get("c")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?;
        if value.truth()? { value } else { v("unknown") }
    })?;

    return Ok(Flow::Return(op(
        "truediv",
        vec![
            s.get("self")?.attr("devices")?,
            combine(vec![format_field(s.get("safe")?, "", v(""))?, v(".json")])?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_store_device(s: Scope) -> Body {
    s.set(
        "p",
        s.get("self")?
            .m("_device_file", vec![s.get("device_id")?])?,
    )?;

    if s.get("p")?.m("exists", vec![])?.truth()? {
        return Ok(Flow::Return(s.get("json")?.m(
            "loads",
            vec![s.get("p")?.attr("read_text")?.kw(vec![],vec![("encoding",v("utf-8"))])?],
        )?));
    }
    Ok(Flow::Return(dict(vec![])?))
}

fn handle_store_save_device(s: Scope) -> Body {
    let _ = s
        .get("self")?
        .attr("devices")?
        .attr("mkdir")?
        .kw(vec![], vec![("parents", v(true)), ("exist_ok", v(true))])?;
    let _ = s
        .get("self")?
        .m("_device_file", vec![s.get("device_id")?])?
        .attr("write_text")?
        .kw(
            vec![s.get("json")?.attr("dumps")?.kw(
                vec![s.get("data")?],
                vec![("ensure_ascii", v(false)), ("indent", v(1i64))],
            )?],
            vec![("encoding", v("utf-8"))],
        )?;
    Ok(Flow::Next)
}

fn handle_store_update_device(s: Scope) -> Body {
    s.set("d", s.get("self")?.m("device", vec![s.get("device_id")?])?)?;

    let _ = s.get("d")?.m("update", vec![s.get("fields")?])?;
    let _ = s
        .get("d")?
        .m("setdefault", vec![v("id"), s.get("device_id")?])?;
    let _ = s
        .get("self")?
        .m("save_device", vec![s.get("device_id")?, s.get("d")?])?;
    Ok(Flow::Return(s.get("d")?))
}

fn handle_store_known_devices(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source = s.get("sorted")?.call(vec![
            s.get("self")?
                .attr("devices")?
                .m("glob", vec![v("*.json")])?,
        ])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("p", item?)?;
            out.m(
                "append",
                vec![s.get("json")?.m(
                    "loads",
                    vec![s.get("p")?.attr("read_text")?.kw(vec![],vec![("encoding",v("utf-8"))])?],
                )?],
            )?;
        }
        out
    }));
    Ok(Flow::Next)
}

// Сертификат локального glagol-сервера станции (стабильный, хранится на диске).
fn handle_store_glagol_security(s: Scope) -> Body {
    s.set("d", s.get("self")?.m("device", vec![s.get("device_id")?])?)?;

    if !s.get("d")?.has(v("glagol"))? {
        {
            let value = dict(vec![(
                v("security"),
                s.get("_self_signed_localhost")?.call(vec![])?,
            )])?;
            s.get("d")?.put(v("glagol"), value)?;
        }
        let _ = s
            .get("d")?
            .m("setdefault", vec![v("id"), s.get("device_id")?])?;
        let _ = s
            .get("self")?
            .m("save_device", vec![s.get("device_id")?, s.get("d")?])?;
    }
    Ok(Flow::Return(s.get("d")?.at(v("glagol"))?))
}

fn handle_store_sync_info(s: Scope) -> Body {
    s.set(
        "base",
        s.get("self")?
            .m("captured_json", vec![v("get_sync_info")])?,
    )?;

    if s.get("base")?.is(none()) {
        s.set("base", s.get("self")?.m("_default_sync_info", vec![])?)?;
    }
    s.set("info", s.get("copy")?.m("deepcopy", vec![s.get("base")?])?)?;

    {
        let value = s
            .get("self")?
            .m("glagol_security", vec![s.get("device_id")?])?;
        s.get("info")?.put(v("glagol"), value)?;
    }
    {
        let value = v("ok");
        s.get("info")?.put(v("status"), value)?;
    }
    s.set(
        "cfg",
        s.get("info")?
            .m("setdefault", vec![v("config"), dict(vec![])?])?,
    )?;

    s.set(
        "sysc",
        s.get("cfg")?
            .m("setdefault", vec![v("system_config"), dict(vec![])?])?,
    )?;

    if s.get("self")?
        .attr("cfg")?
        .attr("server")?
        .attr("public_uniproxy_url")?
        .truth()?
    {
        {
            let value = s
                .get("self")?
                .attr("cfg")?
                .attr("server")?
                .attr("public_uniproxy_url")?;
            s.get("sysc")?.put(v("uniProxyUrl"), value)?;
        }
    }
    // Наш uniproxy говорит JSON-протоколом — бинарный protobuf (AAPI) не включаем
    s.set(
        "vds",
        s.get("sysc")?
            .m("setdefault", vec![v("voiceDialogSettings"), dict(vec![])?])?,
    )?;

    {
        let value = v(false);
        s.get("vds")?.put(v("useProtoAliceApi"), value)?;
    }
    let _ = s.get("vds")?.m("pop", vec![v("protoAliceApi"), none()])?;
    for item in tuple(vec![v("sendVinsRequestProto"), v("useVinsRequestProto")])?.items()? {
        s.set("k", item?)?;
        let _ = s.get("cfg")?.m("pop", vec![s.get("k")?, none()])?;
    }
    // Не даём станции обновиться (новая прошивка может сломать совместимость)
    s.set(
        "upd",
        s.get("sysc")?
            .m(
                "get",
                vec![v("com.yandex.launcher.updaterapp"), dict(vec![])?],
            )?
            .m("get", vec![v("settings"), dict(vec![])?])?,
    )?;

    for item in tuple(vec![v("allowFirmwareUpdate"), v("allowFirmwareUpdateV2")])?.items()? {
        s.set("k", item?)?;
        if s.get("upd")?.has(s.get("k")?)? {
            {
                let value = dict(vec![(v("ota"), v(false))])?;
                s.get("upd")?.put(s.get("k")?, value)?;
            }
        }
    }
    s.set(
        "dev",
        s.get("self")?.m("device", vec![s.get("device_id")?])?,
    )?;

    if s.get("dev")?.m("get", vec![v("name")])?.truth()? {
        {
            let value = s.get("dev")?.at(v("name"))?;
            s.get("cfg")?
                .m("setdefault", vec![v("device_config"), dict(vec![])?])?
                .put(v("name"), value)?;
        }
    }
    Ok(Flow::Return(s.get("info")?))
}

fn handle_store_default_sync_info(s: Scope) -> Body {
    s.set("d", s.get("self")?.attr("cfg")?.attr("device")?)?;

    return Ok(Flow::Return(dict(vec![
        (
            v("alice_pro_subscription"),
            dict(vec![(v("enabled"), v(false))])?,
        ),
        (
            v("config"),
            dict(vec![
                (
                    v("account_config"),
                    dict(vec![
                        (v("spotter"), v("alisa")),
                        (v("jingle"), v(false)),
                        (v("smartActivation"), v(true)),
                        (v("contentAccess"), v("without")),
                        (v("childContentAccess"), v("children")),
                        (v("aliceProactivity"), v(false)),
                        (v("saveHistoryUsage"), v(false)),
                    ])?,
                ),
                (
                    v("device_config"),
                    dict(vec![
                        (v("locale"), v("ru-RU")),
                        (v("name"), s.get("d")?.attr("name")?),
                        (v("beta"), v(false)),
                        (v("tv_beta"), v(false)),
                        (
                            v("location"),
                            dict(vec![
                                (v("latitude"), s.get("d")?.attr("latitude")?),
                                (v("longitude"), s.get("d")?.attr("longitude")?),
                            ])?,
                        ),
                        (
                            v("dndMode"),
                            dict(vec![
                                (v("enabled"), v(false)),
                                (
                                    v("features"),
                                    dict(vec![(v("allowIncomingCalls"), v(false))])?,
                                ),
                            ])?,
                        ),
                        (
                            v("standby"),
                            dict(vec![
                                (v("deepStandbyEnabled"), v(true)),
                                (v("deepStandbyTimeoutMinutes"), v(240i64)),
                            ])?,
                        ),
                    ])?,
                ),
                (
                    v("system_config"),
                    dict(vec![
                        (
                            v("uniProxyUrl"),
                            v("wss://uniproxy.alice.yandex.net/uni.ws"),
                        ),
                        (
                            v("voiceDialogSettings"),
                            dict(vec![(v("useProtoAliceApi"), v(false))])?,
                        ),
                        (v("onlineSpotterEnabled"), v(false)),
                    ])?,
                ),
            ])?,
        ),
        (
            v("subscription"),
            dict(vec![(v("mode"), v("transaction"))])?,
        ),
        (v("tags"), list(vec![])?),
        (v("status"), v("ok")),
    ])?));
    Ok(Flow::Next)
}

fn handle_store_device_list(s: Scope) -> Body {
    s.set(
        "base",
        s.get("self")?.m("captured_json", vec![v("device_list")])?,
    )?;

    s.set("devices", {
        if s.get("base")?.truth()? {
            s.get("copy")?
                .m("deepcopy", vec![s.get("base")?.at(v("devices"))?])?
        } else {
            list(vec![])?
        }
    })?;

    s.set("ids", {
        let source = s.get("devices")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("x", item?)?;
            out.m("add", vec![s.get("x")?.m("get", vec![v("id")])?])?;
        }
        out
    })?;

    for item in s.get("self")?.m("known_devices", vec![])?.items()? {
        s.set("dev", item?)?;
        if (s.get("dev")?.m("get", vec![v("id")])?.truth()?
            && !s.get("ids")?.has(s.get("dev")?.at(v("id"))?)?
            && s.get("dev")?.m("get", vec![v("platform")])?.truth()?)
        {
            let _ = s.get("devices")?.m(
                "append",
                vec![s.get("self")?.m(
                    "_device_entry",
                    vec![s.get("dev")?.at(v("id"))?, s.get("dev")?],
                )?],
            )?;
            let _ = s.get("ids")?.m("add", vec![s.get("dev")?.at(v("id"))?])?;
        }
    }
    if (s.get("device_id")?.truth()? && !s.get("ids")?.has(s.get("device_id")?)?) {
        let _ = s.get("devices")?.m(
            "append",
            vec![s.get("self")?.m(
                "_device_entry",
                vec![
                    s.get("device_id")?,
                    s.get("self")?.m("device", vec![s.get("device_id")?])?,
                ],
            )?],
        )?;
    }
    for item in s.get("devices")?.items()? {
        s.set("x", item?)?;
        if (s.get("x")?.m("get", vec![v("id")])?.truth()? && s.get("x")?.has(v("glagol"))?) {
            {
                let value = s
                    .get("self")?
                    .m("glagol_security", vec![s.get("x")?.at(v("id"))?])?;
                s.get("x")?.put(v("glagol"), value)?;
            }
        }
    }
    return Ok(Flow::Return(dict(vec![
        (v("devices"), s.get("devices")?),
        (v("status"), v("ok")),
    ])?));
    Ok(Flow::Next)
}

fn handle_store_device_entry(s: Scope) -> Body {
    s.set("d", s.get("self")?.attr("cfg")?.attr("device")?)?;

    s.set("name", {
        let value = s.get("dev")?.m("get", vec![v("name")])?;
        if value.truth()? {
            value
        } else {
            s.get("d")?.attr("name")?
        }
    })?;

    return Ok(Flow::Return(dict(vec![
        (v("activation_code"), v(0i64)),
        (v("activation_region"), v("RU")),
        (
            v("config"),
            dict(vec![
                (v("locale"), v("ru-RU")),
                (v("name"), s.get("name")?),
                (
                    v("location"),
                    dict(vec![
                        (v("latitude"), s.get("d")?.attr("latitude")?),
                        (v("longitude"), s.get("d")?.attr("longitude")?),
                    ])?,
                ),
                (
                    v("dndMode"),
                    dict(vec![
                        (v("enabled"), v(false)),
                        (
                            v("features"),
                            dict(vec![(v("allowIncomingCalls"), v(false))])?,
                        ),
                    ])?,
                ),
                (
                    v("standby"),
                    dict(vec![
                        (v("deepStandbyEnabled"), v(true)),
                        (v("deepStandbyTimeoutMinutes"), v(240i64)),
                    ])?,
                ),
            ])?,
        ),
        (
            v("glagol"),
            s.get("self")?
                .m("glagol_security", vec![s.get("device_id")?])?,
        ),
        (v("id"), s.get("device_id")?),
        (v("name"), s.get("name")?),
        (
            v("networkInfo"),
            s.get("dev")?
                .m("get", vec![v("networkInfo"), dict(vec![])?])?,
        ),
        (
            v("platform"),
            s.get("dev")?
                .m("get", vec![v("platform"), v("yandexstation_2")])?,
        ),
        (v("promocode_activated"), v(false)),
        (v("tags"), list(vec![])?),
    ])?));
    Ok(Flow::Next)
}

fn handle_self_signed_localhost(s: Scope) -> Body {
    s.set("x509", s.import("cryptography", 0, "x509")?)?;
    s.set(
        "hashes",
        s.import("cryptography.hazmat.primitives", 0, "hashes")?,
    )?;
    s.set(
        "serialization",
        s.import("cryptography.hazmat.primitives", 0, "serialization")?,
    )?;
    s.set(
        "rsa",
        s.import("cryptography.hazmat.primitives.asymmetric", 0, "rsa")?,
    )?;
    s.set("NameOID", s.import("cryptography.x509.oid", 0, "NameOID")?)?;
    s.set(
        "key",
        s.get("rsa")?.attr("generate_private_key")?.kw(
            vec![],
            vec![("public_exponent", v(65537i64)), ("key_size", v(2048i64))],
        )?,
    )?;

    s.set(
        "name",
        s.get("x509")?.m(
            "Name",
            vec![list(vec![
                s.get("x509")?.m(
                    "NameAttribute",
                    vec![s.get("NameOID")?.attr("COUNTRY_NAME")?, v("RU")],
                )?,
                s.get("x509")?.m(
                    "NameAttribute",
                    vec![s.get("NameOID")?.attr("COMMON_NAME")?, v("localhost")],
                )?,
                s.get("x509")?.m(
                    "NameAttribute",
                    vec![s.get("NameOID")?.attr("ORGANIZATION_NAME")?, v("Yandex")],
                )?,
            ])?],
        )?,
    )?;

    s.set(
        "now",
        s.get("dt")?
            .attr("datetime")?
            .m("now", vec![s.get("dt")?.attr("timezone")?.attr("utc")?])?,
    )?;

    s.set(
        "cert",
        s.get("x509")?
            .m("CertificateBuilder", vec![])?
            .m("subject_name", vec![s.get("name")?])?
            .m("issuer_name", vec![s.get("name")?])?
            .m("public_key", vec![s.get("key")?.m("public_key", vec![])?])?
            .m("serial_number", vec![v(1i64)])?
            .m(
                "not_valid_before",
                vec![op(
                    "sub",
                    vec![
                        s.get("now")?,
                        s.get("dt")?
                            .attr("timedelta")?
                            .kw(vec![], vec![("days", v(1i64))])?,
                    ],
                )?],
            )?
            .m(
                "not_valid_after",
                vec![op(
                    "add",
                    vec![
                        s.get("now")?,
                        s.get("dt")?
                            .attr("timedelta")?
                            .kw(vec![], vec![("days", v(3650i64))])?,
                    ],
                )?],
            )?
            .m(
                "sign",
                vec![s.get("key")?, s.get("hashes")?.m("SHA256", vec![])?],
            )?,
    )?;

    return Ok(Flow::Return(dict(vec![
        (
            v("server_certificate"),
            s.get("cert")?
                .m(
                    "public_bytes",
                    vec![s.get("serialization")?.attr("Encoding")?.attr("PEM")?],
                )?
                .m("decode", vec![])?,
        ),
        (
            v("server_private_key"),
            s.get("key")?
                .m(
                    "private_bytes",
                    vec![
                        s.get("serialization")?.attr("Encoding")?.attr("PEM")?,
                        s.get("serialization")?
                            .attr("PrivateFormat")?
                            .attr("TraditionalOpenSSL")?,
                        s.get("serialization")?.m("NoEncryption", vec![])?,
                    ],
                )?
                .m("decode", vec![])?,
        ),
    ])?));
    Ok(Flow::Next)
}
