use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "http_api.HostPrefixMiddleware___init__" => finish(handle_hostprefixmiddleware_init(s)),
        "http_api.HostPrefixMiddleware___call__" => {
            task(io.clone(), handle_hostprefixmiddleware_call(s, io))
        }
        "http_api._jwt_hs256_b64" => finish(handle_jwt_hs256_b64(s)),
        "http_api._jwt_hs256" => finish(handle_jwt_hs256(s)),
        "http_api.build_router_form" => task(io.clone(), handle_build_router_form(s, io)),
        "http_api.build_router_generate_204" => {
            task(io.clone(), handle_build_router_generate_204(s, io))
        }
        "http_api.build_router_oauth_token" => {
            task(io.clone(), handle_build_router_oauth_token(s, io))
        }
        "http_api.build_router_startup" => task(io.clone(), handle_build_router_startup(s, io)),
        "http_api.build_router_appmetrica_report" => {
            task(io.clone(), handle_build_router_appmetrica_report(s, io))
        }
        "http_api.build_router_clck_batch" => {
            task(io.clone(), handle_build_router_clck_batch(s, io))
        }
        "http_api.build_router_register" => task(io.clone(), handle_build_router_register(s, io)),
        "http_api.build_router_check_updates" => {
            task(io.clone(), handle_build_router_check_updates(s, io))
        }
        "http_api.build_router_push_subscribe" => {
            task(io.clone(), handle_build_router_push_subscribe(s, io))
        }
        "http_api.build_router_device_list" => {
            task(io.clone(), handle_build_router_device_list(s, io))
        }
        "http_api.build_router_tv_updates" => {
            task(io.clone(), handle_build_router_tv_updates(s, io))
        }
        "http_api.build_router_allow_update" => {
            task(io.clone(), handle_build_router_allow_update(s, io))
        }
        "http_api.build_router_get_sync_info" => {
            task(io.clone(), handle_build_router_get_sync_info(s, io))
        }
        "http_api.build_router_get_timezone" => {
            task(io.clone(), handle_build_router_get_timezone(s, io))
        }
        "http_api.build_router_get_user_details" => {
            task(io.clone(), handle_build_router_get_user_details(s, io))
        }
        "http_api.build_router_update_device_state" => {
            task(io.clone(), handle_build_router_update_device_state(s, io))
        }
        "http_api.build_router_glagol_token" => {
            task(io.clone(), handle_build_router_glagol_token(s, io))
        }
        "http_api.build_router__check_jwt" => finish(handle_build_router_check_jwt(s)),
        "http_api.build_router_glagol_check_token" => {
            task(io.clone(), handle_build_router_glagol_check_token(s, io))
        }
        "http_api.build_router_glagol_check_token_v2" => {
            task(io.clone(), handle_build_router_glagol_check_token_v2(s, io))
        }
        "http_api.build_router" => finish(handle_build_router(s)),
        "http_api.fallback" => task(io.clone(), handle_fallback(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_hostprefixmiddleware_init(s: Scope) -> Body {
    {
        let value = s.get("app")?;
        s.get("self")?.field("app", value)?;
    }
    Ok(Flow::Next)
}

async fn handle_hostprefixmiddleware_call(s: Scope, io: Events) -> Body {
    if tuple(vec![v("http"), v("websocket")])?.has(s.get("scope")?.at(v("type"))?)? {
        s.set("path", s.get("scope")?.m("get", vec![v("path"), v("")])?)?;

        s.set(
            "host",
            s.get("dict")?
                .call(vec![{
                    let value = s.get("scope")?.m("get", vec![v("headers")])?;
                    if value.truth()? { value } else { list(vec![])? }
                }])?
                .m("get", vec![bytes(&[104, 111, 115, 116]), bytes(&[])])?
                .m("decode", vec![])?
                .m("split", vec![v(":")])?
                .at(v(0i64))?,
        )?;

        s.set("normalized", none())?;

        if s.get("core")?.truth()? {
            {
                let [part0, part1] = s
                    .get("core")?
                    .m("host_path", vec![s.get("host")?, s.get("path")?])?
                    .unpack()?;
                s.set("host", part0)?;
                s.set("normalized", part1)?;
            }
        } else {
            s.set("parts", s.get("path")?.m("split", vec![v("/"), v(2i64)])?)?;

            if (op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("parts")?])?, v(1i64)],
            )?
            .truth()?
                && s.get("parts")?.at(v(1i64))?.has(v("."))?
                && s.get("parts")?
                    .at(v(1i64))?
                    .m(
                        "endswith",
                        vec![tuple(vec![v(".net"), v(".ru"), v(".com")])?],
                    )?
                    .truth()?)
            {
                s.set("host", s.get("parts")?.at(v(1i64))?)?;

                s.set(
                    "normalized",
                    op(
                        "add",
                        vec![v("/"), {
                            if op(
                                "gt",
                                vec![s.get("len")?.call(vec![s.get("parts")?])?, v(2i64)],
                            )?
                            .truth()?
                            {
                                s.get("parts")?.at(v(2i64))?
                            } else {
                                v("")
                            }
                        }],
                    )?,
                )?;
            }
        }
        if !s.get("normalized")?.is(none()) {
            s.set("scope", s.get("dict")?.call(vec![s.get("scope")?])?)?;

            {
                let value = s.get("normalized")?;
                s.get("scope")?.put(v("path"), value)?;
            }
            {
                let value = s.get("scope")?.at(v("path"))?.m("encode", vec![])?;
                s.get("scope")?.put(v("raw_path"), value)?;
            }
        }
        {
            let value = s.get("host")?;
            s.get("scope")?.put(v("alice_host"), value)?;
        }
    }
    let _ = io
        .wait(s.get("self")?.m(
            "app",
            vec![s.get("scope")?, s.get("receive")?, s.get("send")?],
        )?)
        .await?;
    Ok(Flow::Next)
}

