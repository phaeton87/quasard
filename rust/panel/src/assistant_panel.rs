use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "assistant_panel._note_revision" => finish(handle_note_revision(s)),
        "assistant_panel._cache_bust_callback" => finish(handle_cache_bust_callback(s)),
        "assistant_panel._cache_bust" => finish(handle_cache_bust(s)),
        "assistant_panel.preserve_scenario_delays" => finish(handle_preserve_scenario_delays(s)),
        "assistant_panel._today_payload" => task(io.clone(), handle_today_payload(s, io)),
        "assistant_panel._station_status" => finish(handle_station_status(s)),
        "assistant_panel._today_local_callback_2" => finish(handle_today_local_callback_2(s)),
        "assistant_panel._today_local" => finish(handle_today_local(s)),
        "assistant_panel._plural" => finish(handle_plural(s)),
        "assistant_panel._scrub" => finish(handle_scrub(s)),
        "assistant_panel._capture" => task(io.clone(), handle_capture(s, io)),
        "assistant_panel._services" => task(io.clone(), handle_services(s, io)),
        "assistant_panel._recent_errors" => task(io.clone(), handle_recent_errors(s, io)),
        "assistant_panel._hash" => finish(handle_hash(s)),
        "assistant_panel._send_mail" => finish(handle_send_mail(s)),
        "assistant_panel._recover_html" => finish(handle_recover_html(s)),
        "assistant_panel._ensure_admin" => finish(handle_ensure_admin(s)),
        "assistant_panel._station_queue" => finish(handle_station_queue(s)),
        "assistant_panel._waiting_json" => task(io.clone(), handle_waiting_json(s, io)),
        "assistant_panel._chat_events_run" => task(io.clone(), handle_chat_events_run(s, io)),
        "assistant_panel._chat_events" => task(io.clone(), handle_chat_events(s, io)),
        "assistant_panel._responder" => finish(handle_responder(s)),
        "assistant_panel.router_role_of" => finish(handle_router_role_of(s)),
        "assistant_panel.router_identity" => finish(handle_router_identity(s)),
        "assistant_panel.router_chat_effort" => finish(handle_router_chat_effort(s)),
        "assistant_panel.router_settings_device" => finish(handle_router_settings_device(s)),
        "assistant_panel.router_index" => task(io.clone(), handle_router_index(s, io)),
        "assistant_panel.router_static" => task(io.clone(), handle_router_static(s, io)),
        "assistant_panel.router_login" => task(io.clone(), handle_router_login(s, io)),
        "assistant_panel.router_users_list" => task(io.clone(), handle_router_users_list(s, io)),
        "assistant_panel.router_users_manage" => {
            task(io.clone(), handle_router_users_manage(s, io))
        }
        "assistant_panel.router__set_password" => finish(handle_router_set_password(s)),
        "assistant_panel.router_profile" => task(io.clone(), handle_router_profile(s, io)),
        "assistant_panel.router_profile_update" => {
            task(io.clone(), handle_router_profile_update(s, io))
        }
        "assistant_panel.router_profile_password" => {
            task(io.clone(), handle_router_profile_password(s, io))
        }
        "assistant_panel.router_recover_send" => {
            task(io.clone(), handle_router_recover_send(s, io))
        }
        "assistant_panel.router_recover_page" => {
            task(io.clone(), handle_router_recover_page(s, io))
        }
        "assistant_panel.router_recover_reset" => {
            task(io.clone(), handle_router_recover_reset(s, io))
        }
        "assistant_panel.router_pair_gone" => task(io.clone(), handle_router_pair_gone(s, io)),
        "assistant_panel.router_data" => task(io.clone(), handle_router_data(s, io)),
        "assistant_panel.router_today" => task(io.clone(), handle_router_today(s, io)),
        "assistant_panel.router_events" => task(io.clone(), handle_router_events(s, io)),
        "assistant_panel.router_pet" => task(io.clone(), handle_router_pet(s, io)),
        "assistant_panel.router_weekly" => task(io.clone(), handle_router_weekly(s, io)),
        "assistant_panel.router_diag__vacuum_probe" => {
            task(io.clone(), handle_router_diag_vacuum_probe(s, io))
        }
        "assistant_panel.router_diag__lotok_probe" => {
            task(io.clone(), handle_router_diag_lotok_probe(s, io))
        }
        "assistant_panel.router_diag__emby_probe" => {
            task(io.clone(), handle_router_diag_emby_probe(s, io))
        }
        "assistant_panel.router_diag__tv_probe" => {
            task(io.clone(), handle_router_diag_tv_probe(s, io))
        }
        "assistant_panel.router_diag" => task(io.clone(), handle_router_diag(s, io)),
        "assistant_panel.router_item" => task(io.clone(), handle_router_item(s, io)),
        "assistant_panel.router_undo_item" => task(io.clone(), handle_router_undo_item(s, io)),
        "assistant_panel.router_edit_note" => task(io.clone(), handle_router_edit_note(s, io)),
        "assistant_panel.router_job" => task(io.clone(), handle_router_job(s, io)),
        "assistant_panel.router_settings" => task(io.clone(), handle_router_settings(s, io)),
        "assistant_panel.router_scenario_parse" => {
            task(io.clone(), handle_router_scenario_parse(s, io))
        }
        "assistant_panel.router_scenario_run" => {
            task(io.clone(), handle_router_scenario_run(s, io))
        }
        "assistant_panel.router_scenario_runs" => {
            task(io.clone(), handle_router_scenario_runs(s, io))
        }
        "assistant_panel.router_scenario_cancel" => {
            task(io.clone(), handle_router_scenario_cancel(s, io))
        }
        "assistant_panel.router_workspace_tasks" => {
            task(io.clone(), handle_router_workspace_tasks(s, io))
        }
        "assistant_panel.router_plan_action" => task(io.clone(), handle_router_plan_action(s, io)),
        "assistant_panel.router_memory_action" => {
            task(io.clone(), handle_router_memory_action(s, io))
        }
        "assistant_panel.router_history_action" => {
            task(io.clone(), handle_router_history_action(s, io))
        }
        "assistant_panel.router_chat_action" => task(io.clone(), handle_router_chat_action(s, io)),
        "assistant_panel.router_ask_produce" => task(io.clone(), handle_router_ask_produce(s, io)),
        "assistant_panel.router_ask" => task(io.clone(), handle_router_ask(s, io)),
        "assistant_panel.router_route_ask_respond" => {
            task(io.clone(), handle_router_route_ask_respond(s, io))
        }
        "assistant_panel.router_route_ask" => task(io.clone(), handle_router_route_ask(s, io)),
        "assistant_panel.router_stream_response_respond" => {
            task(io.clone(), handle_router_stream_response_respond(s, io))
        }
        "assistant_panel.router_stream_response" => finish(handle_router_stream_response(s)),
        "assistant_panel.router_chat_reply" => task(io.clone(), handle_router_chat_reply(s, io)),
        "assistant_panel.router_finish_ask" => task(io.clone(), handle_router_finish_ask(s, io)),
        "assistant_panel.router_logout" => task(io.clone(), handle_router_logout(s, io)),
        "assistant_panel.router" => finish(handle_router(s)),
        _ => Err(unknown(name)),
    }
}

// Stable revision for both note fields, including notes edited by voice.
fn handle_note_revision(s: Scope) -> Body {
    s.set(
        "payload",
        s.get("json")?.attr("dumps")?.kw(
            vec![list(vec![s.get("title")?, s.get("value")?])?],
            vec![
                ("ensure_ascii", v(false)),
                ("separators", tuple(vec![v(","), v(":")])?),
            ],
        )?,
    )?;

    return Ok(Flow::Return(
        s.get("hashlib")?
            .m(
                "sha256",
                vec![s.get("payload")?.m("encode", vec![v("utf-8")])?],
            )?
            .m("hexdigest", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_cache_bust_callback(s: Scope) -> Body {
    return Ok(Flow::Return(op(
        "add",
        vec![s.get("m")?.m("group", vec![v(1i64)])?, s.get("version")?],
    )?));
    Ok(Flow::Next)
}

// ?v= для panel_app.js берём из самого asset: релиз меняет URL, тёплый кэш не стареет.
fn handle_cache_bust(s: Scope) -> Body {
    match (match (|| -> Body {
        s.set(
            "asset",
            op(
                "truediv",
                vec![
                    s.get("Path")?
                        .call(vec![s.get("__file__")?])?
                        .m("with_name", vec![v("static")])?,
                    v("panel_app.js"),
                ],
            )?,
        )?;

        s.set(
            "version",
            s.get("_PANEL_VERSION_RE")?
                .m("search", vec![s.get("asset")?.m("read_text", vec![])?])?
                .m("group", vec![v(1i64)])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("OSError")?, s.get("AttributeError")?])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(s.get("html")?)) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    return Ok(Flow::Return(s.get("re")?.m(
        "sub",
        vec![
                v("(panel_app\\.js\\?v=)[^\\\"']*"),
                s.get("_make__cache_bust_callback")?
                    .call(vec![s.captures()?])?,
                s.get("html")?,
            ],
    )?));
    Ok(Flow::Next)
}

// Клиенты пересобирают сценарии без неизвестных полей — задержки сохраняем по названию.
// Явно переданные задержки (поле delays от нового клиента) не переносим и не трогаем.
// Старый клиент переименовал сценарий (имя исчезло, шаги те же) — задержку переносим;
// при нескольких одинаковых совпадениях — ValueError: явный отказ без записи.
fn handle_preserve_scenario_delays(s: Scope) -> Body {
    s.set("old", {
        let source = {
            let value = s.get("old_list")?;
            if value.truth()? { value } else { list(vec![])? }
        };
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            if !(s
                .get("isinstance")?
                .call(vec![s.get("s")?, s.get("dict")?])?
                .truth()?)
            {
                continue;
            }
            out.put(
                s.get("str")?
                    .call(vec![s.get("s")?.m("get", vec![v("label"), v("")])?])?
                    .m("lower", vec![])?,
                s.get("s")?,
            )?;
        }
        out
    })?;

    for item in s.get("clean_list")?.items()? {
        s.set("scen", item?)?;
        if (!(s
            .get("isinstance")?
            .call(vec![s.get("scen")?, s.get("dict")?])?
            .truth()?)
            || s.get("isinstance")?
                .call(vec![
                    s.get("scen")?.m("get", vec![v("delays")])?,
                    s.get("dict")?,
                ])?
                .truth()?)
        {
            continue;
        }
        s.set(
            "prev",
            s.get("old")?.m(
                "get",
                vec![
                    s.get("str")?
                        .call(vec![s.get("scen")?.m("get", vec![v("label"), v("")])?])?
                        .m("lower", vec![])?,
                ],
            )?,
        )?;

        if (!(s
            .get("isinstance")?
            .call(vec![s.get("prev")?, s.get("dict")?])?
            .truth()?)
            || !(s
                .get("isinstance")?
                .call(vec![
                    s.get("prev")?.m("get", vec![v("delays")])?,
                    s.get("dict")?,
                ])?
                .truth()?))
        {
            continue;
        }
        s.set("actions", {
            let value = s.get("scen")?.m("get", vec![v("actions")])?;
            if value.truth()? { value } else { list(vec![])? }
        })?;

        s.set("kept", {
            let source = s.get("prev")?.at(v("delays"))?.m("items", vec![])?;
            let s = s.child()?;
            let out = dict(vec![])?;
            for item in source.items()? {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("a", part0)?;
                    s.set("sec", part1)?;
                }
                if !(s.get("actions")?.has(s.get("a")?)?
                    && s.get("isinstance")?
                        .call(vec![
                            s.get("sec")?,
                            tuple(vec![s.get("int")?, s.get("float")?])?,
                        ])?
                        .truth()?
                    && !(s
                        .get("isinstance")?
                        .call(vec![s.get("sec")?, s.get("bool")?])?
                        .truth()?)
                    && op("gt", vec![s.get("sec")?, v(0i64)])?.truth()?)
                {
                    continue;
                }
                out.put(s.get("a")?, s.get("sec")?)?;
            }
            out
        })?;

        if s.get("kept")?.truth()? {
            {
                let value = s.get("kept")?;
                s.get("scen")?.put(v("delays"), value)?;
            }
        }
    }
    s.set("incoming", {
        let source = s.get("clean_list")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            if !(s
                .get("isinstance")?
                .call(vec![s.get("s")?, s.get("dict")?])?
                .truth()?)
            {
                continue;
            }
            out.m(
                "add",
                vec![
                    s.get("str")?
                        .call(vec![s.get("s")?.m("get", vec![v("label"), v("")])?])?
                        .m("lower", vec![])?,
                ],
            )?;
        }
        out
    })?;

    s.set("renamed", {
        let source = s.get("old")?.m("items", vec![])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("label", part0)?;
                s.set("s", part1)?;
            }
            if !(!s.get("incoming")?.has(s.get("label")?)?
                && s.get("isinstance")?
                    .call(vec![
                        s.get("s")?.m("get", vec![v("delays")])?,
                        s.get("dict")?,
                    ])?
                    .truth()?
                && s.get("s")?.m("get", vec![v("delays")])?.truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("s")?])?;
        }
        out
    })?;

    if !(s.get("renamed")?.truth()?) {
        return Ok(Flow::Return(s.get("clean_list")?));
    }
    s.set("candidates", {
        let source = s.get("clean_list")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            if !(s
                .get("isinstance")?
                .call(vec![s.get("s")?, s.get("dict")?])?
                .truth()?
                && !(s
                    .get("isinstance")?
                    .call(vec![
                        s.get("s")?.m("get", vec![v("delays")])?,
                        s.get("dict")?,
                    ])?
                    .truth()?)
                && !s.get("old")?.has(
                    s.get("str")?
                        .call(vec![s.get("s")?.m("get", vec![v("label"), v("")])?])?
                        .m("lower", vec![])?,
                )?)
            {
                continue;
            }
            out.m("append", vec![s.get("s")?])?;
        }
        out
    })?;

    s.set("pairs", {
        let source = s.get("renamed")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            for item in s.get("candidates")?.items()? {
                s.set("m", item?)?;
                if !(op(
                    "eq",
                    vec![
                        s.get("sorted")?.call(vec![{
                            let value = s.get("r")?.m("get", vec![v("actions")])?;
                            if value.truth()? { value } else { list(vec![])? }
                        }])?,
                        s.get("sorted")?.call(vec![{
                            let value = s.get("m")?.m("get", vec![v("actions")])?;
                            if value.truth()? { value } else { list(vec![])? }
                        }])?,
                    ],
                )?
                .truth()?)
                {
                    continue;
                }
                out.m("append", vec![tuple(vec![s.get("r")?, s.get("m")?])?])?;
            }
        }
        out
    })?;

    s.set("per_old", dict(vec![])?)?;

    s.set("per_new", dict(vec![])?)?;

    for item in s.get("pairs")?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("r", part0)?;
            s.set("m", part1)?;
        }
        {
            let value = op(
                "add",
                vec![
                    s.get("per_old")?
                        .m("get", vec![s.get("id")?.call(vec![s.get("r")?])?, v(0i64)])?,
                    v(1i64),
                ],
            )?;
            s.get("per_old")?
                .put(s.get("id")?.call(vec![s.get("r")?])?, value)?;
        }
        {
            let value = op(
                "add",
                vec![
                    s.get("per_new")?
                        .m("get", vec![s.get("id")?.call(vec![s.get("m")?])?, v(0i64)])?,
                    v(1i64),
                ],
            )?;
            s.get("per_new")?
                .put(s.get("id")?.call(vec![s.get("m")?])?, value)?;
        }
    }
    if (op(
        "gt",
        vec![
            s.get("max")?.kw(
                vec![s.get("per_old")?.m("values", vec![])?],
                vec![("default", v(0i64))],
            )?,
            v(1i64),
        ],
    )?
    .truth()?
        || op(
            "gt",
            vec![
                s.get("max")?.kw(
                    vec![s.get("per_new")?.m("values", vec![])?],
                    vec![("default", v(0i64))],
                )?,
                v(1i64),
            ],
        )?
        .truth()?)
    {
        return Err(error(s.get("ValueError")?.call(vec![v("Переименование сценария с задержкой неоднозначно для старого клиента — измените его в веб-панели")])?));
    }
    for item in s.get("pairs")?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("r", part0)?;
            s.set("m", part1)?;
        }
        s.set("actions", {
            let value = s.get("m")?.m("get", vec![v("actions")])?;
            if value.truth()? { value } else { list(vec![])? }
        })?;

        {
            let value = {
                let source = s.get("r")?.at(v("delays"))?.m("items", vec![])?;
                let s = s.child()?;
                let out = dict(vec![])?;
                for item in source.items()? {
                    {
                        let [part0, part1] = item?.unpack()?;
                        s.set("a", part0)?;
                        s.set("sec", part1)?;
                    }
                    if !(s.get("actions")?.has(s.get("a")?)?
                        && s.get("isinstance")?
                            .call(vec![
                                s.get("sec")?,
                                tuple(vec![s.get("int")?, s.get("float")?])?,
                            ])?
                            .truth()?
                        && !(s
                            .get("isinstance")?
                            .call(vec![s.get("sec")?, s.get("bool")?])?
                            .truth()?)
                        && op("gt", vec![s.get("sec")?, v(0i64)])?.truth()?)
                    {
                        continue;
                    }
                    out.put(s.get("a")?, s.get("sec")?)?;
                }
                out
            };
            s.get("m")?.put(v("delays"), value)?;
        }
    }
    Ok(Flow::Return(s.get("clean_list")?))
}

// Карточка «Сегодня»: расписание заданий, счётчики записей, погода и календарь.
//
// Внешние источники (погода, ICS) деградируют молча: карточка остаётся полезной без них.
async fn handle_today_payload(s: Scope, io: Events) -> Body {
    // Cache only external sources. A login or a station can change lists at any time.
    s.set("calendar", none())?;

    s.set(
        "ics",
        s.get("assistant")?
            .attr("store")?
            .m("setting", vec![s.get("device")?, v("calendar_ics"), v("")])?,
    )?;

    if s.get("ics")?.truth()? {
        s.set(
            "line",
            io.wait(s.get("assistant_calendar")?.m(
                "today_events",
                vec![s.get("ics")?, s.get("assistant")?.attr("tz")?],
            )?)
            .await?,
        )?;

        if s.get("line")?
            .m("startswith", vec![v("Календарь на сегодня:")])?
            .truth()?
        {
            s.set("calendar", s.get("line")?)?;
        }
    }
    s.set(
        "lotok",
        s.get("getattr")?
            .call(vec![s.get("assistant")?.attr("svc")?, v("lotok"), none()])?,
    )?;

    s.set("upkeep", {
        if !s.get("lotok")?.is(none()) {
            s.get("maintenance")?.m(
                "short_line",
                vec![
                    io.wait(s.get("maintenance")?.m("read", vec![s.get("lotok")?])?)
                        .await?,
                ],
            )?
        } else {
            v("")
        }
    })?;

    return Ok(Flow::Return(dict(vec![
        (
            v("weather"),
            io.wait(s.get("webtools")?.m("current_brief", vec![])?)
                .await?,
        ),
        (v("calendar"), s.get("calendar")?),
        (v("maintenance"), {
            let value = s.get("upkeep")?;
            if value.truth()? { value } else { none() }
        }),
        (v("timezone"), s.get("assistant")?.attr("tz")?),
    ])?));
    Ok(Flow::Next)
}

// Report one live household connection without exposing station IDs.
fn handle_station_status(s: Scope) -> Body {
    s.set(
        "connections",
        s.get("getattr")?.call(vec![
            s.get("assistant")?.attr("svc")?,
            v("connections"),
            dict(vec![])?,
        ])?,
    )?;

    s.set("active", {
        let source = s.get("connections")?.m("items", vec![])?;
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("key", part0)?;
                s.set("sessions", part1)?;
            }
            if !(s.get("sessions")?.truth()?) {
                continue;
            }
            out.put(s.get("key")?, s.get("len")?.call(vec![s.get("sessions")?])?)?;
        }
        out
    })?;

    if !(s.get("active")?.truth()?) {
        return Ok(Flow::Return(v("offline")));
    }
    {
        let [part0, part1] = s
            .get("assistant")?
            .attr("store")?
            .m("household", vec![s.get("device")?])?
            .unpack()?;
        s.set("station", part0)?;
        s.set("shared", part1)?;
    }
    if (!(s.get("shared")?.truth()?)
        || op(
            "ne",
            vec![s.get("active")?, dict(vec![(s.get("station")?, v(1i64))])?],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(v("ambiguous")));
    }
    Ok(Flow::Return(v("online")))
}

fn handle_today_local_callback_2(s: Scope) -> Body {
    Ok(Flow::Return(s.get("t")?.at(v("due"))?))
}

fn handle_today_local(s: Scope) -> Body {
    s.set(
        "jobs",
        s.get("assistant")?.attr("store")?.attr("jobs")?.kw(
            vec![s.get("device")?],
            vec![(
                "statuses",
                tuple(vec![v("active"), v("paused"), v("ringing"), v("notifying")])?,
            )],
        )?,
    )?;

    s.set(
        "timeline",
        s.get("sorted")?
            .kw(
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("jobs")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("j", item?)?;
                            io.emit(dict(vec![
                                (v("kind"), s.get("j")?.at(v("kind"))?),
                                (v("label"), s.get("j")?.at(v("label"))?),
                                (v("due"), s.get("j")?.at(v("due"))?),
                                (v("status"), s.get("j")?.at(v("status"))?),
                            ])?)
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
                vec![(
                    "key",
                    s.get("_make__today_local_callback_2")?
                        .call(vec![s.captures()?])?,
                )],
            )?
            .at(slice(none(), v(6i64), none())?)?,
    )?;

    s.set("steps", v(0i64))?;

    s.set(
        "plans",
        s.get("assistant")?.attr("store")?.attr("plans")?.kw(
            vec![s.get("device")?],
            vec![("statuses", tuple(vec![v("planned"), v("running")])?)],
        )?,
    )?;

    for item in s.get("plans")?.items()? {
        s.set("plan", item?)?;
        s.set(
            "steps",
            op(
                "iadd",
                vec![
                    s.get("steps")?,
                    s.get("sum")?.call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s
                            .get("assistant")?
                            .attr("store")?
                            .m("steps", vec![s.get("plan")?.at(v("id"))?])?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("s", item?)?;
                                if !(tuple(vec![v("pending"), v("waiting")])?
                                    .has(s.get("s")?.at(v("status"))?)?)
                                {
                                    continue;
                                }
                                io.emit(v(1i64)).await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }])?,
                ],
            )?,
        )?;
    }
    s.set(
        "week",
        s.get("agenda")?.m(
            "project",
            vec![
                s.get("jobs")?,
                s.get("plans")?,
                s.get("datetime")?.m(
                    "now",
                    vec![
                        s.get("ZoneInfo")?
                            .call(vec![s.get("assistant")?.attr("tz")?])?,
                    ],
                )?,
                s.get("agenda")?.attr("WEEK")?,
                s.get("assistant")?.attr("tz")?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(dict(vec![
        (v("timeline"), s.get("timeline")?),
        (v("agenda"), s.get("week")?),
        (
            v("station"),
            s.get("_station_status")?
                .call(vec![s.get("assistant")?, s.get("device")?])?,
        ),
        (
            v("todos"),
            s.get("len")?.call(vec![
                s.get("assistant")?
                    .attr("store")?
                    .m("items", vec![s.get("device")?, v("todo")])?,
            ])?,
        ),
        (
            v("shopping"),
            s.get("len")?.call(vec![
                s.get("assistant")?
                    .attr("store")?
                    .m("items", vec![s.get("device")?, v("shopping")])?,
            ])?,
        ),
        (v("steps"), s.get("steps")?),
    ])?));
    Ok(Flow::Next)
}

fn handle_plural(s: Scope) -> Body {
    if {
        let left = v(11i64);
        let right = op("mod", vec![s.get("n")?, v(100i64)])?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(14i64);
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
    .truth()?
    {
        return Ok(Flow::Return(s.get("many")?));
    }
    return Ok(Flow::Return(
        dict(vec![
            (v(1i64), s.get("one")?),
            (v(2i64), s.get("few")?),
            (v(3i64), s.get("few")?),
            (v(4i64), s.get("few")?),
        ])?
        .m(
            "get",
            vec![op("mod", vec![s.get("n")?, v(10i64)])?, s.get("many")?],
        )?,
    ));
    Ok(Flow::Next)
}

// Прятать ссылки и длинные токены в диагностических строках.
fn handle_scrub(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("_SECRET_RE")?
            .m(
                "sub",
                vec![
                    v("[скрыто]"),
                    s.get("_URL_RE")?.m(
                        "sub",
                        vec![v("[ссылка]"), s.get("str")?.call(vec![s.get("text")?])?],
                    )?,
                ],
            )?
            .at(slice(none(), v(400i64), none())?)?,
    ));
    Ok(Flow::Next)
}

