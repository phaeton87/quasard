use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "samsung_tv.update_private" => finish(handle_update_private(s)),
        "samsung_tv.SamsungTV___init__" => finish(handle_samsungtv_init(s)),
        "samsung_tv.SamsungTV__render" => task(io.clone(), handle_samsungtv_render(s, io)),
        "samsung_tv.SamsungTV_sound" => task(io.clone(), handle_samsungtv_sound(s, io)),
        "samsung_tv.SamsungTV_power_state" => task(io.clone(), handle_samsungtv_power_state(s, io)),
        "samsung_tv.SamsungTV_power_on" => task(io.clone(), handle_samsungtv_power_on(s, io)),
        "samsung_tv.SamsungTV_wake" => task(io.clone(), handle_samsungtv_wake(s, io)),
        "samsung_tv.SamsungTV_remote" => task(io.clone(), handle_samsungtv_remote(s, io)),
        "samsung_tv.SamsungTV_key" => finish(handle_samsungtv_key(s)),
        "samsung_tv.SamsungTV__app_visible" => {
            task(io.clone(), handle_samsungtv_app_visible(s, io))
        }
        "samsung_tv.SamsungTV__wait_app_visible" => {
            task(io.clone(), handle_samsungtv_wait_app_visible(s, io))
        }
        "samsung_tv.SamsungTV__launch_emby_remote" => {
            task(io.clone(), handle_samsungtv_launch_emby_remote(s, io))
        }
        "samsung_tv.SamsungTV_ensure_emby" => task(io.clone(), handle_samsungtv_ensure_emby(s, io)),
        "samsung_tv.SamsungTV_power_off" => task(io.clone(), handle_samsungtv_power_off(s, io)),
        "samsung_tv.SamsungTV_restart_emby" => {
            task(io.clone(), handle_samsungtv_restart_emby(s, io))
        }
        _ => Err(unknown(name)),
    }
}