fn handle_jwt_hs256_b64(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("base64")?
            .m("urlsafe_b64encode", vec![s.get("b")?])?
            .m("rstrip", vec![bytes(&[61])])?
            .m("decode", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_jwt_hs256(s: Scope) -> Body {
    s.set(
        "b64",
        s.get("_make__jwt_hs256_b64")?.call(vec![s.captures()?])?,
    )?;
    s.set(
        "head",
        s.get("b64")?.call(vec![
            s.get("json")?
                .attr("dumps")?
                .kw(
                    vec![dict(vec![(v("alg"), v("HS256")), (v("typ"), v("JWT"))])?],
                    vec![("separators", tuple(vec![v(","), v(":")])?)],
                )?
                .m("encode", vec![])?,
        ])?,
    )?;

    s.set(
        "body",
        s.get("b64")?.call(vec![
            s.get("json")?
                .attr("dumps")?
                .kw(
                    vec![s.get("claims")?],
                    vec![("separators", tuple(vec![v(","), v(":")])?)],
                )?
                .m("encode", vec![])?,
        ])?,
    )?;

    s.set(
        "sig",
        s.get("hmac")?
            .m(
                "new",
                vec![
                    s.get("key")?,
                    combine(vec![
                        format_field(s.get("head")?, "", v(""))?,
                        v("."),
                        format_field(s.get("body")?, "", v(""))?,
                    ])?
                    .m("encode", vec![])?,
                    s.get("hashlib")?.attr("sha256")?,
                ],
            )?
            .m("digest", vec![])?,
    )?;

    return Ok(Flow::Return(combine(vec![
        format_field(s.get("head")?, "", v(""))?,
        v("."),
        format_field(s.get("body")?, "", v(""))?,
        v("."),
        format_field(s.get("b64")?.call(vec![s.get("sig")?])?, "", v(""))?,
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_form(s: Scope, io: Events) -> Body {
    s.set(
        "body",
        io.wait(s.get("request")?.m("body", vec![])?)
            .await?
            .attr("decode")?
            .kw(vec![], vec![("errors", v("replace"))])?,
    )?;

    return Ok(Flow::Return({
        let source = s
            .get("parse_qs")?
            .call(vec![s.get("body")?])?
            .m("items", vec![])?;
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("k", part0)?;
                s.set("v", part1)?;
            }
            out.put(s.get("k")?, s.get("v")?.at(v(0i64))?)?;
        }
        out
    }));
    Ok(Flow::Next)
}

async fn handle_build_router_generate_204(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(
        s.get("Response")?
            .kw(vec![], vec![("status_code", v(204i64))])?,
    ));
    Ok(Flow::Next)
}

async fn handle_build_router_oauth_token(s: Scope, io: Events) -> Body {
    s.set(
        "f",
        io.wait(s.get("form")?.call(vec![s.get("request")?])?)
            .await?,
    )?;

    s.set("grant", s.get("f")?.m("get", vec![v("grant_type")])?)?;

    s.set(
        "device_id",
        s.get("f")?.m("get", vec![v("device_id"), v("")])?,
    )?;

    if s.get("f")?.m("get", vec![v("device_name")])?.truth()? {
        let _ = s.get("store")?.attr("update_device")?.kw(
            vec![s.get("device_id")?],
            vec![("name", s.get("f")?.at(v("device_name"))?)],
        )?;
    }
    if op("eq", vec![s.get("grant")?, v("authorization_code")])?.truth()? {
        s.set(
            "seed",
            op(
                "add",
                vec![
                    s.get("f")?.m("get", vec![v("code"), v("")])?,
                    s.get("device_id")?,
                ],
            )?,
        )?;

        return Ok(Flow::Return(dict(vec![
            (
                v("access_token"),
                op(
                    "add",
                    vec![
                        v("y0_"),
                        s.get("hashlib")?
                            .m(
                                "sha256",
                                vec![
                                    op("add", vec![v("access"), s.get("seed")?])?
                                        .m("encode", vec![])?,
                                ],
                            )?
                            .m("hexdigest", vec![])?,
                    ],
                )?,
            ),
            (v("expires_in"), v(31536000i64)),
            (
                v("refresh_token"),
                op(
                    "add",
                    vec![
                        v("1:"),
                        s.get("hashlib")?
                            .m(
                                "sha256",
                                vec![
                                    op("add", vec![v("refresh"), s.get("seed")?])?
                                        .m("encode", vec![])?,
                                ],
                            )?
                            .m("hexdigest", vec![])?,
                    ],
                )?,
            ),
            (v("token_type"), v("bearer")),
        ])?));
    }
    if op("eq", vec![s.get("grant")?, v("refresh_token")])?.truth()? {
        s.set(
            "token",
            op(
                "add",
                vec![
                    v("y0_"),
                    s.get("hashlib")?
                        .m(
                            "sha256",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        v("access"),
                                        s.get("f")?.m("get", vec![v("refresh_token"), v("")])?,
                                    ],
                                )?
                                .m("encode", vec![])?,
                            ],
                        )?
                        .m("hexdigest", vec![])?,
                ],
            )?,
        )?;
    } else {
        s.set("token", {
            let value = s.get("f")?.m("get", vec![v("access_token")])?;
            if value.truth()? {
                value
            } else {
                op(
                    "add",
                    vec![v("y0_"), s.get("secrets")?.m("token_hex", vec![v(24i64)])?],
                )?
            }
        })?;
    }
    let _ = s.get("log")?.m(
        "info",
        vec![v("OAuth %s для %s"), s.get("grant")?, {
            let value = s.get("device_id")?;
            if value.truth()? { value } else { v("?") }
        }],
    )?;
    return Ok(Flow::Return(dict(vec![
        (v("access_token"), s.get("token")?),
        (v("expires_in"), v(31536000i64)),
        (v("token_type"), v("bearer")),
        (v("uid"), s.get("cfg")?.attr("device")?.attr("uid")?),
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_startup(s: Scope, io: Events) -> Body {
    s.set("q", s.get("request")?.attr("query_params")?)?;

    s.set(
        "seed",
        op(
            "add",
            vec![
                s.get("q")?.m("get", vec![v("deviceid"), v("")])?,
                s.get("q")?.m("get", vec![v("api_key_128"), v("")])?,
            ],
        )?,
    )?;

    s.set(
        "uid",
        s.get("hashlib")?
            .m("md5", vec![s.get("seed")?.m("encode", vec![])?])?
            .m("hexdigest", vec![])?,
    )?;

    s.set("hosts", {
        let source = dict(vec![
            (v("check_updates"), v("https://analytics.mobile.yandex.net")),
            (v("location"), v("https://rosenberg.appmetrica.yandex.net")),
            (v("startup"), v("https://startup.mobile.yandex.net")),
            (v("report"), v("https://report.appmetrica.yandex.net")),
            (v("diagnostic"), v("https://report.appmetrica.yandex.net")),
        ])?
        .m("items", vec![])?;
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("k", part0)?;
                s.set("u", part1)?;
            }
            out.put(
                s.get("k")?,
                dict(vec![(v("urls"), list(vec![s.get("u")?])?)])?,
            )?;
        }
        out
    })?;

    return Ok(Flow::Return(dict(vec![
        (
            v("device_id"),
            dict(vec![(
                v("hash"),
                s.get("str")?.call(vec![s.get("int")?.call(vec![
                    s.get("uid")?.at(slice(none(), v(15i64), none())?)?,
                    v(16i64),
                ])?])?,
            )])?,
        ),
        (v("query_hosts"), dict(vec![(v("list"), s.get("hosts")?)])?),
        (v("uuid"), dict(vec![(v("value"), s.get("uid")?)])?),
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_appmetrica_report(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(s.get("JSONResponse")?.kw(
        vec![dict(vec![(v("status"), v("accepted"))])?],
        vec![("media_type", v("application/json; encoding=utf-8"))],
    )?));
    Ok(Flow::Next)
}

async fn handle_build_router_clck_batch(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(list(vec![dict(vec![(
        v("ResponseStatus"),
        v("OK"),
    )])?])?));
    Ok(Flow::Next)
}

async fn handle_build_router_register(s: Scope, io: Events) -> Body {
    s.set("q", s.get("request")?.attr("query_params")?)?;

    let _ = s.get("store")?.attr("update_device")?.kw(
        vec![s.get("q")?.m("get", vec![v("device_id"), v("")])?],
        vec![
            ("platform", s.get("q")?.m("get", vec![v("platform")])?),
            (
                "firmware",
                s.get("q")?.m("get", vec![v("firmware_version")])?,
            ),
            (
                "activation_code",
                s.get("q")?.m("get", vec![v("activation_code")])?,
            ),
            (
                "last_register",
                s.get("int")?
                    .call(vec![s.get("time")?.m("time", vec![])?])?,
            ),
        ],
    )?;
    return Ok(Flow::Return(dict(vec![
        (v("hasCriticalUpdate"), v(false)),
        (v("status"), v("ok")),
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_check_updates(s: Scope, io: Events) -> Body {
    Ok(Flow::Return(dict(vec![(v("hasUpdate"), v(false))])?))
}

async fn handle_build_router_push_subscribe(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(dict(vec![
        (v("sign"), s.get("secrets")?.m("token_hex", vec![v(16i64)])?),
        (v("status"), v("ok")),
        (
            v("ts"),
            s.get("str")?.call(vec![op(
                "add",
                vec![
                    s.get("int")?
                        .call(vec![s.get("time")?.m("time", vec![])?])?,
                    v(28800i64),
                ],
            )?])?,
        ),
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_device_list(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(s.get("store")?.m(
        "device_list",
        vec![s.get("request")?.attr("query_params")?.m("get",vec![v("device_id"),v("")])?],
    )?));
    Ok(Flow::Next)
}

async fn handle_build_router_tv_updates(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(dict(vec![
        (v("apps"), list(vec![])?),
        (v("rom_update"), none()),
        (v("ab_update"), none()),
        (v("sys_recovery_update"), none()),
        (v("on_boot_update"), none()),
        (v("batches"), list(vec![])?),
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_allow_update(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(dict(vec![
        (v("status"), v("ok")),
        (v("is_allowed"), v(false)),
        (v("allowed"), v(false)),
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_get_sync_info(s: Scope, io: Events) -> Body {
    s.set("q", s.get("request")?.attr("query_params")?)?;

    return Ok(Flow::Return(s.get("store")?.m(
        "sync_info",
        vec![
                s.get("q")?.m("get", vec![v("device_id"), v("")])?,
                s.get("q")?
                    .m("get", vec![v("platform"), v("yandexstation_2")])?,
            ],
    )?));
    Ok(Flow::Next)
}

async fn handle_build_router_get_timezone(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(dict(vec![
        (
            v("timezone"),
            s.get("cfg")?.attr("device")?.attr("timezone")?,
        ),
        (v("status"), v("ok")),
        (
            v("offset_sec"),
            s.get("cfg")?.attr("device")?.attr("timezone_offset_sec")?,
        ),
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_get_user_details(s: Scope, io: Events) -> Body {
    s.set(
        "captured",
        s.get("store")?
            .m("captured_json", vec![v("user_details")])?,
    )?;

    if s.get("captured")?.truth()? {
        return Ok(Flow::Return(s.get("captured")?));
    }
    return Ok(Flow::Return(dict(vec![
        (v("status"), v("ok")),
        (
            v("user_details"),
            dict(vec![(
                v("display_name"),
                dict(vec![
                    (
                        v("avatar"),
                        dict(vec![(v("default"), v("0/0-0")), (v("empty"), v(true))])?,
                    ),
                    (
                        v("name"),
                        s.get("cfg")?.attr("device")?.attr("display_name")?,
                    ),
                ])?,
            )])?,
        ),
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_update_device_state(s: Scope, io: Events) -> Body {
    s.set("q", s.get("request")?.attr("query_params")?)?;

    match (match async {
        s.set(
            "body",
            s.get("json")?.m(
                "loads",
                vec![{
                    let value = io.wait(s.get("request")?.m("body", vec![])?).await?;
                    if value.truth()? {
                        value
                    } else {
                        bytes(&[123, 125])
                    }
                }],
            )?,
        )?;

        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("ValueError")?) => (|| -> Body {
            s.set("body", dict(vec![])?)?;

            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    let _ = s.get("store")?.attr("update_device")?.kw(
        vec![s.get("q")?.m("get", vec![v("device_id"), v("")])?],
        vec![
            ("platform", s.get("q")?.m("get", vec![v("platform")])?),
            ("networkInfo", s.get("body")?),
        ],
    )?;
    Ok(Flow::Return(dict(vec![(v("status"), v("ok"))])?))
}

async fn handle_build_router_glagol_token(s: Scope, io: Events) -> Body {
    s.set("q", s.get("request")?.attr("query_params")?)?;

    s.set(
        "now",
        s.get("int")?
            .call(vec![s.get("time")?.m("time", vec![])?])?,
    )?;

    s.set(
        "token",
        s.get("_jwt_hs256")?.call(vec![
            dict(vec![
                (v("plt"), s.get("q")?.m("get", vec![v("platform"), v("")])?),
                (v("sub"), s.get("q")?.m("get", vec![v("device_id"), v("")])?),
                (v("iss"), v("quasar-backend")),
                (v("aud"), v("glagol")),
                (v("iat"), s.get("now")?),
                (v("exp"), op("add", vec![s.get("now")?, v(86400i64)])?),
            ])?,
            s.get("jwt_key")?,
        ])?,
    )?;

    return Ok(Flow::Return(dict(vec![
        (v("status"), v("ok")),
        (v("token"), s.get("token")?),
    ])?));
    Ok(Flow::Next)
}

fn handle_build_router_check_jwt(s: Scope) -> Body {
    match (match (|| -> Body {
        {
            let [part0, part1, part2] = s
                .get("token")?
                .m("strip", vec![])?
                .m("split", vec![v(".")])?
                .unpack()?;
            s.set("head", part0)?;
            s.set("body", part1)?;
            s.set("sig", part2)?;
        }
        s.set(
            "good",
            s.get("base64")?
                .m(
                    "urlsafe_b64encode",
                    vec![
                        s.get("hmac")?
                            .m(
                                "new",
                                vec![
                                    s.get("jwt_key")?,
                                    combine(vec![
                                        format_field(s.get("head")?, "", v(""))?,
                                        v("."),
                                        format_field(s.get("body")?, "", v(""))?,
                                    ])?
                                    .m("encode", vec![])?,
                                    s.get("hashlib")?.attr("sha256")?,
                                ],
                            )?
                            .m("digest", vec![])?,
                    ],
                )?
                .m("rstrip", vec![bytes(&[61])])?
                .m("decode", vec![])?,
        )?;

        return Ok(Flow::Return(
            s.get("hmac")?
                .m("compare_digest", vec![s.get("good")?, s.get("sig")?])?,
        ));
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("ValueError")?) => {
            (|| -> Body { Ok(Flow::Return(v(false))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_build_router_glagol_check_token(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(dict(vec![
        (v("status"), v("ok")),
        (
            v("valid"),
            s.get("_check_jwt")?.call(vec![
                io.wait(s.get("request")?.m("body", vec![])?)
                    .await?
                    .attr("decode")?
                    .kw(vec![], vec![("errors", v("replace"))])?,
            ])?,
        ),
    ])?));
    Ok(Flow::Next)
}

async fn handle_build_router_glagol_check_token_v2(s: Scope, io: Events) -> Body {
    s.set(
        "ok",
        s.get("_check_jwt")?.call(vec![
            io.wait(s.get("request")?.m("body", vec![])?)
                .await?
                .attr("decode")?
                .kw(vec![], vec![("errors", v("replace"))])?,
        ])?,
    )?;

    return Ok(Flow::Return(dict(vec![
        (v("guest"), v(false)),
        (v("owner"), s.get("ok")?),
        (v("status"), v("ok")),
    ])?));
    Ok(Flow::Next)
}

fn handle_build_router(s: Scope) -> Body {
    s.set("r", s.get("APIRouter")?.call(vec![])?)?;

    s.set(
        "key_file",
        op(
            "truediv",
            vec![s.get("cfg")?.attr("data_path")?, v("glagol_jwt.key")],
        )?,
    )?;

    if !(s.get("key_file")?.m("exists", vec![])?.truth()?) {
        let _ = s
            .get("key_file")?
            .attr("parent")?
            .attr("mkdir")?
            .kw(vec![], vec![("parents", v(true)), ("exist_ok", v(true))])?;
        let _ = s.get("key_file")?.m(
            "write_bytes",
            vec![s.get("secrets")?.m("token_bytes", vec![v(32i64)])?],
        )?;
    }
    s.set("jwt_key", s.get("key_file")?.m("read_bytes", vec![])?)?;

    s.set(
        "form",
        s.get("_make_build_router_form")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "generate_204",
        s.get("r")?
            .attr("api_route")?
            .kw(
                vec![v("/generate_204")],
                vec![("methods", list(vec![v("GET"), v("HEAD")])?)],
            )?
            .call(vec![
                s.get("_make_build_router_generate_204")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "oauth_token",
        s.get("r")?.m("post", vec![v("/token")])?.call(vec![
            s.get("_make_build_router_oauth_token")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "startup",
        s.get("r")?
            .m("get", vec![v("/analytics/startup")])?
            .call(vec![
                s.get("_make_build_router_startup")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "appmetrica_report",
        s.get("r")?.m("post", vec![v("/report")])?.call(vec![
            s.get("_make_build_router_appmetrica_report")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "clck_batch",
        s.get("r")?
            .m("post", vec![v("/quasar_metrics/write/json/batch")])?
            .call(vec![
                s.get("r")?
                    .m("post", vec![v("/quasar_metrics/write/batch")])?
                    .call(vec![
                        s.get("_make_build_router_clck_batch")?
                            .call(vec![s.captures()?])?,
                    ])?,
            ])?,
    )?;
    s.set(
        "register",
        s.get("r")?.m("post", vec![v("/register")])?.call(vec![
            s.get("_make_build_router_register")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "check_updates",
        s.get("r")?.m("get", vec![v("/check_updates")])?.call(vec![
            s.get("_make_build_router_check_updates")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "push_subscribe",
        s.get("r")?
            .m("post", vec![v("/push_subscribe")])?
            .call(vec![
                s.get("_make_build_router_push_subscribe")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "device_list",
        s.get("r")?
            .m("get", vec![v("/glagol/device_list")])?
            .call(vec![
                s.get("r")?
                    .m("get", vec![v("/glagol/family_device_list")])?
                    .call(vec![
                        s.get("_make_build_router_device_list")?
                            .call(vec![s.captures()?])?,
                    ])?,
            ])?,
    )?;
    s.set(
        "tv_updates",
        s.get("r")?
            .m("post", vec![v("/tv/api/v4/updates")])?
            .call(vec![
                s.get("r")?
                    .m("post", vec![v("/tv/api/v5/updates")])?
                    .call(vec![
                        s.get("_make_build_router_tv_updates")?
                            .call(vec![s.captures()?])?,
                    ])?,
            ])?,
    )?;
    s.set(
        "allow_update",
        s.get("r")?.m("get", vec![v("/allow_update")])?.call(vec![
            s.get("_make_build_router_allow_update")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "get_sync_info",
        s.get("r")?.m("get", vec![v("/get_sync_info")])?.call(vec![
            s.get("_make_build_router_get_sync_info")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "get_timezone",
        s.get("r")?.m("get", vec![v("/get_timezone")])?.call(vec![
            s.get("_make_build_router_get_timezone")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "get_user_details",
        s.get("r")?
            .m("get", vec![v("/get_user_details")])?
            .call(vec![
                s.get("_make_build_router_get_user_details")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "update_device_state",
        s.get("r")?
            .m("post", vec![v("/update_device_state")])?
            .call(vec![
                s.get("_make_build_router_update_device_state")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "glagol_token",
        s.get("r")?.m("get", vec![v("/glagol/token")])?.call(vec![
            s.get("_make_build_router_glagol_token")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "_check_jwt",
        s.get("_make_build_router__check_jwt")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "glagol_check_token",
        s.get("r")?
            .m("post", vec![v("/glagol/check_token")])?
            .call(vec![s.get("r")?.m("post", vec![v("/check_token")])?.call(
                vec![s.get("_make_build_router_glagol_check_token")?.call(vec![s.captures()?])?],
            )?])?,
    )?;
    s.set(
        "glagol_check_token_v2",
        s.get("r")?
            .m("post", vec![v("/glagol/v2.0/check_token")])?
            .call(vec![
                s.get("_make_build_router_glagol_check_token_v2")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    Ok(Flow::Return(s.get("r")?))
}

// Всё неизвестное логируем и отвечаем «ок», чтобы станция не зависала на ретраях.
async fn handle_fallback(s: Scope, io: Events) -> Body {
    s.set("body", io.wait(s.get("request")?.m("body", vec![])?).await?)?;

    let _ = s.get("log")?.m(
        "warning",
        vec![
            v("Неизвестный запрос: %s %s%s ?%s body=%dB"),
            s.get("request")?.attr("method")?,
            s.get("request")?
                .attr("scope")?
                .m("get", vec![v("alice_host"), v("")])?,
            s.get("request")?.attr("url")?.attr("path")?,
            s.get("request")?.attr("url")?.attr("query")?,
            s.get("len")?.call(vec![s.get("body")?])?,
        ],
    )?;
    return Ok(Flow::Return(
        s.get("JSONResponse")?
            .call(vec![dict(vec![(v("status"), v("ok"))])?])?,
    ));
    Ok(Flow::Next)
}