async fn handle_capture(s: Scope, io: Events) -> Body {
    match (match async {
        s.set(
            "proc",
            io.wait(s.get("asyncio")?.attr("create_subprocess_exec")?.kw(
                {
                    let mut args = Vec::new();
                    for item in s.get("args")?.items()? {
                        args.push(item?);
                    }
                    args
                },
                vec![
                    (
                        "stdout",
                        s.get("asyncio")?.attr("subprocess")?.attr("PIPE")?,
                    ),
                    (
                        "stderr",
                        s.get("asyncio")?.attr("subprocess")?.attr("DEVNULL")?,
                    ),
                ],
            )?)
            .await?,
        )?;

        {
            let [part0, part1] = io
                .wait(s.get("proc")?.m("communicate", vec![])?)
                .await?
                .unpack()?;
            s.set("out", part0)?;
            s.set("_", part1)?;
        }
        return Ok(Flow::Return(
            s.get("out")?
                .attr("decode")?
                .kw(vec![], vec![("errors", v("replace"))])?,
        ));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(v(""))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_services(s: Scope, io: Events) -> Body {
    s.set(
        "listing",
        io.wait(s.get("_capture")?.call(vec![
            v("systemctl"),
            v("list-units"),
            v("--type=service"),
            v("--all"),
            v("--no-legend"),
            v("kolonka-*"),
        ])?)
        .await?,
    )?;

    s.set("result", dict(vec![])?)?;

    for item in s.get("listing")?.m("splitlines", vec![])?.items()? {
        s.set("line", item?)?;
        s.set(
            "fields",
            s.get("line")?
                .m("lstrip", vec![v("● ")])?
                .m("split", vec![])?,
        )?;

        if (op(
            "lt",
            vec![s.get("len")?.call(vec![s.get("fields")?])?, v(3i64)],
        )?
        .truth()?
            || !(s
                .get("fields")?
                .at(v(0i64))?
                .m("startswith", vec![v("kolonka-")])?
                .truth()?)
            || !(s
                .get("fields")?
                .at(v(0i64))?
                .m("endswith", vec![v(".service")])?
                .truth()?))
        {
            continue;
        }
        {
            let [part0, part1, part2] = s
                .get("fields")?
                .at(slice(none(), v(3i64), none())?)?
                .unpack()?;
            s.set("name", part0)?;
            s.set("_", part1)?;
            s.set("state", part2)?;
        }
        // The scheduled guard exits after each successful run.
        if (op("eq", vec![s.get("name")?, v("kolonka-liveness.service")])?.truth()?
            && tuple(vec![v("inactive"), v("activating")])?.has(s.get("state")?)?)
        {
            continue;
        }
        {
            let value = s.get("state")?;
            s.get("result")?.put(s.get("name")?, value)?;
        }
    }
    Ok(Flow::Return(s.get("result")?))
}

async fn handle_recent_errors(s: Scope, io: Events) -> Body {
    s.set(
        "args",
        list(vec![
            v("journalctl"),
            v("--since"),
            v("-24 hours"),
            v("-p"),
            v("err"),
            v("--no-pager"),
            v("-n"),
            v("20"),
            v("-u"),
            v("kolonka-bridge"),
            v("-u"),
            v("kolonka-wake"),
            v("-u"),
            v("kolonka-tts"),
        ])?,
    )?;

    s.set(
        "listing",
        io.wait(s.get("_capture")?.call({
            let mut args = Vec::new();
            for item in s.get("args")?.items()? {
                args.push(item?);
            }
            args
        })?)
        .await?,
    )?;

    return Ok(Flow::Return({
        let source = s.get("listing")?.m("splitlines", vec![])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("line", item?)?;
            if !(s.get("line")?.m("strip", vec![])?.truth()?
                && op(
                    "ne",
                    vec![s.get("line")?.m("strip", vec![])?, v("-- No entries --")],
                )?
                .truth()?)
            {
                continue;
            }
            out.m(
                "append",
                vec![
                    s.get("_scrub")?
                        .call(vec![s.get("line")?.m("strip", vec![])?])?,
                ],
            )?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_hash(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("hashlib")?
            .m(
                "pbkdf2_hmac",
                vec![
                    v("sha256"),
                    s.get("password")?.m("encode", vec![])?,
                    s.get("bytes")?.m("fromhex", vec![s.get("salt")?])?,
                    v(200000i64),
                ],
            )?
            .m("hex", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_send_mail(s: Scope) -> Body {
    s.set("msg", s.get("EmailMessage")?.call(vec![])?)?;

    {
        let value = s.get("MAIL_FROM")?;
        s.get("msg")?.put(v("From"), value)?;
    }
    {
        let value = s.get("to")?;
        s.get("msg")?.put(v("To"), value)?;
    }
    {
        let value = s.get("subject")?;
        s.get("msg")?.put(v("Subject"), value)?;
    }
    let _ = s.get("msg")?.m("set_content", vec![s.get("body")?])?;
    match (match (|| -> Body {
        {
            let manager = s.get("smtplib")?.attr("SMTP")?.kw(
                vec![s.get("SMTP_HOST")?, s.get("SMTP_PORT")?],
                vec![("timeout", v(10i64))],
            )?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                s.set("smtp", entered)?;
                let _ = s.get("smtp")?.m("send_message", vec![s.get("msg")?])?;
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
        Ok(Flow::Return(v(true)))
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s.get("log")?.attr("exception")?.kw(
                vec![v("Почта не ушла: %s"), s.get("to")?],
                vec![("exc_info", exception(&failure))],
            )?;
            Ok(Flow::Return(v(false)))
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_recover_html(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("_RECOVER_PAGE")?.m(
        "replace",
        vec![v("__BODY__"), {
            if s.get("valid")?.truth()? {
                s.get("_RECOVER_OK")?
            } else {
                s.get("_RECOVER_BAD")?
            }
        }],
    )?));
    Ok(Flow::Next)
}

// Первый пуск заводит админа; пароль живёт в файле рядом с базой, не в журнале.
fn handle_ensure_admin(s: Scope) -> Body {
    s.set(
        "store",
        s.get("getattr")?
            .call(vec![s.get("assistant")?, v("store"), none()])?,
    )?;

    if s.get("store")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    if s.get("store")?
        .attr("db")?
        .m("execute", vec![v("SELECT COUNT(*) FROM accounts")])?
        .m("fetchone", vec![])?
        .at(v(0i64))?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "path",
        op(
            "truediv",
            vec![
                s.get("Path")?
                    .call(vec![s.get("assistant")?.attr("store")?.attr("path")?])?
                    .attr("parent")?,
                v("admin_password.txt"),
            ],
        )?,
    )?;

    if s.get("path")?.m("exists", vec![])?.truth()? {
        s.set(
            "password",
            s.get("path")?.m("read_text", vec![])?.m("strip", vec![])?,
        )?;
    } else {
        s.set(
            "password",
            s.get("secrets")?.m("token_urlsafe", vec![v(18i64)])?,
        )?;

        let _ = s.get("path")?.m(
            "write_text",
            vec![op("add", vec![s.get("password")?, v("\n")])?],
        )?;
        let _ = s.get("path")?.m("chmod", vec![v(384i64)])?;
    }
    s.set("salt", s.get("secrets")?.m("token_hex", vec![v(16i64)])?)?;

    let _ = s.get("store")?.attr("db")?.m("execute",vec![v("INSERT INTO accounts (username, pass_hash, role, email, created) VALUES (?,?,?,?,?)"),tuple(vec![v("admin"),op("add",vec![op("add",vec![s.get("salt")?,v("$")])?,s.get("_hash")?.call(vec![s.get("password")?,s.get("salt")?])?])?,v("admin"),v(""),s.get("time")?.m("time",vec![])?])?])?;
    Ok(Flow::Next)
}

// Read the same live session as the voice command. Never predict a queue.
fn handle_station_queue(s: Scope) -> Body {
    {
        let [part0, part1] = s
            .get("assistant")?
            .attr("store")?
            .m("household", vec![s.get("device")?])?
            .unpack()?;
        s.set("station", part0)?;
        s.set("shared", part1)?;
    }
    s.set("sessions", {
        if s.get("shared")?.truth()? {
            s.get("assistant")?
                .attr("svc")?
                .attr("connections")?
                .m("get", vec![s.get("station")?, tuple(vec![])?])?
        } else {
            tuple(vec![])?
        }
    })?;

    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("sessions")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v(
            "Не удалось определить активную колонку. Очередь сейчас недоступна.",
        )));
    }
    s.set(
        "session",
        s.get("next")?
            .call(vec![s.get("iter")?.call(vec![s.get("sessions")?])?])?,
    )?;

    if !(s
        .get("getattr")?
        .call(vec![
            s.get("getattr")?
                .call(vec![s.get("session")?.attr("svc")?, v("music"), none()])?,
            v("enabled"),
            v(false),
        ])?
        .truth()?)
    {
        return Ok(Flow::Return(v("Музыка сейчас недоступна.")));
    }
    Ok(Flow::Return(s.get("session")?.m("_queue_preview", vec![])?))
}

// Keep the proxy connection alive without streaming private reasoning.
//
// Leading whitespace is legal JSON. Stop the upstream task when the browser
// aborts the response, including clients that leave while Flash is thinking.
async fn handle_waiting_json(s: Scope, io: Events) -> Body {
    s.set(
        "task",
        s.get("asyncio")?
            .m("create_task", vec![s.get("produce")?.call(vec![])?])?,
    )?;

    match ({
        let pending: Body = async {
            while !(s.get("task")?.m("done", vec![])?.truth()?) {
                {
                    let [part0, part1] = io
                        .wait(s.get("asyncio")?.attr("wait")?.kw(
                            vec![set(vec![s.get("task")?])?],
                            vec![("timeout", s.get("interval")?)],
                        )?)
                        .await?
                        .unpack()?;
                    s.set("done", part0)?;
                    s.set("_", part1)?;
                }
                if s.get("done")?.truth()? {
                    break;
                }
                let _ = io.emit(bytes(&[32])).await?;
            }
            let _ = io
                .emit(
                    s.get("json")?
                        .attr("dumps")?
                        .kw(
                            vec![s.get("task")?.m("result", vec![])?],
                            vec![("ensure_ascii", v(false))],
                        )?
                        .m("encode", vec![])?,
                )
                .await?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match async {
            let _ = s.get("task")?.m("cancel", vec![])?;
            let _ = io
                .wait(
                    s.get("asyncio")?
                        .attr("gather")?
                        .kw(vec![s.get("task")?], vec![("return_exceptions", v(true))])?,
                )
                .await?;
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

async fn handle_chat_events_run(s: Scope, io: Events) -> Body {
    match (match async {
        s.set(
            "result",
            io.wait(s.get("produce")?.call(vec![s.get("queue")?.attr("put")?])?)
                .await?,
        )?;

        let _ = io
            .wait(s.get("queue")?.m(
                "put",
                vec![{
                    let map = dict(vec![])?;
                    map.put(v("type"), v("done"))?;
                    map.m("update", vec![s.get("result")?])?;
                    map
                }],
            )?)
            .await?;
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            async {
                let _ = s.get("log")?.attr("exception")?.kw(
                    vec![v("Не удалось завершить ответ веб-чата")],
                    vec![("exc_info", exception(&failure))],
                )?;
                let _ = io
                    .wait(
                        s.get("queue")?
                            .m("put", vec![dict(vec![(v("type"), v("error"))])?])?,
                    )
                    .await?;
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

// One HTTP response per question. A bounded queue lets slow browsers exert backpressure.
async fn handle_chat_events(s: Scope, io: Events) -> Body {
    s.set(
        "queue",
        s.get("asyncio")?
            .attr("Queue")?
            .kw(vec![], vec![("maxsize", v(16i64))])?,
    )?;

    s.set(
        "run",
        s.get("_make__chat_events_run")?.call(vec![s.captures()?])?,
    )?;
    s.set(
        "task",
        s.get("asyncio")?
            .m("create_task", vec![s.get("run")?.call(vec![])?])?,
    )?;

    match ({
        let pending: Body = async {
            while v(true).truth()? {
                match (match async {
                    s.set(
                        "event",
                        io.wait(s.get("asyncio")?.m(
                            "wait_for",
                            vec![s.get("queue")?.m("get", vec![])?, s.get("interval")?],
                        )?)
                        .await?,
                    )?;

                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await
                {
                    Err(failure) if matches(&failure, s.get("TimeoutError")?) => {
                        // The producer can enqueue a frame in the same loop turn
                        // that cancels queue.get(). Prefer queued data over a
                        // heartbeat. This coroutine is the only consumer.
                        if s.get("queue")?.m("empty", vec![])?.truth()? {
                            io.emit(bytes(&[10])).await?;
                            Ok(Flow::Continue)
                        } else {
                            s.set("event", s.get("queue")?.m("get_nowait", vec![])?)?;
                            Ok(Flow::Next)
                        }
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
                let _ = io
                    .emit(
                        op(
                            "add",
                            vec![
                                s.get("json")?
                                    .attr("dumps")?
                                    .kw(vec![s.get("event")?], vec![("ensure_ascii", v(false))])?,
                                v("\n"),
                            ],
                        )?
                        .m("encode", vec![])?,
                    )
                    .await?;
                if op("ne", vec![s.get("event")?.at(v("type"))?, v("delta")])?.truth()? {
                    break;
                }
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match async {
            let _ = s.get("task")?.m("cancel", vec![])?;
            let _ = io
                .wait(
                    s.get("asyncio")?
                        .attr("gather")?
                        .kw(vec![s.get("task")?], vec![("return_exceptions", v(true))])?,
                )
                .await?;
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

fn handle_responder(s: Scope) -> Body {
    if (!(s.get("turn")?.truth()?) || !(s.get("turn")?.attr("source")?.truth()?)) {
        return Ok(Flow::Return(dict(vec![])?));
    }
    s.set(
        "result",
        dict(vec![(v("source"), s.get("turn")?.attr("source")?)])?,
    )?;

    if op(
        "eq",
        vec![s.get("turn")?.attr("source")?, v("DeepSeek Flash")],
    )?
    .truth()?
    {
        {
            let value = s.get("turn")?.attr("effort")?;
            s.get("result")?.put(v("reasoning_effort"), value)?;
        }
    }
    Ok(Flow::Return(s.get("result")?))
}

fn handle_router_role_of(s: Scope) -> Body {
    if !(s.get("device")?.m("startswith", vec![v("acc:")])?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "row",
        s.get("assistant")?
            .attr("store")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT role FROM accounts WHERE username=?"),
                    tuple(vec![s.get("device")?.at(slice(
                        v(4i64),
                        none(),
                        none(),
                    )?)?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    return Ok(Flow::Return({
        if s.get("row")?.truth()? {
            s.get("row")?.at(v("role"))?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_router_identity(s: Scope) -> Body {
    if s.get("hub")?.is(none()) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(503i64), v("Хранилище панели не подключено")])?,
        ));
    }
    s.set(
        "token",
        s.get("request")?
            .attr("cookies")?
            .m("get", vec![v("assistant_session"), v("")])?,
    )?;

    // Пустой токен не должен совпадать со случайной строкой в БД: сразу 401.
    if !(s.get("token")?.truth()?) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Нужен логин и пароль.")])?,
        ));
    }
    s.set(
        "row",
        s.get("assistant")?
            .attr("store")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT expires FROM panel_sessions WHERE token=?"),
                    tuple(vec![s.get("token")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    if (!(s.get("row")?.truth()?)
        || op(
            "lt",
            vec![
                s.get("row")?.at(v(0i64))?,
                s.get("time")?.m("time", vec![])?,
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Нужен логин и пароль.")])?,
        ));
    }
    s.set(
        "expected",
        s.get("request")?
            .attr("headers")?
            .m("get", vec![v("x-panel-session")])?,
    )?;

    if (s.get("expected")?.truth()?
        && op(
            "ne",
            vec![
                s.get("expected")?,
                s.get("hashlib")?
                    .m("sha256", vec![s.get("token")?.m("encode", vec![])?])?
                    .m("hexdigest", vec![])?,
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Сеанс панели изменился")])?,
        ));
    }
    // A session belonging to a removed account must not be renewed.
    s.set(
        "device",
        s.get("assistant")?
            .attr("store")?
            .m("setting", vec![v("panel"), s.get("token")?, none()])?,
    )?;

    if (!(s
        .get("isinstance")?
        .call(vec![s.get("device")?, s.get("str")?])?
        .truth()?)
        || !(s.get("device")?.truth()?)
        || (s.get("device")?.m("startswith", vec![v("acc:")])?.truth()?
            && !(s.get("role_of")?.call(vec![s.get("device")?])?.truth()?)))
    {
        {
            let manager = s.get("assistant")?.attr("store")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM panel_sessions WHERE token=?"),
                        tuple(vec![s.get("token")?])?,
                    ],
                )?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM settings WHERE device='panel' AND name=?"),
                        tuple(vec![s.get("token")?])?,
                    ],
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
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Сеанс истёк")])?,
        ));
    }
    if op(
        "lt",
        vec![
            s.get("row")?.at(v(0i64))?,
            op(
                "add",
                vec![
                    s.get("time")?.m("time", vec![])?,
                    op("mul", vec![v(15i64), v(86400i64)])?,
                ],
            )?,
        ],
    )?
    .truth()?
    {
        {
            let manager = s.get("assistant")?.attr("store")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE panel_sessions SET expires=? WHERE token=?"),
                        tuple(vec![
                            op(
                                "add",
                                vec![
                                    s.get("time")?.m("time", vec![])?,
                                    op("mul", vec![v(30i64), v(86400i64)])?,
                                ],
                            )?,
                            s.get("token")?,
                        ])?,
                    ],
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
    }
    if op("ne", vec![s.get("request")?.attr("method")?, v("GET")])?.truth()? {
        s.set(
            "origin",
            s.get("request")?
                .attr("headers")?
                .m("get", vec![v("origin")])?,
        )?;

        if (s.get("origin")?.truth()?
            && op(
                "ne",
                vec![
                    s.get("urlparse")?
                        .call(vec![s.get("origin")?])?
                        .attr("netloc")?,
                    s.get("request")?
                        .attr("headers")?
                        .m("get", vec![v("host")])?,
                ],
            )?
            .truth()?)
        {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(403i64), v("Запрос с другого сайта")])?,
            ));
        }
    }
    Ok(Flow::Return(s.get("device")?))
}

fn handle_router_chat_effort(s: Scope) -> Body {
    if !(s
        .get("supports_flash_reasoning")?
        .call(vec![
            s.get("assistant")?.attr("svc")?.attr("cfg")?.attr("llm")?,
        ])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "value",
        s.get("assistant")?.attr("store")?.m(
            "setting",
            vec![s.get("account")?, v("chat_reasoning"), v("none")],
        )?,
    )?;

    return Ok(Flow::Return({
        if s.get("FLASH_EFFORTS")?.has(s.get("value")?)? {
            s.get("value")?
        } else {
            v("none")
        }
    }));
    Ok(Flow::Next)
}

// Колонка и панель должны читать одни и те же настройки дома: ключ — станция,
// а не псевдо-аккаунт панели; иначе галочка в панели не действует на announcements.
fn handle_router_settings_device(s: Scope) -> Body {
    if !(s.get("device")?.m("startswith", vec![v("acc:")])?.truth()?) {
        return Ok(Flow::Return(s.get("device")?));
    }
    return Ok(Flow::Return(
        s.get("assistant")?
            .attr("store")?
            .m("household", vec![s.get("device")?])?
            .at(v(0i64))?,
    ));
    Ok(Flow::Next)
}

async fn handle_router_index(s: Scope, io: Events) -> Body {
    s.set(
        "html",
        s.get("Path")?
            .call(vec![s.get("__file__")?])?
            .m("with_name", vec![v("assistant_panel.html")])?
            .m("read_text", vec![])?,
    )?;

    Ok(Flow::Return(s.get("HTMLResponse")?.kw(vec![s.get("_cache_bust")?.call(vec![s.get("html")?])?],vec![("headers",dict(vec![(v("Cache-Control"),v("no-store")),(v("X-Content-Type-Options"),v("nosniff")),(v("Referrer-Policy"),v("no-referrer")),(v("Content-Security-Policy"),v("default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline' 'unsafe-eval'; frame-ancestors 'none'"))])?)])?))
}

async fn handle_router_static(s: Scope, io: Events) -> Body {
    s.set(
        "path",
        op("truediv", vec![s.get("_STATIC_DIR")?, s.get("name")?])?.m("resolve", vec![])?,
    )?;

    if (!(s
        .get("path")?
        .m("is_relative_to", vec![s.get("_STATIC_DIR")?])?
        .truth()?)
        || !(s.get("path")?.m("is_file", vec![])?.truth()?))
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(404i64), v("Нет такого файла")])?,
        ));
    }
    return Ok(Flow::Return(s.get("FileResponse")?.kw(
        vec![s.get("path")?],
        vec![(
            "headers",
            dict(vec![
                (
                    v("Cache-Control"),
                    v("public, max-age=600, must-revalidate"),
                ),
                (v("X-Content-Type-Options"), v("nosniff")),
            ])?,
        )],
    )?));
    Ok(Flow::Next)
}

async fn handle_router_login(s: Scope, io: Events) -> Body {
    // За прокси реальный адрес приходит в X-Real-IP; без него все наружные клиенты
    // делят один бакет и чужие неудачи могут закрыть вход всем. Доверяем заголовку
    // только приходу от локального nginx, иначе лимитер обходится подделкой.
    s.set("client", {
        if s.get("request")?.attr("client")?.truth()? {
            s.get("request")?.attr("client")?.attr("host")?
        } else {
            v("")
        }
    })?;

    s.set("ip", {
        if tuple(vec![v("127.0.0.1"), v("::1")])?.has(s.get("client")?)? {
            s.get("request")?
                .attr("headers")?
                .m("get", vec![v("x-real-ip")])?
        } else {
            s.get("client")?
        }
    })?;

    s.set("now", s.get("time")?.m("time", vec![])?)?;

    for item in {
        let source = s
            .get("list")?
            .call(vec![s.get("attempts")?.m("items", vec![])?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("key", part0)?;
                s.set("times", part1)?;
            }
            if !(!({
                let source = s.get("times")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("t", item?)?;
                    if !(op(
                        "gt",
                        vec![s.get("t")?, op("sub", vec![s.get("now")?, v(300i64)])?],
                    )?
                    .truth()?)
                    {
                        continue;
                    }
                    out.m("append", vec![s.get("t")?])?;
                }
                out
            }
            .truth()?))
            {
                continue;
            }
            out.m("append", vec![s.get("key")?])?;
        }
        out
    }
    .items()?
    {
        s.set("stale", item?)?;
        let _ = s.get("attempts")?.m("pop", vec![s.get("stale")?, none()])?;
    }
    s.set("recent", {
        let source = s
            .get("attempts")?
            .m("get", vec![s.get("ip")?, list(vec![])?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("t", item?)?;
            if !(op(
                "gt",
                vec![s.get("t")?, op("sub", vec![s.get("now")?, v(300i64)])?],
            )?
            .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("t")?])?;
        }
        out
    })?;

    if op(
        "ge",
        vec![s.get("len")?.call(vec![s.get("recent")?])?, v(10i64)],
    )?
    .truth()?
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(429i64),
            v("Слишком много попыток. Подожди пять минут."),
        ])?));
    }
    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    s.set(
        "username",
        s.get("str")?
            .call(vec![s.get("data")?.m("get", vec![v("username"), v("")])?])?
            .m("strip", vec![])?
            .m("lower", vec![])?,
    )?;

    s.set(
        "password",
        s.get("str")?
            .call(vec![s.get("data")?.m("get", vec![v("password"), v("")])?])?,
    )?;

    s.set(
        "row",
        s.get("assistant")?
            .attr("store")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT pass_hash, role FROM accounts WHERE username=?"),
                    tuple(vec![s.get("username")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    {
        let [part0, part1, part2] = {
            if s.get("row")?.truth()? {
                {
                    let value = s.get("row")?.at(v("pass_hash"))?;
                    if value.truth()? { value } else { v("") }
                }
                .m("partition", vec![v("$")])?
            } else {
                tuple(vec![v(""), v(""), v("")])?
            }
        }
        .unpack()?;
        s.set("salt", part0)?;
        s.set("_", part1)?;
        s.set("digest", part2)?;
    }
    // Хэш считается всегда: иначе время ответа выдаёт, какой логин существует.
    s.set(
        "ok",
        s.get("hmac")?.m(
            "compare_digest",
            vec![
                s.get("_hash")?.call(vec![s.get("password")?, {
                    let value = s.get("salt")?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("DECOY_SALT")?
                    }
                }])?,
                s.get("digest")?,
            ],
        )?,
    )?;

    if (!(s.get("row")?.truth()?) || !(s.get("digest")?.truth()?) || !(s.get("ok")?.truth()?)) {
        {
            let value = op("add", vec![s.get("recent")?, list(vec![s.get("now")?])?])?;
            s.get("attempts")?.put(s.get("ip")?, value)?;
        }
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Неверный логин или пароль")])?,
        ));
    }
    s.set(
        "token",
        s.get("secrets")?.m("token_urlsafe", vec![v(32i64)])?,
    )?;

    {
        let manager = s.get("assistant")?.attr("store")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("INSERT INTO panel_sessions VALUES (?,?)"),
                    tuple(vec![
                        s.get("token")?,
                        op(
                            "add",
                            vec![s.get("now")?, op("mul", vec![v(30i64), v(86400i64)])?],
                        )?,
                    ])?,
                ],
            )?;
            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM panel_sessions WHERE expires<?"),
                    tuple(vec![s.get("now")?])?,
                ],
            )?;
            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("DELETE FROM settings WHERE device='panel' AND name NOT IN (SELECT token FROM panel_sessions)")])?;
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
    let _ = s.get("assistant")?.attr("store")?.m(
        "set_setting",
        vec![
            v("panel"),
            s.get("token")?,
            op("add", vec![v("acc:"), s.get("username")?])?,
        ],
    )?;
    // Lax: cookie доезжает при переходе по ссылке из другого приложения; CSRF закрыт проверкой origin.
    // Secure только по HTTPS (наружу через nginx); по LAN-http иначе вход сломался бы.
    let _ = s.get("response")?.attr("set_cookie")?.kw(
        vec![v("assistant_session"), s.get("token")?],
        vec![
            ("httponly", v(true)),
            ("samesite", v("lax")),
            ("max_age", op("mul", vec![v(30i64), v(86400i64)])?),
            ("path", v("/assistant")),
            (
                "secure",
                op(
                    "eq",
                    vec![
                        s.get("request")?
                            .attr("headers")?
                            .m("get", vec![v("x-forwarded-proto")])?,
                        v("https"),
                    ],
                )?,
            ),
        ],
    )?;
    {
        let value = v("no-store");
        s.get("response")?
            .attr("headers")?
            .put(v("Cache-Control"), value)?;
    }
    return Ok(Flow::Return(dict(vec![
        (v("ok"), v(true)),
        (v("role"), s.get("row")?.at(v("role"))?),
    ])?));
    Ok(Flow::Next)
}

async fn handle_router_users_list(s: Scope, io: Events) -> Body {
    if op(
        "ne",
        vec![
            s.get("role_of")?
                .call(vec![s.get("identity")?.call(vec![s.get("request")?])?])?,
            v("admin"),
        ],
    )?
    .truth()?
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(403i64), v("Только админ")])?,
        ));
    }
    s.set(
        "rows",
        s.get("assistant")?
            .attr("store")?
            .attr("db")?
            .m(
                "execute",
                vec![v("SELECT username, role FROM accounts ORDER BY username")],
            )?
            .m("fetchall", vec![])?,
    )?;

    return Ok(Flow::Return(dict(vec![(v("users"), {
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            out.m(
                "append",
                vec![dict(vec![
                    (v("username"), s.get("r")?.at(v("username"))?),
                    (v("role"), s.get("r")?.at(v("role"))?),
                ])?],
            )?;
        }
        out
    })])?));
    Ok(Flow::Next)
}

