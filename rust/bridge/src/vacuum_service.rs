use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "vacuum_service.room_name" => finish(handle_room_name(s)),
        "vacuum_service.Controller___init__" => finish(handle_controller_init(s)),
        "vacuum_service.Controller_connect" => task(io.clone(), handle_controller_connect(s, io)),
        "vacuum_service.Controller_refresh_rooms" => {
            task(io.clone(), handle_controller_refresh_rooms(s, io))
        }
        "vacuum_service.Controller_status" => task(io.clone(), handle_controller_status(s, io)),
        "vacuum_service.Controller_clean" => task(io.clone(), handle_controller_clean(s, io)),
        "vacuum_service.Controller_close" => task(io.clone(), handle_controller_close(s, io)),
        "vacuum_service.Controller_control" => task(io.clone(), handle_controller_control(s, io)),
        "vacuum_service.lifespan" => task(io.clone(), handle_lifespan(s, io)),
        "vacuum_service.status" => task(io.clone(), handle_status(s, io)),
        "vacuum_service.clean" => task(io.clone(), handle_clean(s, io)),
        "vacuum_service.pause" => task(io.clone(), handle_pause(s, io)),
        "vacuum_service.control" => task(io.clone(), handle_control(s, io)),
        "vacuum_service.stop" => task(io.clone(), handle_stop(s, io)),
        "vacuum_service.resume" => task(io.clone(), handle_resume(s, io)),
        "vacuum_service.dock" => task(io.clone(), handle_dock(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_room_name(s: Scope) -> Body {
    s.set(
        "normalized",
        s.get("re")?
            .m(
                "sub",
                vec![
                    v("\\d+$"),
                    v(""),
                    s.get("name")?
                        .m("strip", vec![])?
                        .m("lower", vec![])?
                        .m("replace", vec![v("ё"), v("е")])?,
                ],
            )?
            .m("strip", vec![])?,
    )?;

    return Ok(Flow::Return(
        s.get("ALIASES")?.m("get", vec![s.get("normalized")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_controller_init(s: Scope) -> Body {
    {
        let value = none();
        s.get("self")?.field("manager", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("device", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("rooms", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("map_id", value)?;
    }
    {
        let value = s.get("asyncio")?.m("Lock", vec![])?;
        s.get("self")?.field("lock", value)?;
    }
    Ok(Flow::Next)
}

async fn handle_controller_connect(s: Scope, io: Events) -> Body {
    s.set(
        "cfg",
        s.get("json")?
            .m("loads", vec![s.get("ACCOUNT")?.m("read_text", vec![])?])?,
    )?;

    {
        let value = io
            .wait(
                s.get("create_device_manager")?
                    .call(vec![s.get("UserParams")?.kw(
                        vec![],
                        vec![
                            ("username", s.get("cfg")?.at(v("username"))?),
                            (
                                "user_data",
                                s.get("UserData")?
                                    .m("from_dict", vec![s.get("cfg")?.at(v("user_data"))?])?,
                            ),
                            ("base_url", s.get("cfg")?.m("get", vec![v("base_url")])?),
                        ],
                    )?])?,
            )
            .await?;
        s.get("self")?.field("manager", value)?;
    }
    s.set("devices", {
        let source = io
            .wait(s.get("self")?.attr("manager")?.m("get_devices", vec![])?)
            .await?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("d", item?)?;
            if !(op(
                "eq",
                vec![s.get("d")?.attr("product")?.attr("model")?, s.get("MODEL")?],
            )?
            .truth()?
                && (!(s.get("cfg")?.m("get", vec![v("duid")])?.truth()?)
                    || op(
                        "eq",
                        vec![s.get("d")?.attr("duid")?, s.get("cfg")?.at(v("duid"))?],
                    )?
                    .truth()?))
            {
                continue;
            }
            out.m("append", vec![s.get("d")?])?;
        }
        out
    })?;

    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("devices")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Err(error(s.get("RuntimeError")?.call(vec![v(
            "Нужно однозначно выбрать Roborock Saros 10R в настройках.",
        )])?));
    }
    {
        let value = s.get("devices")?.at(v(0i64))?;
        s.get("self")?.field("device", value)?;
    }
    // Discovery authenticates and selects one device. A sleeping/offline robot
    // must not force systemd to tear down and recreate its session every 10 s.
    // Fetch the map on the first status call and always before a clean.
    let _ = s.get("log")?.m(
        "info",
        vec![
            v("Выбран пылесос %s"),
            s.get("self")?.attr("device")?.attr("name")?,
        ],
    )?;
    Ok(Flow::Next)
}

async fn handle_controller_refresh_rooms(s: Scope, io: Events) -> Body {
    s.set(
        "properties",
        s.get("self")?.attr("device")?.attr("v1_properties")?,
    )?;

    // Статус и комнаты идут адаптивным RPC: сначала локальная сеть, затем облако.
    // Список карт в python-roborock доступен только через облачный MQTT. Не зовём
    // его здесь: зависшая облачная сессия давала 503, хотя пылесос доступен локально.
    let _ = io
        .wait(s.get("properties")?.attr("status")?.m("refresh", vec![])?)
        .await?;
    let _ = io
        .wait(s.get("properties")?.attr("rooms")?.m("refresh", vec![])?)
        .await?;
    s.set("mapped", dict(vec![])?)?;

    for item in s.get("properties")?.attr("rooms")?.attr("rooms")?.items()? {
        s.set("room", item?)?;
        s.set(
            "name",
            s.get("room_name")?.call(vec![{
                let value = s.get("room")?.attr("raw_name")?;
                if value.truth()? { value } else { v("") }
            }])?,
        )?;

        if s.get("name")?.is(none()) {
            continue;
        }
        if s.get("mapped")?.has(s.get("name")?)? {
            return Err(error(s.get("ValueError")?.call(vec![combine(vec![
                v("На карте несколько комнат с именем «"),
                format_field(s.get("name")?, "", v(""))?,
                v("»."),
            ])?])?));
        }
        {
            let value = s.get("room")?.attr("segment_id")?;
            s.get("mapped")?.put(s.get("name")?, value)?;
        }
    }
    if !(s.get("mapped")?.truth()?) {
        return Err(error(s.get("ValueError")?.call(vec![v(
            "Пылесос пока не отдал карту комнат. Повтори команду после завершения подготовки.",
        )])?));
    }
    {
        let value = s.get("mapped")?;
        s.get("self")?.field("rooms", value)?;
    }
    {
        let value = s.get("properties")?.attr("status")?.attr("current_map")?;
        s.get("self")?.field("map_id", value)?;
    }
    Ok(Flow::Next)
}

async fn handle_controller_status(s: Scope, io: Events) -> Body {
    {
        let manager = s.get("self")?.attr("lock")?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            if !(s.get("self")?.attr("rooms")?.truth()?) {
                let _ = io.wait(s.get("self")?.m("refresh_rooms", vec![])?).await?;
            } else {
                let _ = io
                    .wait(
                        s.get("self")?
                            .attr("device")?
                            .attr("v1_properties")?
                            .attr("status")?
                            .m("refresh", vec![])?,
                    )
                    .await?;
                if op(
                    "ne",
                    vec![
                        s.get("self")?
                            .attr("device")?
                            .attr("v1_properties")?
                            .attr("status")?
                            .attr("current_map")?,
                        s.get("self")?.attr("map_id")?,
                    ],
                )?
                .truth()?
                {
                    let _ = io.wait(s.get("self")?.m("refresh_rooms", vec![])?).await?;
                }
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
    s.set(
        "state",
        s.get("self")?
            .attr("device")?
            .attr("v1_properties")?
            .attr("status")?,
    )?;

    return Ok(Flow::Return(dict(vec![
        (v("name"), s.get("self")?.attr("device")?.attr("name")?),
        (
            v("model"),
            s.get("self")?
                .attr("device")?
                .attr("product")?
                .attr("model")?,
        ),
        (
            v("local"),
            s.get("self")?.attr("device")?.attr("is_local_connected")?,
        ),
        (v("battery"), s.get("state")?.attr("battery")?),
        (v("state"), s.get("state")?.attr("state_name")?),
        (
            v("mode"),
            s.get("state")?.attr("current_cleaning_mode_name")?,
        ),
        (v("map"), s.get("self")?.attr("map_id")?),
        (v("rooms"), s.get("self")?.attr("rooms")?),
    ])?));
    Ok(Flow::Next)
}

async fn handle_controller_clean(s: Scope, io: Events) -> Body {
    {
        let manager = s.get("self")?.attr("lock")?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            // Карта и имена читаются с устройства. Не используем угаданные номера
            // сегментов и не подменяем неизвестную комнату уборкой всей квартиры.
            let _ = io.wait(s.get("self")?.m("refresh_rooms", vec![])?).await?;
            s.set(
                "segment",
                s.get("self")?
                    .attr("rooms")?
                    .m("get", vec![s.get("request")?.attr("room")?])?,
            )?;

            if (s.get("segment")?.is(none())
                && op("ne", vec![s.get("request")?.attr("room")?, v("все")])?.truth()?)
            {
                return Err(error(s.get("ValueError")?.call(vec![combine(vec![
                    v("Комната «"),
                    format_field(s.get("request")?.attr("room")?, "", v(""))?,
                    v("» не найдена на текущей карте пылесоса."),
                ])?])?));
            }
            s.set(
                "properties",
                s.get("self")?.attr("device")?.attr("v1_properties")?,
            )?;

            let _ = io
                .wait(
                    s.get("properties")?
                        .attr("status")?
                        .m("set_cleaning_mode", vec![s.get("request")?.attr("mode")?])?,
                )
                .await?;
            let _ = io
                .wait(s.get("properties")?.attr("status")?.m("refresh", vec![])?)
                .await?;
            if op(
                "ne",
                vec![
                    s.get("properties")?
                        .attr("status")?
                        .attr("current_cleaning_mode_name")?,
                    s.get("request")?.attr("mode")?,
                ],
            )?
            .truth()?
            {
                return Err(error(s.get("ValueError")?.call(vec![v(
                    "Пылесос не подтвердил выбранный режим уборки. Уборка не запущена.",
                )])?));
            }
            if op("eq", vec![s.get("request")?.attr("room")?, v("все")])?.truth()? {
                let _ = io
                    .wait(
                        s.get("properties")?
                            .attr("command")?
                            .m("send", vec![v("app_start")])?,
                    )
                    .await?;
            } else {
                let _ = io
                    .wait(
                        s.get("properties")?
                            .attr("rooms")?
                            .m("clean_segments", vec![list(vec![s.get("segment")?])?])?,
                    )
                    .await?;
            }
            let _ = s.get("log")?.m(
                "info",
                vec![
                    v("Уборка: комната=%s segment=%s режим=%s"),
                    s.get("request")?.attr("room")?,
                    s.get("segment")?,
                    s.get("request")?.attr("mode")?,
                ],
            )?;
            return Ok(Flow::Return(dict(vec![
                (v("status"), v("ok")),
                (v("room"), s.get("request")?.attr("room")?),
                (v("segment_id"), s.get("segment")?),
                (v("map"), s.get("self")?.attr("map_id")?),
                (v("mode"), s.get("request")?.attr("mode")?),
            ])?));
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

async fn handle_controller_close(s: Scope, io: Events) -> Body {
    if !s.get("self")?.attr("manager")?.is(none()) {
        let _ = io
            .wait(s.get("self")?.attr("manager")?.m("close", vec![])?)
            .await?;
    }
    Ok(Flow::Next)
}

async fn handle_controller_control(s: Scope, io: Events) -> Body {
    s.set(
        "command",
        dict(vec![
            (v("pause"), v("app_pause")),
            (v("stop"), v("app_stop")),
            (v("resume"), v("app_start")),
            (v("dock"), v("app_charge")),
        ])?
        .at(s.get("action")?)?,
    )?;

    {
        let manager = s.get("self")?.attr("lock")?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            if op("eq", vec![s.get("action")?, v("resume")])?.truth()? {
                let _ = io
                    .wait(
                        s.get("self")?
                            .attr("device")?
                            .attr("v1_properties")?
                            .attr("status")?
                            .m("refresh", vec![])?,
                    )
                    .await?;
                if op(
                    "ne",
                    vec![
                        s.get("self")?
                            .attr("device")?
                            .attr("v1_properties")?
                            .attr("status")?
                            .attr("state_name")?,
                        v("paused"),
                    ],
                )?
                .truth()?
                {
                    return Err(error(s.get("ValueError")?.call(vec![v(
                        "У пылесоса нет приостановленной уборки. Назови комнату для новой уборки.",
                    )])?));
                }
            }
            let _ = io
                .wait(
                    s.get("self")?
                        .attr("device")?
                        .attr("v1_properties")?
                        .attr("command")?
                        .m("send", vec![s.get("command")?])?,
                )
                .await?;
            let _ = s.get("log")?.m(
                "info",
                vec![v("Управление пылесосом: %s"), s.get("command")?],
            )?;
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
    return Ok(Flow::Return(dict(vec![
        (v("status"), v("ok")),
        (v("action"), s.get("action")?),
    ])?));
    Ok(Flow::Next)
}

async fn handle_lifespan(s: Scope, io: Events) -> Body {
    match ({
        let pending: Body = async {
            let _ = io.wait(s.get("controller")?.m("connect", vec![])?).await?;
            let _ = io.emit(none()).await?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match async {
            let _ = io.wait(s.get("controller")?.m("close", vec![])?).await?;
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

async fn handle_status(s: Scope, io: Events) -> Body {
    match (match async {
        return Ok(Flow::Return(
            io.wait(s.get("controller")?.m("status", vec![])?).await?,
        ));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Нет актуального состояния пылесоса (%s)"),
                        s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                    ],
                )?;
                return Err(caused(
                    error(s.get("HTTPException")?.call(vec![
                        v(503i64),
                        v("Пылесос не ответил. Повтори запрос позже."),
                    ])?),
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
    Ok(Flow::Next)
}

async fn handle_clean(s: Scope, io: Events) -> Body {
    match (match async {
        return Ok(Flow::Return(
            io.wait(s.get("controller")?.m("clean", vec![s.get("request")?])?)
                .await?,
        ));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("ValueError")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                return Err(caused(
                    error(
                        s.get("HTTPException")?
                            .call(vec![v(409i64), s.get("str")?.call(vec![s.get("exc")?])?])?,
                    ),
                    s.get("exc")?,
                ));
                Ok(Flow::Next)
            })()
        }
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.attr("exception")?.kw(
                    vec![v("Ошибка команды уборки")],
                    vec![("exc_info", exception(&failure))],
                )?;
                return Err(caused(
                    error(s.get("HTTPException")?.call(vec![
                        v(503i64),
                        v("Пылесос не ответил. Уборку подтвердить не удалось."),
                    ])?),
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
    Ok(Flow::Next)
}

async fn handle_pause(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(
        io.wait(s.get("control")?.call(vec![v("pause")])?).await?,
    ));
    Ok(Flow::Next)
}

async fn handle_control(s: Scope, io: Events) -> Body {
    match (match async {
        return Ok(Flow::Return(
            io.wait(s.get("controller")?.m("control", vec![s.get("action")?])?)
                .await?,
        ));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("ValueError")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                return Err(caused(
                    error(
                        s.get("HTTPException")?
                            .call(vec![v(409i64), s.get("str")?.call(vec![s.get("exc")?])?])?,
                    ),
                    s.get("exc")?,
                ));
                Ok(Flow::Next)
            })()
        }
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.attr("exception")?.kw(
                    vec![v("Ошибка управления пылесосом: %s"), s.get("action")?],
                    vec![("exc_info", exception(&failure))],
                )?;
                return Err(caused(
                    error(s.get("HTTPException")?.call(vec![
                        v(503i64),
                        v("Пылесос не подтвердил команду. Попробуй ещё раз."),
                    ])?),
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
    Ok(Flow::Next)
}

async fn handle_stop(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(
        io.wait(s.get("control")?.call(vec![v("stop")])?).await?,
    ));
    Ok(Flow::Next)
}

async fn handle_resume(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(
        io.wait(s.get("control")?.call(vec![v("resume")])?).await?,
    ));
    Ok(Flow::Next)
}

async fn handle_dock(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(
        io.wait(s.get("control")?.call(vec![v("dock")])?).await?,
    ));
    Ok(Flow::Next)
}