fn handle_update_private(s: Scope) -> Body {
    {
        let manager = s.get("_account_lock")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "cfg",
                s.get("json")?
                    .m("loads", vec![s.get("path")?.m("read_text", vec![])?])?,
            )?;

            let _ = s.get("cfg")?.m("update", vec![s.get("changes")?])?;
            {
                let [part0, part1] = s
                    .get("tempfile")?
                    .attr("mkstemp")?
                    .kw(
                        vec![],
                        vec![
                            ("dir", s.get("path")?.attr("parent")?),
                            (
                                "prefix",
                                op("add", vec![s.get("path")?.attr("name")?, v(".")])?,
                            ),
                        ],
                    )?
                    .unpack()?;
                s.set("fd", part0)?;
                s.set("name", part1)?;
            }
            match ({
                let pending: Body = (|| -> Body {
                    {
                        let manager = s.get("os")?.m("fdopen", vec![s.get("fd")?, v("w")])?;
                        let entered = manager.m("__enter__", vec![])?;
                        let pending: Body = (|| -> Body {
                            s.set("file", entered)?;
                            let _ = s.get("json")?.attr("dump")?.kw(
                                vec![s.get("cfg")?, s.get("file")?],
                                vec![("ensure_ascii", v(false))],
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
                    let _ = s
                        .get("os")?
                        .m("replace", vec![s.get("name")?, s.get("path")?])?;
                    Ok(Flow::Next)
                })();
                match (|| -> Body {
                    if s.get("os")?
                        .attr("path")?
                        .m("exists", vec![s.get("name")?])?
                        .truth()?
                    {
                        let _ = s.get("os")?.m("unlink", vec![s.get("name")?])?;
                    }
                    Ok(Flow::Next)
                })()? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
                pending
            })? {
                Flow::Next => {}
                other => return Ok(other),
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

fn handle_samsungtv_init(s: Scope) -> Body {
    {
        let value = s.get("account")?;
        s.get("self")?.field("account", value)?;
    }
    Ok(Flow::Next)
}

async fn handle_samsungtv_render(s: Scope, io: Events) -> Body {
    if !tuple(vec![
        v("GetVolume"),
        v("SetVolume"),
        v("GetMute"),
        v("SetMute"),
    ])?
    .has(s.get("action")?)?
    {
        return Err(error(
            s.get("ValueError")?
                .call(vec![v("unsupported sound action")])?,
        ));
    }
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set(
        "service",
        v("urn:schemas-upnp-org:service:RenderingControl:1"),
    )?;

    s.set("extra", {
        if s.get("argument")?.truth()? {
            combine(vec![
                v("<"),
                format_field(s.get("argument")?, "", v(""))?,
                v(">"),
                format_field(s.get("int")?.call(vec![s.get("value")?])?, "", v(""))?,
                v("</"),
                format_field(s.get("argument")?, "", v(""))?,
                v(">"),
            ])?
        } else {
            v("")
        }
    })?;

    s.set("body", combine(vec![v("<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:"),format_field(s.get("action")?,"",v(""))?,v(" xmlns:u=\""),format_field(s.get("service")?,"",v(""))?,v("\"><InstanceID>0</InstanceID><Channel>Master</Channel>"),format_field(s.get("extra")?,"",v(""))?,v("</u:"),format_field(s.get("action")?,"",v(""))?,v("></s:Body></s:Envelope>")])?)?;

    {
        let manager = s
            .get("httpx")?
            .attr("AsyncClient")?
            .kw(vec![], vec![("timeout", v(3i64))])?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            s.set("client", entered)?;
            s.set(
                "response",
                io.wait(s.get("client")?.attr("post")?.kw(
                    vec![combine(vec![
                        v("http://"),
                        format_field(s.get("cfg")?.at(v("tv_ip"))?, "", v(""))?,
                        v(":9197/upnp/control/RenderingControl1"),
                    ])?],
                    vec![
                        ("content", s.get("body")?),
                        (
                            "headers",
                            dict(vec![
                                (v("Content-Type"), v("text/xml; charset=\"utf-8\"")),
                                (
                                    v("SOAPAction"),
                                    combine(vec![
                                        v("\""),
                                        format_field(s.get("service")?, "", v(""))?,
                                        v("#"),
                                        format_field(s.get("action")?, "", v(""))?,
                                        v("\""),
                                    ])?,
                                ),
                            ])?,
                        ),
                    ],
                )?)
                .await?,
            )?;

            let _ = s.get("response")?.m("raise_for_status", vec![])?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        let suppress = io
            .wait(manager.m("__aexit__", exit_args(&pending))?)
            .await?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    match (match (|| -> Body {
        s.set(
            "root",
            s.get("ET")?
                .m("fromstring", vec![s.get("response")?.attr("content")?])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("ET")?.attr("ParseError")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                return Err(caused(
                    error(s.get("RuntimeError")?.call(vec![v(
                        "Телевизор прислал непонятный ответ при управлении звуком.",
                    )])?),
                    s.get("exc")?,
                ));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    s.set("values", {
        let source = s.get("root")?.m("iter", vec![])?;
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            s.set("e", item?)?;
            out.put(
                s.get("e")?
                    .attr("tag")?
                    .m("rsplit", vec![v("}"), v(1i64)])?
                    .at(op("neg", vec![v(1i64)])?)?,
                s.get("e")?.attr("text")?,
            )?;
        }
        out
    })?;

    if s.get("values")?.has(v("Fault"))? {
        return Err(error(
            s.get("RuntimeError")?
                .call(vec![v("Телевизор не подтвердил управление звуком.")])?,
        ));
    }
    Ok(Flow::Return(s.get("values")?))
}

async fn handle_samsungtv_sound(s: Scope, io: Events) -> Body {
    if tuple(vec![v("mute"), v("unmute")])?.has(s.get("action")?)? {
        s.set("desired", op("eq", vec![s.get("action")?, v("mute")])?)?;

        let _ = io
            .wait(s.get("self")?.m(
                "_render",
                vec![
                    v("SetMute"),
                    v("DesiredMute"),
                    s.get("int")?.call(vec![s.get("desired")?])?,
                ],
            )?)
            .await?;
        s.set(
            "reported",
            s.get("str")?
                .call(vec![{
                    let value = io
                        .wait(s.get("self")?.m("_render", vec![v("GetMute")])?)
                        .await?
                        .m("get", vec![v("CurrentMute")])?;
                    if value.truth()? { value } else { v("") }
                }])?
                .m("lower", vec![])?,
        )?;

        if !tuple(vec![v("0"), v("1"), v("true"), v("false")])?.has(s.get("reported")?)? {
            return Err(error(
                s.get("RuntimeError")?
                    .call(vec![v("Телевизор не сообщил состояние звука.")])?,
            ));
        }
        s.set(
            "current",
            v(tuple(vec![v("1"), v("true")])?.has(s.get("reported")?)?),
        )?;

        if op("ne", vec![s.get("current")?, s.get("desired")?])?.truth()? {
            return Err(error(
                s.get("RuntimeError")?
                    .call(vec![v("Телевизор не подтвердил изменение звука.")])?,
            ));
        }
        return Ok(Flow::Return(s.get("current")?));
    }
    match (match async {
        s.set(
            "current",
            s.get("int")?.call(vec![
                io.wait(s.get("self")?.m("_render", vec![v("GetVolume")])?)
                    .await?
                    .m("get", vec![v("CurrentVolume")])?,
            ])?,
        )?;

        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("ValueError")?, s.get("TypeError")?])?,
            ) =>
        {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                return Err(caused(
                    error(
                        s.get("RuntimeError")?
                            .call(vec![v("Телевизор не сообщил уровень громкости.")])?,
                    ),
                    s.get("exc")?,
                ));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if op("eq", vec![s.get("action")?, v("volume_get")])?.truth()? {
        return Ok(Flow::Return(s.get("current")?));
    }
    s.set("target", {
        if op("eq", vec![s.get("action")?, v("volume")])?.truth()? {
            s.get("int")?.call(vec![s.get("value")?])?
        } else {
            s.get("min")?.call(vec![
                v(100i64),
                s.get("max")?.call(vec![
                    v(0i64),
                    op(
                        "add",
                        vec![s.get("current")?, {
                            if op("eq", vec![s.get("action")?, v("louder")])?.truth()? {
                                v(5i64)
                            } else {
                                op("neg", vec![v(5i64)])?
                            }
                        }],
                    )?,
                ])?,
            ])?
        }
    })?;

    if !({
        let left = v(0i64);
        let right = s.get("target")?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(100i64);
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
        return Err(error(s.get("RuntimeError")?.call(vec![v(
            "Громкость телевизора можно выбрать от нуля до ста.",
        )])?));
    }
    let _ = io
        .wait(s.get("self")?.m(
            "_render",
            vec![v("SetVolume"), v("DesiredVolume"), s.get("target")?],
        )?)
        .await?;
    match (match async {
        s.set(
            "actual",
            s.get("int")?.call(vec![
                io.wait(s.get("self")?.m("_render", vec![v("GetVolume")])?)
                    .await?
                    .m("get", vec![v("CurrentVolume")])?,
            ])?,
        )?;

        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("ValueError")?, s.get("TypeError")?])?,
            ) =>
        {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                return Err(caused(
                    error(
                        s.get("RuntimeError")?
                            .call(vec![v("Телевизор не сообщил уровень громкости.")])?,
                    ),
                    s.get("exc")?,
                ));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if op("ne", vec![s.get("actual")?, s.get("target")?])?.truth()? {
        return Err(error(
            s.get("RuntimeError")?
                .call(vec![v("Телевизор не подтвердил изменение громкости.")])?,
        ));
    }
    Ok(Flow::Return(s.get("actual")?))
}

async fn handle_samsungtv_power_state(s: Scope, io: Events) -> Body {
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    match (match async {
        {
            let manager = s
                .get("httpx")?
                .attr("AsyncClient")?
                .kw(vec![], vec![("timeout", v(1.5f64))])?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("client", entered)?;
                s.set(
                    "result",
                    io.wait(s.get("client")?.m(
                        "get",
                        vec![combine(vec![
                            v("http://"),
                            format_field(s.get("cfg")?.at(v("tv_ip"))?, "", v(""))?,
                            v(":8001/api/v2/"),
                        ])?],
                    )?)
                    .await?,
                )?;

                return Ok(Flow::Return(
                    s.get("result")?
                        .m("json", vec![])?
                        .m("get", vec![v("device"), dict(vec![])?])?
                        .m("get", vec![v("PowerState")])?,
                ));
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await;
            let suppress = io
                .wait(manager.m("__aexit__", exit_args(&pending))?)
                .await?;
            if pending.is_ok() || !suppress.truth()? {
                match pending? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            }
        }
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("httpx")?.attr("HTTPError")?,
                    s.get("ValueError")?,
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

async fn handle_samsungtv_power_on(s: Scope, io: Events) -> Body {
    if s.get("awake")?.is(none()) {
        s.set(
            "awake",
            op(
                "eq",
                vec![
                    io.wait(s.get("self")?.m("power_state", vec![])?).await?,
                    v("on"),
                ],
            )?,
        )?;
    }
    if s.get("awake")?.truth()? {
        return Ok(Flow::Return(none()));
    }
    let _ = io.wait(s.get("self")?.m("wake", vec![])?).await?;
    // WOL и загрузка сетевого API опережают включение экрана. Toggle в этот
    // момент может снова выключить уже просыпающийся ТВ. Включение выполняет
    // только WOL; при необходимости повторяем пакет, не переключая питание.
    let _ = io
        .wait(s.get("asyncio")?.m("sleep", vec![v(1i64)])?)
        .await?;
    // Не больше ~8 секунд ожидания: молчаливая полуминутная пауза хуже честной ошибки.
    for item in s.get("range")?.call(vec![v(7i64)])?.items()? {
        s.set("attempt", item?)?;
        s.set(
            "state",
            io.wait(s.get("self")?.m("power_state", vec![])?).await?,
        )?;

        if op("eq", vec![s.get("state")?, v("on")])?.truth()? {
            return Ok(Flow::Return(none()));
        }
        if op(
            "eq",
            vec![op("mod", vec![s.get("attempt")?, v(3i64)])?, v(2i64)],
        )?
        .truth()?
        {
            let _ = io.wait(s.get("self")?.m("wake", vec![])?).await?;
        }
        let _ = io
            .wait(s.get("asyncio")?.m("sleep", vec![v(1i64)])?)
            .await?;
    }
    return Err(error(s.get("RuntimeError")?.call(vec![v(
        "Телевизор не ответил и не подтвердил включение. Проверь питание и сеть телевизора.",
    )])?));
    Ok(Flow::Next)
}

async fn handle_samsungtv_wake(s: Scope, io: Events) -> Body {
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set(
        "mac",
        s.get("bytes")?.m(
            "fromhex",
            vec![
                s.get("cfg")?
                    .at(v("tv_mac"))?
                    .m("replace", vec![v(":"), v("")])?,
            ],
        )?,
    )?;

    s.set(
        "packet",
        op(
            "add",
            vec![
                op("mul", vec![bytes(&[255]), v(6i64)])?,
                op("mul", vec![s.get("mac")?, v(16i64)])?,
            ],
        )?,
    )?;

    s.set(
        "broadcast",
        op(
            "add",
            vec![
                s.get("cfg")?
                    .at(v("tv_ip"))?
                    .m("rsplit", vec![v("."), v(1i64)])?
                    .at(v(0i64))?,
                v(".255"),
            ],
        )?,
    )?;

    {
        let manager = s.get("socket")?.m(
            "socket",
            vec![
                s.get("socket")?.attr("AF_INET")?,
                s.get("socket")?.attr("SOCK_DGRAM")?,
            ],
        )?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = async {
            s.set("sock", entered)?;
            let _ = s.get("sock")?.m(
                "setsockopt",
                vec![
                    s.get("socket")?.attr("SOL_SOCKET")?,
                    s.get("socket")?.attr("SO_BROADCAST")?,
                    v(1i64),
                ],
            )?;
            for item in s.get("range")?.call(vec![v(3i64)])?.items()? {
                s.set("_", item?)?;
                for item in tuple(vec![v(7i64), v(9i64)])?.items()? {
                    s.set("port", item?)?;
                    let _ = s.get("sock")?.m(
                        "sendto",
                        vec![
                            s.get("packet")?,
                            tuple(vec![s.get("broadcast")?, s.get("port")?])?,
                        ],
                    )?;
                }
                let _ = io
                    .wait(s.get("asyncio")?.m("sleep", vec![v(0.2f64)])?)
                    .await?;
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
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

async fn handle_samsungtv_remote(s: Scope, io: Events) -> Body {
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set(
        "query",
        dict(vec![(
            v("name"),
            s.get("base64")?
                .m("b64encode", vec![bytes(&[75, 111, 108, 111, 110, 107, 97])])?
                .m("decode", vec![])?,
        )])?,
    )?;

    if s.get("cfg")?.m("get", vec![v("tv_token")])?.truth()? {
        {
            let value = s.get("cfg")?.at(v("tv_token"))?;
            s.get("query")?.put(v("token"), value)?;
        }
    }
    s.set(
        "url",
        combine(vec![
            v("wss://"),
            format_field(s.get("cfg")?.at(v("tv_ip"))?, "", v(""))?,
            v(":8002/api/v2/channels/samsung.remote.control?"),
            format_field(s.get("urlencode")?.call(vec![s.get("query")?])?, "", v(""))?,
        ])?,
    )?;

    {
        let manager = s.get("websockets")?.attr("connect")?.kw(
            vec![s.get("url")?],
            vec![
                (
                    "ssl",
                    s.get("ssl")?.m("_create_unverified_context", vec![])?,
                ),
                ("open_timeout", v(5i64)),
            ],
        )?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            s.set("ws", entered)?;
            {
                let mut exhausted = true;
                for item in s.get("range")?.call(vec![v(8i64)])?.items()? {
                    s.set("_", item?)?;
                    s.set(
                        "event",
                        s.get("json")?.m(
                            "loads",
                            vec![
                                io.wait(s.get("asyncio")?.m(
                                    "wait_for",
                                    vec![s.get("ws")?.m("recv", vec![])?, v(12i64)],
                                )?)
                                .await?,
                            ],
                        )?,
                    )?;

                    if op(
                        "eq",
                        vec![
                            s.get("event")?.m("get", vec![v("event")])?,
                            v("ms.channel.connect"),
                        ],
                    )?
                    .truth()?
                    {
                        s.set(
                            "token",
                            {
                                let value = s.get("event")?.m("get", vec![v("data")])?;
                                if value.truth()? { value } else { dict(vec![])? }
                            }
                            .m("get", vec![v("token")])?,
                        )?;

                        if s.get("token")?.truth()? {
                            let _ = s.get("update_private")?.call(vec![
                                s.get("self")?.attr("account")?,
                                dict(vec![(v("tv_token"), s.get("token")?)])?,
                            ])?;
                        }
                        exhausted = false;
                        break;
                    }
                    if tuple(vec![v("ms.channel.unauthorized"), v("ms.channel.timeOut")])?
                        .has(s.get("event")?.m("get", vec![v("event")])?)?
                    {
                        return Err(error(
                            s.get("RuntimeError")?
                                .call(vec![v("Разреши пульт «Kolonka» на экране телевизора.")])?,
                        ));
                    }
                }
                if exhausted {
                    return Err(error(
                        s.get("RuntimeError")?
                            .call(vec![v("Телевизор не подтвердил подключение пульта.")])?,
                    ));
                }
            }
            for item in s.get("commands")?.items()? {
                s.set("command", item?)?;
                let _ = io
                    .wait(s.get("ws")?.m(
                        "send",
                        vec![s.get("json")?.m("dumps", vec![s.get("command")?])?],
                    )?)
                    .await?;
                let _ = io
                    .wait(s.get("asyncio")?.m("sleep", vec![v(0.3f64)])?)
                    .await?;
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        let suppress = io
            .wait(manager.m("__aexit__", exit_args(&pending))?)
            .await?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    Ok(Flow::Next)
}

fn handle_samsungtv_key(s: Scope) -> Body {
    return Ok(Flow::Return(dict(vec![
        (v("method"), v("ms.remote.control")),
        (
            v("params"),
            dict(vec![
                (v("Cmd"), v("Click")),
                (v("DataOfCmd"), s.get("key")?),
                (v("Option"), v("false")),
                (v("TypeOfRemote"), v("SendRemoteKey")),
            ])?,
        ),
    ])?));
    Ok(Flow::Next)
}

async fn handle_samsungtv_app_visible(s: Scope, io: Events) -> Body {
    match (match async {
        s.set(
            "response",
            io.wait(s.get("client")?.m("get", vec![s.get("url")?])?)
                .await?,
        )?;

        let _ = s.get("response")?.m("raise_for_status", vec![])?;
        s.set("status", s.get("response")?.m("json", vec![])?)?;

        return Ok(Flow::Return({
            let value = s
                .get("isinstance")?
                .call(vec![s.get("status")?, s.get("dict")?])?;
            if !value.truth()? {
                value
            } else {
                v(s.get("status")?.m("get", vec![v("visible")])?.is(v(true)))
            }
        }));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("httpx")?.attr("HTTPError")?,
                    s.get("ValueError")?,
                ])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(v(false))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_samsungtv_wait_app_visible(s: Scope, io: Events) -> Body {
    for item in s.get("range")?.call(vec![v(3i64)])?.items()? {
        s.set("_", item?)?;
        let _ = io
            .wait(s.get("asyncio")?.m("sleep", vec![v(1i64)])?)
            .await?;
        if io
            .wait(
                s.get("self")?
                    .m("_app_visible", vec![s.get("client")?, s.get("url")?])?,
            )
            .await?
            .truth()?
        {
            return Ok(Flow::Return(v(true)));
        }
    }
    Ok(Flow::Return(v(false)))
}

async fn handle_samsungtv_launch_emby_remote(s: Scope, io: Events) -> Body {
    s.set(
        "command",
        dict(vec![
            (v("method"), v("ms.channel.emit")),
            (
                v("params"),
                dict(vec![
                    (v("event"), v("ed.apps.launch")),
                    (v("to"), v("host")),
                    (
                        v("data"),
                        dict(vec![
                            (v("action_type"), s.get("action_type")?),
                            (v("appId"), s.get("app_id")?),
                            (v("metaTag"), v("")),
                        ])?,
                    ),
                ])?,
            ),
        ])?,
    )?;

    let _ = io
        .wait(s.get("asyncio")?.attr("wait_for")?.kw(
            vec![s.get("self")?.m("remote",vec![list(vec![s.get("command")?])?])?],
            vec![("timeout", v(6i64))],
        )?)
        .await?;
    Ok(Flow::Next)
}

// Return False if Emby was already open, True after requesting launch.
async fn handle_samsungtv_ensure_emby(s: Scope, io: Events) -> Body {
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set(
        "app_id",
        s.get("cfg")?
            .m("get", vec![v("tv_app_id"), v("3201606009872")])?,
    )?;

    s.set(
        "url",
        combine(vec![
            v("http://"),
            format_field(s.get("cfg")?.at(v("tv_ip"))?, "", v(""))?,
            v(":8001/api/v2/applications/"),
            format_field(s.get("app_id")?, "", v(""))?,
        ])?,
    )?;

    {
        let manager = s
            .get("httpx")?
            .attr("AsyncClient")?
            .kw(vec![], vec![("timeout", v(2i64))])?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            s.set("client", entered)?;
            // A sleeping TV cannot report foreground apps. Do not spend a second
            // network timeout probing one before sending Wake-on-LAN.
            s.set(
                "awake",
                op(
                    "eq",
                    vec![
                        io.wait(s.get("self")?.m("power_state", vec![])?).await?,
                        v("on"),
                    ],
                )?,
            )?;

            if (s.get("awake")?.truth()?
                && io
                    .wait(
                        s.get("self")?
                            .m("_app_visible", vec![s.get("client")?, s.get("url")?])?,
                    )
                    .await?
                    .truth()?)
            {
                return Ok(Flow::Return(v(false)));
            }
            let _ = io
                .wait(
                    s.get("self")?
                        .attr("power_on")?
                        .kw(vec![], vec![("awake", s.get("awake")?)])?,
                )
                .await?;
            if (!(s.get("awake")?.truth()?)
                && io
                    .wait(
                        s.get("self")?
                            .m("_app_visible", vec![s.get("client")?, s.get("url")?])?,
                    )
                    .await?
                    .truth()?)
            {
                return Ok(Flow::Return(v(true)));
            }
            // Some TVs accept the socket message without actually opening the app.
            // Use the app's foreground status to decide whether to try another route.
            s.set("sent", v(false))?;

            match (match async {
                let _ = io
                    .wait(s.get("self")?.m(
                        "_launch_emby_remote",
                        vec![s.get("app_id")?, v("NATIVE_LAUNCH")],
                    )?)
                    .await?;
                s.set("sent", v(true))?;

                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure)
                    if matches(
                        &failure,
                        tuple(vec![
                            s.get("OSError")?,
                            s.get("asyncio")?.attr("TimeoutError")?,
                            s.get("websockets")?.attr("WebSocketException")?,
                        ])?,
                    ) =>
                {
                    s.set("exc", exception(&failure))?;
                    (|| -> Body {
                        let _ = s.get("log")?.m(
                            "info",
                            vec![
                                v("Emby native launch transport failed: %s"),
                                s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                            ],
                        )?;
                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            if io
                .wait(
                    s.get("self")?
                        .m("_wait_app_visible", vec![s.get("client")?, s.get("url")?])?,
                )
                .await?
                .truth()?
            {
                return Ok(Flow::Return(v(true)));
            }
            match (match async {
                s.set(
                    "response",
                    io.wait(s.get("client")?.m("post", vec![s.get("url")?])?)
                        .await?,
                )?;

                let _ = s.get("response")?.m("raise_for_status", vec![])?;
                s.set("sent", v(true))?;

                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure) if matches(&failure, s.get("httpx")?.attr("HTTPStatusError")?) => {
                    s.set("exc", exception(&failure))?;
                    (|| -> Body {
                        let _ = s.get("log")?.m(
                            "info",
                            vec![
                                v("Emby REST launch rejected: HTTP %s"),
                                s.get("exc")?.attr("response")?.attr("status_code")?,
                            ],
                        )?;
                        Ok(Flow::Next)
                    })()
                }
                Err(failure) if matches(&failure, s.get("httpx")?.attr("RequestError")?) => {
                    s.set("exc", exception(&failure))?;
                    (|| -> Body {
                        let _ = s.get("log")?.m(
                            "info",
                            vec![
                                v("Emby REST launch transport failed: %s"),
                                s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                            ],
                        )?;
                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            if io
                .wait(
                    s.get("self")?
                        .m("_wait_app_visible", vec![s.get("client")?, s.get("url")?])?,
                )
                .await?
                .truth()?
            {
                return Ok(Flow::Return(v(true)));
            }
            match (match async {
                let _ = io
                    .wait(s.get("self")?.m(
                        "_launch_emby_remote",
                        vec![s.get("app_id")?, v("DEEP_LINK")],
                    )?)
                    .await?;
                return Ok(Flow::Return(v(true)));
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure)
                    if matches(
                        &failure,
                        tuple(vec![
                            s.get("OSError")?,
                            s.get("asyncio")?.attr("TimeoutError")?,
                            s.get("websockets")?.attr("WebSocketException")?,
                        ])?,
                    ) =>
                {
                    s.set("exc", exception(&failure))?;
                    (|| -> Body {
                        let _ = s.get("log")?.m(
                            "info",
                            vec![
                                v("Emby deep link transport failed: %s"),
                                s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                            ],
                        )?;
                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            if s.get("sent")?.truth()? {
                // The TV status endpoint may lag, so also let Emby check for a new session.
                return Ok(Flow::Return(v(true)));
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        let suppress = io
            .wait(manager.m("__aexit__", exit_args(&pending))?)
            .await?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    return Err(error(
        s.get("RuntimeError")?
            .call(vec![v("Телевизор не принял команду открыть Emby.")])?,
    ));
    Ok(Flow::Next)
}

async fn handle_samsungtv_power_off(s: Scope, io: Events) -> Body {
    s.set(
        "state",
        io.wait(s.get("self")?.m("power_state", vec![])?).await?,
    )?;

    if s.get("state")?.is(none()) {
        // В глубоком ожидании сетевое API выключено. Не будим ТВ ради
        // команды выключения и не посылаем toggle в неизвестном состоянии.
        s.set(
            "state",
            io.wait(s.get("self")?.m("power_state", vec![])?).await?,
        )?;

        if s.get("state")?.is(none()) {
            return Ok(Flow::Return(v(false)));
        }
    }
    if op("eq", vec![s.get("state")?, v("standby")])?.truth()? {
        return Ok(Flow::Return(v(true)));
    }
    if op("ne", vec![s.get("state")?, v("on")])?.truth()? {
        return Err(error(
            s.get("RuntimeError")?
                .call(vec![v("Телевизор не сообщил состояние питания.")])?,
        ));
    }
    let _ = io
        .wait(s.get("self")?.m(
            "remote",
            vec![list(vec![s.get("self")?.m("key", vec![v("KEY_POWER")])?])?],
        )?)
        .await?;
    for item in s.get("range")?.call(vec![v(8i64)])?.items()? {
        s.set("_", item?)?;
        let _ = io
            .wait(s.get("asyncio")?.m("sleep", vec![v(0.5f64)])?)
            .await?;
        if tuple(vec![v("standby"), none()])?
            .has(io.wait(s.get("self")?.m("power_state", vec![])?).await?)?
        {
            return Ok(Flow::Return(v(true)));
        }
    }
    return Err(error(
        s.get("RuntimeError")?
            .call(vec![v("Телевизор не подтвердил выключение.")])?,
    ));
    Ok(Flow::Next)
}

async fn handle_samsungtv_restart_emby(s: Scope, io: Events) -> Body {
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set(
        "app_id",
        s.get("cfg")?
            .m("get", vec![v("tv_app_id"), v("3201606009872")])?,
    )?;

    {
        let manager = s
            .get("httpx")?
            .attr("AsyncClient")?
            .kw(vec![], vec![("timeout", v(5i64))])?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            s.set("client", entered)?;
            s.set(
                "url",
                combine(vec![
                    v("http://"),
                    format_field(s.get("cfg")?.at(v("tv_ip"))?, "", v(""))?,
                    v(":8001/api/v2/applications/"),
                    format_field(s.get("app_id")?, "", v(""))?,
                ])?,
            )?;

            let _ = io
                .wait(s.get("client")?.m("delete", vec![s.get("url")?])?)
                .await?
                .m("raise_for_status", vec![])?;
            let _ = io
                .wait(s.get("asyncio")?.m("sleep", vec![v(1i64)])?)
                .await?;
            let _ = io
                .wait(s.get("client")?.m("post", vec![s.get("url")?])?)
                .await?
                .m("raise_for_status", vec![])?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        let suppress = io
            .wait(manager.m("__aexit__", exit_args(&pending))?)
            .await?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    Ok(Flow::Next)
}