async fn handle_router_users_manage(s: Scope, io: Events) -> Body {
    s.set("me", s.get("identity")?.call(vec![s.get("request")?])?)?;

    if op(
        "ne",
        vec![s.get("role_of")?.call(vec![s.get("me")?])?, v("admin")],
    )?
    .truth()?
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(403i64), v("Только админ")])?,
        ));
    }
    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    s.set(
        "username",
        s.get("str")?
            .call(vec![s.get("data")?.m("get", vec![v("username"), v("")])?])?
            .m("strip", vec![])?
            .m("lower", vec![])?,
    )?;

    if op(
        "eq",
        vec![s.get("data")?.m("get", vec![v("action")])?, v("remove")],
    )?
    .truth()?
    {
        if op(
            "eq",
            vec![
                s.get("username")?,
                s.get("me")?.at(slice(v(4i64), none(), none())?)?,
            ],
        )?
        .truth()?
        {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("Нельзя удалить свою учётку")])?,
            ));
        }
        s.set(
            "row",
            s.get("assistant")?
                .attr("store")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT role FROM accounts WHERE username=?"),
                        tuple(vec![s.get("username")?])?,
                    ],
                )?
                .m("fetchone", vec![])?,
        )?;

        if (s.get("row")?.truth()?
            && op("eq", vec![s.get("row")?.at(v("role"))?, v("admin")])?.truth()?)
        {
            s.set(
                "others",
                s.get("assistant")?
                    .attr("store")?
                    .attr("db")?
                    .m(
                        "execute",
                        vec![
                            v("SELECT COUNT(*) FROM accounts WHERE role='admin' AND username<>?"),
                            tuple(vec![s.get("username")?])?,
                        ],
                    )?
                    .m("fetchone", vec![])?
                    .at(v(0i64))?,
            )?;

            if !(s.get("others")?.truth()?) {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(422i64), v("Нельзя удалить единственного админа")])?,
                ));
            }
        }
        {
            let manager = s.get("assistant")?.attr("store")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                s.set("device", op("add", vec![v("acc:"), s.get("username")?])?)?;

                let _ = s.get("hub")?.m("purge", vec![s.get("device")?])?;
                // Preserve shared legacy records on account removal. Do not copy
                // the user's chat, credentials, contexts or pending announcements.
                {
                    let [part0, part1] = s
                        .get("assistant")?
                        .attr("store")?
                        .m("household", vec![s.get("device")?])?
                        .unpack()?;
                    s.set("station", part0)?;
                    s.set("shared", part1)?;
                }
                if s.get("shared")?.truth()? {
                    for item in
                        tuple(vec![v("items"), v("memory"), v("plans"), v("jobs")])?.items()?
                    {
                        s.set("table", item?)?;
                        let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                            "execute",
                            vec![
                                combine(vec![
                                    v("UPDATE "),
                                    format_field(s.get("table")?, "", v(""))?,
                                    v(" SET device=? WHERE device=?"),
                                ])?,
                                tuple(vec![s.get("station")?, s.get("device")?])?,
                            ],
                        )?;
                    }
                }
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM accounts WHERE username=?"),
                        tuple(vec![s.get("username")?])?,
                    ],
                )?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("DELETE FROM panel_sessions WHERE token IN (SELECT name FROM settings WHERE device='panel' AND value=?)"),tuple(vec![s.get("json")?.m("dumps",vec![s.get("device")?])?])?])?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM settings WHERE device='panel' AND value=?"),
                        tuple(vec![s.get("json")?.m("dumps", vec![s.get("device")?])?])?,
                    ],
                )?;
                // Логин можно создать заново — личные данные удалённого аккаунта не должны достаться новому.
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("DELETE FROM memory_vec WHERE id IN (SELECT id FROM memory WHERE device=?)"),tuple(vec![s.get("device")?])?])?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM memory WHERE device=?"),
                        tuple(vec![s.get("device")?])?,
                    ],
                )?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("DELETE FROM plan_steps WHERE plan_id IN (SELECT id FROM plans WHERE device=?)"),tuple(vec![s.get("device")?])?])?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM plans WHERE device=?"),
                        tuple(vec![s.get("device")?])?,
                    ],
                )?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("DELETE FROM outbox WHERE job_id IN (SELECT id FROM jobs WHERE device=?)"),tuple(vec![s.get("device")?])?])?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM jobs WHERE device=?"),
                        tuple(vec![s.get("device")?])?,
                    ],
                )?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM items WHERE device=?"),
                        tuple(vec![s.get("device")?])?,
                    ],
                )?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM history WHERE device=?"),
                        tuple(vec![s.get("device")?])?,
                    ],
                )?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM context WHERE device=?"),
                        tuple(vec![s.get("device")?])?,
                    ],
                )?;
                let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM settings WHERE device=?"),
                        tuple(vec![s.get("device")?])?,
                    ],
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
        // Живые данные сессии тоже сбрасываем, иначе удалённая учётка «доживает» в памяти.
        s.set(
            "leftovers",
            s.get("getattr")?
                .call(vec![s.get("assistant")?, v("last_answers"), none()])?,
        )?;

        if s.get("isinstance")?
            .call(vec![s.get("leftovers")?, s.get("dict")?])?
            .truth()?
        {
            let _ = s
                .get("leftovers")?
                .m("pop", vec![s.get("device")?, none()])?;
        }
        s.set(
            "dialog",
            s.get("getattr")?.call(vec![
                s.get("getattr")?
                    .call(vec![s.get("assistant")?, v("svc"), none()])?,
                v("dialog"),
                none(),
            ])?,
        )?;

        if !s.get("dialog")?.is(none()) {
            let _ = s.get("dialog")?.m("reset", vec![s.get("device")?])?;
        }
        return Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?));
    }
    s.set(
        "password",
        s.get("str")?
            .call(vec![s.get("data")?.m("get", vec![v("password"), v("")])?])?,
    )?;

    if (!(s
        .get("re")?
        .m(
            "fullmatch",
            vec![v("[a-z0-9_.-]{3,32}"), s.get("username")?],
        )?
        .truth()?)
        || !({
            let left = v(6i64);
            let right = s.get("len")?.call(vec![s.get("password")?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(200i64);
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
        .truth()?))
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(422i64),
            v("Логин: латиница, цифры, точка, дефис, подчёркивание; пароль от 6 символов"),
        ])?));
    }
    s.set("salt", s.get("secrets")?.m("token_hex", vec![v(16i64)])?)?;

    let _ = s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("INSERT INTO accounts (username, pass_hash, role, email, created) VALUES (?,?,?,?,?)"),tuple(vec![s.get("username")?,op("add",vec![op("add",vec![s.get("salt")?,v("$")])?,s.get("_hash")?.call(vec![s.get("password")?,s.get("salt")?])?])?,v("user"),v(""),s.get("time")?.m("time",vec![])?])?])?;
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

fn handle_router_set_password(s: Scope) -> Body {
    s.set("salt", s.get("secrets")?.m("token_hex", vec![v(16i64)])?)?;

    let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
        "execute",
        vec![
            v("UPDATE accounts SET pass_hash=? WHERE username=?"),
            tuple(vec![
                op(
                    "add",
                    vec![
                        op("add", vec![s.get("salt")?, v("$")])?,
                        s.get("_hash")?
                            .call(vec![s.get("password")?, s.get("salt")?])?,
                    ],
                )?,
                s.get("username")?,
            ])?,
        ],
    )?;
    Ok(Flow::Next)
}

async fn handle_router_profile(s: Scope, io: Events) -> Body {
    s.set(
        "username",
        s.get("identity")?
            .call(vec![s.get("request")?])?
            .at(slice(v(4i64), none(), none())?)?,
    )?;

    s.set(
        "row",
        s.get("assistant")?
            .attr("store")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT username, role, email FROM accounts WHERE username=?"),
                    tuple(vec![s.get("username")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    if !(s.get("row")?.truth()?) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Сеанс истёк")])?,
        ));
    }
    return Ok(Flow::Return(dict(vec![
        (v("username"), s.get("row")?.at(v("username"))?),
        (v("role"), s.get("row")?.at(v("role"))?),
        (v("email"), s.get("row")?.at(v("email"))?),
    ])?));
    Ok(Flow::Next)
}

async fn handle_router_profile_update(s: Scope, io: Events) -> Body {
    s.set(
        "username",
        s.get("identity")?
            .call(vec![s.get("request")?])?
            .at(slice(v(4i64), none(), none())?)?,
    )?;

    s.set(
        "email",
        s.get("str")?
            .call(vec![
                io.wait(s.get("request")?.m("json", vec![])?)
                    .await?
                    .m("get", vec![v("email"), v("")])?,
            ])?
            .m("strip", vec![])?
            .m("lower", vec![])?,
    )?;

    if (s.get("email")?.truth()?
        && !(s
            .get("re")?
            .m(
                "fullmatch",
                vec![v("[^@\\s]+@[^@\\s]+\\.[^@\\s]+"), s.get("email")?],
            )?
            .truth()?))
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Неверный адрес почты")])?,
        ));
    }
    let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
        "execute",
        vec![
            v("UPDATE accounts SET email=? WHERE username=?"),
            tuple(vec![s.get("email")?, s.get("username")?])?,
        ],
    )?;
    return Ok(Flow::Return(dict(vec![
        (v("ok"), v(true)),
        (v("email"), s.get("email")?),
    ])?));
    Ok(Flow::Next)
}

async fn handle_router_profile_password(s: Scope, io: Events) -> Body {
    s.set(
        "username",
        s.get("identity")?
            .call(vec![s.get("request")?])?
            .at(slice(v(4i64), none(), none())?)?,
    )?;

    s.set(
        "password",
        s.get("str")?.call(vec![
            io.wait(s.get("request")?.m("json", vec![])?)
                .await?
                .m("get", vec![v("password"), v("")])?,
        ])?,
    )?;

    if !({
        let left = v(6i64);
        let right = s.get("len")?.call(vec![s.get("password")?])?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(200i64);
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
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Пароль от 6 символов")])?,
        ));
    }
    if op(
        "ne",
        vec![
            s.get("identity")?.call(vec![s.get("request")?])?,
            op("add", vec![v("acc:"), s.get("username")?])?,
        ],
    )?
    .truth()?
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Сеанс панели изменился")])?,
        ));
    }
    let _ = s
        .get("_set_password")?
        .call(vec![s.get("username")?, s.get("password")?])?;
    let _ = s.get("hub")?.attr("drafts")?.m(
        "forget",
        vec![op("add", vec![v("acc:"), s.get("username")?])?],
    )?;
    // Смена пароля гасит все прочие сеансы; свой оставляем, чтобы не выбивать самого пользователя.
    s.set(
        "keep",
        s.get("request")?
            .attr("cookies")?
            .m("get", vec![v("assistant_session"), v("")])?,
    )?;

    {
        let manager = s.get("assistant")?.attr("store")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("DELETE FROM panel_sessions WHERE token IN (SELECT name FROM settings WHERE device='panel' AND value=?) AND token<>?"),tuple(vec![s.get("json")?.m("dumps",vec![op("add",vec![v("acc:"),s.get("username")?])?])?,s.get("keep")?])?])?;
            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM settings WHERE device='panel' AND value=? AND name<>?"),
                    tuple(vec![
                        s.get("json")?.m(
                            "dumps",
                            vec![op("add", vec![v("acc:"), s.get("username")?])?],
                        )?,
                        s.get("keep")?,
                    ])?,
                ],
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
    // Revoked sessions must not continue receiving deltas from open streams.
    for item in s
        .get("list")?
        .call(vec![s.get("hub")?.attr("active")?.m("values", vec![])?])?
        .items()?
    {
        s.set("transfer", item?)?;
        if (op(
            "eq",
            vec![
                s.get("transfer")?.attr("key")?.at(v(0i64))?,
                op("add", vec![v("acc:"), s.get("username")?])?,
            ],
        )?
        .truth()?
            && op(
                "ne",
                vec![s.get("transfer")?.attr("session")?, s.get("keep")?],
            )?
            .truth()?)
        {
            let _ = s.get("transfer")?.m("cancel", vec![])?;
        }
    }
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

async fn handle_router_recover_send(s: Scope, io: Events) -> Body {
    s.set("client", {
        if s.get("request")?.attr("client")?.truth()? {
            s.get("request")?.attr("client")?.attr("host")?
        } else {
            v("")
        }
    })?;

    s.set("ip", {
        if tuple(vec![v("127.0.0.1"), v("::1")])?.has(s.get("client")?)? {
            s.get("request")?
                .attr("headers")?
                .m("get", vec![v("x-real-ip")])?
        } else {
            s.get("client")?
        }
    })?;

    s.set("now", s.get("time")?.m("time", vec![])?)?;

    for item in {
        let source = s
            .get("list")?
            .call(vec![s.get("attempts")?.m("items", vec![])?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("key", part0)?;
                s.set("times", part1)?;
            }
            if !(!({
                let source = s.get("times")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("t", item?)?;
                    if !(op(
                        "gt",
                        vec![s.get("t")?, op("sub", vec![s.get("now")?, v(300i64)])?],
                    )?
                    .truth()?)
                    {
                        continue;
                    }
                    out.m("append", vec![s.get("t")?])?;
                }
                out
            }
            .truth()?))
            {
                continue;
            }
            out.m("append", vec![s.get("key")?])?;
        }
        out
    }
    .items()?
    {
        s.set("stale", item?)?;
        let _ = s.get("attempts")?.m("pop", vec![s.get("stale")?, none()])?;
    }
    s.set("recent", {
        let source = s.get("attempts")?.m(
            "get",
            vec![tuple(vec![v("recover"), s.get("ip")?])?, list(vec![])?],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("t", item?)?;
            if !(op(
                "gt",
                vec![s.get("t")?, op("sub", vec![s.get("now")?, v(300i64)])?],
            )?
            .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("t")?])?;
        }
        out
    })?;

    {
        let value = op("add", vec![s.get("recent")?, list(vec![s.get("now")?])?])?;
        s.get("attempts")?
            .put(tuple(vec![v("recover"), s.get("ip")?])?, value)?;
    }
    if op(
        "ge",
        vec![s.get("len")?.call(vec![s.get("recent")?])?, v(5i64)],
    )?
    .truth()?
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(429i64),
            v("Слишком много попыток. Подожди пять минут."),
        ])?));
    }
    s.set(
        "email",
        s.get("str")?
            .call(vec![
                io.wait(s.get("request")?.m("json", vec![])?)
                    .await?
                    .m("get", vec![v("email"), v("")])?,
            ])?
            .m("strip", vec![])?
            .m("lower", vec![])?,
    )?;

    s.set("row", {
        if s.get("email")?.truth()? {
            s.get("assistant")?
                .attr("store")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT username FROM accounts WHERE email=? AND email<>''"),
                        tuple(vec![s.get("email")?])?,
                    ],
                )?
                .m("fetchone", vec![])?
        } else {
            none()
        }
    })?;

    if s.get("row")?.truth()? {
        s.set(
            "token",
            s.get("secrets")?.m("token_urlsafe", vec![v(32i64)])?,
        )?;

        let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
            "execute",
            vec![
                v("INSERT INTO recovery VALUES (?,?,?)"),
                tuple(vec![
                    s.get("hashlib")?
                        .m("sha256", vec![s.get("token")?.m("encode", vec![])?])?
                        .m("hexdigest", vec![])?,
                    s.get("row")?.at(v("username"))?,
                    op("add", vec![s.get("now")?, v(3600i64)])?,
                ])?,
            ],
        )?;
        s.set("sent", io.wait(s.get("asyncio")?.m("to_thread",vec![s.get("_send_mail")?,s.get("email")?,v("Восстановление пароля колонки"),op("add",vec![op("add",vec![v("Чтобы задать новый пароль, открой ссылку: https://kolonka.ssh24.ru/assistant/recover/"),s.get("token")?])?,v("\nСсылка действует один час.")])?])?).await?)?;

        if !(s.get("sent")?.truth()?) {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(502i64), v("Почтовый сервер не ответил")])?,
            ));
        }
    }
    // Не раскрываем, есть ли адрес в базе.
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

async fn handle_router_recover_page(s: Scope, io: Events) -> Body {
    s.set(
        "row",
        s.get("assistant")?
            .attr("store")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT username FROM recovery WHERE token_hash=? AND expires>?"),
                    tuple(vec![
                        s.get("hashlib")?
                            .m("sha256", vec![s.get("token")?.m("encode", vec![])?])?
                            .m("hexdigest", vec![])?,
                        s.get("time")?.m("time", vec![])?,
                    ])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    if !(s.get("row")?.truth()?) {
        return Ok(Flow::Return(s.get("HTMLResponse")?.kw(
            vec![s.get("_recover_html")?.call(vec![v(""), v(false)])?],
            vec![("status_code", v(400i64))],
        )?));
    }
    return Ok(Flow::Return(s.get("HTMLResponse")?.call(
        vec![s.get("_recover_html")?.call(vec![s.get("token")?,v(true)])?],
    )?));
    Ok(Flow::Next)
}

async fn handle_router_recover_reset(s: Scope, io: Events) -> Body {
    s.set(
        "token_hash",
        s.get("hashlib")?
            .m("sha256", vec![s.get("token")?.m("encode", vec![])?])?
            .m("hexdigest", vec![])?,
    )?;

    s.set(
        "row",
        s.get("assistant")?
            .attr("store")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT username FROM recovery WHERE token_hash=? AND expires>?"),
                    tuple(vec![
                        s.get("token_hash")?,
                        s.get("time")?.m("time", vec![])?,
                    ])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    if !(s.get("row")?.truth()?) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(400i64), v("Ссылка истекла или неверна")])?,
        ));
    }
    s.set(
        "password",
        s.get("str")?.call(vec![
            io.wait(s.get("request")?.m("json", vec![])?)
                .await?
                .m("get", vec![v("password"), v("")])?,
        ])?,
    )?;

    if !({
        let left = v(6i64);
        let right = s.get("len")?.call(vec![s.get("password")?])?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(200i64);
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
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Пароль от 6 символов")])?,
        ));
    }
    let _ = s
        .get("_set_password")?
        .call(vec![s.get("row")?.at(v("username"))?, s.get("password")?])?;
    {
        let manager = s.get("assistant")?.attr("store")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM recovery WHERE token_hash=?"),
                    tuple(vec![s.get("token_hash")?])?,
                ],
            )?;
            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("DELETE FROM panel_sessions WHERE token IN (SELECT name FROM settings WHERE device='panel' AND value=?)"),tuple(vec![s.get("json")?.m("dumps",vec![op("add",vec![v("acc:"),s.get("row")?.at(v("username"))?])?])?])?])?;
            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM settings WHERE device='panel' AND value=?"),
                    tuple(vec![s.get("json")?.m(
                        "dumps",
                        vec![op(
                            "add",
                            vec![v("acc:"), s.get("row")?.at(v("username"))?],
                        )?],
                    )?])?,
                ],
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
    let _ = s.get("hub")?.m(
        "invalidate",
        vec![op(
            "add",
            vec![v("acc:"), s.get("row")?.at(v("username"))?],
        )?],
    )?;
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

async fn handle_router_pair_gone(s: Scope, io: Events) -> Body {
    // Старые сборки приложения шлют код сюда: вместо пустого 404 объясняем, что изменилось.
    return Err(error(s.get("HTTPException")?.call(vec![
        v(410i64),
        v("Коды входа больше не используются: обновите приложение или войдите логином и паролем."),
    ])?));
    Ok(Flow::Next)
}

async fn handle_router_data(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    // Старая strict-cookie обновляется до lax: переход по ссылке из чужого приложения не выбьет.
    let _ = s.get("response")?.attr("set_cookie")?.kw(
        vec![
            v("assistant_session"),
            s.get("request")?
                .attr("cookies")?
                .m("get", vec![v("assistant_session")])?,
        ],
        vec![
            ("httponly", v(true)),
            ("samesite", v("lax")),
            ("max_age", op("mul", vec![v(30i64), v(86400i64)])?),
            ("path", v("/assistant")),
            (
                "secure",
                op(
                    "eq",
                    vec![
                        s.get("request")?
                            .attr("headers")?
                            .m("get", vec![v("x-forwarded-proto")])?,
                        v("https"),
                    ],
                )?,
            ),
        ],
    )?;
    {
        let value = v("no-store");
        s.get("response")?
            .attr("headers")?
            .put(v("Cache-Control"), value)?;
    }
    s.set(
        "sd",
        s.get("settings_device")?.call(vec![s.get("device")?])?,
    )?;

    s.set(
        "keys",
        tuple(vec![
            v("notifications"),
            v("dnd"),
            v("private"),
            v("verbosity"),
            v("scene_away"),
            v("scene_sleep"),
            v("scene_cinema"),
        ])?,
    )?;

    s.set("settings", {
        let source = s.get("keys")?;
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            s.set("key", item?)?;
            out.put(
                s.get("key")?,
                s.get("assistant")?
                    .attr("store")?
                    .m("setting", vec![s.get("sd")?, s.get("key")?, none()])?,
            )?;
        }
        out
    })?;

    {
        let value = s.get("chat")?.m(
            "private",
            vec![s.get("assistant")?.attr("store")?, s.get("device")?],
        )?;
        s.get("settings")?.put(v("chat_private"), value)?;
    }
    {
        let value = {
            if op("ne", vec![s.get("sd")?, s.get("device")?])?.truth()? {
                s.get("bool")?
                    .call(vec![s.get("settings")?.at(v("private"))?])?
            } else {
                none()
            }
        };
        s.get("settings")?.put(v("station_private"), value)?;
    }
    {
        let value = s.get("settings")?.at(v("chat_private"))?;
        s.get("settings")?.put(v("private"), value)?;
    }
    {
        let value = v(4i64);
        s.get("settings")?.put(v("workspace"), value)?;
    }
    {
        let value = s
            .get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("request")?
                        .attr("cookies")?
                        .at(v("assistant_session"))?
                        .m("encode", vec![])?,
                ],
            )?
            .m("hexdigest", vec![])?;
        s.get("settings")?.put(v("panel_session"), value)?;
    }
    {
        let value = s
            .get("hub")?
            .attr("generations")?
            .m("get", vec![s.get("device")?, v(0i64)])?;
        s.get("settings")?.put(v("chat_epoch"), value)?;
    }
    {
        let value = {
            let source = s.get("assistant")?.attr("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("SELECT id FROM chat_topics WHERE owner=? ORDER BY id"),
                    tuple(vec![s.get("device")?])?,
                ],
            )?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("r", item?)?;
                out.m("append", vec![s.get("r")?.at(v(0i64))?])?;
            }
            out
        };
        s.get("settings")?.put(v("topic_ids"), value)?;
    }
    if !s
        .bind(
            "effort",
            s.get("chat_effort")?.call(vec![s.get("device")?])?,
        )?
        .is(none())
    {
        {
            let value = s.get("effort")?;
            s.get("settings")?.put(v("chat_reasoning"), value)?;
        }
    }
    {
        let value = s.get("bool")?.call(vec![
            s.get("assistant")?
                .attr("store")?
                .m("setting", vec![s.get("sd")?, v("calendar_ics"), v("")])?,
        ])?;
        s.get("settings")?.put(v("calendar_connected"), value)?;
    }
    s.set(
        "jobs",
        s.get("assistant")?.attr("store")?.attr("jobs")?.kw(
            vec![s.get("device")?],
            vec![(
                "statuses",
                tuple(vec![
                    v("active"),
                    v("paused"),
                    v("ringing"),
                    v("notifying"),
                    v("failed"),
                    v("executing"),
                ])?,
            )],
        )?,
    )?;

    s.set("plans", list(vec![])?)?;

    for item in s
        .get("assistant")?
        .attr("store")?
        .attr("plans")?
        .kw(
            vec![s.get("device")?],
            vec![(
                "statuses",
                tuple(vec![v("planned"), v("running"), v("failed")])?,
            )],
        )?
        .items()?
    {
        s.set("plan", item?)?;
        let _ = s.get("plans")?.m(
            "append",
            vec![dict(vec![
                (v("id"), s.get("plan")?.at(v("id"))?),
                (v("label"), s.get("plan")?.at(v("label"))?),
                (v("status"), s.get("plan")?.at(v("status"))?),
                (v("due"), s.get("plan")?.at(v("due"))?),
                (v("steps"), {
                    let source = s
                        .get("assistant")?
                        .attr("store")?
                        .m("steps", vec![s.get("plan")?.at(v("id"))?])?;
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        s.set("s", item?)?;
                        out.m(
                            "append",
                            vec![dict(vec![
                                (v("id"), s.get("s")?.at(v("id"))?),
                                (v("ord"), s.get("s")?.at(v("ord"))?),
                                (v("status"), s.get("s")?.at(v("status"))?),
                                (
                                    v("desc"),
                                    s.get("assistant")?
                                        .attr("plans")?
                                        .m("describe_step", vec![s.get("s")?])?,
                                ),
                                (v("attempts"), s.get("s")?.at(v("attempts"))?),
                                (v("error"), {
                                    if (tuple(vec![v("failed"), v("unknown")])?
                                        .has(s.get("s")?.at(v("status"))?)?
                                        && s.get("s")?.at(v("result"))?.truth()?)
                                    {
                                        s.get("_scrub")?.call(vec![s.get("s")?.at(v("result"))?])?
                                    } else {
                                        v("")
                                    }
                                }),
                            ])?],
                        )?;
                    }
                    out
                }),
            ])?],
        )?;
    }
    s.set("memory_rows", {
        let source = s.get("assistant")?.attr("store")?.attr("memories")?.kw(
            vec![s.get("device")?],
            vec![("statuses", tuple(vec![v("active"), v("superseded")])?)],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("m", item?)?;
            out.m(
                "append",
                vec![dict(vec![
                    (v("id"), s.get("m")?.at(v("id"))?),
                    (v("kind"), s.get("m")?.at(v("kind"))?),
                    (v("title"), s.get("m")?.at(v("title"))?),
                    (
                        v("body"),
                        {
                            let value = s.get("m")?.at(v("body"))?;
                            if value.truth()? { value } else { v("") }
                        }
                        .at(slice(none(), v(500i64), none())?)?,
                    ),
                    (v("source"), s.get("m")?.at(v("source"))?),
                    (v("created"), s.get("m")?.at(v("created"))?),
                    (v("status"), s.get("m")?.at(v("status"))?),
                ])?],
            )?;
        }
        out
    })?;

    s.set("history", {
let source=s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("SELECT role, content, created FROM history WHERE device=? ORDER BY id DESC LIMIT 20"),tuple(vec![s.get("device")?])?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("row", item?)?;
out.m("append",vec![dict(vec![(v("role"),s.get("row")?.at(v("role"))?),(v("content"),s.get("row")?.at(v("content"))?.at(slice(none(),v(500i64),none())?)?),(v("created"),s.get("row")?.at(v("created"))?)])?])?;
}out
})?;

    if s.get("settings")?.at(v("chat_private"))?.truth()? {
        s.set("history", list(vec![])?)?;
    }
    // Payload может включать закрытые ссылки календаря; наружу только поля интерфейса.
    s.set("summary", v("Поручения и шаблоны"))?;

    s.set(
        "current",
        s.get("assistant")?.attr("store")?.attr("plans")?.kw(
            vec![s.get("device")?],
            vec![(
                "statuses",
                tuple(vec![v("planned"), v("running"), v("failed"), v("paused")])?,
            )],
        )?,
    )?;

    s.set("active", {
        let source = s.get("current")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("p", item?)?;
            if !(op("eq", vec![s.get("p")?.at(v("source"))?, v("workspace")])?.truth()?) {
                continue;
            }
            out.m("append", vec![s.get("p")?])?;
        }
        out
    })?;

    if s.get("active")?.truth()? {
        s.set(
            "target",
            s.get("next")?.call(vec![
                {
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("active")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("p", item?)?;
                            if !(op("eq", vec![s.get("p")?.at(v("status"))?, v("failed")])?
                                .truth()?)
                            {
                                continue;
                            }
                            io.emit(s.get("p")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                },
                s.get("active")?.at(v(0i64))?,
            ])?,
        )?;

        s.set(
            "summary",
            op(
                "add",
                vec![
                    op("add", vec![s.get("target")?.at(v("label"))?, v(" · ")])?,
                    s.get("board")?
                        .m("card", vec![s.get("target")?])?
                        .at(v("status"))?,
                ],
            )?,
        )?;
    }
    return Ok(Flow::Return(dict(vec![
        (v("task_summary"), s.get("summary")?),
        (v("items"), {
            let source = s
                .get("assistant")?
                .attr("store")?
                .m("items", vec![s.get("device")?])?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("i", item?)?;
                out.m(
                    "append",
                    vec![op(
                        "or_",
                        vec![
                            {
                                let source = tuple(vec![
                                    v("id"),
                                    v("kind"),
                                    v("title"),
                                    v("value"),
                                    v("done"),
                                    v("created"),
                                ])?;
                                let s = s.child()?;
                                let out = dict(vec![])?;
                                for item in source.items()? {
                                    s.set("k", item?)?;
                                    out.put(s.get("k")?, s.get("i")?.at(s.get("k")?)?)?;
                                }
                                out
                            },
                            {
                                if op("eq", vec![s.get("i")?.at(v("kind"))?, v("note")])?.truth()? {
                                    dict(vec![(
                                        v("revision"),
                                        s.get("_note_revision")?.call(vec![
                                            s.get("i")?.at(v("title"))?,
                                            s.get("i")?.at(v("value"))?,
                                        ])?,
                                    )])?
                                } else {
                                    dict(vec![])?
                                }
                            },
                        ],
                    )?],
                )?;
            }
            out
        }),
        (v("jobs"), {
            let source = s.get("jobs")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("j", item?)?;
                out.m(
                    "append",
                    vec![op(
                        "or_",
                        vec![
                            {
                                let source = tuple(vec![
                                    v("id"),
                                    v("kind"),
                                    v("label"),
                                    v("due"),
                                    v("status"),
                                    v("remaining"),
                                ])?;
                                let s = s.child()?;
                                let out = dict(vec![])?;
                                for item in source.items()? {
                                    s.set("k", item?)?;
                                    out.put(s.get("k")?, s.get("j")?.at(s.get("k")?)?)?;
                                }
                                out
                            },
                            dict(vec![(v("recurrence"), {
                                let value = s
                                    .get("json")?
                                    .m(
                                        "loads",
                                        vec![{
                                            let value = s.get("j")?.at(v("recurrence"))?;
                                            if value.truth()? { value } else { v("{}") }
                                        }],
                                    )?
                                    .m("get", vec![v("days")])?;
                                if value.truth()? { value } else { list(vec![])? }
                            })])?,
                        ],
                    )?],
                )?;
            }
            out
        }),
        (v("plans"), s.get("plans")?),
        (v("memory"), s.get("memory_rows")?),
        (v("history"), s.get("history")?),
        (v("settings"), s.get("settings")?),
        (v("role"), s.get("role_of")?.call(vec![s.get("device")?])?),
        (
            v("custom_scenarios"),
            s.get("assistant")?.attr("store")?.m(
                "setting",
                vec![s.get("sd")?, v("custom_scenarios"), list(vec![])?],
            )?,
        ),
        (v("location"), v("посёлок Знамя Октября")),
        (v("timezone"), s.get("assistant")?.attr("tz")?),
    ])?));
    Ok(Flow::Next)
}

async fn handle_router_today(s: Scope, io: Events) -> Body {
    {
        let value = v("no-store");
        s.get("response")?
            .attr("headers")?
            .put(v("Cache-Control"), value)?;
    }
    s.set("account", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set(
        "device",
        s.get("settings_device")?.call(vec![s.get("account")?])?,
    )?;

    s.set(
        "hit",
        s.get("_TODAY_CACHE")?.m("get", vec![s.get("device")?])?,
    )?;

    s.set("now", s.get("time")?.m("time", vec![])?)?;

    if (!(s.get("hit")?.truth()?)
        || op("le", vec![s.get("hit")?.at(v(0i64))?, s.get("now")?])?.truth()?)
    {
        s.set(
            "hit",
            tuple(vec![
                op("add", vec![s.get("now")?, s.get("_TODAY_TTL")?])?,
                io.wait(
                    s.get("_today_payload")?
                        .call(vec![s.get("assistant")?, s.get("device")?])?,
                )
                .await?,
            ])?,
        )?;

        {
            let value = s.get("hit")?;
            s.get("_TODAY_CACHE")?.put(s.get("device")?, value)?;
        }
    }
    return Ok(Flow::Return({
        let map = dict(vec![])?;
        map.m("update", vec![s.get("hit")?.at(v(1i64))?])?;
        map.m(
            "update",
            vec![
                s.get("_today_local")?
                    .call(vec![s.get("assistant")?, s.get("account")?])?,
            ],
        )?;
        map
    }));
    Ok(Flow::Next)
}

async fn handle_router_events(s: Scope, io: Events) -> Body {
    s.set(
        "device",
        s.get("settings_device")?
            .call(vec![s.get("identity")?.call(vec![s.get("request")?])?])?,
    )?;

    s.set(
        "rows",
        s.get("assistant")?.attr("store")?.attr("events")?.kw(
            vec![s.get("device")?],
            vec![
                ("kinds", {
                    if s.get("kind")?.truth()? {
                        list(vec![s.get("kind")?])?
                    } else {
                        none()
                    }
                }),
                (
                    "limit",
                    s.get("max")?.call(vec![
                        v(1i64),
                        s.get("min")?.call(vec![s.get("limit")?, v(200i64)])?,
                    ])?,
                ),
            ],
        )?,
    )?;

    return Ok(Flow::Return(dict(vec![(v("events"), {
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            out.m(
                "append",
                vec![dict(vec![
                    (v("id"), s.get("r")?.at(v("id"))?),
                    (v("kind"), s.get("r")?.at(v("kind"))?),
                    (v("title"), s.get("r")?.at(v("title"))?),
                    (v("ts"), s.get("r")?.at(v("ts"))?),
                    (
                        v("label"),
                        s.get("assistant")?.attr("EVENT_LABELS")?.m(
                            "get",
                            vec![s.get("r")?.at(v("kind"))?, s.get("r")?.at(v("kind"))?],
                        )?,
                    ),
                ])?],
            )?;
        }
        out
    })])?));
    Ok(Flow::Next)
}

async fn handle_router_pet(s: Scope, io: Events) -> Body {
    s.set(
        "device",
        s.get("settings_device")?
            .call(vec![s.get("identity")?.call(vec![s.get("request")?])?])?,
    )?;

    s.set(
        "rows",
        s.get("assistant")?
            .attr("store")?
            .m("pet_days", vec![s.get("device")?, v(7i64)])?,
    )?;

    s.set(
        "cat",
        s.get("next")?.call(vec![
            {
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("rows")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("row", item?)?;
                        if !(s.get("row")?.at(v("cat"))?.truth()?) {
                            continue;
                        }
                        io.emit(s.get("row")?.at(v("cat"))?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            },
            v(""),
        ])?,
    )?;

    s.set(
        "total",
        s.get("sum")?.call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("rows")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("row", item?)?;
                    io.emit(s.get("row")?.at(v("visits"))?).await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?,
    )?;

    s.set("today", {
        if s.get("rows")?.truth()? {
            s.get("rows")?.at(v(0i64))?.at(v("visits"))?
        } else {
            v(0i64)
        }
    })?;

    s.set("line", v(""))?;

    if s.get("total")?.truth()? {
        s.set(
            "line",
            combine(vec![
                format_field(
                    {
                        let value = s.get("cat")?;
                        if value.truth()? {
                            value
                        } else {
                            v("питомец")
                        }
                    },
                    "",
                    v(""),
                )?,
                v(": "),
                format_field(s.get("total")?, "", v(""))?,
                v(" "),
                format_field(
                    s.get("_plural")?.call(vec![
                        s.get("total")?,
                        v("посещение"),
                        v("посещения"),
                        v("посещений"),
                    ])?,
                    "",
                    v(""),
                )?,
                v(" за неделю, сегодня "),
                format_field(s.get("today")?, "", v(""))?,
                v("."),
            ])?,
        )?;
    }
    return Ok(Flow::Return(dict(vec![
        (v("cat"), s.get("cat")?),
        (v("week"), s.get("total")?),
        (v("today"), s.get("today")?),
        (v("line"), s.get("line")?),
        (v("days"), {
            let source = s.get("rows")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("row", item?)?;
                out.m(
                    "append",
                    vec![dict(vec![
                        (v("day"), s.get("row")?.at(v("day"))?),
                        (v("visits"), s.get("row")?.at(v("visits"))?),
                        (v("cleanings"), s.get("row")?.at(v("cleanings"))?),
                    ])?],
                )?;
            }
            out
        }),
    ])?));
    Ok(Flow::Next)
}

async fn handle_router_weekly(s: Scope, io: Events) -> Body {
    s.set(
        "device",
        s.get("settings_device")?
            .call(vec![s.get("identity")?.call(vec![s.get("request")?])?])?,
    )?;

    return Ok(Flow::Return(dict(vec![(
        v("digest"),
        io.wait(
            s.get("assistant")?
                .m("weekly_report", vec![s.get("device")?])?,
        )
        .await?,
    )])?));
    Ok(Flow::Next)
}

async fn handle_router_diag_vacuum_probe(s: Scope, io: Events) -> Body {
    match (match async {
        {
            let manager = s
                .get("httpx")?
                .attr("AsyncClient")?
                .kw(vec![], vec![("timeout", v(2.5f64))])?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("c", entered)?;
                s.set(
                    "data",
                    io.wait(s.get("c")?.m(
                        "get",
                        vec![op(
                            "add",
                            vec![
                                s.get("svc")?.attr("vacuum")?.attr("base_url")?,
                                v("/status"),
                            ],
                        )?],
                    )?)
                    .await?
                    .m("json", vec![])?,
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
            (
                v("state"),
                s.get("str")?
                    .call(vec![s.get("data")?.m("get", vec![v("state"), v("")])?])?
                    .at(slice(none(), v(40i64), none())?)?,
            ),
            (v("battery"), s.get("data")?.m("get", vec![v("battery")])?),
        ])?));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(v("offline"))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_router_diag_lotok_probe(s: Scope, io: Events) -> Body {
    match (match async {
        return Ok(Flow::Return(
            s.get("str")?
                .call(vec![
                    io.wait(
                        s.get("svc")?
                            .attr("lotok")?
                            .m("_request", vec![v("GET"), v("/device")])?,
                    )
                    .await?
                    .m("get", vec![v("state"), v("")])?,
                ])?
                .at(slice(none(), v(40i64), none())?)?,
        ));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(v("offline"))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_router_diag_emby_probe(s: Scope, io: Events) -> Body {
    match (match async {
        let _ = io
            .wait(
                s.get("svc")?
                    .attr("emby")?
                    .m("_request", vec![v("GET"), v("/System/Info")])?,
            )
            .await?;
        return Ok(Flow::Return(v(true)));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(v(false))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_router_diag_tv_probe(s: Scope, io: Events) -> Body {
    match (match async {
        return Ok(Flow::Return(
            s.get("str")?
                .call(vec![{
                    let value = io
                        .wait(
                            s.get("svc")?
                                .attr("emby")?
                                .attr("tv")?
                                .m("power_state", vec![])?,
                        )
                        .await?;
                    if value.truth()? {
                        value
                    } else {
                        v("ожидание")
                    }
                }])?
                .at(slice(none(), v(40i64), none())?)?,
        ));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(v("неизвестно"))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_router_diag(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    {
        let value = v("no-store");
        s.get("response")?
            .attr("headers")?
            .put(v("Cache-Control"), value)?;
    }
    s.set(
        "svc",
        s.get("getattr")?
            .call(vec![s.get("assistant")?, v("svc"), none()])?,
    )?;

    s.set(
        "_vacuum_probe",
        s.get("_make_router_diag__vacuum_probe")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "_lotok_probe",
        s.get("_make_router_diag__lotok_probe")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "_emby_probe",
        s.get("_make_router_diag__emby_probe")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "_tv_probe",
        s.get("_make_router_diag__tv_probe")?
            .call(vec![s.captures()?])?,
    )?;
    // Статус служб, журнал и устройства независимы. Не задерживаем
    // сетевые запросы ожиданием systemctl и journalctl под нагрузкой.
    s.set(
        "probes",
        dict(vec![
            (v("services"), s.get("_services")?.call(vec![])?),
            (v("errors"), s.get("_recent_errors")?.call(vec![])?),
        ])?,
    )?;

    if !s
        .get("getattr")?
        .call(vec![s.get("svc")?, v("vacuum"), none()])?
        .is(none())
    {
        {
            let value = s.get("_vacuum_probe")?.call(vec![])?;
            s.get("probes")?.put(v("vacuum"), value)?;
        }
    }
    if !s
        .get("getattr")?
        .call(vec![s.get("svc")?, v("lotok"), none()])?
        .is(none())
    {
        {
            let value = s.get("_lotok_probe")?.call(vec![])?;
            s.get("probes")?.put(v("lotok"), value)?;
        }
    }
    if !s
        .get("getattr")?
        .call(vec![s.get("svc")?, v("emby"), none()])?
        .is(none())
    {
        {
            let value = s.get("_emby_probe")?.call(vec![])?;
            s.get("probes")?.put(v("emby"), value)?;
        }
        {
            let value = s.get("_tv_probe")?.call(vec![])?;
            s.get("probes")?.put(v("tv"), value)?;
        }
    }
    s.set(
        "result",
        s.get("dict")?.call(vec![s.get("zip")?.call(vec![
                s.get("probes")?,
                io.wait(s.get("asyncio")?.m("gather", {
                    let mut args = Vec::new();
                    for item in s.get("probes")?.m("values", vec![])?.items()? {
                        args.push(item?);
                    }
                    args
                })?)
                .await?,
            ])?])?,
    )?;

    s.set(
        "dialog",
        s.get("getattr")?
            .call(vec![s.get("svc")?, v("dialog"), none()])?,
    )?;

    {
        let value = op(
            "gt",
            vec![
                s.get("getattr")?
                    .call(vec![s.get("dialog")?, v("_primary_retry_at"), v(0i64)])?,
                s.get("time")?.m("monotonic", vec![])?,
            ],
        )?;
        s.get("result")?.put(v("llm_fallback"), value)?;
    }
    {
        let value = {
            if s.get("svc")?.truth()? {
                s.get("sum")?.call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s
                        .get("getattr")?
                        .call(vec![s.get("svc")?, v("connections"), dict(vec![])?])?
                        .m("values", vec![])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("v", item?)?;
                            io.emit(s.get("len")?.call(vec![s.get("v")?])?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
            } else {
                v(0i64)
            }
        };
        s.get("result")?.put(v("connections"), value)?;
    }
    s.set(
        "local_stats",
        s.get("getattr")?
            .call(vec![s.get("dialog")?, v("local_stats"), none()])?,
    )?;

    if (s
        .get("callable")?
        .call(vec![s.get("local_stats")?])?
        .truth()?
        && s.get("isinstance")?
            .call(vec![
                s.bind("stats", s.get("local_stats")?.call(vec![])?)?,
                s.get("dict")?,
            ])?
            .truth()?)
    {
        {
            let value = s.get("stats")?;
            s.get("result")?.put(v("local_llm"), value)?;
        }
    }
    {
        let value = s
            .get("_station_status")?
            .call(vec![s.get("assistant")?, s.get("device")?])?;
        s.get("result")?.put(v("station"), value)?;
    }
    s.set(
        "recognizer",
        s.get("getattr")?
            .call(vec![s.get("svc")?, v("recognizer"), none()])?,
    )?;

    if !s.get("recognizer")?.is(none()) {
        {
            let value = s.get("recognizer")?.m("diagnostics", vec![])?;
            s.get("result")?.put(v("asr"), value)?;
        }
    }
    Ok(Flow::Return(s.get("result")?))
}

async fn handle_router_item(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    if tuple(vec![v("delete"), v("done")])?.has(s.get("data")?.m("get", vec![v("action")])?)? {
        s.set(
            "item_id",
            s.get("int")?.call(vec![s.get("data")?.at(v("id"))?])?,
        )?;

        s.set("key", tuple(vec![s.get("device")?, s.get("item_id")?])?)?;

        s.set(
            "delete",
            op("eq", vec![s.get("data")?.at(v("action"))?, v("delete")])?,
        )?;

        s.set("row", none())?;

        if (!(s.get("delete")?.truth()?)
            && s.get("data")?.m("get", vec![v("want_undo")])?.is(v(true)))
        {
            s.set("row", s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("SELECT created FROM items WHERE device=? AND id=? AND done=0 AND kind IN ('todo','shopping')"),tuple(vec![s.get("assistant")?.attr("store")?.m("item_owner",vec![s.get("device")?,s.get("item_id")?])?,s.get("item_id")?])?])?.m("fetchone",vec![])?)?;
        }
        let _ = s.get("assistant")?.attr("store")?.attr("change_item")?.kw(
            vec![s.get("device")?, s.get("item_id")?],
            vec![("done", v(true)), ("delete", s.get("delete")?)],
        )?;
        if s.get("delete")?.truth()? {
            let _ = s.get("item_undo")?.m("pop", vec![s.get("key")?, none()])?;
        }
        if s.get("row")?.truth()? {
            s.set("now", s.get("time")?.m("monotonic", vec![])?)?;

            for item in {
                let source = s.get("item_undo")?.m("items", vec![])?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    {
                        let [part0, part1] = item?.unpack()?;
                        s.set("k", part0)?;
                        s.set("v", part1)?;
                    }
                    if !(op("le", vec![s.get("v")?.at(v(3i64))?, s.get("now")?])?.truth()?) {
                        continue;
                    }
                    out.m("append", vec![s.get("k")?])?;
                }
                out
            }
            .items()?
            {
                s.set("stale", item?)?;
                let _ = s
                    .get("item_undo")?
                    .m("pop", vec![s.get("stale")?, none()])?;
            }
            if op(
                "ge",
                vec![s.get("len")?.call(vec![s.get("item_undo")?])?, v(128i64)],
            )?
            .truth()?
            {
                let _ = s.get("item_undo")?.m(
                    "pop",
                    vec![
                        s.get("next")?
                            .call(vec![s.get("iter")?.call(vec![s.get("item_undo")?])?])?,
                    ],
                )?;
            }
            s.set(
                "token",
                s.get("secrets")?.m("token_urlsafe", vec![v(24i64)])?,
            )?;

            s.set(
                "session",
                s.get("hashlib")?
                    .m(
                        "sha256",
                        vec![
                            s.get("request")?
                                .attr("cookies")?
                                .at(v("assistant_session"))?
                                .m("encode", vec![])?,
                        ],
                    )?
                    .m("digest", vec![])?,
            )?;

            {
                let value = tuple(vec![
                    s.get("token")?,
                    s.get("session")?,
                    s.get("row")?.at(v("created"))?,
                    op("add", vec![s.get("now")?, s.get("_ITEM_UNDO_TTL")?])?,
                ])?;
                s.get("item_undo")?.put(s.get("key")?, value)?;
            }
            return Ok(Flow::Return(dict(vec![
                (v("ok"), v(true)),
                (
                    v("undo"),
                    dict(vec![
                        (v("id"), s.get("item_id")?),
                        (v("token"), s.get("token")?),
                        (v("seconds"), s.get("_ITEM_UNDO_TTL")?),
                    ])?,
                ),
            ])?));
        }
    } else {
        s.set("kind", s.get("data")?.m("get", vec![v("kind")])?)?;

        s.set(
            "title",
            s.get("str")?
                .call(vec![s.get("data")?.m("get", vec![v("title"), v("")])?])?
                .m("strip", vec![])?,
        )?;

        if (!tuple(vec![v("shopping"), v("todo"), v("note"), v("fact")])?.has(s.get("kind")?)?
            || !({
                let left = v(1i64);
                let right = s.get("len")?.call(vec![s.get("title")?])?;
                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = v(1000i64);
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
            .truth()?))
        {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("Неверный тип или длина записи")])?,
            ));
        }
        let _ = s.get("assistant")?.attr("store")?.m(
            "add_item",
            vec![s.get("device")?, s.get("kind")?, s.get("title")?],
        )?;
    }
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

async fn handle_router_undo_item(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    match (match async {
        s.set("body", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("ValueError")?) => (|| -> Body {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("Проверь данные отмены")])?,
            ));
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if !(s
        .get("isinstance")?
        .call(vec![s.get("body")?, s.get("dict")?])?
        .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Проверь данные отмены")])?,
        ));
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("body")?.m("get", vec![v("id")])?,
            s.get("body")?.m("get", vec![v("token")])?,
        ])?
        .unpack()?;
        s.set("item_id", part0)?;
        s.set("token", part1)?;
    }
    if (!s
        .get("type")?
        .call(vec![s.get("item_id")?])?
        .is(s.get("int")?)
        || !({
            let left = v(1i64);
            let right = s.get("item_id")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = op("sub", vec![op("pow", vec![v(2i64), v(63i64)])?, v(1i64)])?;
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
        || !(s
            .get("isinstance")?
            .call(vec![s.get("token")?, s.get("str")?])?
            .truth()?)
        || !(s
            .get("_ITEM_UNDO_TOKEN")?
            .m("fullmatch", vec![s.get("token")?])?
            .truth()?))
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Проверь данные отмены")])?,
        ));
    }
    s.set("key", tuple(vec![s.get("device")?, s.get("item_id")?])?)?;

    s.set(
        "receipt",
        s.get("item_undo")?.m("get", vec![s.get("key")?])?,
    )?;

    s.set(
        "session",
        s.get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("request")?
                        .attr("cookies")?
                        .at(v("assistant_session"))?
                        .m("encode", vec![])?,
                ],
            )?
            .m("digest", vec![])?,
    )?;

    if (s.get("receipt")?.is(none())
        || op(
            "le",
            vec![
                s.get("receipt")?.at(v(3i64))?,
                s.get("time")?.m("monotonic", vec![])?,
            ],
        )?
        .truth()?
        || !(s
            .get("hmac")?
            .m(
                "compare_digest",
                vec![s.get("receipt")?.at(v(0i64))?, s.get("token")?],
            )?
            .truth()?)
        || !(s
            .get("hmac")?
            .m(
                "compare_digest",
                vec![s.get("receipt")?.at(v(1i64))?, s.get("session")?],
            )?
            .truth()?))
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(409i64), v("Отмена больше недоступна")])?,
        ));
    }
    // created links the receipt to this row even if SQLite reuses a removed id.
    s.set("db", s.get("assistant")?.attr("store")?.attr("db")?)?;

    {
        let manager = s.get("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("changed", s.get("db")?.m("execute",vec![v("UPDATE items SET done=0 WHERE device=? AND id=? AND created=? AND done=1 AND kind IN ('todo','shopping')"),tuple(vec![s.get("assistant")?.attr("store")?.m("item_owner",vec![s.get("device")?,s.get("item_id")?])?,s.get("item_id")?,s.get("receipt")?.at(v(2i64))?])?])?.attr("rowcount")?)?;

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
    let _ = s.get("item_undo")?.m("pop", vec![s.get("key")?, none()])?;
    if op("ne", vec![s.get("changed")?, v(1i64)])?.truth()? {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(409i64), v("Отмена больше недоступна")])?,
        ));
    }
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

async fn handle_router_edit_note(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    match (match async {
        s.set("body", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("ValueError")?) => (|| -> Body {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("Проверь поля заметки")])?,
            ));
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if !(s
        .get("isinstance")?
        .call(vec![s.get("body")?, s.get("dict")?])?
        .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Проверь поля заметки")])?,
        ));
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("body")?.m("get", vec![v("id")])?,
            s.get("body")?.m("get", vec![v("revision")])?,
        ])?
        .unpack()?;
        s.set("note_id", part0)?;
        s.set("expected", part1)?;
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("body")?.m("get", vec![v("title")])?,
            s.get("body")?.m("get", vec![v("value")])?,
        ])?
        .unpack()?;
        s.set("title", part0)?;
        s.set("value", part1)?;
    }
    if (!s
        .get("type")?
        .call(vec![s.get("note_id")?])?
        .is(s.get("int")?)
        || !({
            let left = v(1i64);
            let right = s.get("note_id")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = op("sub", vec![op("pow", vec![v(2i64), v(63i64)])?, v(1i64)])?;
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
        || !(s
            .get("isinstance")?
            .call(vec![s.get("expected")?, s.get("str")?])?
            .truth()?)
        || !(s
            .get("_NOTE_REVISION_RE")?
            .m("fullmatch", vec![s.get("expected")?])?
            .truth()?)
        || !(s
            .get("isinstance")?
            .call(vec![s.get("title")?, s.get("str")?])?
            .truth()?)
        || !(s
            .get("isinstance")?
            .call(vec![s.get("value")?, s.get("str")?])?
            .truth()?)
        || !({
            let left = v(1i64);
            let right = s
                .get("len")?
                .call(vec![s.get("title")?.m("strip", vec![])?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(1000i64);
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
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("value")?])?, v(4000i64)],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Проверь поля заметки")])?,
        ));
    }
    s.set("title", s.get("title")?.m("strip", vec![])?)?;

    match (match (|| -> Body {
        let _ = s.get("title")?.m("encode", vec![v("utf-8")])?;
        let _ = s.get("value")?.m("encode", vec![v("utf-8")])?;
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("UnicodeError")?) => (|| -> Body {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("Проверь поля заметки")])?,
            ));
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    s.set("db", s.get("assistant")?.attr("store")?.attr("db")?)?;

    {
        let manager = s.get("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "owner",
                s.get("assistant")?
                    .attr("store")?
                    .m("item_owner", vec![s.get("device")?, s.get("note_id")?])?,
            )?;

            s.set("row", s.get("db")?.m("execute",vec![v("SELECT title,value FROM items WHERE id=? AND device=? AND kind='note'"),tuple(vec![s.get("note_id")?,s.get("owner")?])?])?.m("fetchone",vec![])?)?;

            if s.get("row")?.is(none()) {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(404i64), v("Заметка не найдена")])?,
                ));
            }
            {
                let [part0, part1] = tuple(vec![
                    s.get("row")?.at(v("title"))?,
                    s.get("row")?.at(v("value"))?,
                ])?
                .unpack()?;
                s.set("old_title", part0)?;
                s.set("old_value", part1)?;
            }
            if !(s
                .get("hmac")?
                .m(
                    "compare_digest",
                    vec![
                        s.get("_note_revision")?
                            .call(vec![s.get("old_title")?, s.get("old_value")?])?,
                        s.get("expected")?,
                    ],
                )?
                .truth()?)
            {
                return Err(error(s.get("HTTPException")?.call(vec![
                    v(409i64),
                    v("Заметка уже изменилась. Черновик не записан."),
                ])?));
            }
            if op(
                "ne",
                vec![
                    tuple(vec![s.get("title")?, s.get("value")?])?,
                    tuple(vec![s.get("old_title")?, s.get("old_value")?])?,
                ],
            )?
            .truth()?
            {
                s.set("changed", s.get("db")?.m("execute",vec![v("UPDATE items SET title=?,value=? WHERE id=? AND device=? AND kind='note' AND title IS ? AND value IS ?"),tuple(vec![s.get("title")?,s.get("value")?,s.get("note_id")?,s.get("owner")?,s.get("old_title")?,s.get("old_value")?])?])?.attr("rowcount")?)?;

                if op("ne", vec![s.get("changed")?, v(1i64)])?.truth()? {
                    return Err(error(s.get("HTTPException")?.call(vec![
                        v(409i64),
                        v("Заметка уже изменилась. Черновик не записан."),
                    ])?));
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
    return Ok(Flow::Return(dict(vec![
        (v("ok"), v(true)),
        (
            v("revision"),
            s.get("_note_revision")?
                .call(vec![s.get("title")?, s.get("value")?])?,
        ),
    ])?));
    Ok(Flow::Next)
}

async fn handle_router_job(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    if op(
        "eq",
        vec![s.get("data")?.m("get", vec![v("action")])?, v("cancel")],
    )?
    .truth()?
    {
        match (match (|| -> Body {
            s.set(
                "job_id",
                s.get("int")?.call(vec![s.get("data")?.at(v("id"))?])?,
            )?;

            Ok(Flow::Next)
        })() {
            Err(failure)
                if matches(
                    &failure,
                    tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
                ) =>
            {
                (|| -> Body {
                    return Err(error(
                        s.get("HTTPException")?
                            .call(vec![v(422i64), v("Неверный номер задания")])?,
                    ));
                    Ok(Flow::Next)
                })()
            }
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
        s.set(
            "job",
            s.get("assistant")?
                .attr("store")?
                .m("job", vec![s.get("job_id")?, s.get("device")?])?,
        )?;

        if !(s.get("job")?.truth()?) {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(404i64), v("Задание не найдено")])?,
            ));
        }
        if !tuple(vec![v("active"), v("paused")])?.has(s.get("job")?.at(v("status"))?)? {
            // Гонка: задание уже сработало/отменено — не перерисовываем историю задним числом.
            return Err(error(s.get("HTTPException")?.call(vec![
                v(409i64),
                v("Задание уже не ожидает — его состояние изменилось, обновите страницу"),
            ])?));
        }
        let _ = s.get("assistant")?.attr("store")?.attr("update_job")?.kw(
            vec![s.get("job_id")?, s.get("device")?],
            vec![("status", v("cancelled"))],
        )?;
    } else {
        s.set(
            "kind",
            s.get("data")?.m("get", vec![v("kind"), v("reminder")])?,
        )?;

        s.set(
            "label",
            s.get("str")?
                .call(vec![s.get("data")?.m("get", vec![v("label"), v("")])?])?
                .m("strip", vec![])?,
        )?;

        s.set(
            "due",
            s.get("float")?
                .call(vec![s.get("data")?.m("get", vec![v("due"), v(0i64)])?])?,
        )?;

        if (!tuple(vec![v("reminder"), v("alarm"), v("timer")])?.has(s.get("kind")?)?
            || !(s.get("label")?.truth()?)
            || op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("label")?])?, v(500i64)],
            )?
            .truth()?
            || !({
                let left = s.get("time")?.m("time", vec![])?;
                let right = s.get("due")?;
                if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = op(
                        "add",
                        vec![
                            s.get("time")?.m("time", vec![])?,
                            op("mul", vec![v(366i64), v(86400i64)])?,
                        ],
                    )?;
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
            .truth()?))
        {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("Проверь название и время")])?,
            ));
        }
        let _ = s.get("assistant")?.attr("store")?.m(
            "add_job",
            vec![
                s.get("device")?,
                s.get("kind")?,
                s.get("label")?,
                s.get("due")?,
            ],
        )?;
    }
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

async fn handle_router_settings(s: Scope, io: Events) -> Body {
    s.set("account", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    if (s.get("data")?.has(v("chat_reasoning"))?
        && (!s
            .get("FLASH_EFFORTS")?
            .has(s.get("data")?.at(v("chat_reasoning"))?)?
            || s.get("chat_effort")?
                .call(vec![s.get("account")?])?
                .is(none())))
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(422i64),
            v("Недоступный уровень рассуждений DeepSeek Flash"),
        ])?));
    }
    s.set(
        "device",
        s.get("settings_device")?.call(vec![s.get("account")?])?,
    )?;

    for item in s.get("data")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("key", part0)?;
            s.set("value", part1)?;
        }
        if op("eq", vec![s.get("key")?, v("chat_reasoning")])?.truth()? {
            let _ = s.get("assistant")?.attr("store")?.m(
                "set_setting",
                vec![s.get("account")?, s.get("key")?, s.get("value")?],
            )?;
        } else {
            if (tuple(vec![v("chat_private"), v("station_private"), v("private")])?
                .has(s.get("key")?)?
                && s.get("type")?
                    .call(vec![s.get("value")?])?
                    .is(s.get("bool")?))
            {
                // Legacy clients send a single switch. They cannot silently undo a 4.0 preference.
                if (op("eq", vec![s.get("key")?, v("station_private")])?.truth()?
                    && op(
                        "ne",
                        vec![s.get("role_of")?.call(vec![s.get("account")?])?, v("admin")],
                    )?
                    .truth()?)
                {
                    return Err(error(s.get("HTTPException")?.call(vec![
                        v(403i64),
                        v("Настройки колонки доступны администратору"),
                    ])?));
                }
                if (op("eq", vec![s.get("key")?, v("private")])?.truth()?
                    && !(s.get("value")?.truth()?)
                    && (s
                        .get("assistant")?
                        .attr("store")?
                        .m("setting", vec![s.get("account")?, v("privacy_v4")])?
                        .truth()?
                        || (op(
                            "eq",
                            vec![s.get("role_of")?.call(vec![s.get("account")?])?, v("admin")],
                        )?
                        .truth()?
                            && s.get("assistant")?
                                .attr("store")?
                                .m("setting", vec![s.get("device")?, v("privacy_v4")])?
                                .truth()?)))
                {
                    continue;
                }
                if op("ne", vec![s.get("key")?, v("private")])?.truth()? {
                    let _ = s.get("assistant")?.attr("store")?.m(
                        "set_setting",
                        vec![s.get("account")?, v("privacy_v4"), v(true)],
                    )?;
                }
                if op("ne", vec![s.get("key")?, v("station_private")])?.truth()? {
                    if op(
                        "ne",
                        vec![
                            s.get("chat")?.m(
                                "private",
                                vec![s.get("assistant")?.attr("store")?, s.get("account")?],
                            )?,
                            s.get("value")?,
                        ],
                    )?
                    .truth()?
                    {
                        let _ = s.get("hub")?.m("invalidate", vec![s.get("account")?])?;
                    }
                    let _ = s.get("assistant")?.attr("store")?.m(
                        "set_setting",
                        vec![s.get("account")?, v("chat_private"), s.get("value")?],
                    )?;
                    if s.get("value")?.truth()? {
                        let _ = s
                            .get("assistant")?
                            .attr("store")?
                            .m("forget_history", vec![s.get("account")?])?;
                        let _ = s.get("assistant")?.attr("store")?.m(
                            "set_setting",
                            vec![s.get("account")?, v("last_answer"), v("")],
                        )?;
                    }
                }
                if (op("ne", vec![s.get("key")?, v("chat_private")])?.truth()?
                    && op(
                        "eq",
                        vec![s.get("role_of")?.call(vec![s.get("account")?])?, v("admin")],
                    )?
                    .truth()?)
                {
                    if op("eq", vec![s.get("device")?, s.get("account")?])?.truth()? {
                        if op("eq", vec![s.get("key")?, v("station_private")])?.truth()? {
                            return Err(error(
                                s.get("HTTPException")?
                                    .call(vec![v(409i64), v("Колонка ещё не привязана")])?,
                            ));
                        }
                        continue;
                    }
                    if (op("eq", vec![s.get("key")?, v("station_private")])?.truth()?
                        && !(s
                            .get("assistant")?
                            .attr("store")?
                            .m("setting", vec![s.get("device")?, v("privacy_v4")])?
                            .truth()?))
                    {
                        // Freeze the legacy default before the first independent station change.
                        for item in s
                            .get("assistant")?
                            .attr("store")?
                            .attr("db")?
                            .m("execute", vec![v("SELECT username FROM accounts")])?
                            .m("fetchall", vec![])?
                            .items()?
                        {
                            s.set("row", item?)?;
                            s.set(
                                "owner",
                                op("add", vec![v("acc:"), s.get("row")?.at(v("username"))?])?,
                            )?;

                            if s.get("assistant")?
                                .attr("store")?
                                .m("setting", vec![s.get("owner")?, v("chat_private")])?
                                .is(none())
                            {
                                let _ = s.get("assistant")?.attr("store")?.m(
                                    "set_setting",
                                    vec![
                                        s.get("owner")?,
                                        v("chat_private"),
                                        s.get("chat")?.m(
                                            "private",
                                            vec![
                                                s.get("assistant")?.attr("store")?,
                                                s.get("owner")?,
                                            ],
                                        )?,
                                    ],
                                )?;
                            }
                        }
                        let _ = s.get("assistant")?.attr("store")?.m(
                            "set_setting",
                            vec![s.get("device")?, v("privacy_v4"), v(true)],
                        )?;
                    }
                    s.set(
                        "previous",
                        s.get("assistant")?
                            .attr("store")?
                            .m("setting", vec![s.get("device")?, v("private"), v(false)])?,
                    )?;

                    let _ = s.get("assistant")?.attr("store")?.m(
                        "set_setting",
                        vec![s.get("device")?, v("private"), s.get("value")?],
                    )?;
                    if (s.get("value")?.truth()?
                        || op("ne", vec![s.get("previous")?, s.get("value")?])?.truth()?)
                    {
                        let _ = s.get("hub")?.m("invalidate", vec![s.get("device")?])?;
                        let _ = s
                            .get("assistant")?
                            .m("reset_conversation", vec![s.get("device")?])?;
                    }
                    if s.get("value")?.truth()? {
                        let _ = s
                            .get("assistant")?
                            .attr("store")?
                            .m("forget_history", vec![s.get("device")?])?;
                    }
                }
            } else {
                if (op("eq", vec![s.get("key")?, v("notifications")])?.truth()?
                    && s.get("type")?
                        .call(vec![s.get("value")?])?
                        .is(s.get("bool")?))
                {
                    let _ = s.get("assistant")?.attr("store")?.m(
                        "set_setting",
                        vec![s.get("device")?, s.get("key")?, s.get("value")?],
                    )?;
                } else {
                    if (op("eq", vec![s.get("key")?, v("verbosity")])?.truth()?
                        && tuple(vec![v("short"), v("long")])?.has(s.get("value")?)?)
                    {
                        let _ = s.get("assistant")?.attr("store")?.m(
                            "set_setting",
                            vec![s.get("device")?, s.get("key")?, s.get("value")?],
                        )?;
                    } else {
                        if (op("eq", vec![s.get("key")?, v("dnd")])?.truth()?
                            && (s.get("value")?.is(none())
                                || (s
                                    .get("isinstance")?
                                    .call(vec![s.get("value")?, s.get("list")?])?
                                    .truth()?
                                    && op(
                                        "eq",
                                        vec![s.get("len")?.call(vec![s.get("value")?])?, v(2i64)],
                                    )?
                                    .truth()?
                                    && s.get("all")?
                                        .call(vec![{
                                            let s_gen = s.get("_rust_iter")?;
                                            let source = s.get("value")?;
                                            let s = s.child()?;
                                            let io = Events::default();
                                            let job = task(io.clone(), async move {
                                                for item in source.items()? {
                                                    s.set("v", item?)?;
                                                    io.emit({
                                                        let value = v(s
                                                            .get("type")?
                                                            .call(vec![s.get("v")?])?
                                                            .is(s.get("int")?));
                                                        if !value.truth()? {
                                                            value
                                                        } else {
                                                            {
                                                                let left = v(0i64);
                                                                let right = s.get("v")?;
                                                                if op(
                                                                    "le",
                                                                    vec![
                                                                        left.clone(),
                                                                        right.clone(),
                                                                    ],
                                                                )?
                                                                .truth()?
                                                                {
                                                                    let left = right;
                                                                    let right = v(24i64);
                                                                    if op(
                                                                        "lt",
                                                                        vec![
                                                                            left.clone(),
                                                                            right.clone(),
                                                                        ],
                                                                    )?
                                                                    .truth()?
                                                                    {
                                                                        let left = right;
                                                                        v(true)
                                                                    } else {
                                                                        v(false)
                                                                    }
                                                                } else {
                                                                    v(false)
                                                                }
                                                            }
                                                        }
                                                    })
                                                    .await?;
                                                }
                                                Ok(Flow::Next)
                                            })?;
                                            s_gen.call(vec![job])?
                                        }])?
                                        .truth()?)))
                        {
                            let _ = s.get("assistant")?.attr("store")?.m(
                                "set_setting",
                                vec![s.get("device")?, s.get("key")?, s.get("value")?],
                            )?;
                        } else {
                            if (op("eq", vec![s.get("key")?, v("custom_scenarios")])?.truth()?
                                && s.get("isinstance")?
                                    .call(vec![s.get("value")?, s.get("list")?])?
                                    .truth()?)
                            {
                                if op(
                                    "gt",
                                    vec![s.get("len")?.call(vec![s.get("value")?])?, v(12i64)],
                                )?
                                .truth()?
                                {
                                    return Err(error(s.get("HTTPException")?.call(vec![
                                        v(422i64),
                                        v("Не больше двенадцати сценариев"),
                                    ])?));
                                }
                                s.set("labels", s.get("set")?.call(vec![])?)?;

                                s.set("clean", list(vec![])?)?;

                                for item in s
                                    .get("value")?
                                    .at(slice(none(), v(12i64), none())?)?
                                    .items()?
                                {
                                    s.set("scen", item?)?;
                                    if !(s
                                        .get("isinstance")?
                                        .call(vec![s.get("scen")?, s.get("dict")?])?
                                        .truth()?)
                                    {
                                        continue;
                                    }
                                    s.set(
                                        "label",
                                        s.get("str")?
                                            .call(vec![
                                                s.get("scen")?.m("get", vec![v("label"), v("")])?,
                                            ])?
                                            .m("strip", vec![])?
                                            .at(slice(none(), v(40i64), none())?)?,
                                    )?;

                                    s.set("actions", {
                                        let source = {
                                            let value =
                                                s.get("scen")?.m("get", vec![v("actions")])?;
                                            if value.truth()? { value } else { list(vec![])? }
                                        };
                                        let s = s.child()?;
                                        let out = list(vec![])?;
                                        for item in source.items()? {
                                            s.set("a", item?)?;
                                            if !(s.get("SCENE_ACTIONS")?.has(s.get("a")?)?) {
                                                continue;
                                            }
                                            out.m("append", vec![s.get("a")?])?;
                                        }
                                        out
                                    })?;

                                    if (s.get("label")?.truth()?
                                        && s.get("labels")?
                                            .has(s.get("label")?.m("lower", vec![])?)?)
                                    {
                                        return Err(error(s.get("HTTPException")?.call(vec![v(422i64),v("Одинаковые названия сценариев: запуск стал бы неоднозначным")])?));
                                    }
                                    if (s.get("label")?.truth()? && s.get("actions")?.truth()?) {
                                        let _ = s
                                            .get("labels")?
                                            .m("add", vec![s.get("label")?.m("lower", vec![])?])?;
                                        s.set(
                                            "text",
                                            s.get("str")?
                                                .call(vec![{
                                                    let value =
                                                        s.get("scen")?.m("get", vec![v("text")])?;
                                                    if value.truth()? { value } else { v("") }
                                                }])?
                                                .m("strip", vec![])?
                                                .at(slice(none(), v(500i64), none())?)?,
                                        )?;

                                        s.set("entry", {
                                            let map = dict(vec![])?;
                                            map.put(v("label"), s.get("label")?)?;
                                            map.put(v("actions"), s.get("actions")?)?;
                                            map.m(
                                                "update",
                                                vec![{
                                                    if s.get("text")?.truth()? {
                                                        dict(vec![(v("text"), s.get("text")?)])?
                                                    } else {
                                                        dict(vec![])?
                                                    }
                                                }],
                                            )?;
                                            map
                                        })?;

                                        // Поле отсутствует — старый клиент, задержки перенесёт preserve_scenario_delays.
                                        // Поле есть (даже пустое) — клиент заявил задержки явно: берем как есть.
                                        if s.get("scen")?.has(v("delays"))? {
                                            if s.get("isinstance")?
                                                .call(vec![
                                                    s.get("scen")?.at(v("delays"))?,
                                                    s.get("dict")?,
                                                ])?
                                                .truth()?
                                            {
                                                {
                                                    let value = {
                                                        let source = s
                                                            .get("scen")?
                                                            .at(v("delays"))?
                                                            .m("items", vec![])?;
                                                        let s = s.child()?;
                                                        let out = dict(vec![])?;
                                                        for item in source.items()? {
                                                            {
                                                                let [part0, part1] =
                                                                    item?.unpack()?;
                                                                s.set("a", part0)?;
                                                                s.set("sec", part1)?;
                                                            }
                                                            if !(s
                                                                .get("actions")?
                                                                .has(s.get("a")?)?
                                                                && s.get("isinstance")?
                                                                    .call(vec![
                                                                        s.get("sec")?,
                                                                        tuple(vec![
                                                                            s.get("int")?,
                                                                            s.get("float")?,
                                                                        ])?,
                                                                    ])?
                                                                    .truth()?
                                                                && !(s
                                                                    .get("isinstance")?
                                                                    .call(vec![
                                                                        s.get("sec")?,
                                                                        s.get("bool")?,
                                                                    ])?
                                                                    .truth()?)
                                                                && op(
                                                                    "gt",
                                                                    vec![s.get("sec")?, v(0i64)],
                                                                )?
                                                                .truth()?)
                                                            {
                                                                continue;
                                                            }
                                                            out.put(s.get("a")?, s.get("sec")?)?;
                                                        }
                                                        out
                                                    };
                                                    s.get("entry")?.put(v("delays"), value)?;
                                                }
                                            }
                                        }
                                        let _ =
                                            s.get("clean")?.m("append", vec![s.get("entry")?])?;
                                    }
                                }
                                match (match (|| -> Body {
                                    let _ = s.get("preserve_scenario_delays")?.call(vec![
                                        {
                                            let value = s.get("assistant")?.attr("store")?.m(
                                                "setting",
                                                vec![
                                                    s.get("device")?,
                                                    v("custom_scenarios"),
                                                    list(vec![])?,
                                                ],
                                            )?;
                                            if value.truth()? { value } else { list(vec![])? }
                                        },
                                        s.get("clean")?,
                                    ])?;
                                    Ok(Flow::Next)
                                })() {
                                    Err(failure) if matches(&failure, s.get("ValueError")?) => {
                                        s.set("exc", exception(&failure))?;
                                        (|| -> Body {
                                            return Err(error(s.get("HTTPException")?.call(
                                                vec![
                                                    v(422i64),
                                                    s.get("str")?.call(vec![s.get("exc")?])?,
                                                ],
                                            )?));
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
                                let _ = s.get("assistant")?.attr("store")?.m(
                                    "set_setting",
                                    vec![s.get("device")?, s.get("key")?, s.get("clean")?],
                                )?;
                            } else {
                                if (tuple(vec![
                                    v("scene_away"),
                                    v("scene_sleep"),
                                    v("scene_cinema"),
                                ])?
                                .has(s.get("key")?)?
                                    && s.get("isinstance")?
                                        .call(vec![s.get("value")?, s.get("list")?])?
                                        .truth()?
                                    && op(
                                        "le",
                                        vec![
                                            s.get("set")?.call(vec![s.get("value")?])?,
                                            s.get("set")?.call(vec![s.get("SCENE_ACTIONS")?])?,
                                        ],
                                    )?
                                    .truth()?)
                                {
                                    if (s.get("value")?.has(v("tv_on"))?
                                        && s.get("value")?.has(v("tv_off"))?)
                                    {
                                        return Err(error(s.get("HTTPException")?.call(vec![v(422i64),v("Выбери одно действие с телевизором: включить или выключить")])?));
                                    }
                                    if (s.get("value")?.has(v("music_on"))?
                                        && s.get("value")?.has(v("music_off"))?)
                                    {
                                        return Err(error(s.get("HTTPException")?.call(vec![v(422i64),v("Выбери одно действие с музыкой: включить или поставить на паузу")])?));
                                    }
                                    if op(
                                        "gt",
                                        vec![
                                            s.get("len")?.call(vec![op(
                                                "and_",
                                                vec![
                                                    s.get("set")?.call(vec![s.get("value")?])?,
                                                    set(vec![
                                                        v("vacuum_all"),
                                                        v("vacuum_mop_all"),
                                                        v("vacuum_dock"),
                                                    ])?,
                                                ],
                                            )?])?,
                                            v(1i64),
                                        ],
                                    )?
                                    .truth()?
                                    {
                                        return Err(error(s.get("HTTPException")?.call(vec![
                                            v(422i64),
                                            v("Выбери одно действие для пылесоса"),
                                        ])?));
                                    }
                                    let _ = s.get("assistant")?.attr("store")?.m(
                                        "set_setting",
                                        vec![s.get("device")?, s.get("key")?, s.get("value")?],
                                    )?;
                                } else {
                                    if (op("eq", vec![s.get("key")?, v("calendar_ics")])?
                                        .truth()?
                                        && s.get("isinstance")?
                                            .call(vec![s.get("value")?, s.get("str")?])?
                                            .truth()?
                                        && (!(s.get("value")?.truth()?)
                                            || s.get("value")?
                                                .m("startswith", vec![v("https://")])?
                                                .truth()?)
                                        && op(
                                            "le",
                                            vec![
                                                s.get("len")?.call(vec![s.get("value")?])?,
                                                v(2000i64),
                                            ],
                                        )?
                                        .truth()?)
                                    {
                                        let _ = s.get("assistant")?.attr("store")?.m(
                                            "set_setting",
                                            vec![s.get("device")?, s.get("key")?, s.get("value")?],
                                        )?;
                                    } else {
                                        return Err(error(
                                            s.get("HTTPException")?
                                                .call(vec![v(422i64), v("Неверная настройка")])?,
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

// Разбор свободной фразы. Ничего не исполняет и не сохраняет.
async fn handle_router_scenario_parse(s: Scope, io: Events) -> Body {
    let _ = s.get("identity")?.call(vec![s.get("request")?])?;
    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    return Ok(Flow::Return(dict(vec![(
        v("steps"),
        s.get("parse_scenario")?.call(vec![
            s.get("str")?
                .call(vec![{
                    let value = s.get("data")?.m("get", vec![v("text")])?;
                    if value.truth()? { value } else { v("") }
                }])?
                .at(slice(none(), v(2000i64), none())?)?,
        ])?,
    )])?));
    Ok(Flow::Next)
}

// Явный запуск сохранённого сценария; отдельно от разбора и сохранения.
async fn handle_router_scenario_run(s: Scope, io: Events) -> Body {
    s.set(
        "device",
        s.get("settings_device")?
            .call(vec![s.get("identity")?.call(vec![s.get("request")?])?])?,
    )?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    s.set(
        "label",
        s.get("str")?
            .call(vec![{
                let value = s.get("data")?.m("get", vec![v("label")])?;
                if value.truth()? { value } else { v("") }
            }])?
            .m("strip", vec![])?
            .m("lower", vec![])?
            .at(slice(none(), v(80i64), none())?)?,
    )?;

    s.set("scenarios", {
        let value = s.get("assistant")?.attr("store")?.m(
            "setting",
            vec![s.get("device")?, v("custom_scenarios"), list(vec![])?],
        )?;
        if value.truth()? { value } else { list(vec![])? }
    })?;

    s.set(
        "scen",
        s.get("next")?.call(vec![
            {
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("scenarios")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("s", item?)?;
                        if !(op(
                            "eq",
                            vec![
                                s.get("s")?
                                    .m("get", vec![v("label"), v("")])?
                                    .m("lower", vec![])?,
                                s.get("label")?,
                            ],
                        )?
                        .truth()?)
                        {
                            continue;
                        }
                        io.emit(s.get("s")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            },
            none(),
        ])?,
    )?;

    if !(s.get("scen")?.truth()?) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(404i64), v("Сценарий не найден")])?,
        ));
    }
    return Ok(Flow::Return(dict(vec![
        (v("ok"), v(true)),
        (
            v("replies"),
            io.wait(
                s.get("assistant")?
                    .m("run_scenario", vec![s.get("device")?, s.get("scen")?])?,
            )
            .await?,
        ),
    ])?));
    Ok(Flow::Next)
}

// Отложенные запуски сценария: что сервер реально знает о каждом задании.
//
// Состояния берутся из журнала заданий: ожидает/выполняется/выполнено/отменено/
// ошибка/пропущено при простое (пометка mark_missed). Ничего не выполняется.
async fn handle_router_scenario_runs(s: Scope, io: Events) -> Body {
    s.set(
        "device",
        s.get("settings_device")?
            .call(vec![s.get("identity")?.call(vec![s.get("request")?])?])?,
    )?;

    s.set(
        "label",
        s.get("str")?
            .call(vec![{
                let value = s
                    .get("request")?
                    .attr("query_params")?
                    .m("get", vec![v("label")])?;
                if value.truth()? { value } else { v("") }
            }])?
            .m("strip", vec![])?
            .m("lower", vec![])?
            .at(slice(none(), v(80i64), none())?)?,
    )?;

    if !(s.get("label")?.truth()?) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Нужен label сценария")])?,
        ));
    }
    s.set("runs", list(vec![])?)?;

    s.set("rows", s.get("assistant")?.attr("store")?.attr("db")?.m("execute",vec![v("SELECT id, label, due, status, payload FROM jobs WHERE device=? AND kind='action' AND due>? ORDER BY id DESC LIMIT 500"),tuple(vec![s.get("device")?,op("sub",vec![s.get("time")?.m("time",vec![])?,op("mul",vec![v(30i64),v(86400i64)])?])?])?])?.m("fetchall",vec![])?)?;

    for item in s.get("rows")?.items()? {
        s.set("row", item?)?;
        match (match (|| -> Body {
            s.set(
                "payload",
                s.get("json")?
                    .m("loads", vec![s.get("row")?.at(v("payload"))?])?,
            )?;

            Ok(Flow::Next)
        })() {
            Err(failure)
                if matches(
                    &failure,
                    tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
                ) =>
            {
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
        if (!(s.get("payload")?.m("get", vec![v("delayed")])?.truth()?)
            || op(
                "ne",
                vec![
                    s.get("str")?
                        .call(vec![{
                            let value = s.get("payload")?.m("get", vec![v("scenario")])?;
                            if value.truth()? { value } else { v("") }
                        }])?
                        .m("lower", vec![])?,
                    s.get("label")?,
                ],
            )?
            .truth()?)
        {
            continue;
        }
        let _ = s.get("runs")?.m(
            "append",
            vec![dict(vec![
                (v("id"), s.get("row")?.at(v("id"))?),
                (v("label"), s.get("row")?.at(v("label"))?),
                (v("due"), s.get("row")?.at(v("due"))?),
                (v("status"), s.get("row")?.at(v("status"))?),
                (v("action"), s.get("payload")?.m("get", vec![v("action")])?),
                (
                    v("missed"),
                    s.get("bool")?.call(vec![
                        s.get("payload")?.m("get", vec![v("missed_downtime")])?,
                    ])?,
                ),
            ])?],
        )?;
    }
    Ok(Flow::Return(dict(vec![(v("runs"), s.get("runs")?)])?))
}

// Отменить конкретный ожидающий отложенный шаг. Сценарий и другие запуски не трогает.
async fn handle_router_scenario_cancel(s: Scope, io: Events) -> Body {
    s.set(
        "device",
        s.get("settings_device")?
            .call(vec![s.get("identity")?.call(vec![s.get("request")?])?])?,
    )?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    match (match (|| -> Body {
        s.set(
            "run_id",
            s.get("int")?
                .call(vec![s.get("data")?.m("get", vec![v("id")])?])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
            ) =>
        {
            (|| -> Body {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(422i64), v("Неверный номер запуска")])?,
                ));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    s.set(
        "label",
        s.get("str")?
            .call(vec![{
                let value = s.get("data")?.m("get", vec![v("label")])?;
                if value.truth()? { value } else { v("") }
            }])?
            .m("strip", vec![])?
            .m("lower", vec![])?
            .at(slice(none(), v(80i64), none())?)?,
    )?;

    s.set(
        "job",
        s.get("assistant")?
            .attr("store")?
            .m("job", vec![s.get("run_id")?, s.get("device")?])?,
    )?;

    if !(s.get("job")?.truth()?) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(404i64), v("Запуск не найден")])?,
        ));
    }
    match (match (|| -> Body {
        s.set(
            "payload",
            s.get("json")?
                .m("loads", vec![s.get("job")?.at(v("payload"))?])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
            ) =>
        {
            (|| -> Body {
                s.set("payload", dict(vec![])?)?;

                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if (!(s.get("payload")?.m("get", vec![v("delayed")])?.truth()?)
        || op(
            "ne",
            vec![
                s.get("str")?
                    .call(vec![{
                        let value = s.get("payload")?.m("get", vec![v("scenario")])?;
                        if value.truth()? { value } else { v("") }
                    }])?
                    .m("lower", vec![])?,
                s.get("label")?,
            ],
        )?
        .truth()?)
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(422i64),
            v("Это не отложенный шаг данного сценария"),
        ])?));
    }
    if !tuple(vec![v("active"), v("paused")])?.has(s.get("job")?.at(v("status"))?)? {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(409i64),
            v("Шаг уже не ожидает — его состояние изменилось, обновите страницу"),
        ])?));
    }
    let _ = s.get("assistant")?.attr("store")?.attr("update_job")?.kw(
        vec![s.get("run_id")?, s.get("device")?],
        vec![("status", v("cancelled"))],
    )?;
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

async fn handle_router_workspace_tasks(s: Scope, io: Events) -> Body {
    s.set("owner", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    if op(
        "ne",
        vec![
            s.get("identity")?.call(vec![s.get("request")?])?,
            s.get("owner")?,
        ],
    )?
    .truth()?
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Сеанс панели изменился")])?,
        ));
    }
    return Ok(Flow::Return(
        io.wait(
            s.get("board")?
                .m("api", vec![s.get("owner")?, s.get("data")?])?,
        )
        .await?,
    ));
    Ok(Flow::Next)
}

async fn handle_router_plan_action(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    s.set("action", s.get("data")?.m("get", vec![v("action")])?)?;

    if op("eq", vec![s.get("action")?, v("cancel_plan")])?.truth()? {
        s.set(
            "plan",
            s.get("assistant")?.attr("store")?.m(
                "plan",
                vec![
                    s.get("int")?
                        .call(vec![s.get("data")?.m("get", vec![v("id"), v(0i64)])?])?,
                    s.get("device")?,
                ],
            )?,
        )?;

        if !(s.get("plan")?.truth()?) {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(404i64), v("Задание не найдено")])?,
            ));
        }
        if op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()? {
            return Err(error(s.get("HTTPException")?.call(vec![
                v(409i64),
                v("Открой поручение в обновлённой панели"),
            ])?));
        }
        for item in s
            .get("assistant")?
            .attr("store")?
            .m("steps", vec![s.get("plan")?.at(v("id"))?])?
            .items()?
        {
            s.set("step", item?)?;
            if op("eq", vec![s.get("step")?.at(v("status"))?, v("pending")])?.truth()? {
                let _ = s.get("assistant")?.attr("store")?.attr("update_step")?.kw(
                    vec![s.get("step")?.at(v("id"))?],
                    vec![("status", v("cancelled"))],
                )?;
            }
        }
        let _ = s.get("assistant")?.attr("store")?.attr("update_plan")?.kw(
            vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
            vec![("status", v("cancelled"))],
        )?;
    } else {
        if op("eq", vec![s.get("action")?, v("cancel_step")])?.truth()? {
            s.set(
                "step",
                s.get("assistant")?.attr("store")?.m(
                    "step",
                    vec![
                        s.get("int")?
                            .call(vec![s.get("data")?.m("get", vec![v("step_id"), v(0i64)])?])?,
                    ],
                )?,
            )?;

            if (!(s.get("step")?.truth()?)
                || !(s
                    .get("assistant")?
                    .attr("store")?
                    .m(
                        "plan",
                        vec![s.get("step")?.at(v("plan_id"))?, s.get("device")?],
                    )?
                    .truth()?))
            {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(404i64), v("Шаг не найден")])?,
                ));
            }
            if op(
                "eq",
                vec![
                    s.get("assistant")?
                        .attr("store")?
                        .m(
                            "plan",
                            vec![s.get("step")?.at(v("plan_id"))?, s.get("device")?],
                        )?
                        .at(v("source"))?,
                    v("workspace"),
                ],
            )?
            .truth()?
            {
                return Err(error(s.get("HTTPException")?.call(vec![
                    v(409i64),
                    v("Открой поручение в обновлённой панели"),
                ])?));
            }
            if op("ne", vec![s.get("step")?.at(v("status"))?, v("pending")])?.truth()? {
                return Err(error(s.get("HTTPException")?.call(vec![
                    v(409i64),
                    v("Шаг уже выполняется — отменить его нельзя"),
                ])?));
            }
            let _ = s.get("assistant")?.attr("store")?.attr("update_step")?.kw(
                vec![s.get("step")?.at(v("id"))?],
                vec![("status", v("cancelled"))],
            )?;
        } else {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("Неизвестное действие")])?,
            ));
        }
    }
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

async fn handle_router_memory_action(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    if op(
        "ne",
        vec![
            s.get("identity")?.call(vec![s.get("request")?])?,
            s.get("device")?,
        ],
    )?
    .truth()?
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Сеанс панели изменился")])?,
        ));
    }
    s.set("action", s.get("data")?.m("get", vec![v("action")])?)?;

    if op("eq", vec![s.get("action")?, v("delete")])?.truth()? {
        s.set(
            "mem_id",
            s.get("int")?
                .call(vec![s.get("data")?.m("get", vec![v("id"), v(0i64)])?])?,
        )?;

        if !(s
            .get("assistant")?
            .attr("store")?
            .m("memory", vec![s.get("mem_id")?, s.get("device")?])?
            .truth()?)
        {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(404i64), v("Запись не найдена")])?,
            ));
        }
        let _ = s
            .get("assistant")?
            .attr("store")?
            .m("delete_memory", vec![s.get("mem_id")?, s.get("device")?])?;
    } else {
        if op("eq", vec![s.get("action")?, v("add")])?.truth()? {
            s.set("KINDS", s.import("memory", 1, "KINDS")?)?;
            s.set("kind", s.get("data")?.m("get", vec![v("kind")])?)?;

            s.set(
                "title",
                s.get("str")?
                    .call(vec![s.get("data")?.m("get", vec![v("title"), v("")])?])?
                    .m("strip", vec![])?,
            )?;

            if (!s.get("KINDS")?.has(s.get("kind")?)?
                || !({
                    let left = v(1i64);
                    let right = s.get("len")?.call(vec![s.get("title")?])?;
                    if op("le", vec![left.clone(), right.clone()])?.truth()? {
                        let left = right;
                        let right = v(300i64);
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
                .truth()?))
            {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(422i64), v("Неверный тип или длина записи")])?,
                ));
            }
            s.set(
                "mem_id",
                s.get("assistant")?.attr("store")?.attr("add_memory")?.kw(
                    vec![
                        s.get("device")?,
                        s.get("kind")?,
                        s.get("title")?,
                        s.get("title")?,
                    ],
                    vec![("source", v("panel"))],
                )?,
            )?;

            let _ = s
                .get("assistant")?
                .m("remember_background", vec![s.get("mem_id")?])?;
        } else {
            if op("eq", vec![s.get("action")?, v("rebuild")])?.truth()? {
                s.set(
                    "report",
                    io.wait(
                        s.get("assistant")?
                            .attr("memory")?
                            .m("rebuild", vec![s.get("device")?])?,
                    )
                    .await?,
                )?;

                return Ok(Flow::Return(dict(vec![
                    (v("ok"), v(true)),
                    (v("report"), s.get("report")?),
                ])?));
            } else {
                if op("eq", vec![s.get("action")?, v("search")])?.truth()? {
                    s.set(
                        "query",
                        s.get("str")?
                            .call(vec![s.get("data")?.m("get", vec![v("query"), v("")])?])?
                            .m("strip", vec![])?,
                    )?;

                    if (!(s.get("query")?.truth()?)
                        || op(
                            "gt",
                            vec![s.get("len")?.call(vec![s.get("query")?])?, v(300i64)],
                        )?
                        .truth()?)
                    {
                        return Err(error(
                            s.get("HTTPException")?
                                .call(vec![v(422i64), v("Нужен запрос до 300 символов")])?,
                        ));
                    }
                    s.set(
                        "found",
                        io.wait(s.get("assistant")?.attr("memory")?.attr("search")?.kw(
                            vec![s.get("device")?, s.get("query")?],
                            vec![("limit", v(10i64))],
                        )?)
                        .await?,
                    )?;

                    return Ok(Flow::Return(dict(vec![
                        (v("ok"), v(true)),
                        (v("results"), {
                            let source = s.get("found")?;
                            let s = s.child()?;
                            let out = list(vec![])?;
                            for item in source.items()? {
                                s.set("r", item?)?;
                                out.m(
                                    "append",
                                    vec![dict(vec![
                                        (v("id"), s.get("r")?.at(v("row"))?.at(v("id"))?),
                                        (v("kind"), s.get("r")?.at(v("row"))?.at(v("kind"))?),
                                        (v("title"), s.get("r")?.at(v("row"))?.at(v("title"))?),
                                        (
                                            v("body"),
                                            {
                                                let value =
                                                    s.get("r")?.at(v("row"))?.at(v("body"))?;
                                                if value.truth()? { value } else { v("") }
                                            }
                                            .at(slice(none(), v(500i64), none())?)?,
                                        ),
                                        (v("created"), s.get("r")?.at(v("row"))?.at(v("created"))?),
                                        (
                                            v("score"),
                                            s.get("round")?
                                                .call(vec![s.get("r")?.at(v("score"))?, v(2i64)])?,
                                        ),
                                        (v("method"), s.get("r")?.at(v("method"))?),
                                    ])?],
                                )?;
                            }
                            out
                        }),
                    ])?));
                } else {
                    if op("eq", vec![s.get("action")?, v("update")])?.truth()? {
                        s.set(
                            "mem_id",
                            s.get("int")?
                                .call(vec![s.get("data")?.m("get", vec![v("id"), v(0i64)])?])?,
                        )?;

                        s.set(
                            "title",
                            s.get("str")?
                                .call(vec![s.get("data")?.m("get", vec![v("title"), v("")])?])?
                                .m("strip", vec![])?,
                        )?;

                        s.set(
                            "body",
                            s.get("str")?
                                .call(vec![s.get("data")?.m("get", vec![v("body"), v("")])?])?
                                .m("strip", vec![])?,
                        )?;

                        if !(s
                            .get("assistant")?
                            .attr("store")?
                            .m("memory", vec![s.get("mem_id")?, s.get("device")?])?
                            .truth()?)
                        {
                            return Err(error(
                                s.get("HTTPException")?
                                    .call(vec![v(404i64), v("Запись не найдена")])?,
                            ));
                        }
                        if (!({
                            let left = v(1i64);
                            let right = s.get("len")?.call(vec![s.get("title")?])?;
                            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                                let left = right;
                                let right = v(300i64);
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
                            || op(
                                "gt",
                                vec![s.get("len")?.call(vec![s.get("body")?])?, v(2000i64)],
                            )?
                            .truth()?)
                        {
                            return Err(error(
                                s.get("HTTPException")?
                                    .call(vec![v(422i64), v("Неверная длина записи")])?,
                            ));
                        }
                        let _ = s
                            .get("assistant")?
                            .attr("store")?
                            .attr("update_memory")?
                            .kw(
                                vec![s.get("mem_id")?, s.get("device")?],
                                vec![("title", s.get("title")?), ("body", s.get("body")?)],
                            )?;
                        let _ = s
                            .get("assistant")?
                            .m("remember_background", vec![s.get("mem_id")?])?;
                    } else {
                        return Err(error(
                            s.get("HTTPException")?
                                .call(vec![v(422i64), v("Неизвестное действие")])?,
                        ));
                    }
                }
            }
        }
    }
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

async fn handle_router_history_action(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    if op(
        "eq",
        vec![s.get("data")?.m("get", vec![v("action")])?, v("clear")],
    )?
    .truth()?
    {
        let _ = s.get("hub")?.m("invalidate", vec![s.get("device")?])?;
        let _ = s
            .get("assistant")?
            .attr("store")?
            .m("forget_history", vec![s.get("device")?])?;
        let _ = s.get("assistant")?.attr("store")?.m(
            "set_setting",
            vec![s.get("device")?, v("last_answer"), v("")],
        )?;
        let _ = s
            .get("assistant")?
            .attr("last_answers")?
            .m("pop", vec![s.get("device")?, none()])?;
        return Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?));
    }
    return Err(error(
        s.get("HTTPException")?
            .call(vec![v(422i64), v("Неизвестное действие")])?,
    ));
    Ok(Flow::Next)
}

async fn handle_router_chat_action(s: Scope, io: Events) -> Body {
    s.set("owner", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    if op(
        "ne",
        vec![
            s.get("identity")?.call(vec![s.get("request")?])?,
            s.get("owner")?,
        ],
    )?
    .truth()?
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Сеанс панели изменился")])?,
        ));
    }
    s.set(
        "result",
        io.wait(s.get("hub")?.m(
            "action",
            vec![
                    s.get("owner")?,
                    s.get("request")?
                        .attr("cookies")?
                        .at(v("assistant_session"))?,
                    s.get("data")?,
                ],
        )?)
        .await?,
    )?;

    // A semantic search can outlive the requesting session.
    if (op(
        "eq",
        vec![s.get("data")?.m("get", vec![v("action")])?, v("search")],
    )?
    .truth()?
        && op(
            "ne",
            vec![
                s.get("identity")?.call(vec![s.get("request")?])?,
                s.get("owner")?,
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Сеанс панели изменился")])?,
        ));
    }
    Ok(Flow::Return(s.get("result")?))
}

async fn handle_router_ask_produce(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(
        io.wait(s.get("route_ask")?.call(vec![
                s.get("request")?,
                s.get("device")?,
                s.get("dict")?
                    .kw(vec![s.get("data")?], vec![("_send", s.get("emit")?)])?,
                s.get("text")?,
                s.get("effort")?,
            ])?)
        .await?,
    ));
    Ok(Flow::Next)
}

// Чат с помощником из панели: те же интенты и диалог, что у колонки.
async fn handle_router_ask(s: Scope, io: Events) -> Body {
    s.set("device", s.get("identity")?.call(vec![s.get("request")?])?)?;

    s.set("data", io.wait(s.get("request")?.m("json", vec![])?).await?)?;

    if op(
        "ne",
        vec![
            s.get("identity")?.call(vec![s.get("request")?])?,
            s.get("device")?,
        ],
    )?
    .truth()?
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(401i64), v("Сеанс панели изменился")])?,
        ));
    }
    s.set("saved", s.get("chat_effort")?.call(vec![s.get("device")?])?)?;

    // Only clients explicitly sending the web selector may opt in.
    // Saved preferences must never slow down voice or other clients.
    s.set("effort", {
        if !s.get("saved")?.is(none()) {
            s.get("data")?
                .m("get", vec![v("reasoning_effort"), v("none")])?
        } else {
            none()
        }
    })?;

    if (s.get("data")?.has(v("reasoning_effort"))?
        && !s.get("FLASH_EFFORTS")?.has(s.get("effort")?)?)
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(422i64),
            v("Недоступный уровень рассуждений DeepSeek Flash"),
        ])?));
    }
    s.set(
        "text",
        s.get("str")?
            .call(vec![s.get("data")?.m("get", vec![v("text"), v("")])?])?
            .m("strip", vec![])?,
    )?;

    if (!(s.get("text")?.truth()?)
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("text")?])?, v(1000i64)],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Нужен вопрос до 1000 символов")])?,
        ));
    }
    s.set(
        "text",
        s.get("phrases")?
            .m("strip_wake_word", vec![s.get("text")?])?
            .m("strip", vec![])?,
    )?;

    if !(s.get("text")?.truth()?) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Нужен вопрос до 1000 символов")])?,
        ));
    }
    {
        let value = s
            .get("hub")?
            .attr("generations")?
            .m("get", vec![s.get("device")?, v(0i64)])?;
        s.get("data")?.put(v("_epoch"), value)?;
    }
    {
        let value = s.get("chat")?.m(
            "private",
            vec![s.get("assistant")?.attr("store")?, s.get("device")?],
        )?;
        s.get("data")?.put(v("_private"), value)?;
    }
    let _ = s.get("data")?.m("pop", vec![v("_send"), none()])?;
    if s.get("data")?.has(v("request_id"))? {
        s.set(
            "produce",
            s.get("_make_router_ask_produce")?
                .call(vec![s.captures()?])?,
        )?;
        return Ok(Flow::Return(s.get("hub")?.m(
            "launch",
            vec![
                    s.get("device")?,
                    s.get("request")?
                        .attr("cookies")?
                        .at(v("assistant_session"))?,
                    s.get("data")?,
                    s.get("produce")?,
                ],
        )?));
    }
    if (s.get("data")?.m("get", vec![v("topic")])?.truth()?
        || s.get("data")?.m("get", vec![v("temporary")])?.truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Нужен идентификатор запроса")])?,
        ));
    }
    return Ok(Flow::Return(
        io.wait(s.get("route_ask")?.call(vec![
            s.get("request")?,
            s.get("device")?,
            s.get("data")?,
            s.get("text")?,
            s.get("effort")?,
        ])?)
        .await?,
    ));
    Ok(Flow::Next)
}

async fn handle_router_route_ask_respond(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(
        io.wait(s.get("chat_reply")?.call(vec![
            s.get("request")?,
            s.get("data")?,
            s.get("device")?,
            s.get("text")?,
            s.get("effort")?,
        ])?)
        .await?,
    ));
    Ok(Flow::Next)
}

async fn handle_router_route_ask(s: Scope, io: Events) -> Body {
    s.set(
        "is_memory_write",
        s.import("memory_edits", 1, "is_memory_write")?,
    )?;
    s.set(
        "release_unrelated",
        s.import("memory_edits", 1, "release_unrelated")?,
    )?;
    s.set(
        "quick",
        v(!(s.get("data")?.m("get", vec![v("topic")])?.truth()?
            || s.get("data")?.m("get", vec![v("temporary")])?.truth()?
            || s.get("data")?.at(v("_private"))?.truth()?)),
    )?;

    if s.get("quick")?.truth()? {
        s.set(
            "memory_session",
            op(
                "add",
                vec![
                    v("panel-"),
                    s.get("hashlib")?
                        .m(
                            "sha256",
                            vec![
                                s.get("request")?
                                    .attr("cookies")?
                                    .at(v("assistant_session"))?
                                    .m("encode", vec![])?,
                            ],
                        )?
                        .m("hexdigest", vec![])?,
                ],
            )?,
        )?;

        s.set(
            "_ctx_now",
            s.get("release_unrelated")?.call(vec![
                s.get("assistant")?.attr("store")?,
                s.get("device")?,
                s.get("text")?,
                s.get("memory_session")?,
            ])?,
        )?;

        if (s
            .get("is_memory_write")?
            .call(vec![s.get("text")?, s.get("_ctx_now")?])?
            .truth()?
            && !(s
                .get("assistant")?
                .attr("ringing")?
                .m("get", vec![s.get("device")?])?
                .truth()?))
        {
            if s.bind(
                "result",
                io.wait(s.get("assistant")?.m(
                    "memory_turn",
                    vec![
                        s.get("device")?,
                        s.get("text")?,
                        s.get("_ctx_now")?,
                        s.get("memory_session")?,
                    ],
                )?)
                .await?,
            )?
            .truth()?
            {
                return Ok(Flow::Return(
                    io.wait(s.get("finish_ask")?.call(vec![
                        s.get("request")?,
                        s.get("data")?,
                        s.get("device")?,
                        s.get("text")?,
                        s.get("result")?.attr("text")?,
                        v(false),
                    ])?)
                    .await?,
                ));
            }
        }
    }
    if (s.get("data")?.m("get", vec![v("_send")])?.truth()?
        && !(s.get("data")?.m("get", vec![v("temporary")])?.truth()?)
        && !(s.get("data")?.at(v("_private"))?.truth()?))
    {
        s.set(
            "matches",
            io.wait(s.get("hub")?.m(
                "recall",
                vec![
                    s.get("device")?,
                    s.get("data")?.m("get", vec![v("topic"), v(0i64)])?,
                    s.get("text")?,
                ],
            )?)
            .await?,
        )?;

        if (!s.get("matches")?.is(none())
            && (s.get("matches")?.truth()? || !(s.get("quick")?.truth()?)))
        {
            s.set("lines", {
                let source = s.get("matches")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("m", item?)?;
                    out.m(
                        "append",
                        vec![op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        s.get("datetime")?
                                            .m(
                                                "fromtimestamp",
                                                vec![
                                                    s.get("m")?.at(v("created"))?,
                                                    s.get("ZoneInfo")?.call(vec![
                                                        s.get("assistant")?.attr("tz")?,
                                                    ])?,
                                                ],
                                            )?
                                            .m("strftime", vec![v("%d.%m.%Y")])?,
                                        v(" · "),
                                    ],
                                )?,
                                s.get("m")?.at(v("title"))?,
                            ],
                        )?],
                    )?;
                }
                out
            })?;

            s.set("answer", {
                if s.get("lines")?.truth()? {
                    op(
                        "add",
                        vec![
                            v("Сохранённые решения\n"),
                            v("\n").m("join", vec![s.get("lines")?])?,
                        ],
                    )?
                } else {
                    v("Сохранённых решений по этой теме не нашла.")
                }
            })?;

            return Ok(Flow::Return(
                io.wait(s.get("finish_ask")?.kw(
                    vec![
                        s.get("request")?,
                        s.get("data")?,
                        s.get("device")?,
                        s.get("text")?,
                        s.get("answer")?,
                        v(false),
                    ],
                    vec![("meta", dict(vec![(v("sources"), s.get("matches")?)])?)],
                )?)
                .await?,
            ));
        }
        s.set("topic", s.get("data")?.m("get", vec![v("topic"), v(0i64)])?)?;

        if s.get("topic")?.truth()? {
            s.set(
                "answer",
                io.wait(s.get("hub")?.attr("drafts")?.m(
                    "handle",
                    vec![
                            s.get("board")?,
                            s.get("device")?,
                            s.get("request")?
                                .attr("cookies")?
                                .at(v("assistant_session"))?,
                            s.get("topic")?,
                            s.get("text")?,
                        ],
                )?)
                .await?,
            )?;

            if !s.get("answer")?.is(none()) {
                return Ok(Flow::Return(
                    io.wait(s.get("finish_ask")?.call(vec![
                        s.get("request")?,
                        s.get("data")?,
                        s.get("device")?,
                        s.get("text")?,
                        s.get("answer")?,
                        v(false),
                    ])?)
                    .await?,
                ));
            }
        }
    }
    if (s.get("data")?.m("get", vec![v("topic")])?.truth()?
        || s.get("data")?.m("get", vec![v("temporary")])?.truth()?
        || s.get("data")?.at(v("_private"))?.truth()?)
    {
        s.set("calculate", s.import("assistant_math", 1, "calculate")?)?;
        s.set("math", s.get("calculate")?.call(vec![s.get("text")?])?)?;

        if !s.get("math")?.is(none()) {
            return Ok(Flow::Return(
                io.wait(s.get("finish_ask")?.call(vec![
                    s.get("request")?,
                    s.get("data")?,
                    s.get("device")?,
                    s.get("text")?,
                    s.get("math")?,
                    v(false),
                ])?)
                .await?,
            ));
        }
        // Older clients omit request_id. Keep private turns isolated there too.
        if (!(s.get("data")?.m("get", vec![v("_send")])?.truth()?)
            && s.get("data")?.m("get", vec![v("stream")])?.is(v(true)))
        {
            return Ok(Flow::Return(s.get("stream_response")?.call(vec![
                s.get("request")?,
                s.get("data")?,
                s.get("device")?,
                s.get("text")?,
                s.get("effort")?,
            ])?));
        }
        return Ok(Flow::Return(
            io.wait(s.get("chat_reply")?.kw(
                vec![
                    s.get("request")?,
                    s.get("data")?,
                    s.get("device")?,
                    s.get("text")?,
                    s.get("effort")?,
                ],
                vec![("emit", s.get("data")?.m("get", vec![v("_send")])?)],
            )?)
            .await?,
        ));
    }
    // Resolve spoken timer lengths before a generic «поставь ...» music search.
    s.set("command_chain", s.import("", 1, "command_chain")?)?;
    s.set(
        "timer_request",
        s.import("spoken_time", 1, "timer_request")?,
    )?;
    if !(s
        .get("assistant")?
        .attr("ringing")?
        .m("get", vec![s.get("device")?])?
        .truth()?)
    {
        s.set("memory_recall", s.import("", 1, "memory_recall")?)?;
        if s.bind(
            "result",
            io.wait(s.get("memory_recall")?.m(
                "handle",
                vec![
                    s.get("assistant")?,
                    s.get("device")?,
                    s.get("text")?,
                    s.get("_ctx_now")?,
                    s.get("memory_session")?,
                ],
            )?)
            .await?,
        )?
        .truth()?
        {
            return Ok(Flow::Return(
                io.wait(s.get("finish_ask")?.call(vec![
                    s.get("request")?,
                    s.get("data")?,
                    s.get("device")?,
                    s.get("text")?,
                    s.get("result")?.attr("text")?,
                    v(false),
                ])?)
                .await?,
            ));
        }
        if (op(
            "eq",
            vec![
                s.get("_ctx_now")?.m("get", vec![v("dialog")])?,
                s.get("memory_session")?,
            ],
        )?
        .truth()?
            && s.get("_ctx_now")?
                .m("get", vec![v("memory_focus")])?
                .truth()?)
        {
            let _ = s
                .get("assistant")?
                .attr("store")?
                .m("set_context", vec![s.get("device")?])?;
            s.set("_ctx_now", dict(vec![])?)?;
        }
    }
    s.set("dictating", {
        let value = op(
            "eq",
            vec![
                s.get("_ctx_now")?.m("get", vec![v("dialog")])?,
                s.get("device")?,
            ],
        )?;
        if !value.truth()? {
            value
        } else {
            v(tuple(vec![v("note_text"), v("schedule_label")])?
                .has(s.get("_ctx_now")?.m("get", vec![v("pending")])?)?)
        }
    })?;

    s.set("batch", {
        if s.get("assistant")?
            .attr("ringing")?
            .m("get", vec![s.get("device")?])?
            .truth()?
        {
            none()
        } else {
            s.get("command_chain")?.m(
                "parse",
                vec![s.get("text")?, s.get("assistant")?.attr("tz")?],
            )?
        }
    })?;

    if (s.get("data")?.m("get", vec![v("_send")])?.truth()?
        && !(s.get("dictating")?.truth()?)
        && !(s.get("_ctx_now")?.m("get", vec![v("pending")])?.truth()?)
        && !(s
            .get("assistant")?
            .attr("ringing")?
            .m("get", vec![s.get("device")?])?
            .truth()?))
    {
        s.set(
            "answer",
            io.wait(s.get("hub")?.attr("drafts")?.attr("handle")?.kw(
                vec![
                        s.get("board")?,
                        s.get("device")?,
                        s.get("request")?
                            .attr("cookies")?
                            .at(v("assistant_session"))?,
                        v(0i64),
                        s.get("text")?,
                    ],
                vec![(
                    "batch",
                    s.get("bool")?.call(vec![{
                        let value = s.get("batch")?;
                        if !value.truth()? {
                            value
                        } else {
                            v(!(s.get("batch")?.attr("local")?.truth()?))
                        }
                    }])?,
                )],
            )?)
            .await?,
        )?;

        if !s.get("answer")?.is(none()) {
            return Ok(Flow::Return(
                io.wait(s.get("finish_ask")?.call(vec![
                    s.get("request")?,
                    s.get("data")?,
                    s.get("device")?,
                    s.get("text")?,
                    s.get("answer")?,
                    v(false),
                ])?)
                .await?,
            ));
        }
    }
    if (s.get("batch")?.truth()? && s.get("dictating")?.truth()?) {
        s.set(
            "reply",
            s.get("assistant")?.m(
                "dictated_chain",
                vec![
                    s.get("device")?,
                    s.get("text")?,
                    s.get("_ctx_now")?,
                    s.get("device")?,
                ],
            )?,
        )?;

        return Ok(Flow::Return(
            io.wait(s.get("finish_ask")?.call(vec![
                s.get("request")?,
                s.get("data")?,
                s.get("device")?,
                s.get("text")?,
                s.get("reply")?.attr("text")?,
                v(false),
            ])?)
            .await?,
        ));
    }
    if (s.get("batch")?.truth()? && !(s.get("_ctx_now")?.m("get", vec![v("pending")])?.truth()?)) {
        if s.get("batch")?.attr("error")?.truth()? {
            s.set("answer", s.get("batch")?.attr("error")?)?;
        } else {
            if s.get("batch")?.attr("local")?.truth()? {
                s.set("started", s.get("time")?.m("time", vec![])?)?;

                s.set("parts", {
                    let source = s.get("batch")?.attr("steps")?;
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        s.set("step", item?)?;
                        out.m(
                            "append",
                            vec![
                                io.wait(s.get("command_chain")?.m(
                                    "local_step",
                                    vec![
                                        s.get("assistant")?,
                                        s.get("device")?,
                                        s.get("device")?,
                                        none(),
                                        s.get("step")?,
                                        s.get("started")?,
                                    ],
                                )?)
                                .await?,
                            ],
                        )?;
                    }
                    out
                })?;

                s.set("answer", v(" ").m("join", vec![s.get("parts")?])?)?;
            } else {
                s.set("answer", v("В этой просьбе есть управление устройствами. Скажи её колонке целиком. Ничего не меняю."))?;
            }
        }
        return Ok(Flow::Return(
            io.wait(s.get("finish_ask")?.call(vec![
                s.get("request")?,
                s.get("data")?,
                s.get("device")?,
                s.get("text")?,
                s.get("answer")?,
                v(false),
            ])?)
            .await?,
        ));
    }
    if (s.get("data")?.m("get", vec![v("stream")])?.is(v(true))
        && tuple(vec![
            v("продолжи"),
            v("расскажи подробнее"),
            v("подробнее"),
            v("продолжи рассказ"),
        ])?
        .has(s.get("phrases")?.m("normal", vec![s.get("text")?])?)?
        && !(s
            .get("assistant")?
            .attr("ringing")?
            .m("get", vec![s.get("device")?])?
            .truth()?)
        && !(s.get("_ctx_now")?.m("get", vec![v("pending")])?.truth()?)
        && !(s.get("_ctx_now")?.m("get", vec![v("job_id")])?.truth()?)
        && !(s
            .get("_ctx_now")?
            .m("get", vec![v("schedule_focus")])?
            .truth()?)
        && !(s
            .get("_ctx_now")?
            .m("get", vec![v("memory_focus")])?
            .truth()?)
        && op(
            "eq",
            vec![
                s.get("assistant")?
                    .attr("store")?
                    .m("setting", vec![s.get("device")?, v("last_domain"), v("")])?,
                v("conversation"),
            ],
        )?
        .truth()?)
    {
        s.set("prompt", v("Продолжи предыдущий ответ, добавь подробности и примеры без повторения уже сказанного."))?;

        if s.get("data")?.m("get", vec![v("_send")])?.truth()? {
            return Ok(Flow::Return(
                io.wait(s.get("chat_reply")?.kw(
                    vec![
                        s.get("request")?,
                        s.get("data")?,
                        s.get("device")?,
                        s.get("text")?,
                        s.get("effort")?,
                    ],
                    vec![
                        ("emit", s.get("data")?.at(v("_send"))?),
                        ("prompt", s.get("prompt")?),
                    ],
                )?)
                .await?,
            ));
        }
        return Ok(Flow::Return(s.get("stream_response")?.call(vec![
            s.get("request")?,
            s.get("data")?,
            s.get("device")?,
            s.get("text")?,
            s.get("effort")?,
            s.get("prompt")?,
        ])?));
    }
    if !(s.get("dictating")?.truth()?) {
        s.set("text", {
            let value = s.get("timer_request")?.call(vec![s.get("text")?])?;
            if value.truth()? {
                value
            } else {
                s.get("text")?
            }
        })?;
    }
    s.set(
        "routed",
        s.get("intents")?.m(
            "route",
            vec![s.get("text")?, s.get("assistant")?.attr("tz")?],
        )?,
    )?;

    s.set("_media_reply", none())?;

    if (tuple(vec![v("media_choice"), v("emby_episode")])?
        .has(s.get("_ctx_now")?.m("get", vec![v("pending")])?)?
        && s.get("voice_intent")?
            .m("media_cancel", vec![s.get("text")?])?
            .truth()?)
    {
        s.set(
            "_media_reply",
            io.wait(s.get("assistant")?.attr("handle")?.kw(
                vec![s.get("device")?, s.get("text")?],
                vec![("dialog", s.get("device")?)],
            )?)
            .await?,
        )?;
    }
    s.set("_resume_reply", none())?;

    s.set(
        "_music_now",
        s.get("intents")?.m("match_music", vec![s.get("text")?])?,
    )?;

    if (s.get("_music_now")?.truth()?
        && op("eq", vec![s.get("_music_now")?.at(v(0i64))?, v("resume")])?.truth()?
        && (op(
            "eq",
            vec![
                s.get("_ctx_now")?.m("get", vec![v("pending")])?,
                v("timer_choice"),
            ],
        )?
        .truth()?
            || s.get("_ctx_now")?
                .m("get", vec![v("schedule_focus")])?
                .truth()?
            || op(
                "eq",
                vec![
                    s.get("assistant")?
                        .attr("store")?
                        .m("setting", vec![s.get("device")?, v("last_domain"), v("")])?,
                    v("conversation"),
                ],
            )?
            .truth()?))
    {
        s.set(
            "_resume_reply",
            io.wait(s.get("assistant")?.attr("handle")?.kw(
                vec![s.get("device")?, s.get("text")?],
                vec![("dialog", s.get("device")?)],
            )?)
            .await?,
        )?;
    }
    s.set("_domain_reply", none())?;

    if (s.get("_music_now")?.truth()?
        && tuple(vec![v("search"), v("pause")])?.has(s.get("_music_now")?.at(v(0i64))?)?
        && (s.get("text")?.m("lower", vec![])?.has(v("таймер"))?
            || s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(фильм|сериал)\\w*\\b"),
                        s.get("text")?.m("lower", vec![])?,
                    ],
                )?
                .truth()?))
    {
        s.set(
            "_domain_reply",
            io.wait(s.get("assistant")?.attr("handle")?.kw(
                vec![s.get("device")?, s.get("text")?],
                vec![("dialog", s.get("device")?)],
            )?)
            .await?,
        )?;
    }
    if !s.get("_domain_reply")?.is(none()) {
        s.set("reply", s.get("_domain_reply")?)?;

        s.set("web", v(false))?;

        s.set("can_plan", v(false))?;
    } else {
        if !s.get("_resume_reply")?.is(none()) {
            s.set("reply", s.get("_resume_reply")?)?;

            s.set("web", v(false))?;

            s.set("can_plan", v(false))?;
        } else {
            if !s.get("_media_reply")?.is(none()) {
                s.set("reply", s.get("_media_reply")?)?;

                s.set("web", v(false))?;

                s.set("can_plan", v(false))?;
            } else {
                if (!s.get("routed")?.is(none())
                    && op("eq", vec![s.get("routed")?.attr("kind")?, v("queue")])?.truth()?)
                {
                    s.set(
                        "reply",
                        s.get("intents")?.m(
                            "IntentResult",
                            vec![
                                s.get("_station_queue")?
                                    .call(vec![s.get("assistant")?, s.get("device")?])?,
                            ],
                        )?,
                    )?;

                    let _ = s.get("assistant")?.attr("store")?.m(
                        "set_setting",
                        vec![s.get("device")?, v("last_domain"), v("music")],
                    )?;
                    s.set("can_plan", v(false))?;
                } else {
                    if (!s.get("routed")?.is(none())
                        && tuple(vec![v(""), v("end"), v("reset"), v("music")])?
                            .has(s.get("routed")?.attr("kind")?)?)
                    {
                        // Тот же встроенный маршрут, что у колонки: панель не уводит в LLM.
                        s.set("reply", s.get("routed")?)?;

                        let _ = s.get("assistant")?.attr("store")?.m(
                            "set_setting",
                            vec![s.get("device")?, v("last_domain"), {
                                if op("eq", vec![s.get("routed")?.attr("kind")?, v("music")])?
                                    .truth()?
                                {
                                    v("music")
                                } else {
                                    v("")
                                }
                            }],
                        )?;
                        s.set("web", v(false))?;

                        s.set("can_plan", v(false))?;
                    } else {
                        s.set(
                            "verdict",
                            s.get("voice_intent")?.attr("interpret_voice")?.kw(
                                vec![s.get("text")?],
                                vec![("dictating", s.get("dictating")?)],
                            )?,
                        )?;

                        if (s.get("verdict")?.attr("declined")?.truth()?
                            || s.get("verdict")?.attr("multiple_actions")?.truth()?)
                        {
                            s.set("reply", s.get("intents")?.attr("IntentResult")?.kw(vec![],vec![("text",{
if s.get("verdict")?.attr("declined")?.truth()? { v("Хорошо, ничего не меняю.") } else { v("Я услышала несколько действий. Какое выполнить первым?") }
})])?)?;

                            s.set("web", v(false))?;

                            s.set("can_plan", v(false))?;
                        } else {
                            s.set(
                                "web",
                                s.get("webtools")?.m(
                                    "prefer_search",
                                    vec![s.get("assistant")?, s.get("device")?, s.get("text")?],
                                )?,
                            )?;

                            s.set("can_plan", {
                                let value = v(!(s.get("web")?.truth()?));
                                if !value.truth()? {
                                    value
                                } else {
                                    s.get("command_plan")?.m(
                                        "available",
                                        vec![s.get("assistant")?, s.get("device")?],
                                    )?
                                }
                            })?;

                            s.set("reply", {
                                if s.get("web")?.truth()? {
                                    none()
                                } else {
                                    io.wait(s.get("assistant")?.attr("handle")?.kw(
                                        vec![s.get("device")?, s.get("text")?],
                                        vec![("dialog", s.get("device")?)],
                                    )?)
                                    .await?
                                }
                            })?;
                        }
                    }
                }
            }
        }
    }
    s.set("suggestion", none())?;

    if (s.get("reply")?.is(none())
        && s.get("can_plan")?.truth()?
        && s.get("command_plan")?
            .m("domains", vec![s.get("text")?])?
            .truth()?
        && s.get("command_plan")?
            .m("available", vec![s.get("assistant")?, s.get("device")?])?
            .truth()?)
    {
        s.set(
            "plan",
            io.wait(s.get("command_plan")?.m(
                "propose",
                vec![
                    s.get("text")?,
                    s.get("assistant")?.attr("svc")?.attr("cfg")?.attr("llm")?,
                ],
            )?)
            .await?,
        )?;

        if (s.get("plan")?.truth()?
            && s.bind(
                "plan",
                s.get("command_plan")?.m(
                    "bind",
                    vec![s.get("assistant")?, s.get("device")?, s.get("plan")?],
                )?,
            )?
            .truth()?)
        {
            // The panel has no voice confirmation turn and may be open on
            // multiple clients. Do not bind a bare "yes" to another client.
            if (s.get("plan")?.attr("action")?.truth()?
                || s.get("plan")?.attr("voice_only")?.truth()?)
            {
                s.set(
                    "suggestion",
                    combine(vec![
                        v("Можно сказать колонке «"),
                        format_field(s.get("plan")?.attr("command")?, "", v(""))?,
                        v("»."),
                    ])?,
                )?;
            } else {
                s.set(
                    "reply",
                    io.wait(s.get("assistant")?.attr("handle")?.kw(
                        vec![s.get("device")?, s.get("plan")?.attr("command")?],
                        vec![("dialog", s.get("device")?)],
                    )?)
                    .await?,
                )?;
            }
        }
    }
    if s.get("suggestion")?.truth()? {
        s.set("answer", s.get("suggestion")?)?;
    } else {
        if !s.get("reply")?.is(none()) {
            s.set("answer", s.get("reply")?.attr("text")?)?;

            if !(s.get("answer")?.truth()?) {
                s.set("_names", {
                    let source = {
                        let value = s.get("reply")?.attr("directives")?;
                        if value.truth()? { value } else { list(vec![])? }
                    };
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        s.set("d", item?)?;
                        if !(s
                            .get("isinstance")?
                            .call(vec![s.get("d")?, s.get("dict")?])?
                            .truth()?)
                        {
                            continue;
                        }
                        out.m(
                            "append",
                            vec![s.get("d")?.m("get", vec![v("name"), v("")])?],
                        )?;
                    }
                    out
                })?;

                if s.get("_names")?.has(v("sound_louder"))? {
                    s.set("answer", v("Хорошо, делаю громче."))?;
                } else {
                    if s.get("_names")?.has(v("sound_quiter"))? {
                        s.set("answer", v("Хорошо, делаю тише."))?;
                    } else {
                        s.set("answer", v("Хорошо, молчу."))?;
                    }
                }
            }
        } else {
            if s.get("data")?.m("get", vec![v("_send")])?.truth()? {
                return Ok(Flow::Return(
                    io.wait(s.get("chat_reply")?.kw(
                        vec![
                            s.get("request")?,
                            s.get("data")?,
                            s.get("device")?,
                            s.get("text")?,
                            s.get("effort")?,
                        ],
                        vec![("emit", s.get("data")?.at(v("_send"))?)],
                    )?)
                    .await?,
                ));
            }
            if s.get("data")?.m("get", vec![v("stream")])?.is(v(true)) {
                return Ok(Flow::Return(s.get("stream_response")?.call(vec![
                    s.get("request")?,
                    s.get("data")?,
                    s.get("device")?,
                    s.get("text")?,
                    s.get("effort")?,
                ])?));
            }
            s.set(
                "respond",
                s.get("_make_router_route_ask_respond")?
                    .call(vec![s.captures()?])?,
            )?;
            if (s.get("effort")?.truth()?
                && op("ne", vec![s.get("effort")?, v("none")])?.truth()?)
            {
                return Ok(Flow::Return(s.get("StreamingResponse")?.kw(
                    vec![s.get("_waiting_json")?.call(vec![s.get("respond")?])?],
                    vec![
                        ("media_type", v("application/json")),
                        (
                            "headers",
                            dict(vec![
                                (v("X-Accel-Buffering"), v("no")),
                                (v("Cache-Control"), v("no-store")),
                            ])?,
                        ),
                    ],
                )?));
            }
            return Ok(Flow::Return(
                io.wait(s.get("respond")?.call(vec![])?).await?,
            ));
        }
    }
    return Ok(Flow::Return(
        io.wait(s.get("finish_ask")?.call(vec![
            s.get("request")?,
            s.get("data")?,
            s.get("device")?,
            s.get("text")?,
            s.get("answer")?,
            v(false),
        ])?)
        .await?,
    ));
    Ok(Flow::Next)
}

async fn handle_router_stream_response_respond(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(
        io.wait(s.get("chat_reply")?.kw(
            vec![
                s.get("request")?,
                s.get("data")?,
                s.get("device")?,
                s.get("text")?,
                s.get("effort")?,
            ],
            vec![("emit", s.get("emit")?), ("prompt", s.get("prompt")?)],
        )?)
        .await?,
    ));
    Ok(Flow::Next)
}

fn handle_router_stream_response(s: Scope) -> Body {
    s.set(
        "respond",
        s.get("_make_router_stream_response_respond")?
            .call(vec![s.captures()?])?,
    )?;
    return Ok(Flow::Return(s.get("StreamingResponse")?.kw(
        vec![s.get("_chat_events")?.call(vec![s.get("respond")?])?],
        vec![
            ("media_type", v("application/x-ndjson")),
            (
                "headers",
                dict(vec![
                    (v("X-Accel-Buffering"), v("no")),
                    (v("Cache-Control"), v("no-store, no-transform")),
                ])?,
            ),
        ],
    )?));
    Ok(Flow::Next)
}

async fn handle_router_chat_reply(s: Scope, io: Events) -> Body {
    s.set("turn", {
        if (!s.get("effort")?.is(none()) || s.get("emit")?.truth()?) {
            s.get("PanelTurn")?.kw(
                vec![{
                    let value = s.get("effort")?;
                    if value.truth()? { value } else { v("none") }
                }],
                vec![
                    ("incremental", s.get("bool")?.call(vec![s.get("emit")?])?),
                    ("managed", v(true)),
                ],
            )?
        } else {
            none()
        }
    })?;

    s.set("topic", s.get("data")?.m("get", vec![v("topic"), v(0i64)])?)?;

    s.set("isolated", {
        let value = s.get("topic")?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("data")?.m("get", vec![v("temporary")])?;
                if value.truth()? {
                    value
                } else {
                    s.get("data")?.at(v("_private"))?
                }
            }
        }
    })?;

    if s.get("isolated")?.truth()? {
        s.set("turn", {
            let value = s.get("turn")?;
            if value.truth()? {
                value
            } else {
                s.get("PanelTurn")?.call(vec![])?
            }
        })?;

        {
            let value = list(vec![])?;
            s.get("turn")?.field("history", value)?;
        }
        if (s.get("data")?.m("get", vec![v("temporary")])?.truth()?
            || s.get("data")?.at(v("_private"))?.truth()?)
        {
            {
                let value = s.get("secrets")?.m("token_hex", vec![v(12i64)])?;
                s.get("turn")?.field("scope", value)?;
            }
            s.set(
                "recent",
                s.get("data")?.m("get", vec![v("recent"), list(vec![])?])?,
            )?;

            if s.get("isinstance")?
                .call(vec![s.get("recent")?, s.get("list")?])?
                .truth()?
            {
                {
                    let value = {
                        let source = s.get("recent")?.at(slice(
                            op("neg", vec![v(8i64)])?,
                            none(),
                            none(),
                        )?)?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("m", item?)?;
                            if !(s
                                .get("isinstance")?
                                .call(vec![s.get("m")?, s.get("dict")?])?
                                .truth()?
                                && tuple(vec![v("user"), v("assistant")])?
                                    .has(s.get("m")?.m("get", vec![v("role")])?)?)
                            {
                                continue;
                            }
                            out.m(
                                "append",
                                vec![dict(vec![
                                    (v("role"), s.get("m")?.at(v("role"))?),
                                    (
                                        v("content"),
                                        s.get("str")?
                                            .call(vec![
                                                s.get("m")?.m("get", vec![v("content"), v("")])?,
                                            ])?
                                            .at(slice(none(), v(1500i64), none())?)?,
                                    ),
                                ])?],
                            )?;
                        }
                        out
                    };
                    s.get("turn")?.field("history", value)?;
                }
            }
        } else {
            {
                let value = s
                    .get("hub")?
                    .m("history", vec![s.get("device")?, s.get("topic")?])?;
                s.get("turn")?.field("history", value)?;
            }
            {
                let value = s.get("str")?.call(vec![s.get("topic")?])?;
                s.get("turn")?.field("scope", value)?;
            }
        }
    }
    s.set("options", {
        if s.get("turn")?.truth()? {
            dict(vec![(v("panel"), s.get("turn")?)])?
        } else {
            dict(vec![])?
        }
    })?;

    s.set("collected", list(vec![])?)?;

    s.set("limit", {
        if (s.get("effort")?.truth()? && op("ne", vec![s.get("effort")?, v("none")])?.truth()?) {
            op("add", vec![s.get("FLASH_FIRST_PHRASE_S")?, v(40i64)])?
        } else {
            none()
        }
    })?;

    s.set("degraded", v(false))?;

    match (match async {
        {
            let manager = s.get("asyncio")?.m("timeout", vec![s.get("limit")?])?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                {
                    let manager = s.get("aclosing")?.call(vec![
                        s.get("assistant")?
                            .attr("svc")?
                            .attr("dialog")?
                            .attr("stream")?
                            .kw(
                                vec![s.get("device")?, {
                                    let value = s.get("prompt")?;
                                    if value.truth()? {
                                        value
                                    } else {
                                        s.get("text")?
                                    }
                                }],
                                vec![("", s.get("options")?)],
                            )?,
                    ])?;
                    let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
                    let pending: Body = async {
                        s.set("response", entered)?;
                        let stream = builtin("aiter")?.call(vec![s.get("response")?])?;
                        while let Some(item) = stream.next_async(&io).await? {
                            s.set("part", item)?;
                            if (s.get("emit")?.truth()? && s.get("part")?.truth()?) {
                                s.set("meta", {
                                    if !(s.get("collected")?.truth()?) {
                                        s.get("_responder")?.call(vec![s.get("turn")?])?
                                    } else {
                                        dict(vec![])?
                                    }
                                })?;

                                let _ = io
                                    .wait(s.get("emit")?.call(vec![{
                                        let map = dict(vec![])?;
                                        map.put(v("type"), v("delta"))?;
                                        map.put(v("text"), s.get("part")?)?;
                                        map.m("update", vec![s.get("meta")?])?;
                                        map
                                    }])?)
                                    .await?;
                            }
                            if s.get("part")?.truth()? {
                                let _ = s.get("collected")?.m("append", vec![s.get("part")?])?;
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
            "answer",
            {
                if s.get("emit")?.truth()? {
                    v("")
                } else {
                    v(" ")
                }
            }
            .m("join", vec![s.get("collected")?])?
            .m("strip", vec![])?,
        )?;

        if (s.get("answer")?.truth()?
            && !(s.get("isolated")?.truth()?)
            && op(
                "eq",
                vec![
                    s.get("data")?.at(v("_epoch"))?,
                    s.get("hub")?
                        .attr("generations")?
                        .m("get", vec![s.get("device")?, v(0i64)])?,
                ],
            )?
            .truth()?)
        {
            let _ = s.get("assistant")?.attr("store")?.m(
                "set_setting",
                vec![s.get("device")?, v("last_domain"), v("conversation")],
            )?;
        }
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("TimeoutError")?,
                    s.get("httpx")?.attr("HTTPError")?,
                ])?,
            ) =>
        {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Диалог панели не ответил (%s), деградированный ответ"),
                        s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                    ],
                )?;
                s.set(
                    "answer",
                    v("Модель сейчас молчит. Скажи ещё раз через минуту — я рядом."),
                )?;

                s.set("degraded", v(true))?;

                Ok(Flow::Next)
            })()
        }
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s.get("log")?.attr("exception")?.kw(
                vec![v("Диалог панели не ответил")],
                vec![("exc_info", exception(&failure))],
            )?;
            s.set(
                "answer",
                v("Модель сейчас молчит. Скажи ещё раз через минуту — я рядом."),
            )?;

            s.set("degraded", v(true))?;

            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if (s.get("emit")?.truth()? && s.get("degraded")?.truth()? && s.get("collected")?.truth()?) {
        // Never save or announce a partial answer as complete.
        return Ok(Flow::Return(dict(vec![
            (v("ok"), v(false)),
            (v("incomplete"), v(true)),
        ])?));
    }
    return Ok(Flow::Return(
        io.wait(s.get("finish_ask")?.kw(
            vec![
                s.get("request")?,
                s.get("data")?,
                s.get("device")?,
                s.get("text")?,
                s.get("answer")?,
                s.get("degraded")?,
            ],
            vec![
                ("formatted", s.get("bool")?.call(vec![s.get("emit")?])?),
                ("meta", {
                    if s.get("degraded")?.truth()? {
                        dict(vec![])?
                    } else {
                        s.get("_responder")?.call(vec![s.get("turn")?])?
                    }
                }),
            ],
        )?)
        .await?,
    ));
    Ok(Flow::Next)
}

async fn handle_router_finish_ask(s: Scope, io: Events) -> Body {
    if !(s.get("answer")?.truth()?) {
        s.set("answer", v("Сейчас не получилось ответить."))?;
    }
    if (op(
        "ne",
        vec![
            s.get("identity")?.call(vec![s.get("request")?])?,
            s.get("device")?,
        ],
    )?
    .truth()?
        || op(
            "ne",
            vec![
                s.get("data")?.at(v("_epoch"))?,
                s.get("hub")?
                    .attr("generations")?
                    .m("get", vec![s.get("device")?, v(0i64)])?,
            ],
        )?
        .truth()?
        || !(s
            .get("hub")?
            .m("current", vec![s.get("device")?, s.get("data")?])?
            .truth()?)
        || op(
            "ne",
            vec![
                s.get("data")?.at(v("_private"))?,
                s.get("chat")?.m(
                    "private",
                    vec![s.get("assistant")?.attr("store")?, s.get("device")?],
                )?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(dict(vec![
            (v("ok"), v(false)),
            (v("incomplete"), v(true)),
        ])?));
    }
    s.set("result", {
        let map = dict(vec![])?;
        map.put(v("ok"), v(true))?;
        map.put(v("answer"), s.get("answer")?)?;
        map.m(
            "update",
            vec![{
                let value = s.get("meta")?;
                if value.truth()? { value } else { dict(vec![])? }
            }],
        )?;
        map
    })?;

    if (!(s.get("degraded")?.truth()?) && !(s.get("data")?.at(v("_private"))?.truth()?)) {
        s.set(
            "mid",
            s.get("hub")?.m(
                "save",
                vec![
                    s.get("device")?,
                    s.get("data")?,
                    s.get("text")?,
                    s.get("answer")?,
                    s.get("result")?,
                ],
            )?,
        )?;

        if s.get("mid")?.truth()? {
            {
                let value = s.get("mid")?;
                s.get("result")?.put(v("message_id"), value)?;
            }
        }
    }
    // A cancelled browser request cannot undo actions already executed.
    // Avoid starting a new announcement once the client is gone.
    s.set("spoken", v(false))?;

    if (s.get("data")?.m("get", vec![v("say_out")])?.truth()?
        && !(s.get("result")?.m("get", vec![v("sources")])?.truth()?)
        && !(s.get("degraded")?.truth()?)
        && !(s.get("data")?.m("get", vec![v("temporary")])?.truth()?)
        && !(s.get("data")?.at(v("_private"))?.truth()?)
        && !(s.get("data")?.m("get", vec![v("topic")])?.truth()?)
        && !(io
            .wait(s.get("request")?.m("is_disconnected", vec![])?)
            .await?
            .truth()?))
    {
        s.set("speech", {
            if s.get("formatted")?.truth()? {
                s.get("clean_for_speech")?.call(vec![s.get("answer")?])?
            } else {
                s.get("answer")?
            }
        })?;

        if op(
            "eq",
            vec![
                s.get("_station_status")?
                    .call(vec![s.get("assistant")?, s.get("device")?])?,
                v("online"),
            ],
        )?
        .truth()?
        {
            s.set(
                "spoken",
                s.get("assistant")?
                    .m("speak_on_station", vec![s.get("speech")?])?,
            )?;
        }
        if (s.get("formatted")?.truth()? && !(s.get("spoken")?.truth()?)) {
            {
                let value = s.get("speech")?;
                s.get("result")?.put(v("speech"), value)?;
            }
        }
    }
    {
        let value = s.get("spoken")?;
        s.get("result")?.put(v("spoken"), value)?;
    }
    Ok(Flow::Return(s.get("result")?))
}

async fn handle_router_logout(s: Scope, io: Events) -> Body {
    s.set("owner", s.get("identity")?.call(vec![s.get("request")?])?)?;

    let _ = s.get("hub")?.attr("invalidate")?.kw(
        vec![s.get("owner")?],
        vec![(
            "session",
            s.get("request")?
                .attr("cookies")?
                .at(v("assistant_session"))?,
        )],
    )?;
    {
        let manager = s.get("assistant")?.attr("store")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "token",
                s.get("request")?
                    .attr("cookies")?
                    .m("get", vec![v("assistant_session")])?,
            )?;

            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM panel_sessions WHERE token=?"),
                    tuple(vec![s.get("token")?])?,
                ],
            )?;
            let _ = s.get("assistant")?.attr("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM settings WHERE device='panel' AND name=?"),
                    tuple(vec![s.get("token")?])?,
                ],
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
    let _ = s.get("response")?.attr("delete_cookie")?.kw(
        vec![v("assistant_session")],
        vec![("path", v("/assistant"))],
    )?;
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

fn handle_router(s: Scope) -> Body {
    s.set(
        "api",
        s.get("APIRouter")?
            .kw(vec![], vec![("prefix", v("/assistant"))])?,
    )?;

    s.set("attempts", dict(vec![])?)?;

    // Short-lived, one-use acknowledgment. No completed item is added or
    // exposed by /data, and a service restart safely invalidates receipts.
    s.set("item_undo", dict(vec![])?)?;

    let _ = s.get("_ensure_admin")?.call(vec![s.get("assistant")?])?;
    s.set("hub", {
        if s.get("getattr")?
            .call(vec![s.get("assistant")?, v("store"), none()])?
            .truth()?
        {
            s.get("chat")?.m("Hub", vec![s.get("assistant")?])?
        } else {
            none()
        }
    })?;

    s.set("Board", s.import("taskboard", 1, "Board")?)?;
    s.set("board", {
        if s.get("hub")?.truth()? {
            s.get("Board")?.call(vec![s.get("assistant")?])?
        } else {
            none()
        }
    })?;

    s.set(
        "role_of",
        s.get("_make_router_role_of")?.call(vec![s.captures()?])?,
    )?;
    s.set(
        "identity",
        s.get("_make_router_identity")?.call(vec![s.captures()?])?,
    )?;
    s.set(
        "chat_effort",
        s.get("_make_router_chat_effort")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "settings_device",
        s.get("_make_router_settings_device")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "index",
        s.get("api")?
            .attr("get")?
            .kw(
                vec![v("")],
                vec![("response_class", s.get("HTMLResponse")?)],
            )?
            .call(vec![
                s.get("api")?
                    .attr("get")?
                    .kw(
                        vec![v("/")],
                        vec![("response_class", s.get("HTMLResponse")?)],
                    )?
                    .call(vec![
                        s.get("_make_router_index")?.call(vec![s.captures()?])?,
                    ])?,
            ])?,
    )?;
    s.set(
        "_STATIC_DIR",
        s.get("Path")?
            .call(vec![s.get("__file__")?])?
            .m("with_name", vec![v("static")])?
            .m("resolve", vec![])?,
    )?;

    s.set(
        "static",
        s.get("api")?
            .m("get", vec![v("/static/{name}")])?
            .call(vec![
                s.get("_make_router_static")?.call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "login",
        s.get("api")?.m("post", vec![v("/login")])?.call(vec![
            s.get("_make_router_login")?.call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "users_list",
        s.get("api")?.m("get", vec![v("/users")])?.call(vec![
            s.get("_make_router_users_list")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "users_manage",
        s.get("api")?.m("post", vec![v("/users")])?.call(vec![
            s.get("_make_router_users_manage")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "_set_password",
        s.get("_make_router__set_password")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "profile",
        s.get("api")?.m("get", vec![v("/profile")])?.call(vec![
            s.get("_make_router_profile")?.call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "profile_update",
        s.get("api")?.m("post", vec![v("/profile")])?.call(vec![
            s.get("_make_router_profile_update")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "profile_password",
        s.get("api")?
            .m("post", vec![v("/profile/password")])?
            .call(vec![
                s.get("_make_router_profile_password")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "recover_send",
        s.get("api")?
            .m("post", vec![v("/recover/send")])?
            .call(vec![
                s.get("_make_router_recover_send")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "recover_page",
        s.get("api")?
            .m("get", vec![v("/recover/{token}")])?
            .call(vec![
                s.get("_make_router_recover_page")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "recover_reset",
        s.get("api")?
            .m("post", vec![v("/recover/{token}")])?
            .call(vec![
                s.get("_make_router_recover_reset")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "pair_gone",
        s.get("api")?.m("post", vec![v("/pair")])?.call(vec![
            s.get("_make_router_pair_gone")?.call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "data",
        s.get("api")?
            .m("get", vec![v("/data")])?
            .call(vec![s.get("_make_router_data")?.call(vec![s.captures()?])?])?,
    )?;
    s.set(
        "today",
        s.get("api")?.m("get", vec![v("/today")])?.call(vec![
            s.get("_make_router_today")?.call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "events",
        s.get("api")?.m("get", vec![v("/events")])?.call(vec![
            s.get("_make_router_events")?
                .call(vec![s.captures()?, v(""), v(40i64)])?,
        ])?,
    )?;
    s.set(
        "pet",
        s.get("api")?
            .m("get", vec![v("/pet")])?
            .call(vec![s.get("_make_router_pet")?.call(vec![s.captures()?])?])?,
    )?;
    s.set(
        "weekly",
        s.get("api")?.m("get", vec![v("/weekly")])?.call(vec![
            s.get("_make_router_weekly")?.call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "diag",
        s.get("api")?
            .m("get", vec![v("/diag")])?
            .call(vec![s.get("_make_router_diag")?.call(vec![s.captures()?])?])?,
    )?;
    s.set(
        "item",
        s.get("api")?
            .m("post", vec![v("/item")])?
            .call(vec![s.get("_make_router_item")?.call(vec![s.captures()?])?])?,
    )?;
    s.set(
        "undo_item",
        s.get("api")?.m("post", vec![v("/item/undo")])?.call(vec![
            s.get("_make_router_undo_item")?.call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "edit_note",
        s.get("api")?.m("post", vec![v("/note/edit")])?.call(vec![
            s.get("_make_router_edit_note")?.call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "job",
        s.get("api")?
            .m("post", vec![v("/job")])?
            .call(vec![s.get("_make_router_job")?.call(vec![s.captures()?])?])?,
    )?;
    s.set(
        "settings",
        s.get("api")?.m("post", vec![v("/settings")])?.call(vec![
            s.get("_make_router_settings")?.call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "scenario_parse",
        s.get("api")?
            .m("post", vec![v("/scenario/parse")])?
            .call(vec![
                s.get("_make_router_scenario_parse")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "scenario_run",
        s.get("api")?
            .m("post", vec![v("/scenario/run")])?
            .call(vec![
                s.get("_make_router_scenario_run")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "scenario_runs",
        s.get("api")?
            .m("get", vec![v("/scenario/runs")])?
            .call(vec![
                s.get("_make_router_scenario_runs")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "scenario_cancel",
        s.get("api")?
            .m("post", vec![v("/scenario/cancel")])?
            .call(vec![
                s.get("_make_router_scenario_cancel")?
                    .call(vec![s.captures()?])?,
            ])?,
    )?;
    s.set(
        "workspace_tasks",
        s.get("api")?.m("post", vec![v("/tasks")])?.call(vec![
            s.get("_make_router_workspace_tasks")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "plan_action",
        s.get("api")?.m("post", vec![v("/plan")])?.call(vec![
            s.get("_make_router_plan_action")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "memory_action",
        s.get("api")?.m("post", vec![v("/memory")])?.call(vec![
            s.get("_make_router_memory_action")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "history_action",
        s.get("api")?.m("post", vec![v("/history")])?.call(vec![
            s.get("_make_router_history_action")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "chat_action",
        s.get("api")?.m("post", vec![v("/chat")])?.call(vec![
            s.get("_make_router_chat_action")?
                .call(vec![s.captures()?])?,
        ])?,
    )?;
    s.set(
        "ask",
        s.get("api")?
            .m("post", vec![v("/ask")])?
            .call(vec![s.get("_make_router_ask")?.call(vec![s.captures()?])?])?,
    )?;
    s.set(
        "route_ask",
        s.get("_make_router_route_ask")?.call(vec![s.captures()?])?,
    )?;
    s.set(
        "stream_response",
        s.get("_make_router_stream_response")?
            .call(vec![s.captures()?, none()])?,
    )?;
    s.set(
        "chat_reply",
        s.get("_make_router_chat_reply")?
            .call(vec![s.captures()?, none(), none()])?,
    )?;
    s.set(
        "finish_ask",
        s.get("_make_router_finish_ask")?
            .call(vec![s.captures()?, v(false), none()])?,
    )?;
    s.set(
        "logout",
        s.get("api")?.m("post", vec![v("/logout")])?.call(vec![
            s.get("_make_router_logout")?.call(vec![s.captures()?])?,
        ])?,
    )?;
    Ok(Flow::Return(s.get("api")?))
}
