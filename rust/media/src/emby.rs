use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "emby._spoken_track_name" => finish(handle_spoken_track_name(s)),
        "emby._named_audio" => finish(handle_named_audio(s)),
        "emby._series_word" => finish(handle_series_word(s)),
        "emby.Emby___init__" => finish(handle_emby_init(s)),
        "emby.Emby_active_for" => finish(handle_emby_active_for(s)),
        "emby.Emby_target" => finish(handle_emby_target(s)),
        "emby.Emby__request" => task(io.clone(), handle_emby_request(s, io)),
        "emby.Emby__within_budget" => task(io.clone(), handle_emby_within_budget(s, io)),
        "emby.Emby_select_session" => finish(handle_emby_select_session(s)),
        "emby.Emby_session" => task(io.clone(), handle_emby_session(s, io)),
        "emby.Emby__title_stems" => finish(handle_emby_title_stems(s)),
        "emby.Emby__title_fallback" => task(io.clone(), handle_emby_title_fallback(s, io)),
        "emby.Emby__play_candidates" => task(io.clone(), handle_emby_play_candidates(s, io)),
        "emby.Emby_exact_playback_titles" => {
            task(io.clone(), handle_emby_exact_playback_titles(s, io))
        }
        "emby.Emby__split_series" => task(io.clone(), handle_emby_split_series(s, io)),
        "emby.Emby__ask_season" => finish(handle_emby_ask_season(s)),
        "emby.Emby_find" => task(io.clone(), handle_emby_find(s, io)),
        "emby.Emby_search" => task(io.clone(), handle_emby_search(s, io)),
        "emby.Emby_inspect_episode" => task(io.clone(), handle_emby_inspect_episode(s, io)),
        "emby.Emby__numbered_season_episodes" => finish(handle_emby_numbered_season_episodes(s)),
        "emby.Emby__search_episode_collect" => finish(handle_emby_search_episode_collect(s)),
        "emby.Emby__search_episode" => task(io.clone(), handle_emby_search_episode(s, io)),
        "emby.Emby__media_streams" => task(io.clone(), handle_emby_media_streams(s, io)),
        "emby.Emby__preferred_audio_index" => {
            task(io.clone(), handle_emby_preferred_audio_index(s, io))
        }
        "emby.Emby__apply_preferred_audio_callback" => {
            finish(handle_emby_apply_preferred_audio_callback(s))
        }
        "emby.Emby__apply_preferred_audio" => {
            task(io.clone(), handle_emby_apply_preferred_audio(s, io))
        }
        "emby.Emby_audio_poll_due" => finish(handle_emby_audio_poll_due(s)),
        "emby.Emby_poll_audio_queue" => task(io.clone(), handle_emby_poll_audio_queue(s, io)),
        "emby.Emby__prepare_playback" => task(io.clone(), handle_emby_prepare_playback(s, io)),
        "emby.Emby_play_callback_2" => finish(handle_emby_play_callback_2(s)),
        "emby.Emby_play_callback_3" => finish(handle_emby_play_callback_3(s)),
        "emby.Emby_play" => task(io.clone(), handle_emby_play(s, io)),
        "emby.Emby__activity" => finish(handle_emby_activity(s)),
        "emby.Emby__position" => finish(handle_emby_position(s)),
        "emby.Emby__confirm" => task(io.clone(), handle_emby_confirm(s, io)),
        "emby.Emby__full_item" => task(io.clone(), handle_emby_full_item(s, io)),
        "emby.Emby_execute" => task(io.clone(), handle_emby_execute(s, io)),
        "emby.Emby__execute_callback_4" => finish(handle_emby_execute_callback_4(s)),
        "emby.Emby__execute_callback_5" => finish(handle_emby_execute_callback_5(s)),
        "emby.Emby__execute_callback_6" => finish(handle_emby_execute_callback_6(s)),
        "emby.Emby__execute_callback_7" => finish(handle_emby_execute_callback_7(s)),
        "emby.Emby__execute_callback_8" => finish(handle_emby_execute_callback_8(s)),
        "emby.Emby__execute_callback_9" => finish(handle_emby_execute_callback_9(s)),
        "emby.Emby__execute_confirmed" => finish(handle_emby_execute_confirmed(s)),
        "emby.Emby__execute_reached" => finish(handle_emby_execute_reached(s)),
        "emby.Emby__execute_callback_10" => finish(handle_emby_execute_callback_10(s)),
        "emby.Emby__execute_callback_11" => finish(handle_emby_execute_callback_11(s)),
        "emby.Emby__execute_callback_12" => finish(handle_emby_execute_callback_12(s)),
        "emby.Emby__execute" => task(io.clone(), handle_emby_execute_inner(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_spoken_track_name(s: Scope) -> Body {
    s.set("title", {
        let value = s.get("stream")?.m("get", vec![v("Title")])?;
        if value.truth()? { value } else { v("") }
    })?;

    s.set("key", s.get("audio_name")?.call(vec![s.get("title")?])?)?;

    if s.get("SPOKEN_TRACK_NAMES")?.has(s.get("key")?)? {
        return Ok(Flow::Return(
            s.get("SPOKEN_TRACK_NAMES")?.at(s.get("key")?)?,
        ));
    }
    s.set(
        "language",
        s.get("SPOKEN_LANGUAGES")?
            .m("get", vec![s.get("stream")?.m("get", vec![v("Language")])?])?,
    )?;

    if (!(s.get("title")?.truth()?) && s.get("language")?.truth()?) {
        return Ok(Flow::Return({
            if op(
                "eq",
                vec![s.get("stream")?.m("get", vec![v("Type")])?, v("Audio")],
            )?
            .truth()?
            {
                combine(vec![
                    format_field(s.get("language")?, "", v(""))?,
                    v(" звук"),
                ])?
            } else {
                combine(vec![
                    v("язык "),
                    format_field(s.get("language")?, "", v(""))?,
                ])?
            }
        }));
    }
    s.set(
        "label",
        s.get("normal")?
            .call(vec![{
                let value = s.get("title")?;
                if value.truth()? {
                    value
                } else {
                    {
                        let value = s.get("stream")?.m("get", vec![v("DisplayTitle")])?;
                        if value.truth()? {
                            value
                        } else {
                            v("без названия")
                        }
                    }
                }
            }])?
            .at(slice(none(), v(60i64), none())?)?,
    )?;

    return Ok(Flow::Return(
        s.get("spoken_list_label")?.call(vec![s.get("label")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_named_audio(s: Scope) -> Body {
    s.set("key", s.get("audio_name")?.call(vec![s.get("title")?])?)?;

    return Ok(Flow::Return({
        let source = s.get("streams")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("stream", item?)?;
            if !(s
                .get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = tuple(vec![
                        s.get("stream")?.m("get", vec![v("Title")])?,
                        s.get("stream")?.m("get", vec![v("DisplayTitle")])?,
                    ])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("value", item?)?;
                            io.emit({
                                let value = s.get("value")?;
                                if !value.truth()? {
                                    value
                                } else {
                                    op(
                                        "eq",
                                        vec![
                                            s.get("audio_name")?.call(vec![s.get("value")?])?,
                                            s.get("key")?,
                                        ],
                                    )?
                                }
                            })
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("stream")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_series_word(s: Scope) -> Body {
    if (op(
        "eq",
        vec![op("mod", vec![s.get("count")?, v(10i64)])?, v(1i64)],
    )?
    .truth()?
        && op(
            "ne",
            vec![op("mod", vec![s.get("count")?, v(100i64)])?, v(1i64)],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(v("серия")));
    }
    if (tuple(vec![v(2i64), v(3i64), v(4i64)])?.has(op("mod", vec![s.get("count")?, v(10i64)])?)?
        && !tuple(vec![v(12i64), v(13i64), v(14i64)])?
            .has(op("mod", vec![s.get("count")?, v(100i64)])?)?)
    {
        return Ok(Flow::Return(v("серии")));
    }
    Ok(Flow::Return(v("серий")))
}

fn handle_emby_init(s: Scope) -> Body {
    {
        let value = s.get("Path")?.call(vec![s.get("os")?.attr("environ")?.m(
            "get",
            vec![v("EMBY_ACCOUNT"), v("/opt/kolonka/home/emby-account.json")],
        )?])?;
        s.get("self")?.field("account", value)?;
    }
    {
        let value = s
            .get("SamsungTV")?
            .call(vec![s.get("self")?.attr("account")?])?;
        s.get("self")?.field("tv", value)?;
    }
    {
        let value = s.get("asyncio")?.m("Lock", vec![])?;
        s.get("self")?.field("_command_lock", value)?;
    }
    {
        let value = list(vec![])?;
        s.get("self")?.field("last_choices", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("last_series", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("last_track_item", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("audio_queue", value)?;
    }
    {
        let value = v(0.0f64);
        s.get("self")?.field("_next_audio_poll", value)?;
    }
    Ok(Flow::Next)
}

fn handle_emby_active_for(s: Scope) -> Body {
    match (match (|| -> Body {
        return Ok(Flow::Return(v(s
            .get("json")?
            .m(
                "loads",
                vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
            )?
            .m("get", vec![v("voice_devices"), list(vec![])?])?
            .has(s.get("device")?)?)));
        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("OSError")?, s.get("ValueError")?])?,
            ) =>
        {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Emby account не читается (active_for): %r"),
                        s.get("exc")?,
                    ],
                )?;
                Ok(Flow::Return(v(false)))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_emby_target(s: Scope) -> Body {
    if !(s
        .get("self")?
        .attr("account")?
        .m("exists", vec![])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set(
        "devices",
        s.get("set")?.call(vec![
            s.get("cfg")?
                .m("get", vec![v("voice_devices"), list(vec![])?])?,
        ])?,
    )?;

    let _ = {
        if s.get("enabled")?.truth()? {
            s.get("devices")?.m("add", vec![s.get("device")?])?
        } else {
            s.get("devices")?.m("discard", vec![s.get("device")?])?
        }
    };
    let _ = s.get("update_private")?.call(vec![
        s.get("self")?.attr("account")?,
        dict(vec![(
            v("voice_devices"),
            s.get("sorted")?.call(vec![s.get("devices")?])?,
        )])?,
    ])?;
    Ok(Flow::Next)
}

async fn handle_emby_request(s: Scope, io: Events) -> Body {
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    {
        let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
            vec![],
            vec![
                ("base_url", s.get("cfg")?.at(v("base_url"))?),
                (
                    "headers",
                    dict(vec![(v("X-Emby-Token"), s.get("cfg")?.at(v("api_key"))?)])?,
                ),
                ("timeout", v(15i64)),
            ],
        )?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            s.set("client", entered)?;
            s.set(
                "response",
                io.wait(s.get("client")?.attr("request")?.kw(
                    vec![s.get("method")?, s.get("path")?],
                    vec![("params", s.get("params")?), ("json", s.get("body")?)],
                )?)
                .await?,
            )?;

            let _ = s.get("response")?.m("raise_for_status", vec![])?;
            return Ok(Flow::Return({
                if s.get("response")?.attr("content")?.truth()? {
                    s.get("response")?.m("json", vec![])?
                } else {
                    dict(vec![])?
                }
            }));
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

// Ограничить вызов остатком общего дедлайна запуска; без дедлайна — как раньше.
// Отмена прерывает ожидание, но уже отправленные пакеты не отзываются — это
// ограничение зафиксировано в STATUS и в ответе голоса (результат неизвестен).
async fn handle_emby_within_budget(s: Scope, io: Events) -> Body {
    if s.get("deadline")?.is(none()) {
        return Ok(Flow::Return(io.wait(s.get("coro")?).await?));
    }
    s.set(
        "left",
        op(
            "sub",
            vec![s.get("deadline")?, s.get("time")?.m("monotonic", vec![])?],
        )?,
    )?;

    if op("le", vec![s.get("left")?, v(0i64)])?.truth()? {
        if s.get("inspect")?
            .m("iscoroutine", vec![s.get("coro")?])?
            .truth()?
        {
            let _ = s.get("coro")?.m("close", vec![])?;
        }
        return Err(error(s.get("asyncio")?.m("TimeoutError", vec![])?));
    }
    return Ok(Flow::Return(
        io.wait(
            s.get("asyncio")?
                .attr("wait_for")?
                .kw(vec![s.get("coro")?], vec![("timeout", s.get("left")?)])?,
        )
        .await?,
    ));
    Ok(Flow::Next)
}

fn handle_emby_select_session(s: Scope) -> Body {
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    // У сервера есть другие Samsung за пределами дома. Их не выбираем даже
    // при отсутствии домашнего телевизора или при смене его session id.
    s.set("matches", {
        let source = s.get("sessions")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            if !(op(
                "eq",
                vec![
                    s.get("str")?
                        .call(vec![s.get("s")?.m("get", vec![v("InternalDeviceId")])?])?,
                    s.get("str")?
                        .call(vec![s.get("cfg")?.at(v("device_internal_id"))?])?,
                ],
            )?
            .truth()?
                && op(
                    "eq",
                    vec![
                        s.get("s")?
                            .m("get", vec![v("RemoteEndPoint"), v("")])?
                            .m("split", vec![v(":")])?
                            .at(v(0i64))?,
                        s.get("cfg")?.at(v("tv_ip"))?,
                    ],
                )?
                .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("s")?])?;
        }
        out
    })?;

    if op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("matches")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Err(error(s.get("RuntimeError")?.call(vec![v(
            "У телевизора несколько сеансов Emby. Перезапусти приложение на телевизоре.",
        )])?));
    }
    return Ok(Flow::Return({
        if s.get("matches")?.truth()? {
            s.get("matches")?.at(v(0i64))?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

async fn handle_emby_session(s: Scope, io: Events) -> Body {
    s.set("started", s.get("time")?.m("time", vec![])?)?;

    s.set("require_fresh", {
        if s.get("wake")?.truth()? {
            io.wait(s.get("self")?.m(
                "_within_budget",
                vec![
                    s.get("self")?.attr("tv")?.m("ensure_emby", vec![])?,
                    s.get("deadline")?,
                ],
            )?)
            .await?
        } else {
            v(false)
        }
    })?;

    s.set("launched", s.get("require_fresh")?)?;

    s.set("repaired", v(false))?;

    s.set("attempts", {
        if s.get("wake")?.truth()? {
            v(20i64)
        } else {
            v(1i64)
        }
    })?;

    for item in s.get("range")?.call(vec![s.get("attempts")?])?.items()? {
        s.set("attempt", item?)?;
        s.set(
            "result",
            s.get("self")?.m(
                "select_session",
                vec![
                    io.wait(s.get("self")?.m(
                        "_within_budget",
                        vec![
                                s.get("self")?
                                    .m("_request", vec![v("GET"), v("/Sessions")])?,
                                s.get("deadline")?,
                            ],
                    )?)
                    .await?,
                ],
            )?,
        )?;

        if s.get("result")?.truth()? {
            s.set(
                "fresh",
                op(
                    "ge",
                    vec![
                        s.get("self")?.m("_activity", vec![s.get("result")?])?,
                        op("sub", vec![s.get("started")?, v(1i64)])?,
                    ],
                )?,
            )?;

            s.set(
                "cfg",
                s.get("json")?.m(
                    "loads",
                    vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
                )?,
            )?;

            if ((!(s.get("require_fresh")?.truth()?) || s.get("fresh")?.truth()?)
                && op(
                    "ne",
                    vec![
                        s.get("result")?.m("get", vec![v("UserId")])?,
                        s.get("cfg")?.at(v("user_id"))?,
                    ],
                )?
                .truth()?)
            {
                return Err(error(s.get("RuntimeError")?.call(vec![v(
                    "В Emby на телевизоре выбери профиль tv, чтобы продолжить твой просмотр.",
                )])?));
            }
            if (s
                .get("result")?
                .m("get", vec![v("SupportsRemoteControl")])?
                .truth()?
                && (!(s.get("require_fresh")?.truth()?) || s.get("fresh")?.truth()?)
                && s.get("result")?.m("get", vec![v("Id")])?.truth()?)
            {
                return Ok(Flow::Return(s.get("result")?));
            }
            if (s.get("wake")?.truth()?
                && op("ge", vec![s.get("attempt")?, v(3i64)])?.truth()?
                && !(s.get("launched")?.truth()?)
                && !(s.get("repaired")?.truth()?)
                && !(s
                    .get("result")?
                    .m("get", vec![v("SupportsRemoteControl")])?
                    .truth()?))
            {
                s.set("repaired", v(true))?;

                // Only repair a client that was already open. After a cold launch
                // the stale server record must not trigger a DELETE on Samsung.
                s.set("started", s.get("time")?.m("time", vec![])?)?;

                s.set("require_fresh", v(true))?;

                match (match async {
                    let _ = io
                        .wait(s.get("self")?.m(
                            "_within_budget",
                            vec![
                                s.get("self")?.attr("tv")?.m("restart_emby", vec![])?,
                                s.get("deadline")?,
                            ],
                        )?)
                        .await?;
                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await
                {
                    Err(failure) if matches(&failure, s.get("httpx")?.attr("HTTPStatusError")?) => {
                        s.set("exc", exception(&failure))?;
                        (|| -> Body {
                            let _ = s.get("log")?.m(
                                "warning",
                                vec![
                                    v("Emby app restart rejected: HTTP %s; waiting for control"),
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
                                "warning",
                                vec![
                                    v("Emby app restart transport failed: %s; waiting for control"),
                                    s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                                ],
                            )?;
                            Ok(Flow::Next)
                        })()
                    }
                    Err(failure) if matches(&failure, s.get("asyncio")?.attr("TimeoutError")?) => {
                        (|| -> Body {
                            return Ok(Flow::Break);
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
            }
        }
        if op(
            "lt",
            vec![
                s.get("attempt")?,
                op("sub", vec![s.get("attempts")?, v(1i64)])?,
            ],
        )?
        .truth()?
        {
            s.set("delay", {
                if s.get("deadline")?.is(none()) {
                    v(1i64)
                } else {
                    s.get("min")?.call(vec![
                        v(1i64),
                        op(
                            "sub",
                            vec![s.get("deadline")?, s.get("time")?.m("monotonic", vec![])?],
                        )?,
                    ])?
                }
            })?;

            if op("le", vec![s.get("delay")?, v(0i64)])?.truth()? {
                break;
            }
            let _ = io
                .wait(s.get("asyncio")?.m("sleep", vec![s.get("delay")?])?)
                .await?;
        }
    }
    return Err(error(s.get("RuntimeError")?.call(vec![v(
        "Emby на телевизоре не подключился к управлению.",
    )])?));
    Ok(Flow::Next)
}

// Основы названия без падежного окончания у одного из слов.
//
// Эмби не склоняет названия: «Включи Гарри Поттера и философский камень»
// не находит фильм, пока не отсечь «-а» у слова в середине фразы.
// Пробуем только типичные окончания и слова не короче трёх букв основы.
fn handle_emby_title_stems(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        return Ok(Flow::Return(
            s.get("core")?.m("title_stems", vec![s.get("title")?])?,
        ));
    }
    s.set("words", s.get("title")?.m("split", vec![])?)?;

    s.set("stems", list(vec![])?)?;

    for item in s.get("enumerate")?.call(vec![s.get("words")?])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("index", part0)?;
            s.set("word", part1)?;
        }
        for item in tuple(vec![
            v("ой"),
            v("ей"),
            v("а"),
            v("я"),
            v("у"),
            v("ю"),
            v("ы"),
            v("и"),
        ])?
        .items()?
        {
            s.set("ending", item?)?;
            if (s
                .get("word")?
                .m("endswith", vec![s.get("ending")?])?
                .truth()?
                && op(
                    "ge",
                    vec![
                        op(
                            "sub",
                            vec![
                                s.get("len")?.call(vec![s.get("word")?])?,
                                s.get("len")?.call(vec![s.get("ending")?])?,
                            ],
                        )?,
                        v(3i64),
                    ],
                )?
                .truth()?)
            {
                s.set(
                    "variant",
                    v(" ").m(
                        "join",
                        vec![op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        s.get("words")?.at(slice(
                                            none(),
                                            s.get("index")?,
                                            none(),
                                        )?)?,
                                        list(vec![s.get("word")?.at(slice(
                                            none(),
                                            op(
                                                "neg",
                                                vec![s.get("len")?.call(vec![s.get("ending")?])?],
                                            )?,
                                            none(),
                                        )?)?])?,
                                    ],
                                )?,
                                s.get("words")?.at(slice(
                                    op("add", vec![s.get("index")?, v(1i64)])?,
                                    none(),
                                    none(),
                                )?)?,
                            ],
                        )?],
                    )?,
                )?;

                if (op("ne", vec![s.get("variant")?, s.get("title")?])?.truth()?
                    && !s.get("stems")?.has(s.get("variant")?)?)
                {
                    let _ = s.get("stems")?.m("append", vec![s.get("variant")?])?;
                }
                break;
            }
        }
    }
    Ok(Flow::Return(s.get("stems")?))
}

async fn handle_emby_title_fallback(s: Scope, io: Events) -> Body {
    if s.get("items")?.truth()? {
        return Ok(Flow::Return(s.get("items")?));
    }
    for item in s
        .get("self")?
        .m("_title_stems", vec![s.get("title")?])?
        .at(slice(none(), v(4i64), none())?)?
        .items()?
    {
        s.set("stem", item?)?;
        s.set(
            "data",
            io.wait(s.get("self")?.attr("_request")?.kw(
                vec![
                    v("GET"),
                    combine(vec![
                        v("/Users/"),
                        format_field(s.get("uid")?, "", v(""))?,
                        v("/Items"),
                    ])?,
                ],
                vec![(
                    "params",
                    dict(vec![
                        (v("SearchTerm"), s.get("stem")?),
                        (v("Recursive"), v("true")),
                        (v("IncludeItemTypes"), s.get("kind")?),
                        (v("Fields"), v("UserData,OriginalTitle,ProductionYear")),
                        (v("Limit"), v(100i64)),
                    ])?,
                )],
            )?)
            .await?,
        )?;

        if s.bind(
            "found",
            s.get("data")?.m("get", vec![v("Items"), list(vec![])?])?,
        )?
        .truth()?
        {
            return Ok(Flow::Return(s.get("found")?));
        }
    }
    Ok(Flow::Return(s.get("items")?))
}

async fn handle_emby_play_candidates(s: Scope, io: Events) -> Body {
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set(
        "year",
        s.get("re")?.m(
            "search",
            vec![v("\\s((?:19|20)\\d{2})(?: года)?$"), s.get("title")?],
        )?,
    )?;

    if s.get("year")?.truth()? {
        s.set(
            "title",
            s.get("title")?
                .at(slice(none(), s.get("year")?.m("start", vec![])?, none())?)?,
        )?;
    }
    s.set(
        "data",
        io.wait(s.get("self")?.attr("_request")?.kw(
            vec![
                v("GET"),
                combine(vec![
                    v("/Users/"),
                    format_field(s.get("cfg")?.at(v("user_id"))?, "", v(""))?,
                    v("/Items"),
                ])?,
            ],
            vec![(
                "params",
                dict(vec![
                    (v("SearchTerm"), s.get("title")?),
                    (v("Recursive"), v("true")),
                    (v("IncludeItemTypes"), s.get("kind")?),
                    (v("Fields"), v("UserData,OriginalTitle,ProductionYear")),
                    (v("Limit"), v(100i64)),
                ])?,
            )],
        )?)
        .await?,
    )?;

    s.set(
        "items",
        s.get("data")?.m("get", vec![v("Items"), list(vec![])?])?,
    )?;

    if !(s.get("exact_only")?.truth()?) {
        s.set(
            "items",
            io.wait(s.get("self")?.m(
                "_title_fallback",
                vec![
                    s.get("items")?,
                    s.get("cfg")?.at(v("user_id"))?,
                    s.get("title")?,
                    s.get("kind")?,
                ],
            )?)
            .await?,
        )?;
    }
    if s.get("year")?.truth()? {
        s.set("items", {
            let source = s.get("items")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("x", item?)?;
                if !(op(
                    "eq",
                    vec![
                        s.get("x")?.m("get", vec![v("ProductionYear")])?,
                        s.get("int")?.call(vec![s.get("year")?.at(v(1i64))?])?,
                    ],
                )?
                .truth()?)
                {
                    continue;
                }
                out.m("append", vec![s.get("x")?])?;
            }
            out
        })?;
    }
    s.set("exact", {
        let source = s.get("items")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("x", item?)?;
            if !(op(
                "eq",
                vec![
                    s.get("normal")?.call(vec![s.get("x")?.at(v("Name"))?])?,
                    s.get("title")?,
                ],
            )?
            .truth()?
                || op(
                    "eq",
                    vec![
                        s.get("normal")?.call(vec![{
                            let value = s.get("x")?.m("get", vec![v("OriginalTitle")])?;
                            if value.truth()? { value } else { v("") }
                        }])?,
                        s.get("title")?,
                    ],
                )?
                .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("x")?])?;
        }
        out
    })?;

    if (s.get("exact_only")?.truth()? && !(s.get("exact")?.truth()?)) {
        // Падежная форма: точный поиск пуст или мимо. Принимаем только
        // точное совпадение с основой слова — подстрочные догадки не в счёт.
        for item in s
            .get("self")?
            .m("_title_stems", vec![s.get("title")?])?
            .at(slice(none(), v(4i64), none())?)?
            .items()?
        {
            s.set("stem", item?)?;
            s.set(
                "data",
                io.wait(s.get("self")?.attr("_request")?.kw(
                    vec![
                        v("GET"),
                        combine(vec![
                            v("/Users/"),
                            format_field(s.get("cfg")?.at(v("user_id"))?, "", v(""))?,
                            v("/Items"),
                        ])?,
                    ],
                    vec![(
                        "params",
                        dict(vec![
                            (v("SearchTerm"), s.get("stem")?),
                            (v("Recursive"), v("true")),
                            (v("IncludeItemTypes"), s.get("kind")?),
                            (v("Fields"), v("UserData,OriginalTitle,ProductionYear")),
                            (v("Limit"), v(100i64)),
                        ])?,
                    )],
                )?)
                .await?,
            )?;

            s.set(
                "found",
                s.get("data")?.m("get", vec![v("Items"), list(vec![])?])?,
            )?;

            if s.get("year")?.truth()? {
                s.set("found", {
                    let source = s.get("found")?;
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        s.set("x", item?)?;
                        if !(op(
                            "eq",
                            vec![
                                s.get("x")?.m("get", vec![v("ProductionYear")])?,
                                s.get("int")?.call(vec![s.get("year")?.at(v(1i64))?])?,
                            ],
                        )?
                        .truth()?)
                        {
                            continue;
                        }
                        out.m("append", vec![s.get("x")?])?;
                    }
                    out
                })?;
            }
            s.set("exact", {
                let source = s.get("found")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("x", item?)?;
                    if !(op(
                        "eq",
                        vec![
                            s.get("normal")?.call(vec![s.get("x")?.at(v("Name"))?])?,
                            s.get("stem")?,
                        ],
                    )?
                    .truth()?
                        || op(
                            "eq",
                            vec![
                                s.get("normal")?.call(vec![{
                                    let value = s.get("x")?.m("get", vec![v("OriginalTitle")])?;
                                    if value.truth()? { value } else { v("") }
                                }])?,
                                s.get("stem")?,
                            ],
                        )?
                        .truth()?)
                    {
                        continue;
                    }
                    out.m("append", vec![s.get("x")?])?;
                }
                out
            })?;

            if s.get("exact")?.truth()? {
                break;
            }
        }
    }
    return Ok(Flow::Return({
        if s.get("exact_only")?.truth()? {
            s.get("exact")?
        } else {
            {
                let value = s.get("exact")?;
                if value.truth()? {
                    value
                } else {
                    s.get("items")?
                }
            }
        }
    }));
    Ok(Flow::Next)
}

// Resolve bare playback titles without using partial matches to select a domain.
async fn handle_emby_exact_playback_titles(s: Scope, io: Events) -> Body {
    s.set(
        "items",
        io.wait(s.get("self")?.attr("_play_candidates")?.kw(
            vec![s.get("title")?, v("Movie,Series")],
            vec![("exact_only", v(true))],
        )?)
        .await?,
    )?;

    if (!(s.get("items")?.truth()?)
        && s.bind(
            "first",
            s.get("re")?.m(
                "fullmatch",
                vec![v("(?:первый|первую часть) (.+)"), s.get("title")?],
            )?,
        )?
        .truth()?)
    {
        s.set(
            "items",
            io.wait(s.get("self")?.attr("_play_candidates")?.kw(
                vec![s.get("first")?.at(v(1i64))?, v("Movie")],
                vec![("exact_only", v(true))],
            )?)
            .await?,
        )?;
    }
    return Ok(Flow::Return({
        let source = s.get("items")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("item", item?)?;
            if !(tuple(vec![v("Movie"), v("Series")])?
                .has(s.get("item")?.m("get", vec![v("Type")])?)?
                && s.get("item")?.m("get", vec![v("Id")])?.truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("item")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

// Recognize one show stored as separate Emby entries, one owner per season.
async fn handle_emby_split_series(s: Scope, io: Events) -> Body {
    if !({
        let left = v(2i64);
        let right = s.get("len")?.call(vec![s.get("series")?])?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(8i64);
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
    s.set("first", s.get("series")?.at(v(0i64))?)?;

    s.set(
        "name",
        s.get("normal")?.call(vec![{
            let value = s.get("first")?.m("get", vec![v("Name")])?;
            if value.truth()? { value } else { v("") }
        }])?,
    )?;

    s.set(
        "original",
        s.get("normal")?.call(vec![{
            let value = s.get("first")?.m("get", vec![v("OriginalTitle")])?;
            if value.truth()? { value } else { v("") }
        }])?,
    )?;

    s.set("year", s.get("first")?.m("get", vec![v("ProductionYear")])?)?;

    s.set(
        "term",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\s(?:19|20)\\d{2}(?: года)?$"),
                v(""),
                s.get("normal")?.call(vec![s.get("title")?])?,
            ],
        )?,
    )?;

    s.set("names", set(vec![s.get("term")?])?)?;

    if s.get("re")?
        .m("search", vec![v("[а-я]{4,}[иыу]$"), s.get("term")?])?
        .truth()?
    {
        let _ = s.get("names")?.m(
            "update",
            vec![set(vec![
                op(
                    "add",
                    vec![
                        s.get("term")?
                            .at(slice(none(), op("neg", vec![v(1i64)])?, none())?)?,
                        v("а"),
                    ],
                )?,
                op(
                    "add",
                    vec![
                        s.get("term")?
                            .at(slice(none(), op("neg", vec![v(1i64)])?, none())?)?,
                        v("я"),
                    ],
                )?,
            ])?],
        )?;
    }
    if (!(s.get("name")?.truth()?)
        || !(s.get("original")?.truth()?)
        || !(s.get("year")?.truth()?)
        || !(s
            .get("names")?
            .m(
                "intersection",
                vec![set(vec![s.get("name")?, s.get("original")?])?],
            )?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("series")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("s", item?)?;
                    io.emit({
                        let value = op(
                            "ne",
                            vec![s.get("s")?.m("get", vec![v("Type")])?, v("Series")],
                        )?;
                        if value.truth()? {
                            value
                        } else {
                            {
                                let value = v(!(s.get("s")?.m("get", vec![v("Id")])?.truth()?));
                                if value.truth()? {
                                    value
                                } else {
                                    {
                                        let value = op(
                                            "ne",
                                            vec![
                                                s.get("s")?.m("get", vec![v("ProductionYear")])?,
                                                s.get("year")?,
                                            ],
                                        )?;
                                        if value.truth()? {
                                            value
                                        } else {
                                            {
                                                let value = op(
                                                    "ne",
                                                    vec![
                                                        s.get("normal")?.call(vec![{
                                                            let value = s
                                                                .get("s")?
                                                                .m("get", vec![v("Name")])?;
                                                            if value.truth()? {
                                                                value
                                                            } else {
                                                                v("")
                                                            }
                                                        }])?,
                                                        s.get("name")?,
                                                    ],
                                                )?;
                                                if value.truth()? {
                                                    value
                                                } else {
                                                    op(
                                                        "ne",
                                                        vec![
                                                            s.get("normal")?.call(vec![{
                                                                let value = s.get("s")?.m(
                                                                    "get",
                                                                    vec![v("OriginalTitle")],
                                                                )?;
                                                                if value.truth()? {
                                                                    value
                                                                } else {
                                                                    v("")
                                                                }
                                                            }])?,
                                                            s.get("original")?,
                                                        ],
                                                    )?
                                                }
                                            }
                                        }
                                    }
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
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    if op(
        "ne",
        vec![
            s.get("len")?.call(vec![{
                let source = s.get("series")?;
                let s = s.child()?;
                let out = set(vec![])?;
                for item in source.items()? {
                    s.set("s", item?)?;
                    out.m("add", vec![s.get("s")?.at(v("Id"))?])?;
                }
                out
            }])?,
            s.get("len")?.call(vec![s.get("series")?])?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1] = tuple(vec![dict(vec![])?, list(vec![])?])?.unpack()?;
        s.set("owners", part0)?;
        s.set("episodes", part1)?;
    }
    {
        let manager = s.get("asyncio")?.m(
            "timeout",
            vec![s.get("self")?.attr("SEASON_EPISODES_BUDGET")?],
        )?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            for item in s.get("series")?.items()? {
                s.set("part", item?)?;
                s.set(
                    "data",
                    io.wait(s.get("self")?.attr("_request")?.kw(
                        vec![
                            v("GET"),
                            combine(vec![
                                v("/Shows/"),
                                format_field(s.get("part")?.at(v("Id"))?, "", v(""))?,
                                v("/Episodes"),
                            ])?,
                        ],
                        vec![(
                            "params",
                            dict(vec![
                                (v("UserId"), s.get("uid")?),
                                (v("IsMissing"), v("false")),
                                (v("IsVirtualUnaired"), v("false")),
                                (v("IsPlaceHolder"), v("false")),
                                (v("EnableUserData"), v("false")),
                            ])?,
                        )],
                    )?)
                    .await?,
                )?;

                s.set("rows", {
                    if s.get("isinstance")?
                        .call(vec![s.get("data")?, s.get("dict")?])?
                        .truth()?
                    {
                        s.get("data")?.m("get", vec![v("Items")])?
                    } else {
                        none()
                    }
                })?;

                if (!(s
                    .get("isinstance")?
                    .call(vec![s.get("rows")?, s.get("list")?])?
                    .truth()?)
                    || op(
                        "ne",
                        vec![
                            s.get("data")?.m(
                                "get",
                                vec![
                                    v("TotalRecordCount"),
                                    s.get("len")?.call(vec![s.get("rows")?])?,
                                ],
                            )?,
                            s.get("len")?.call(vec![s.get("rows")?])?,
                        ],
                    )?
                    .truth()?)
                {
                    return Err(error(
                        s.get("ValueError")?
                            .call(vec![v("Incomplete episode catalogue")])?,
                    ));
                }
                s.set("seasons", s.get("set")?.call(vec![])?)?;

                for item in s.get("rows")?.items()? {
                    s.set("row", item?)?;
                    if !(s
                        .get("isinstance")?
                        .call(vec![s.get("row")?, s.get("dict")?])?
                        .truth()?)
                    {
                        return Err(error(
                            s.get("ValueError")?
                                .call(vec![v("Invalid episode metadata")])?,
                        ));
                    }
                    if s.get("any")?
                        .call(vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = tuple(vec![
                                v("IsVirtualItem"),
                                v("IsMissing"),
                                v("IsVirtualUnaired"),
                                v("IsPlaceHolder"),
                            ])?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("k", item?)?;
                                    io.emit(s.get("row")?.m("get", vec![s.get("k")?])?).await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }])?
                        .truth()?
                    {
                        continue;
                    }
                    s.set(
                        "season",
                        s.get("row")?.m("get", vec![v("ParentIndexNumber")])?,
                    )?;

                    if (!s
                        .get("type")?
                        .call(vec![s.get("season")?])?
                        .is(s.get("int")?)
                        || !s
                            .get("type")?
                            .call(vec![s.get("row")?.m("get", vec![v("IndexNumber")])?])?
                            .is(s.get("int")?)
                        || op(
                            "ne",
                            vec![
                                s.get("row")?.m("get", vec![v("Type"), v("Episode")])?,
                                v("Episode"),
                            ],
                        )?
                        .truth()?
                        || !(s.get("row")?.m("get", vec![v("Id")])?.truth()?)
                        || op(
                            "ne",
                            vec![
                                s.get("row")?
                                    .m("get", vec![v("SeriesId"), s.get("part")?.at(v("Id"))?])?,
                                s.get("part")?.at(v("Id"))?,
                            ],
                        )?
                        .truth()?)
                    {
                        return Err(error(
                            s.get("ValueError")?
                                .call(vec![v("Incomplete episode numbering")])?,
                        ));
                    }
                    let _ = s.get("episodes")?.m("append", vec![s.get("row")?])?;
                    if op("gt", vec![s.get("season")?, v(0i64)])?.truth()? {
                        let _ = s.get("seasons")?.m("add", vec![s.get("season")?])?;
                    }
                }
                if (!(s.get("seasons")?.truth()?)
                    || s.get("seasons")?
                        .m("intersection", vec![s.get("owners")?])?
                        .truth()?)
                {
                    return Ok(Flow::Return(none()));
                }
                let _ = s.get("owners")?.m(
                    "update",
                    vec![
                        s.get("dict")?
                            .m("fromkeys", vec![s.get("seasons")?, s.get("part")?])?,
                    ],
                )?;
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
    return Ok(Flow::Return(tuple(vec![
        s.get("owners")?,
        s.get("episodes")?,
    ])?));
    Ok(Flow::Next)
}

fn handle_emby_ask_season(s: Scope) -> Body {
    {
        let value = list(vec![])?;
        s.get("self")?.field("last_choices", value)?;
    }
    {
        let value = dict(vec![
            (v("Name"), s.get("name")?),
            (v("UserId"), s.get("uid")?),
            (v("SeasonOptions"), s.get("options")?),
        ])?;
        s.get("self")?.field("last_series", value)?;
    }
    s.set(
        "numbers",
        v(", ").m(
            "join",
            vec![s.get("map")?.call(vec![
                s.get("str")?,
                s.get("sorted")?.call(vec![s.get("options")?])?,
            ])?],
        )?,
    )?;

    s.set("which", {
        if op("gt", vec![s.get("episode")?, v(0i64)])?.truth()? {
            combine(vec![
                v("Серия "),
                format_field(s.get("episode")?, "", v(""))?,
            ])?
        } else {
            v("Последняя серия")
        }
    })?;

    return Ok(Flow::Return(combine(vec![
        format_field(s.get("which")?, "", v(""))?,
        v(" «"),
        format_field(s.get("name")?, "", v(""))?,
        v("» есть в сезонах "),
        format_field(s.get("numbers")?, "", v(""))?,
        v(". Какой сезон включить?"),
    ])?));
    Ok(Flow::Next)
}

async fn handle_emby_find(s: Scope, io: Events) -> Body {
    {
        let value = list(vec![])?;
        s.get("self")?.field("last_choices", value)?;
    }
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set(
        "candidates",
        io.wait(
            s.get("self")?
                .m("_play_candidates", vec![s.get("title")?, s.get("kind")?])?,
        )
        .await?,
    )?;

    if (!(s.get("candidates")?.truth()?)
        && tuple(vec![v("Movie"), v("Movie,Series")])?.has(s.get("kind")?)?)
    {
        if s.bind(
            "first",
            s.get("re")?.m(
                "fullmatch",
                vec![v("(?:первый|первую часть) (.+)"), s.get("title")?],
            )?,
        )?
        .truth()?
        {
            s.set(
                "candidates",
                io.wait(s.get("self")?.attr("_play_candidates")?.kw(
                    vec![s.get("first")?.at(v(1i64))?, v("Movie")],
                    vec![("exact_only", v(true))],
                )?)
                .await?,
            )?;
        }
    }
    if !(s.get("candidates")?.truth()?) {
        return Ok(Flow::Return(combine(vec![
            v("В твоей библиотеке не нашла «"),
            format_field(s.get("title")?, "", v(""))?,
            v("»."),
        ])?));
    }
    if (op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("candidates")?])?, v(1i64)],
    )?
    .truth()?
        && s.get("selector")?.truth()?
        && tuple(vec![v("episode"), v("season")])?.has(s.get("selector")?.attr("action")?)?)
    {
        if s.bind(
            "parts",
            io.wait(s.get("self")?.m(
                "_split_series",
                vec![
                    s.get("title")?,
                    s.get("candidates")?,
                    s.get("cfg")?.at(v("user_id"))?,
                ],
            )?)
            .await?,
        )?
        .truth()?
        {
            {
                let [part0, part1] = s.get("parts")?.unpack()?;
                s.set("owners", part0)?;
                s.set("rows", part1)?;
            }
            s.set("season", {
                if op(
                    "eq",
                    vec![
                        s.get("selector")?.attr("season")?,
                        op("neg", vec![v(1i64)])?,
                    ],
                )?
                .truth()?
                {
                    s.get("max")?.call(vec![s.get("owners")?])?
                } else {
                    s.get("selector")?.attr("season")?
                }
            })?;

            if !(s.get("season")?.truth()?) {
                s.set("options", {
                    let source = s.get("rows")?;
                    let s = s.child()?;
                    let out = dict(vec![])?;
                    for item in source.items()? {
                        s.set("ep", item?)?;
                        if !(op(
                            "gt",
                            vec![s.get("ep")?.at(v("ParentIndexNumber"))?, v(0i64)],
                        )?
                        .truth()?
                            && (op(
                                "eq",
                                vec![
                                    s.get("selector")?.attr("episode")?,
                                    op("neg", vec![v(1i64)])?,
                                ],
                            )?
                            .truth()?
                                || op(
                                    "eq",
                                    vec![
                                        s.get("ep")?.at(v("IndexNumber"))?,
                                        s.get("selector")?.attr("episode")?,
                                    ],
                                )?
                                .truth()?))
                        {
                            continue;
                        }
                        out.put(
                            s.get("ep")?.at(v("ParentIndexNumber"))?,
                            s.get("owners")?
                                .at(s.get("ep")?.at(v("ParentIndexNumber"))?)?
                                .at(v("Id"))?,
                        )?;
                    }
                    out
                })?;

                if op(
                    "gt",
                    vec![s.get("len")?.call(vec![s.get("options")?])?, v(1i64)],
                )?
                .truth()?
                {
                    return Ok(Flow::Return(s.get("self")?.m(
                        "_ask_season",
                        vec![
                            s.get("candidates")?.at(v(0i64))?.at(v("Name"))?,
                            s.get("cfg")?.at(v("user_id"))?,
                            s.get("selector")?.attr("episode")?,
                            s.get("options")?,
                        ],
                    )?));
                }
                s.set(
                    "season",
                    s.get("next")?
                        .call(vec![s.get("iter")?.call(vec![s.get("options")?])?, v(0i64)])?,
                )?;
            }
            return Ok(Flow::Return({
                let value = s.get("owners")?.m("get", vec![s.get("season")?])?;
                if value.truth()? {
                    value
                } else {
                    v("Этой серии или сезона нет в библиотеке.")
                }
            }));
        }
    }
    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("candidates")?])?, v(1i64)],
    )?
    .truth()?
    {
        {
            let value = {
                let source = s.get("candidates")?.at(slice(none(), v(4i64), none())?)?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("x", item?)?;
                    out.m(
                        "append",
                        vec![{
                            let source =
                                tuple(vec![v("Id"), v("Name"), v("Type"), v("ProductionYear")])?;
                            let s = s.child()?;
                            let out = dict(vec![])?;
                            for item in source.items()? {
                                s.set("k", item?)?;
                                if !(s.get("x")?.has(s.get("k")?)?) {
                                    continue;
                                }
                                out.put(s.get("k")?, s.get("x")?.at(s.get("k")?)?)?;
                            }
                            out
                        }],
                    )?;
                }
                out
            };
            s.get("self")?.field("last_choices", value)?;
        }
        s.set(
            "choices",
            v(", ").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("candidates")?.at(slice(none(), v(4i64), none())?)?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("x", item?)?;
                            io.emit(op(
                                "add",
                                vec![s.get("x")?.at(v("Name"))?, {
                                    if s.get("x")?.m("get", vec![v("ProductionYear")])?.truth()? {
                                        combine(vec![
                                            v(" "),
                                            format_field(
                                                s.get("x")?.at(v("ProductionYear"))?,
                                                "",
                                                v(""),
                                            )?,
                                            v(" года"),
                                        ])?
                                    } else {
                                        v("")
                                    }
                                }],
                            )?)
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?,
        )?;

        return Ok(Flow::Return(combine(vec![
            v("Нашла несколько вариантов: "),
            format_field(s.get("choices")?, "", v(""))?,
            v(". Уточни полное название."),
        ])?));
    }
    if (op("eq", vec![s.get("kind")?, v("Series")])?.truth()?
        || op(
            "eq",
            vec![
                s.get("candidates")?
                    .at(v(0i64))?
                    .m("get", vec![v("Type")])?,
                v("Series"),
            ],
        )?
        .truth()?)
    {
        {
            let value = {
                let map = dict(vec![])?;
                map.m("update", vec![s.get("candidates")?.at(v(0i64))?])?;
                map.put(v("Type"), v("Series"))?;
                map.put(v("UserId"), s.get("cfg")?.at(v("user_id"))?)?;
                map
            };
            s.get("self")?.field("last_series", value)?;
        }
    }
    Ok(Flow::Return(s.get("candidates")?.at(v(0i64))?))
}

// Поиск каталога только для чтения: ничего не включает и не меняет.
async fn handle_emby_search(s: Scope, io: Events) -> Body {
    if (s.get("command")?.attr("season")?.truth()? || s.get("command")?.attr("episode")?.truth()?) {
        return Ok(Flow::Return(
            io.wait(
                s.get("self")?
                    .m("_search_episode", vec![s.get("command")?])?,
            )
            .await?,
        ));
    }
    s.set("title", s.get("command")?.attr("title")?)?;

    s.set(
        "year",
        s.get("re")?.m(
            "search",
            vec![v("\\s((?:19|20)\\d{2})(?: года)?$"), s.get("title")?],
        )?,
    )?;

    s.set(
        "term",
        {
            if s.get("year")?.truth()? {
                s.get("title")?
                    .at(slice(none(), s.get("year")?.m("start", vec![])?, none())?)?
            } else {
                s.get("title")?
            }
        }
        .m("strip", vec![])?,
    )?;

    if !(s.get("term")?.truth()?) {
        return Ok(Flow::Return(v(
            "Назови фильм или сериал, который поискать.",
        )));
    }
    {
        let value = list(vec![])?;
        s.get("self")?.field("last_choices", value)?;
    }
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set(
        "data",
        io.wait(s.get("self")?.attr("_request")?.kw(
            vec![
                v("GET"),
                combine(vec![
                    v("/Users/"),
                    format_field(s.get("cfg")?.at(v("user_id"))?, "", v(""))?,
                    v("/Items"),
                ])?,
            ],
            vec![(
                "params",
                dict(vec![
                    (v("SearchTerm"), s.get("term")?),
                    (v("Recursive"), v("true")),
                    (v("IncludeItemTypes"), {
                        let value = s.get("command")?.attr("kind")?;
                        if value.truth()? {
                            value
                        } else {
                            v("Movie,Series")
                        }
                    }),
                    (v("Fields"), v("ProductionYear")),
                    (v("Limit"), v(10i64)),
                ])?,
            )],
        )?)
        .await?,
    )?;

    s.set(
        "items",
        s.get("data")?.m("get", vec![v("Items"), list(vec![])?])?,
    )?;

    if s.get("year")?.truth()? {
        s.set("items", {
            let source = s.get("items")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("x", item?)?;
                if !(op(
                    "eq",
                    vec![
                        s.get("x")?.m("get", vec![v("ProductionYear")])?,
                        s.get("int")?
                            .call(vec![s.get("year")?.m("group", vec![v(1i64)])?])?,
                    ],
                )?
                .truth()?)
                {
                    continue;
                }
                out.m("append", vec![s.get("x")?])?;
            }
            out
        })?;
    }
    s.set(
        "items",
        s.get("items")?.at(slice(none(), v(3i64), none())?)?,
    )?;

    if (op(
        "eq",
        vec![s.get("len")?.call(vec![s.get("items")?])?, v(1i64)],
    )?
    .truth()?
        && op(
            "eq",
            vec![
                s.get("items")?.at(v(0i64))?.m("get", vec![v("Type")])?,
                v("Series"),
            ],
        )?
        .truth()?)
    {
        {
            let value = {
                let map = dict(vec![])?;
                map.m("update", vec![s.get("items")?.at(v(0i64))?])?;
                map.put(v("UserId"), s.get("cfg")?.at(v("user_id"))?)?;
                map
            };
            s.get("self")?.field("last_series", value)?;
        }
    }
    {
        let value = {
            let source = s.get("items")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("x", item?)?;
                out.m(
                    "append",
                    vec![{
                        let source =
                            tuple(vec![v("Id"), v("Name"), v("Type"), v("ProductionYear")])?;
                        let s = s.child()?;
                        let out = dict(vec![])?;
                        for item in source.items()? {
                            s.set("k", item?)?;
                            if !(s.get("x")?.has(s.get("k")?)?) {
                                continue;
                            }
                            out.put(s.get("k")?, s.get("x")?.at(s.get("k")?)?)?;
                        }
                        out
                    }],
                )?;
            }
            out
        };
        s.get("self")?.field("last_choices", value)?;
    }
    if !(s.get("items")?.truth()?) {
        return Ok(Flow::Return(combine(vec![
            v("В Эмби ничего не нашлось по запросу «"),
            format_field(s.get("term")?, "", v(""))?,
            v("». Поиск идёт по названию, по сюжету не искала — назови точнее."),
        ])?));
    }
    s.set("parts", list(vec![])?)?;

    for item in s
        .get("enumerate")?
        .call(vec![s.get("items")?, v(1i64)])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("x", part1)?;
        }
        s.set("year_label", {
            if s.get("x")?.m("get", vec![v("ProductionYear")])?.truth()? {
                combine(vec![
                    v(" ("),
                    format_field(s.get("x")?.at(v("ProductionYear"))?, "", v(""))?,
                    v(")"),
                ])?
            } else {
                v("")
            }
        })?;

        s.set(
            "kind",
            dict(vec![
                (v("Movie"), v("фильм")),
                (v("Series"), v("сериал")),
                (v("Episode"), v("серия")),
            ])?
            .m("get", vec![s.get("x")?.m("get", vec![v("Type")])?, v("")])?,
        )?;

        let _ = s.get("parts")?.m(
            "append",
            vec![op(
                "add",
                vec![
                    combine(vec![
                        format_field(s.get("i")?, "", v(""))?,
                        v(") "),
                        format_field(
                            {
                                let value = s.get("x")?.m("get", vec![v("Name")])?;
                                if value.truth()? {
                                    value
                                } else {
                                    v("без названия")
                                }
                            },
                            "",
                            v(""),
                        )?,
                        format_field(s.get("year_label")?, "", v(""))?,
                    ])?,
                    {
                        if s.get("kind")?.truth()? {
                            combine(vec![v(", "), format_field(s.get("kind")?, "", v(""))?])?
                        } else {
                            v("")
                        }
                    },
                ],
            )?],
        )?;
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![v("Нашла: "), v("; ").m("join", vec![s.get("parts")?])?],
            )?,
            v(". Что включить — скажи номер или название?"),
        ],
    )?));
    Ok(Flow::Next)
}

// Проверка каталога без смены сессии, включения или нового выбора.
async fn handle_emby_inspect_episode(s: Scope, io: Events) -> Body {
    match (match async {
        {
            let manager = s.get("asyncio")?.m(
                "timeout",
                vec![s.get("self")?.attr("SEASON_EPISODES_BUDGET")?],
            )?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                return Ok(Flow::Return(
                    io.wait(s.get("self")?.attr("_search_episode")?.kw(
                        vec![s.get("command")?],
                        vec![("availability_only", v(true))],
                    )?)
                    .await?,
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
                    s.get("OSError")?,
                    s.get("ValueError")?,
                    s.get("KeyError")?,
                    s.get("TypeError")?,
                    s.get("httpx")?.attr("HTTPError")?,
                    s.get("TimeoutError")?,
                ])?,
            ) =>
        {
            (|| -> Body {
                return Ok(Flow::Return(v(
                    "Не удалось проверить каталог Emby. Это не значит, что серии нет.",
                )));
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

fn handle_emby_numbered_season_episodes(s: Scope) -> Body {
    // Keep the season filter local as well: some servers may ignore query filters.
    s.set("available", {
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            if !(op(
                "eq",
                vec![
                    s.get("r")?.m("get", vec![v("Type"), v("Episode")])?,
                    v("Episode"),
                ],
            )?
            .truth()?
                && !(s
                    .get("any")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = tuple(vec![
                            v("IsVirtualItem"),
                            v("IsMissing"),
                            v("IsVirtualUnaired"),
                            v("IsPlaceHolder"),
                        ])?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("k", item?)?;
                                io.emit(s.get("r")?.m("get", vec![s.get("k")?])?).await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }])?
                    .truth()?))
            {
                continue;
            }
            out.m("append", vec![s.get("r")?])?;
        }
        out
    })?;

    if s.get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("available")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("r", item?)?;
                    io.emit(v(!s
                        .get("type")?
                        .call(vec![s.get("r")?.m("get", vec![v("ParentIndexNumber")])?])?
                        .is(s.get("int")?)))
                        .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?
        .truth()?
    {
        return Ok(Flow::Return(combine(vec![
            v("Не удалось получить полный список: у некоторых записей «"),
            format_field(s.get("name")?, "", v(""))?,
            v("» в Emby не указан сезон."),
        ])?));
    }
    s.set("actual", {
        let source = s.get("available")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            if !(op(
                "eq",
                vec![s.get("r")?.at(v("ParentIndexNumber"))?, s.get("season")?],
            )?
            .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("r")?])?;
        }
        out
    })?;

    if !(s.get("actual")?.truth()?) {
        return Ok(Flow::Return(combine(vec![
            v("В каталоге Emby не нашла доступных серий "),
            format_field(s.get("season")?, "", v(""))?,
            v(" сезона «"),
            format_field(s.get("name")?, "", v(""))?,
            v("»."),
        ])?));
    }
    s.set(
        "numbers",
        s.get("sorted")?.call(vec![{
            let source = s.get("actual")?;
            let s = s.child()?;
            let out = set(vec![])?;
            for item in source.items()? {
                s.set("r", item?)?;
                if !(s
                    .get("type")?
                    .call(vec![s.get("r")?.m("get", vec![v("IndexNumber")])?])?
                    .is(s.get("int")?)
                    && op("gt", vec![s.get("r")?.at(v("IndexNumber"))?, v(0i64)])?.truth()?)
                {
                    continue;
                }
                out.m("add", vec![s.get("r")?.at(v("IndexNumber"))?])?;
            }
            out
        }])?,
    )?;

    if !(s.get("numbers")?.truth()?) {
        return Ok(Flow::Return(combine(vec![
            v("В "),
            format_field(s.get("season")?, "", v(""))?,
            v(" сезоне «"),
            format_field(s.get("name")?, "", v(""))?,
            v("» есть записи в Emby, но номера серий не указаны."),
        ])?));
    }
    s.set("ranges", list(vec![])?)?;

    {
        let value = s.get("numbers")?.at(v(0i64))?;
        s.set("start", value.clone())?;
        s.set("end", value.clone())?;
    }
    for item in s
        .get("numbers")?
        .at(slice(v(1i64), none(), none())?)?
        .items()?
    {
        s.set("num", item?)?;
        if op(
            "eq",
            vec![s.get("num")?, op("add", vec![s.get("end")?, v(1i64)])?],
        )?
        .truth()?
        {
            s.set("end", s.get("num")?)?;

            continue;
        }
        let _ = s.get("ranges")?.m(
            "append",
            vec![{
                if op("eq", vec![s.get("start")?, s.get("end")?])?.truth()? {
                    s.get("str")?.call(vec![s.get("start")?])?
                } else {
                    combine(vec![
                        format_field(s.get("start")?, "", v(""))?,
                        v("–"),
                        format_field(s.get("end")?, "", v(""))?,
                    ])?
                }
            }],
        )?;
        {
            let value = s.get("num")?;
            s.set("start", value.clone())?;
            s.set("end", value.clone())?;
        }
    }
    let _ = s.get("ranges")?.m(
        "append",
        vec![{
            if op("eq", vec![s.get("start")?, s.get("end")?])?.truth()? {
                s.get("str")?.call(vec![s.get("start")?])?
            } else {
                combine(vec![
                    format_field(s.get("start")?, "", v(""))?,
                    v("–"),
                    format_field(s.get("end")?, "", v(""))?,
                ])?
            }
        }],
    )?;
    s.set(
        "listing",
        v(", ").m(
            "join",
            vec![s.get("ranges")?.at(slice(none(), v(12i64), none())?)?],
        )?,
    )?;

    if op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("ranges")?])?, v(12i64)],
    )?
    .truth()?
    {
        s.set(
            "listing",
            op("iadd", vec![s.get("listing")?, v(" и другие")])?,
        )?;
    }
    s.set("details", {
        if s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("actual")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("r", item?)?;
                        io.emit({
                            let value = v(!s
                                .get("type")?
                                .call(vec![s.get("r")?.m("get", vec![v("IndexNumber")])?])?
                                .is(s.get("int")?));
                            if value.truth()? {
                                value
                            } else {
                                op("le", vec![s.get("r")?.at(v("IndexNumber"))?, v(0i64)])?
                            }
                        })
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
        {
            v(" Есть записи без номера.")
        } else {
            v("")
        }
    })?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            combine(vec![
                format_field(s.get("season")?, "", v(""))?,
                v(" сезон «"),
                format_field(s.get("name")?, "", v(""))?,
                v("» в каталоге Emby: "),
                format_field(s.get("len")?.call(vec![s.get("numbers")?])?, "", v(""))?,
                v(" "),
                format_field(
                    s.get("_series_word")?
                        .call(vec![s.get("len")?.call(vec![s.get("numbers")?])?])?,
                    "",
                    v(""),
                )?,
                v(" с номером. Номера: "),
                format_field(s.get("listing")?, "", v(""))?,
                v("."),
            ])?,
            s.get("details")?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_emby_search_episode_collect(s: Scope) -> Body {
    for item in s.get("rows")?.items()? {
        s.set("row", item?)?;
        if (!(s
            .get("isinstance")?
            .call(vec![s.get("row")?, s.get("dict")?])?
            .truth()?)
            || !(s.get("row")?.m("get", vec![v("Id")])?.truth()?)
            || op(
                "ne",
                vec![s.get("row")?.m("get", vec![v("Type")])?, v("Series")],
            )?
            .truth()?)
        {
            continue;
        }
        if (s.get("year")?.truth()?
            && op(
                "ne",
                vec![
                    s.get("row")?.m("get", vec![v("ProductionYear")])?,
                    s.get("int")?.call(vec![s.get("year")?.at(v(1i64))?])?,
                ],
            )?
            .truth()?)
        {
            continue;
        }
        if s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = tuple(vec![v("Name"), v("OriginalTitle")])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("k", item?)?;
                        io.emit(v(s.get("names")?.has(s.get("normal")?.call(vec![{
                            let value = s.get("row")?.m("get", vec![s.get("k")?])?;
                            if value.truth()? { value } else { v("") }
                        }])?)?))
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
        {
            {
                let value = s.get("row")?;
                s.get("seen")?.put(s.get("row")?.at(v("Id"))?, value)?;
            }
        }
    }
    Ok(Flow::Next)
}

// Точная пара сезон/серия по локальному каталогу: только чтение, без запуска.
//
// Нумерация берётся из ParentIndexNumber/IndexNumber, а не из цифр в названии:
// внешняя нумерация дубляжа может не совпадать с каталогом Emby.
async fn handle_emby_search_episode(s: Scope, io: Events) -> Body {
    s.set("term", s.get("command")?.attr("title")?)?;

    s.set(
        "year",
        s.get("re")?.m(
            "search",
            vec![v("\\s((?:19|20)\\d{2})(?: года)?$"), s.get("term")?],
        )?,
    )?;

    if s.get("year")?.truth()? {
        s.set(
            "term",
            s.get("term")?
                .at(slice(none(), s.get("year")?.m("start", vec![])?, none())?)?
                .m("strip", vec![])?,
        )?;
    }
    s.set("season_list", {
        let value = s.get("availability_only")?;
        if !value.truth()? {
            value
        } else {
            op("eq", vec![s.get("command")?.attr("action")?, v("seasons")])?
        }
    })?;

    s.set("episode_list", {
        let value = s.get("availability_only")?;
        if !value.truth()? {
            value
        } else {
            op(
                "eq",
                vec![s.get("command")?.attr("action")?, v("season_episodes")],
            )?
        }
    })?;

    s.set("exact_lookup", {
        let value = s.get("availability_only")?;
        if !value.truth()? {
            value
        } else {
            op(
                "eq",
                vec![s.get("command")?.attr("action")?, v("find_readonly")],
            )?
        }
    })?;

    s.set("catalogue_question", {
        let value = s.get("season_list")?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("episode_list")?;
                if value.truth()? {
                    value
                } else {
                    s.get("exact_lookup")?
                }
            }
        }
    })?;

    s.set("require_complete", {
        let value = s.get("episode_list")?;
        if value.truth()? {
            value
        } else {
            s.get("exact_lookup")?
        }
    })?;

    s.set("split_rows", none())?;

    if !(s.get("term")?.truth()?) {
        return Ok(Flow::Return(v("Назови сериал, в котором искать серию.")));
    }
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set("uid", s.get("cfg")?.at(v("user_id"))?)?;

    if s.get("command")?.attr("item_id")?.truth()? {
        s.set(
            "item",
            io.wait(s.get("self")?.attr("_request")?.kw(
                vec![
                    v("GET"),
                    combine(vec![
                        v("/Users/"),
                        format_field(s.get("uid")?, "", v(""))?,
                        v("/Items/"),
                        format_field(s.get("command")?.attr("item_id")?, "", v(""))?,
                    ])?,
                ],
                vec![("params", dict(vec![(v("Fields"), v("ProductionYear"))])?)],
            )?)
            .await?,
        )?;

        if op(
            "ne",
            vec![s.get("item")?.m("get", vec![v("Type")])?, v("Series")],
        )?
        .truth()?
        {
            return Ok(Flow::Return(v(
                "Нужно уточнить сериал: выбранная запись больше не является сериалом.",
            )));
        }
        s.set("series", list(vec![s.get("item")?])?)?;

        s.set("name", {
            let value = s.get("item")?.m("get", vec![v("Name")])?;
            if value.truth()? {
                value
            } else {
                s.get("term")?
            }
        })?;
    } else {
        s.set(
            "lookup_params",
            dict(vec![
                (v("SearchTerm"), s.get("term")?),
                (v("IncludeItemTypes"), v("Series")),
                (v("Fields"), v("OriginalTitle,ProductionYear")),
                (v("Recursive"), v("true")),
                (v("Limit"), v(100i64)),
            ])?,
        )?;

        s.set(
            "data",
            io.wait(s.get("self")?.attr("_request")?.kw(
                vec![
                    v("GET"),
                    combine(vec![
                        v("/Users/"),
                        format_field(s.get("uid")?, "", v(""))?,
                        v("/Items"),
                    ])?,
                ],
                vec![("params", s.get("lookup_params")?)],
            )?)
            .await?,
        )?;

        if (s.get("require_complete")?.truth()?
            && !(s
                .get("isinstance")?
                .call(vec![s.get("data")?, s.get("dict")?])?
                .truth()?))
        {
            return Ok(Flow::Return(v(
                "Не удалось получить полный список сериалов из Emby.",
            )));
        }
        s.set(
            "items",
            s.get("data")?.m("get", vec![v("Items"), list(vec![])?])?,
        )?;

        if (s.get("require_complete")?.truth()?
            && (!(s
                .get("isinstance")?
                .call(vec![
                    s.get("data")?.m("get", vec![v("Items")])?,
                    s.get("list")?,
                ])?
                .truth()?)
                || (s
                    .get("type")?
                    .call(vec![s.get("data")?.m("get", vec![v("TotalRecordCount")])?])?
                    .is(s.get("int")?)
                    && op(
                        "gt",
                        vec![
                            s.get("data")?.at(v("TotalRecordCount"))?,
                            s.get("len")?.call(vec![s.get("items")?])?,
                        ],
                    )?
                    .truth()?)))
        {
            return Ok(Flow::Return(v(
                "Не удалось получить полный список сериалов из Emby.",
            )));
        }
        if s.get("catalogue_question")?.truth()? {
            // Только совпавшее название, включая обычную форму «Клиники» → «Клиника».
            s.set("names", set(vec![s.get("term")?])?)?;

            s.set("stem", {
                if s.get("re")?
                    .m("search", vec![v("[а-я]{4,}[иыу]$"), s.get("term")?])?
                    .truth()?
                {
                    s.get("term")?
                        .at(slice(none(), op("neg", vec![v(1i64)])?, none())?)?
                } else {
                    v("")
                }
            })?;

            if s.get("stem")?.truth()? {
                let _ = s.get("names")?.m(
                    "update",
                    vec![set(vec![
                        op("add", vec![s.get("stem")?, v("а")])?,
                        op("add", vec![s.get("stem")?, v("я")])?,
                    ])?],
                )?;
            }
            s.set("seen", dict(vec![])?)?;

            s.set(
                "collect",
                s.get("_make_Emby__search_episode_collect")?
                    .call(vec![s.captures()?])?,
            )?;
            let _ = s.get("collect")?.call(vec![s.get("items")?])?;
            if (!(s.get("seen")?.truth()?) && s.get("stem")?.truth()?) {
                s.set(
                    "fallback",
                    io.wait(s.get("self")?.attr("_request")?.kw(
                        vec![
                            v("GET"),
                            combine(vec![
                                v("/Users/"),
                                format_field(s.get("uid")?, "", v(""))?,
                                v("/Items"),
                            ])?,
                        ],
                        vec![(
                            "params",
                            dict(vec![
                                (v("SearchTerm"), s.get("stem")?),
                                (v("Recursive"), v("true")),
                                (v("IncludeItemTypes"), v("Series")),
                                (v("Fields"), v("OriginalTitle,ProductionYear")),
                                (v("Limit"), v(100i64)),
                            ])?,
                        )],
                    )?)
                    .await?,
                )?;

                if (s.get("require_complete")?.truth()?
                    && !(s
                        .get("isinstance")?
                        .call(vec![s.get("fallback")?, s.get("dict")?])?
                        .truth()?))
                {
                    return Ok(Flow::Return(v(
                        "Не удалось получить полный список сериалов из Emby.",
                    )));
                }
                s.set(
                    "fallback_items",
                    s.get("fallback")?
                        .m("get", vec![v("Items"), list(vec![])?])?,
                )?;

                if (s.get("require_complete")?.truth()?
                    && (!(s
                        .get("isinstance")?
                        .call(vec![
                            s.get("fallback")?.m("get", vec![v("Items")])?,
                            s.get("list")?,
                        ])?
                        .truth()?)
                        || (s
                            .get("type")?
                            .call(vec![
                                s.get("fallback")?.m("get", vec![v("TotalRecordCount")])?,
                            ])?
                            .is(s.get("int")?)
                            && op(
                                "gt",
                                vec![
                                    s.get("fallback")?.at(v("TotalRecordCount"))?,
                                    s.get("len")?.call(vec![s.get("fallback_items")?])?,
                                ],
                            )?
                            .truth()?)))
                {
                    return Ok(Flow::Return(v(
                        "Не удалось получить полный список сериалов из Emby.",
                    )));
                }
                let _ = s.get("collect")?.call(vec![s.get("fallback_items")?])?;
            }
            s.set(
                "items",
                s.get("list")?
                    .call(vec![s.get("seen")?.m("values", vec![])?])?,
            )?;
        } else {
            s.set(
                "items",
                io.wait(s.get("self")?.m(
                    "_title_fallback",
                    vec![s.get("items")?, s.get("uid")?, s.get("term")?, v("Series")],
                )?)
                .await?,
            )?;
        }
        if s.get("year")?.truth()? {
            s.set("items", {
                let source = s.get("items")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("x", item?)?;
                    if !(op(
                        "eq",
                        vec![
                            s.get("x")?.m("get", vec![v("ProductionYear")])?,
                            s.get("int")?
                                .call(vec![s.get("year")?.m("group", vec![v(1i64)])?])?,
                        ],
                    )?
                    .truth()?)
                    {
                        continue;
                    }
                    out.m("append", vec![s.get("x")?])?;
                }
                out
            })?;
        }
        s.set("exact", {
            let source = s.get("items")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("x", item?)?;
                if !(op(
                    "eq",
                    vec![
                        s.get("normal")?
                            .call(vec![s.get("x")?.m("get", vec![v("Name"), v("")])?])?,
                        s.get("term")?,
                    ],
                )?
                .truth()?
                    || op(
                        "eq",
                        vec![
                            s.get("normal")?.call(vec![{
                                let value = s.get("x")?.m("get", vec![v("OriginalTitle")])?;
                                if value.truth()? { value } else { v("") }
                            }])?,
                            s.get("term")?,
                        ],
                    )?
                    .truth()?)
                {
                    continue;
                }
                out.m("append", vec![s.get("x")?])?;
            }
            out
        })?;

        s.set("series", {
            let value = s.get("exact")?;
            if value.truth()? {
                value
            } else {
                s.get("items")?
            }
        })?;

        if !(s.get("series")?.truth()?) {
            return Ok(Flow::Return(combine(vec![
                v("В Эмби не нашлось сериала «"),
                format_field(s.get("term")?, "", v(""))?,
                v("» — проверь название."),
            ])?));
        }
        s.set("name", {
            let value = s.get("series")?.at(v(0i64))?.m("get", vec![v("Name")])?;
            if value.truth()? {
                value
            } else {
                s.get("term")?
            }
        })?;

        if (op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("series")?])?, v(1i64)],
        )?
        .truth()?
            && s.bind(
                "parts",
                io.wait(s.get("self")?.m(
                    "_split_series",
                    vec![s.get("term")?, s.get("series")?, s.get("uid")?],
                )?)
                .await?,
            )?
            .truth()?)
        {
            {
                let [part0, part1] = s.get("parts")?.unpack()?;
                s.set("owners", part0)?;
                s.set("split_rows", part1)?;
            }
            s.set("requested", {
                if op(
                    "eq",
                    vec![s.get("command")?.attr("season")?, op("neg", vec![v(1i64)])?],
                )?
                .truth()?
                {
                    s.get("max")?.call(vec![s.get("owners")?])?
                } else {
                    s.get("command")?.attr("season")?
                }
            })?;

            s.set("series", {
                if s.get("owners")?.has(s.get("requested")?)? {
                    list(vec![s.get("owners")?.at(s.get("requested")?)?])?
                } else {
                    list(vec![])?
                }
            })?;
        } else {
            if op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("series")?])?, v(1i64)],
            )?
            .truth()?
            {
                if op(
                    "gt",
                    vec![
                        s.get("len")?.call(vec![{
                            let source = s.get("series")?;
                            let s = s.child()?;
                            let out = set(vec![])?;
                            for item in source.items()? {
                                s.set("x", item?)?;
                                out.m(
                                    "add",
                                    vec![s.get("normal")?.call(vec![
                                        s.get("x")?.m("get", vec![v("Name"), v("")])?,
                                    ])?],
                                )?;
                            }
                            out
                        }])?,
                        v(1i64),
                    ],
                )?
                .truth()?
                {
                    s.set(
                        "listed",
                        v(", ").m(
                            "join",
                            vec![
                                s.get("sorted")?
                                    .call(vec![{
                                        let source = s.get("series")?;
                                        let s = s.child()?;
                                        let out = set(vec![])?;
                                        for item in source.items()? {
                                            s.set("x", item?)?;
                                            out.m(
                                                "add",
                                                vec![{
                                                    let value =
                                                        s.get("x")?.m("get", vec![v("Name")])?;
                                                    if value.truth()? {
                                                        value
                                                    } else {
                                                        v("без названия")
                                                    }
                                                }],
                                            )?;
                                        }
                                        out
                                    }])?
                                    .at(slice(none(), v(3i64), none())?)?,
                            ],
                        )?,
                    )?;

                    return Ok(Flow::Return(combine(vec![
                        v("Нашла несколько сериалов: "),
                        format_field(s.get("listed")?, "", v(""))?,
                        v(". Уточни полное название."),
                    ])?));
                }
                s.set(
                    "years",
                    s.get("sorted")?.call(vec![{
                        let source = s.get("series")?;
                        let s = s.child()?;
                        let out = set(vec![])?;
                        for item in source.items()? {
                            s.set("x", item?)?;
                            if !(s.get("x")?.m("get", vec![v("ProductionYear")])?.truth()?) {
                                continue;
                            }
                            out.m(
                                "add",
                                vec![s.get("x")?.m("get", vec![v("ProductionYear")])?],
                            )?;
                        }
                        out
                    }])?,
                )?;

                if s.get("years")?.truth()? {
                    return Ok(Flow::Return(combine(vec![
                        v("Есть несколько сериалов «"),
                        format_field(s.get("name")?, "", v(""))?,
                        v("»: "),
                        format_field(
                            v(", ").m(
                                "join",
                                vec![{
                                    let s_gen = s.get("_rust_iter")?;
                                    let source = s.get("years")?;
                                    let s = s.child()?;
                                    let io = Events::default();
                                    let job = task(io.clone(), async move {
                                        for item in source.items()? {
                                            s.set("y", item?)?;
                                            io.emit(s.get("str")?.call(vec![s.get("y")?])?).await?;
                                        }
                                        Ok(Flow::Next)
                                    })?;
                                    s_gen.call(vec![job])?
                                }],
                            )?,
                            "",
                            v(""),
                        )?,
                        v(". Уточни год — повтори запрос с годом, например «"),
                        format_field(s.get("name")?, "", v(""))?,
                        v(" "),
                        format_field(s.get("years")?.at(v(0i64))?, "", v(""))?,
                        v("»."),
                    ])?));
                }
                return Ok(Flow::Return(combine(vec![
                    v("Есть несколько сериалов «"),
                    format_field(s.get("name")?, "", v(""))?,
                    v("». Уточни полное название."),
                ])?));
            }
        }
    }
    if (!(s.get("availability_only")?.truth()?) && s.get("series")?.truth()?) {
        {
            let value = {
                let map = dict(vec![])?;
                map.m("update", vec![s.get("series")?.at(v(0i64))?])?;
                map.put(v("Type"), v("Series"))?;
                map.put(v("UserId"), s.get("uid")?)?;
                map
            };
            s.get("self")?.field("last_series", value)?;
        }
    }
    s.set(
        "params",
        dict(vec![
            (v("UserId"), s.get("uid")?),
            (v("IsMissing"), v("false")),
            (v("IsVirtualUnaired"), v("false")),
        ])?,
    )?;

    if (s.get("episode_list")?.truth()? || s.get("exact_lookup")?.truth()?) {
        let _ = s.get("params")?.attr("update")?.kw(
            vec![],
            vec![
                ("Season", s.get("command")?.attr("season")?),
                ("IsPlaceHolder", v("false")),
            ],
        )?;
    }
    s.set("catalog", {
        if !s.get("split_rows")?.is(none()) {
            dict(vec![(v("Items"), s.get("split_rows")?)])?
        } else {
            io.wait(s.get("self")?.attr("_request")?.kw(
                vec![
                    v("GET"),
                    combine(vec![
                        v("/Shows/"),
                        format_field(s.get("series")?.at(v(0i64))?.at(v("Id"))?, "", v(""))?,
                        v("/Episodes"),
                    ])?,
                ],
                vec![("params", s.get("params")?)],
            )?)
            .await?
        }
    })?;

    if (s.get("require_complete")?.truth()?
        && !(s
            .get("isinstance")?
            .call(vec![s.get("catalog")?, s.get("dict")?])?
            .truth()?))
    {
        return Ok(Flow::Return(combine(vec![
            v("Не удалось получить полный список серий "),
            format_field(s.get("command")?.attr("season")?, "", v(""))?,
            v(" сезона «"),
            format_field(s.get("name")?, "", v(""))?,
            v("» из Emby."),
        ])?));
    }
    s.set(
        "rows",
        s.get("catalog")?
            .m("get", vec![v("Items"), list(vec![])?])?,
    )?;

    if (s.get("exact_lookup")?.truth()?
        && (!(s
            .get("isinstance")?
            .call(vec![
                s.get("catalog")?.m("get", vec![v("Items")])?,
                s.get("list")?,
            ])?
            .truth()?)
            || (s
                .get("type")?
                .call(vec![
                    s.get("catalog")?.m("get", vec![v("TotalRecordCount")])?,
                ])?
                .is(s.get("int")?)
                && op(
                    "gt",
                    vec![
                        s.get("catalog")?.at(v("TotalRecordCount"))?,
                        s.get("len")?.call(vec![s.get("rows")?])?,
                    ],
                )?
                .truth()?)
            || s.get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("rows")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("x", item?)?;
                            io.emit(v(!(s
                                .get("isinstance")?
                                .call(vec![s.get("x")?, s.get("dict")?])?
                                .truth()?)))
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?))
    {
        return Ok(Flow::Return(combine(vec![
            v("Не удалось проверить полный каталог Emby для «"),
            format_field(s.get("name")?, "", v(""))?,
            v("»."),
        ])?));
    }
    if s.get("episode_list")?.truth()? {
        if (!(s
            .get("isinstance")?
            .call(vec![
                s.get("catalog")?.m("get", vec![v("Items")])?,
                s.get("list")?,
            ])?
            .truth()?)
            || (s
                .get("type")?
                .call(vec![
                    s.get("catalog")?.m("get", vec![v("TotalRecordCount")])?,
                ])?
                .is(s.get("int")?)
                && op(
                    "gt",
                    vec![
                        s.get("catalog")?.at(v("TotalRecordCount"))?,
                        s.get("len")?.call(vec![s.get("rows")?])?,
                    ],
                )?
                .truth()?)
            || s.get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("rows")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("x", item?)?;
                            io.emit(v(!(s
                                .get("isinstance")?
                                .call(vec![s.get("x")?, s.get("dict")?])?
                                .truth()?)))
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?)
        {
            return Ok(Flow::Return(combine(vec![
                v("Не удалось получить полный список серий "),
                format_field(s.get("command")?.attr("season")?, "", v(""))?,
                v(" сезона «"),
                format_field(s.get("name")?, "", v(""))?,
                v("» из Emby."),
            ])?));
        }
        return Ok(Flow::Return(s.get("self")?.m(
            "_numbered_season_episodes",
            vec![
                s.get("name")?,
                s.get("command")?.attr("season")?,
                s.get("rows")?,
            ],
        )?));
    }
    if (s.get("season_list")?.truth()?
        && (s
            .get("type")?
            .call(vec![
                s.get("catalog")?.m("get", vec![v("TotalRecordCount")])?,
            ])?
            .is(s.get("int")?)
            && op(
                "gt",
                vec![
                    s.get("catalog")?.at(v("TotalRecordCount"))?,
                    s.get("len")?.call(vec![s.get("rows")?])?,
                ],
            )?
            .truth()?))
    {
        return Ok(Flow::Return(combine(vec![
            v("Не удалось получить полный список сезонов «"),
            format_field(s.get("name")?, "", v(""))?,
            v("» из Emby."),
        ])?));
    }
    s.set("episodes", {
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("x", item?)?;
            if !(s
                .get("isinstance")?
                .call(vec![s.get("x")?, s.get("dict")?])?
                .truth()?
                && !(s
                    .get("any")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = tuple(vec![
                            v("IsVirtualItem"),
                            v("IsMissing"),
                            v("IsVirtualUnaired"),
                        ])?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("k", item?)?;
                                io.emit(s.get("x")?.m("get", vec![s.get("k")?])?).await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }])?
                    .truth()?))
            {
                continue;
            }
            out.m("append", vec![s.get("x")?])?;
        }
        out
    })?;

    if s.get("exact_lookup")?.truth()? {
        s.set("episodes", {
            let source = s.get("episodes")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("x", item?)?;
                if !(!(s.get("x")?.m("get", vec![v("IsPlaceHolder")])?.truth()?)
                    && op(
                        "eq",
                        vec![
                            s.get("x")?.m("get", vec![v("Type"), v("Episode")])?,
                            v("Episode"),
                        ],
                    )?
                    .truth()?
                    && s.get("type")?
                        .call(vec![s.get("x")?.m("get", vec![v("ParentIndexNumber")])?])?
                        .is(s.get("int")?)
                    && s.get("type")?
                        .call(vec![s.get("x")?.m("get", vec![v("IndexNumber")])?])?
                        .is(s.get("int")?))
                {
                    continue;
                }
                out.m("append", vec![s.get("x")?])?;
            }
            out
        })?;
    }
    if s.get("season_list")?.truth()? {
        s.set("indices", {
            let source = s.get("episodes")?;
            let s = s.child()?;
            let out = set(vec![])?;
            for item in source.items()? {
                s.set("ep", item?)?;
                if !(s
                    .get("type")?
                    .call(vec![s.get("ep")?.m("get", vec![v("ParentIndexNumber")])?])?
                    .is(s.get("int")?))
                {
                    continue;
                }
                out.m(
                    "add",
                    vec![s.get("ep")?.m("get", vec![v("ParentIndexNumber")])?],
                )?;
            }
            out
        })?;

        s.set(
            "numbered",
            s.get("sorted")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("indices")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("i", item?)?;
                        if !(op("gt", vec![s.get("i")?, v(0i64)])?.truth()?) {
                            continue;
                        }
                        io.emit(s.get("i")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?,
        )?;

        s.set("specials", {
            if s.get("indices")?.has(v(0i64))? {
                v(" Есть спецвыпуски.")
            } else {
                v("")
            }
        })?;

        if !(s.get("numbered")?.truth()?) {
            return Ok(Flow::Return(op(
                "add",
                vec![
                    combine(vec![
                        v("В каталоге Emby у «"),
                        format_field(s.get("name")?, "", v(""))?,
                        v("» не нашла доступных нумерованных сезонов."),
                    ])?,
                    s.get("specials")?,
                ],
            )?));
        }
        s.set(
            "numbers",
            v(", ").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("numbered")?.at(slice(none(), v(12i64), none())?)?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("i", item?)?;
                            io.emit(s.get("str")?.call(vec![s.get("i")?])?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?,
        )?;

        if op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("numbered")?])?, v(12i64)],
        )?
        .truth()?
        {
            s.set(
                "numbers",
                op("iadd", vec![s.get("numbers")?, v(" и другие")])?,
            )?;
        }
        return Ok(Flow::Return(op(
            "add",
            vec![
                combine(vec![
                    v("Сезоны «"),
                    format_field(s.get("name")?, "", v(""))?,
                    v("» в каталоге Emby (всего "),
                    format_field(s.get("len")?.call(vec![s.get("numbered")?])?, "", v(""))?,
                    v("): "),
                    format_field(s.get("numbers")?, "", v(""))?,
                    v("."),
                ])?,
                s.get("specials")?,
            ],
        )?));
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("command")?.attr("season")?,
            s.get("command")?.attr("episode")?,
        ])?
        .unpack()?;
        s.set("season", part0)?;
        s.set("episode", part1)?;
    }
    if !(s.get("episodes")?.truth()?) {
        return Ok(Flow::Return(combine(vec![
            v("В «"),
            format_field(s.get("name")?, "", v(""))?,
            v("» такой записи в каталоге нет: доступные серии не найдены."),
        ])?));
    }
    if op("eq", vec![s.get("season")?, op("neg", vec![v(1i64)])?])?.truth()? {
        s.set(
            "season",
            s.get("max")?.kw(
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("episodes")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("x", item?)?;
                            io.emit(
                                s.get("x")?
                                    .m("get", vec![v("ParentIndexNumber"), v(0i64)])?,
                            )
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
                vec![("default", v(0i64))],
            )?,
        )?;
    }
    if op("eq", vec![s.get("episode")?, op("neg", vec![v(1i64)])?])?.truth()? {
        s.set("available", {
            let source = s.get("episodes")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("x", item?)?;
                if !(!(s.get("season")?.truth()?)
                    || op(
                        "eq",
                        vec![
                            s.get("x")?.m("get", vec![v("ParentIndexNumber")])?,
                            s.get("season")?,
                        ],
                    )?
                    .truth()?)
                {
                    continue;
                }
                out.m("append", vec![s.get("x")?])?;
            }
            out
        })?;

        if (!(s.get("season")?.truth()?)
            && op(
                "gt",
                vec![
                    s.get("len")?.call(vec![{
                        let source = s.get("available")?;
                        let s = s.child()?;
                        let out = set(vec![])?;
                        for item in source.items()? {
                            s.set("x", item?)?;
                            out.m(
                                "add",
                                vec![s.get("x")?.m("get", vec![v("ParentIndexNumber")])?],
                            )?;
                        }
                        out
                    }])?,
                    v(1i64),
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(v("В каком сезоне искать последнюю серию?")));
        }
        s.set(
            "episode",
            s.get("max")?.kw(
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("available")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("x", item?)?;
                            io.emit(s.get("x")?.m("get", vec![v("IndexNumber"), v(0i64)])?)
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
                vec![("default", v(0i64))],
            )?,
        )?;
    }
    if (s.get("season")?.truth()? && s.get("episode")?.truth()?) {
        s.set("chosen", {
            let source = s.get("episodes")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("x", item?)?;
                if !(op(
                    "eq",
                    vec![
                        s.get("x")?.m("get", vec![v("ParentIndexNumber")])?,
                        s.get("season")?,
                    ],
                )?
                .truth()?
                    && op(
                        "eq",
                        vec![
                            s.get("x")?.m("get", vec![v("IndexNumber")])?,
                            s.get("episode")?,
                        ],
                    )?
                    .truth()?)
                {
                    continue;
                }
                out.m("append", vec![s.get("x")?])?;
            }
            out
        })?;

        if !(s.get("chosen")?.truth()?) {
            return Ok(Flow::Return(combine(vec![
                v("Не нашла в «"),
                format_field(s.get("name")?, "", v(""))?,
                v("» "),
                format_field(s.get("episode")?, "", v(""))?,
                v(" серию "),
                format_field(s.get("season")?, "", v(""))?,
                v(" сезона — такой записи в каталоге нет."),
            ])?));
        }
    } else {
        if s.get("episode")?.truth()? {
            s.set("chosen", {
                let source = s.get("episodes")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("x", item?)?;
                    if !(op(
                        "eq",
                        vec![
                            s.get("x")?.m("get", vec![v("IndexNumber")])?,
                            s.get("episode")?,
                        ],
                    )?
                    .truth()?)
                    {
                        continue;
                    }
                    out.m("append", vec![s.get("x")?])?;
                }
                out
            })?;

            s.set(
                "seasons",
                s.get("sorted")?.call(vec![{
                    let source = s.get("chosen")?;
                    let s = s.child()?;
                    let out = set(vec![])?;
                    for item in source.items()? {
                        s.set("x", item?)?;
                        if !(!s
                            .get("x")?
                            .m("get", vec![v("ParentIndexNumber")])?
                            .is(none()))
                        {
                            continue;
                        }
                        out.m(
                            "add",
                            vec![s.get("x")?.m("get", vec![v("ParentIndexNumber")])?],
                        )?;
                    }
                    out
                }])?,
            )?;

            if !(s.get("chosen")?.truth()?) {
                return Ok(Flow::Return(combine(vec![
                    v("Не нашла в «"),
                    format_field(s.get("name")?, "", v(""))?,
                    v("» "),
                    format_field(s.get("episode")?, "", v(""))?,
                    v(" серию — такой записи в каталоге нет."),
                ])?));
            }
            if op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("seasons")?])?, v(1i64)],
            )?
            .truth()?
            {
                return Ok(Flow::Return(combine(vec![
                    v("Серия "),
                    format_field(s.get("episode")?, "", v(""))?,
                    v(" есть в нескольких сезонах: "),
                    format_field(
                        v(", ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("seasons")?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        s.set("s", item?)?;
                                        io.emit(s.get("str")?.call(vec![s.get("s")?])?).await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                        "",
                        v(""),
                    )?,
                    v(". Уточни сезон — повтори запрос с номером сезона."),
                ])?));
            }
        } else {
            if s.get("season")?.truth()? {
                s.set(
                    "count",
                    s.get("sum")?.call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("episodes")?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("x", item?)?;
                                if !(op(
                                    "eq",
                                    vec![
                                        s.get("x")?.m("get", vec![v("ParentIndexNumber")])?,
                                        s.get("season")?,
                                    ],
                                )?
                                .truth()?)
                                {
                                    continue;
                                }
                                io.emit(v(1i64)).await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }])?,
                )?;

                if !(s.get("count")?.truth()?) {
                    return Ok(Flow::Return(combine(vec![
                        v("В каталоге «"),
                        format_field(s.get("name")?, "", v(""))?,
                        v("» нет "),
                        format_field(s.get("season")?, "", v(""))?,
                        v(" сезона."),
                    ])?));
                }
                return Ok(Flow::Return(combine(vec![
                    v("В "),
                    format_field(s.get("season")?, "", v(""))?,
                    v(" сезоне «"),
                    format_field(s.get("name")?, "", v(""))?,
                    v("» "),
                    format_field(s.get("count")?, "", v(""))?,
                    v(" "),
                    format_field(
                        s.get("_series_word")?.call(vec![s.get("count")?])?,
                        "",
                        v(""),
                    )?,
                    v(". Скажи номер. Какую серию найти?"),
                ])?));
            }
        }
    }
    if op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("chosen")?])?, v(1i64)],
    )?
    .truth()?
    {
        if s.get("exact_lookup")?.truth()? {
            return Ok(Flow::Return(combine(vec![
                v("В каталоге Emby есть "),
                format_field(s.get("episode")?, "", v(""))?,
                v(" серия "),
                format_field(s.get("season")?, "", v(""))?,
                v(" сезона «"),
                format_field(s.get("name")?, "", v(""))?,
                v("», в нескольких вариантах."),
            ])?));
        }
        return Ok(Flow::Return(v(
            "Нашла несколько записей этой серии. Уточни вариант в Emby.",
        )));
    }
    s.set("ep", s.get("chosen")?.at(v(0i64))?)?;

    if s.get("availability_only")?.truth()? {
        return Ok(Flow::Return(combine(vec![
            v("В каталоге Emby есть "),
            format_field(s.get("ep")?.m("get", vec![v("IndexNumber")])?, "", v(""))?,
            v(" серия "),
            format_field(
                s.get("ep")?.m("get", vec![v("ParentIndexNumber")])?,
                "",
                v(""),
            )?,
            v(" сезона «"),
            format_field(s.get("name")?, "", v(""))?,
            v("»."),
        ])?));
    }
    {
        let value = list(vec![{
            let source = tuple(vec![
                v("Id"),
                v("Name"),
                v("Type"),
                v("ParentIndexNumber"),
                v("IndexNumber"),
            ])?;
            let s = s.child()?;
            let out = dict(vec![])?;
            for item in source.items()? {
                s.set("k", item?)?;
                if !(s.get("ep")?.has(s.get("k")?)?) {
                    continue;
                }
                out.put(s.get("k")?, s.get("ep")?.at(s.get("k")?)?)?;
            }
            out
        }])?;
        s.get("self")?.field("last_choices", value)?;
    }
    return Ok(Flow::Return(combine(vec![
        v("Нашла: "),
        format_field(
            {
                let value = s.get("ep")?.m("get", vec![v("Name")])?;
                if value.truth()? {
                    value
                } else {
                    v("без названия")
                }
            },
            "",
            v(""),
        )?,
        v(" ("),
        format_field(
            s.get("ep")?.m("get", vec![v("ParentIndexNumber")])?,
            "",
            v(""),
        )?,
        v(" сезон, "),
        format_field(s.get("ep")?.m("get", vec![v("IndexNumber")])?, "", v(""))?,
        v(" серия) в сериале «"),
        format_field(s.get("name")?, "", v(""))?,
        v("». Что включить — скажи номер или название?"),
    ])?));
    Ok(Flow::Next)
}

async fn handle_emby_media_streams(s: Scope, io: Events) -> Body {
    s.set("state", {
        let value = s.get("state")?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set("stream_source", {
        let value = s.get("state")?.m("get", vec![v("MediaSource")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    if s.get("stream_source")?
        .m("get", vec![v("MediaStreams")])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("stream_source")?.at(v("MediaStreams"))?));
    }
    s.set(
        "source_id",
        s.get("state")?.m("get", vec![v("MediaSourceId")])?,
    )?;

    if (!(s.get("source_id")?.truth()?)
        && s.get("item")?.m("get", vec![v("MediaStreams")])?.truth()?)
    {
        return Ok(Flow::Return(s.get("item")?.at(v("MediaStreams"))?));
    }
    s.set(
        "full",
        io.wait(s.get("self")?.m("_full_item", vec![s.get("item")?])?)
            .await?,
    )?;

    if s.get("source_id")?.truth()? {
        s.set(
            "source",
            s.get("next")?.call(vec![
                {
                    let s_gen = s.get("_rust_iter")?;
                    let source = {
                        let value = s.get("full")?.m("get", vec![v("MediaSources")])?;
                        if value.truth()? { value } else { list(vec![])? }
                    };
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("entry", item?)?;
                            if !(op(
                                "eq",
                                vec![
                                    s.get("entry")?.m("get", vec![v("Id")])?,
                                    s.get("source_id")?,
                                ],
                            )?
                            .truth()?)
                            {
                                continue;
                            }
                            io.emit(s.get("entry")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                },
                none(),
            ])?,
        )?;

        if s.get("source")?.truth()? {
            return Ok(Flow::Return({
                let value = s.get("source")?.m("get", vec![v("MediaStreams")])?;
                if value.truth()? { value } else { list(vec![])? }
            }));
        }
        if s.get("full")?.m("get", vec![v("MediaSources")])?.truth()? {
            return Ok(Flow::Return(list(vec![])?));
        }
    }
    return Ok(Flow::Return({
        let value = s.get("full")?.m("get", vec![v("MediaStreams")])?;
        if value.truth()? { value } else { list(vec![])? }
    }));
    Ok(Flow::Next)
}

async fn handle_emby_preferred_audio_index(s: Scope, io: Events) -> Body {
    s.set(
        "streams",
        io.wait(
            s.get("self")?
                .m("_media_streams", vec![s.get("item")?, s.get("state")?])?,
        )
        .await?,
    )?;

    s.set(
        "matches",
        s.get("_named_audio")?.call(vec![
            {
                let source = s.get("streams")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("stream", item?)?;
                    if !(op(
                        "eq",
                        vec![s.get("stream")?.m("get", vec![v("Type")])?, v("Audio")],
                    )?
                    .truth()?)
                    {
                        continue;
                    }
                    out.m("append", vec![s.get("stream")?])?;
                }
                out
            },
            s.get("title")?,
        ])?,
    )?;

    return Ok(Flow::Return({
        if op(
            "eq",
            vec![s.get("len")?.call(vec![s.get("matches")?])?, v(1i64)],
        )?
        .truth()?
        {
            s.get("matches")?.at(v(0i64))?.m("get", vec![v("Index")])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_emby_apply_preferred_audio_callback(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = op(
            "eq",
            vec![
                s.get("current")?.m("get", vec![v("Id")])?,
                s.get("live")?.at(v("Id"))?,
            ],
        )?;
        if !value.truth()? {
            value
        } else {
            {
                let value = op(
                    "eq",
                    vec![
                        s.get("current")?.m("get", vec![v("UserId")])?,
                        s.get("live")?.m("get", vec![v("UserId")])?,
                    ],
                )?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = op(
                            "eq",
                            vec![
                                {
                                    let value =
                                        s.get("current")?.m("get", vec![v("NowPlayingItem")])?;
                                    if value.truth()? { value } else { dict(vec![])? }
                                }
                                .m("get", vec![v("Id")])?,
                                s.get("item_id")?,
                            ],
                        )?;
                        if !value.truth()? {
                            value
                        } else {
                            op(
                                "eq",
                                vec![
                                    {
                                        let value =
                                            s.get("current")?.m("get", vec![v("PlayState")])?;
                                        if value.truth()? { value } else { dict(vec![])? }
                                    }
                                    .m("get", vec![v("AudioStreamIndex")])?,
                                    s.get("index")?,
                                ],
                            )?
                        }
                    }
                }
            }
        }
    }));
    Ok(Flow::Next)
}

// Apply after playback only if this exact episode is still playing.
async fn handle_emby_apply_preferred_audio(s: Scope, io: Events) -> Body {
    match (match async {
        s.set(
            "index",
            io.wait(s.get("self")?.m(
                "_within_budget",
                vec![
                    s.get("self")?.m(
                        "_preferred_audio_index",
                        vec![
                            s.get("session")?.at(v("NowPlayingItem"))?,
                            s.get("title")?,
                            s.get("session")?.m("get", vec![v("PlayState")])?,
                        ],
                    )?,
                    s.get("deadline")?,
                ],
            )?)
            .await?,
        )?;

        if s.get("index")?.is(none()) {
            return Ok(Flow::Return(v(false)));
        }
        s.set(
            "live",
            io.wait(
                s.get("self")?
                    .attr("session")?
                    .kw(vec![], vec![("deadline", s.get("deadline")?)])?,
            )
            .await?,
        )?;

        if (op(
            "ne",
            vec![
                s.get("live")?.m("get", vec![v("Id")])?,
                s.get("session")?.m("get", vec![v("Id")])?,
            ],
        )?
        .truth()?
            || op(
                "ne",
                vec![
                    s.get("live")?.m("get", vec![v("UserId")])?,
                    s.get("session")?.m("get", vec![v("UserId")])?,
                ],
            )?
            .truth()?
            || op(
                "ne",
                vec![
                    {
                        let value = s.get("live")?.m("get", vec![v("NowPlayingItem")])?;
                        if value.truth()? { value } else { dict(vec![])? }
                    }
                    .m("get", vec![v("Id")])?,
                    s.get("item_id")?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(v(false)));
        }
        if op(
            "eq",
            vec![
                {
                    let value = s.get("live")?.m("get", vec![v("PlayState")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                }
                .m("get", vec![v("AudioStreamIndex")])?,
                s.get("index")?,
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(v(true)));
        }
        if !s
            .get("live")?
            .m("get", vec![v("SupportedCommands"), list(vec![])?])?
            .has(v("SetAudioStreamIndex"))?
        {
            return Ok(Flow::Return(v(false)));
        }
        let _ = io
            .wait(s.get("self")?.m(
                "_within_budget",
                vec![
                    s.get("self")?.attr("_request")?.kw(
                        vec![
                            v("POST"),
                            combine(vec![
                                v("/Sessions/"),
                                format_field(s.get("live")?.at(v("Id"))?, "", v(""))?,
                                v("/Command"),
                            ])?,
                        ],
                        vec![(
                            "body",
                            dict(vec![
                                (v("Name"), v("SetAudioStreamIndex")),
                                (
                                    v("Arguments"),
                                    dict(vec![(
                                        v("Index"),
                                        s.get("str")?.call(vec![s.get("index")?])?,
                                    )])?,
                                ),
                            ])?,
                        )],
                    )?,
                    s.get("deadline")?,
                ],
            )?)
            .await?;
        return Ok(Flow::Return(
            io.wait(s.get("self")?.attr("_confirm")?.kw(
                vec![
                        s.get("_make_Emby__apply_preferred_audio_callback")?
                            .call(vec![s.captures()?])?,
                    ],
                vec![("deadline", s.get("deadline")?)],
            )?)
            .await?,
        ));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("RuntimeError")?,
                    s.get("OSError")?,
                    s.get("ValueError")?,
                    s.get("httpx")?.attr("HTTPError")?,
                ])?,
            ) =>
        {
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "info",
                    vec![v("Emby preferred audio could not be confirmed")],
                )?;
                Ok(Flow::Return(v(false)))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_emby_audio_poll_due(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = v(!s.get("self")?.attr("audio_queue")?.is(none()));
        if !value.truth()? {
            value
        } else {
            op(
                "ge",
                vec![
                    s.get("time")?.m("monotonic", vec![])?,
                    s.get("self")?.attr("_next_audio_poll")?,
                ],
            )?
        }
    }));
    Ok(Flow::Next)
}

async fn handle_emby_poll_audio_queue(s: Scope, io: Events) -> Body {
    if (!(s.get("self")?.m("audio_poll_due", vec![])?.truth()?)
        || s.get("self")?
            .attr("_command_lock")?
            .m("locked", vec![])?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    {
        let value = op("add", vec![s.get("time")?.m("monotonic", vec![])?, v(3i64)])?;
        s.get("self")?.field("_next_audio_poll", value)?;
    }
    {
        let manager = s.get("self")?.attr("_command_lock")?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            s.set("queue", s.get("self")?.attr("audio_queue")?)?;

            if s.get("queue")?.is(none()) {
                return Ok(Flow::Return(none()));
            }
            if op(
                "gt",
                vec![
                    op(
                        "sub",
                        vec![
                            s.get("time")?.m("monotonic", vec![])?,
                            s.get("queue")?.attr("seen_at")?,
                        ],
                    )?,
                    v(300i64),
                ],
            )?
            .truth()?
            {
                {
                    let value = none();
                    s.get("self")?.field("audio_queue", value)?;
                }
                return Ok(Flow::Return(none()));
            }
            match (match async {
                s.set(
                    "session",
                    io.wait(s.get("self")?.m("session", vec![])?).await?,
                )?;

                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure)
                    if matches(
                        &failure,
                        tuple(vec![
                            s.get("RuntimeError")?,
                            s.get("OSError")?,
                            s.get("ValueError")?,
                            s.get("httpx")?.attr("HTTPError")?,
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
            s.set("item", {
                let value = s.get("session")?.m("get", vec![v("NowPlayingItem")])?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            s.set("item_id", s.get("item")?.m("get", vec![v("Id")])?)?;

            if (op(
                "ne",
                vec![
                    s.get("session")?.at(v("Id"))?,
                    s.get("queue")?.attr("session_id")?,
                ],
            )?
            .truth()?
                || op(
                    "ne",
                    vec![
                        s.get("session")?.m("get", vec![v("UserId")])?,
                        s.get("queue")?.attr("profile_id")?,
                    ],
                )?
                .truth()?)
            {
                {
                    let value = none();
                    s.get("self")?.field("audio_queue", value)?;
                }
            } else {
                if (s.get("item_id")?.truth()?
                    && !s.get("queue")?.attr("items")?.has(s.get("item_id")?)?)
                {
                    {
                        let value = none();
                        s.get("self")?.field("audio_queue", value)?;
                    }
                } else {
                    if (s.get("item_id")?.truth()?
                        && op(
                            "lt",
                            vec![
                                op(
                                    "sub",
                                    vec![
                                        s.get("time")?.m("time", vec![])?,
                                        s.get("self")?.m("_activity", vec![s.get("session")?])?,
                                    ],
                                )?,
                                v(60i64),
                            ],
                        )?
                        .truth()?)
                    {
                        {
                            let value = s.get("time")?.m("monotonic", vec![])?;
                            s.get("queue")?.field("seen_at", value)?;
                        }
                        if (op(
                            "ne",
                            vec![s.get("item_id")?, s.get("queue")?.attr("current_id")?],
                        )?
                        .truth()?
                            && !({
                                let value = s.get("session")?.m("get", vec![v("PlayState")])?;
                                if value.truth()? { value } else { dict(vec![])? }
                            }
                            .m("get", vec![v("IsPaused")])?
                            .truth()?))
                        {
                            {
                                let value = s.get("item_id")?;
                                s.get("queue")?.field("current_id", value)?;
                            }
                            let _ = io
                                .wait(s.get("self")?.m(
                                    "_apply_preferred_audio",
                                    vec![
                                        s.get("session")?,
                                        s.get("item_id")?,
                                        s.get("queue")?.attr("title")?,
                                    ],
                                )?)
                                .await?;
                        }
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
    Ok(Flow::Next)
}

// Keep one cancellable launch. Only a spoken progress update buys extra time.
async fn handle_emby_prepare_playback(s: Scope, io: Events) -> Body {
    s.set("started", s.get("time")?.m("monotonic", vec![])?)?;

    s.set(
        "deadline",
        op("add", vec![s.get("started")?, s.get("PLAY_BUDGET_S")?])?,
    )?;

    if s.get("on_wait")?.is(none()) {
        return Ok(Flow::Return(tuple(vec![
            io.wait(s.get("self")?.attr("session")?.kw(
                vec![],
                vec![("wake", v(true)), ("deadline", s.get("deadline")?)],
            )?)
            .await?,
            s.get("deadline")?,
        ])?));
    }
    s.set(
        "limit",
        op("add", vec![s.get("started")?, s.get("PLAY_VOICE_LIMIT_S")?])?,
    )?;

    s.set(
        "opening",
        s.get("asyncio")?.m(
            "create_task",
            vec![s.get("self")?.attr("session")?.kw(
                vec![],
                vec![("wake", v(true)), ("deadline", s.get("limit")?)],
            )?],
        )?,
    )?;

    match ({
        let pending: Body =
            async {
                {
                    let [part0, part1] = io
                        .wait(s.get("asyncio")?.attr("wait")?.kw(
                            vec![set(vec![s.get("opening")?])?],
                            vec![(
                                "timeout",
                                s.get("min")?.call(vec![
                                    s.get("PLAY_PROGRESS_S")?,
                                    s.get("PLAY_BUDGET_S")?,
                                ])?,
                            )],
                        )?)
                        .await?
                        .unpack()?;
                    s.set("done", part0)?;
                    s.set("_", part1)?;
                }
                if !(s.get("done")?.truth()?) {
                    let _ = io
                        .wait(s.get("self")?.m(
                            "_within_budget",
                            vec![s.get("on_wait")?.call(vec![])?, s.get("deadline")?],
                        )?)
                        .await?;
                    s.set("deadline", s.get("limit")?)?;
                }
                return Ok(Flow::Return(tuple(vec![
                    io.wait(s.get("self")?.m(
                        "_within_budget",
                        vec![s.get("opening")?, s.get("deadline")?],
                    )?)
                    .await?,
                    s.get("deadline")?,
                ])?));
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await;
        match async {
            if !(s.get("opening")?.m("done", vec![])?.truth()?) {
                let _ = s.get("opening")?.m("cancel", vec![])?;
            }
            let _ = io
                .wait(s.get("asyncio")?.attr("gather")?.kw(
                    vec![s.get("opening")?],
                    vec![("return_exceptions", v(true))],
                )?)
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

fn handle_emby_play_callback_2(s: Scope) -> Body {
    return Ok(Flow::Return(tuple(vec![
        s.get("x")?
            .m("get", vec![v("ParentIndexNumber"), v(0i64)])?,
        s.get("x")?.m("get", vec![v("IndexNumber"), v(0i64)])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_emby_play_callback_3(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = op(
            "eq",
            vec![
                s.get("s")?
                    .m("get", vec![v("NowPlayingItem"), dict(vec![])?])?
                    .m("get", vec![v("Id")])?,
                s.get("first")?.at(v("Id"))?,
            ],
        )?;
        if !value.truth()? {
            value
        } else {
            {
                let value = v(!(s
                    .get("s")?
                    .m("get", vec![v("PlayState"), dict(vec![])?])?
                    .m("get", vec![v("IsPaused")])?
                    .truth()?));
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = v(!(s.get("command")?.attr("from_start")?.truth()?));
                        if value.truth()? {
                            value
                        } else {
                            op(
                                "lt",
                                vec![
                                    s.get("self")?.m("_position", vec![s.get("s")?])?,
                                    op("mul", vec![v(5i64), s.get("TICKS")?])?,
                                ],
                            )?
                        }
                    }
                }
            }
        }
    }));
    Ok(Flow::Next)
}

async fn handle_emby_play(s: Scope, io: Events) -> Body {
    if s.get("command")?.attr("item_id")?.truth()? {
        s.set(
            "cfg",
            s.get("json")?.m(
                "loads",
                vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
            )?,
        )?;

        s.set(
            "item",
            io.wait(s.get("self")?.attr("_request")?.kw(
                vec![
                    v("GET"),
                    combine(vec![
                        v("/Users/"),
                        format_field(s.get("cfg")?.at(v("user_id"))?, "", v(""))?,
                        v("/Items/"),
                        format_field(s.get("command")?.attr("item_id")?, "", v(""))?,
                    ])?,
                ],
                vec![("params", dict(vec![(v("Fields"), v("UserData"))])?)],
            )?)
            .await?,
        )?;
    } else {
        if (tuple(vec![v("episode"), v("season")])?.has(s.get("command")?.attr("action")?)?
            && !(s.get("command")?.attr("title")?.truth()?))
        {
            s.set("current", {
                let value = io
                    .wait(s.get("self")?.m("session", vec![])?)
                    .await?
                    .m("get", vec![v("NowPlayingItem")])?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            if !(s.get("current")?.m("get", vec![v("SeriesId")])?.truth()?) {
                return Ok(Flow::Return(v("Назови сериал для выбора серии.")));
            }
            s.set(
                "item",
                dict(vec![
                    (v("Id"), s.get("current")?.at(v("SeriesId"))?),
                    (
                        v("Name"),
                        s.get("current")?
                            .m("get", vec![v("SeriesName"), v("Сериал")])?,
                    ),
                ])?,
            )?;
        } else {
            if tuple(vec![v("episode"), v("season")])?.has(s.get("command")?.attr("action")?)? {
                match (match async {
                    s.set(
                        "item",
                        io.wait(s.get("self")?.m(
                            "find",
                            vec![
                                s.get("command")?.attr("title")?,
                                s.get("command")?.attr("kind")?,
                                s.get("command")?,
                            ],
                        )?)
                        .await?,
                    )?;

                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await
                {
                    Err(failure)
                        if matches(
                            &failure,
                            tuple(vec![
                                s.get("ValueError")?,
                                s.get("httpx")?.attr("HTTPError")?,
                                s.get("asyncio")?.attr("TimeoutError")?,
                            ])?,
                        ) =>
                    {
                        (|| -> Body {
                            return Ok(Flow::Return(v(
                                "Не удалось проверить сезоны и серии в Emby. Попробуй ещё раз.",
                            )));
                            Ok(Flow::Next)
                        })()
                    }
                    value => value,
                })? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            } else {
                s.set(
                    "item",
                    io.wait(s.get("self")?.m(
                        "find",
                        vec![
                            s.get("command")?.attr("title")?,
                            s.get("command")?.attr("kind")?,
                        ],
                    )?)
                    .await?,
                )?;
            }
        }
    }
    if s.get("isinstance")?
        .call(vec![s.get("item")?, s.get("str")?])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("item")?));
    }
    s.set(
        "cfg",
        s.get("json")?.m(
            "loads",
            vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
        )?,
    )?;

    s.set("uid", s.get("cfg")?.at(v("user_id"))?)?;

    if (s.get("command")?.attr("item_id")?.truth()?
        && tuple(vec![v("episode"), v("season")])?.has(s.get("command")?.attr("action")?)?
        && (op(
            "ne",
            vec![s.get("item")?.m("get", vec![v("Type")])?, v("Series")],
        )?
        .truth()?
            || op(
                "ne",
                vec![
                    s.get("item")?.m("get", vec![v("Id")])?,
                    s.get("command")?.attr("item_id")?,
                ],
            )?
            .truth()?))
    {
        return Ok(Flow::Return(v(
            "Запись сериала изменилась. Повтори название, сезон и серию.",
        )));
    }
    if (op("eq", vec![s.get("command")?.attr("kind")?, v("Series")])?.truth()?
        || op(
            "eq",
            vec![s.get("item")?.m("get", vec![v("Type")])?, v("Series")],
        )?
        .truth()?)
    {
        {
            let value = {
                let map = dict(vec![])?;
                map.m("update", vec![s.get("item")?])?;
                map.put(v("Type"), v("Series"))?;
                map.put(v("UserId"), s.get("uid")?)?;
                map
            };
            s.get("self")?.field("last_series", value)?;
        }
    } else {
        if (op(
            "eq",
            vec![s.get("item")?.m("get", vec![v("Type")])?, v("Episode")],
        )?
        .truth()?
            && s.get("item")?.m("get", vec![v("SeriesId")])?.truth()?
            && s.get("item")?.m("get", vec![v("SeriesName")])?.truth()?)
        {
            {
                let value = dict(vec![
                    (v("Id"), s.get("item")?.at(v("SeriesId"))?),
                    (v("Name"), s.get("item")?.at(v("SeriesName"))?),
                    (v("Type"), v("Series")),
                    (v("UserId"), s.get("uid")?),
                ])?;
                s.get("self")?.field("last_series", value)?;
            }
        }
    }
    if (op("eq", vec![s.get("command")?.attr("kind")?, v("Series")])?.truth()?
        || op(
            "eq",
            vec![s.get("item")?.m("get", vec![v("Type")])?, v("Series")],
        )?
        .truth()?)
    {
        s.set(
            "data",
            io.wait(s.get("self")?.attr("_request")?.kw(
                vec![v("GET"), v("/Shows/NextUp")],
                vec![(
                    "params",
                    dict(vec![
                        (v("UserId"), s.get("uid")?),
                        (v("SeriesId"), s.get("item")?.at(v("Id"))?),
                        (v("Limit"), v(1i64)),
                    ])?,
                )],
            )?)
            .await?,
        )?;

        s.set(
            "episodes",
            io.wait(s.get("self")?.attr("_request")?.kw(
                vec![
                    v("GET"),
                    combine(vec![
                        v("/Shows/"),
                        format_field(s.get("item")?.at(v("Id"))?, "", v(""))?,
                        v("/Episodes"),
                    ])?,
                ],
                vec![(
                    "params",
                    dict(vec![
                        (v("UserId"), s.get("uid")?),
                        (v("Fields"), v("UserData")),
                        (v("IsMissing"), v("false")),
                        (v("IsVirtualUnaired"), v("false")),
                    ])?,
                )],
            )?)
            .await?
            .m("get", vec![v("Items"), list(vec![])?])?,
        )?;

        s.set(
            "episodes",
            s.get("sorted")?.kw(
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("episodes")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("x", item?)?;
                            if !(s.get("x")?.m("get", vec![v("Id")])?.truth()?
                                && op(
                                    "gt",
                                    vec![
                                        s.get("x")?
                                            .m("get", vec![v("ParentIndexNumber"), v(0i64)])?,
                                        v(0i64),
                                    ],
                                )?
                                .truth()?
                                && !(s
                                    .get("any")?
                                    .call(vec![{
                                        let s_gen = s.get("_rust_iter")?;
                                        let source = tuple(vec![
                                            v("IsVirtualItem"),
                                            v("IsMissing"),
                                            v("IsVirtualUnaired"),
                                            v("IsPlaceHolder"),
                                        ])?;
                                        let s = s.child()?;
                                        let io = Events::default();
                                        let job = task(io.clone(), async move {
                                            for item in source.items()? {
                                                s.set("k", item?)?;
                                                io.emit(s.get("x")?.m("get", vec![s.get("k")?])?)
                                                    .await?;
                                            }
                                            Ok(Flow::Next)
                                        })?;
                                        s_gen.call(vec![job])?
                                    }])?
                                    .truth()?))
                            {
                                continue;
                            }
                            io.emit(s.get("x")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
                vec![(
                    "key",
                    s.get("_make_Emby_play_callback_2")?
                        .call(vec![s.captures()?])?,
                )],
            )?,
        )?;

        s.set(
            "next_up",
            s.get("data")?.m("get", vec![v("Items"), list(vec![])?])?,
        )?;

        if tuple(vec![v("episode"), v("season")])?.has(s.get("command")?.attr("action")?)? {
            s.set("season", s.get("command")?.attr("season")?)?;

            if (!(s.get("season")?.truth()?)
                && !(s.get("command")?.attr("title")?.truth()?)
                && !(s.get("command")?.attr("item_id")?.truth()?))
            {
                s.set(
                    "season",
                    s.get("current")?
                        .m("get", vec![v("ParentIndexNumber"), v(1i64)])?,
                )?;
            }
            if op("eq", vec![s.get("season")?, op("neg", vec![v(1i64)])?])?.truth()? {
                s.set(
                    "season",
                    s.get("max")?.kw(
                        vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("episodes")?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("x", item?)?;
                                    io.emit(
                                        s.get("x")?
                                            .m("get", vec![v("ParentIndexNumber"), v(0i64)])?,
                                    )
                                    .await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }],
                        vec![("default", v(0i64))],
                    )?,
                )?;
            }
            if !(s.get("season")?.truth()?) {
                s.set("seasons", {
                    let source = s.get("episodes")?;
                    let s = s.child()?;
                    let out = set(vec![])?;
                    for item in source.items()? {
                        s.set("x", item?)?;
                        if !(op(
                            "eq",
                            vec![
                                s.get("command")?.attr("episode")?,
                                op("neg", vec![v(1i64)])?,
                            ],
                        )?
                        .truth()?
                            || op(
                                "eq",
                                vec![
                                    s.get("x")?.m("get", vec![v("IndexNumber")])?,
                                    s.get("command")?.attr("episode")?,
                                ],
                            )?
                            .truth()?)
                        {
                            continue;
                        }
                        out.m(
                            "add",
                            vec![s.get("x")?.m("get", vec![v("ParentIndexNumber")])?],
                        )?;
                    }
                    out
                })?;

                if op(
                    "gt",
                    vec![s.get("len")?.call(vec![s.get("seasons")?])?, v(1i64)],
                )?
                .truth()?
                {
                    return Ok(Flow::Return(s.get("self")?.m(
                        "_ask_season",
                        vec![
                            s.get("item")?.at(v("Name"))?,
                            s.get("uid")?,
                            s.get("command")?.attr("episode")?,
                            s.get("dict")?.m(
                                "fromkeys",
                                vec![s.get("seasons")?, s.get("item")?.at(v("Id"))?],
                            )?,
                        ],
                    )?));
                }
                s.set(
                    "season",
                    s.get("next")?
                        .call(vec![s.get("iter")?.call(vec![s.get("seasons")?])?, v(0i64)])?,
                )?;
            }
            s.set("chosen", {
                let source = s.get("episodes")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("x", item?)?;
                    if !(op(
                        "eq",
                        vec![
                            s.get("x")?.m("get", vec![v("ParentIndexNumber")])?,
                            s.get("season")?,
                        ],
                    )?
                    .truth()?)
                    {
                        continue;
                    }
                    out.m("append", vec![s.get("x")?])?;
                }
                out
            })?;

            s.set("number", {
                if op(
                    "eq",
                    vec![
                        s.get("command")?.attr("episode")?,
                        op("neg", vec![v(1i64)])?,
                    ],
                )?
                .truth()?
                {
                    s.get("max")?.kw(
                        vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("chosen")?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("x", item?)?;
                                    io.emit(s.get("x")?.m("get", vec![v("IndexNumber"), v(0i64)])?)
                                        .await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }],
                        vec![("default", v(0i64))],
                    )?
                } else {
                    s.get("command")?.attr("episode")?
                }
            })?;

            if (op("eq", vec![s.get("command")?.attr("action")?, v("episode")])?.truth()?
                && op(
                    "gt",
                    vec![
                        s.get("sum")?.call(vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("chosen")?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("x", item?)?;
                                    io.emit(op(
                                        "eq",
                                        vec![
                                            s.get("x")?.m("get", vec![v("IndexNumber")])?,
                                            s.get("number")?,
                                        ],
                                    )?)
                                    .await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }])?,
                        v(1i64),
                    ],
                )?
                .truth()?)
            {
                return Ok(Flow::Return(v(
                    "Нашла несколько записей этой серии. Уточни вариант в Emby.",
                )));
            }
            s.set("first", {
                if op("eq", vec![s.get("command")?.attr("action")?, v("episode")])?.truth()? {
                    s.get("next")?.call(vec![
                        {
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("chosen")?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("x", item?)?;
                                    if !(op(
                                        "eq",
                                        vec![
                                            s.get("x")?.m("get", vec![v("IndexNumber")])?,
                                            s.get("number")?,
                                        ],
                                    )?
                                    .truth()?)
                                    {
                                        continue;
                                    }
                                    io.emit(s.get("x")?).await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        },
                        none(),
                    ])?
                } else {
                    s.get("next")?.call(vec![
                        {
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("chosen")?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("x", item?)?;
                                    if !(!(s
                                        .get("x")?
                                        .m("get", vec![v("UserData"), dict(vec![])?])?
                                        .m("get", vec![v("Played")])?
                                        .truth()?))
                                    {
                                        continue;
                                    }
                                    io.emit(s.get("x")?).await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        },
                        {
                            if s.get("chosen")?.truth()? {
                                s.get("chosen")?.at(v(0i64))?
                            } else {
                                none()
                            }
                        },
                    ])?
                }
            })?;

            if !(s.get("first")?.truth()?) {
                return Ok(Flow::Return(v("Этой серии нет в библиотеке.")));
            }
        } else {
            s.set("next_id", {
                if s.get("next_up")?.truth()? {
                    s.get("next_up")?.at(v(0i64))?.at(v("Id"))?
                } else {
                    none()
                }
            })?;

            s.set(
                "first",
                s.get("next")?.call(vec![
                    {
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("episodes")?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("x", item?)?;
                                if !(op("eq", vec![s.get("x")?.at(v("Id"))?, s.get("next_id")?])?
                                    .truth()?
                                    && !(s
                                        .get("x")?
                                        .m("get", vec![v("UserData"), dict(vec![])?])?
                                        .m("get", vec![v("Played")])?
                                        .truth()?))
                                {
                                    continue;
                                }
                                io.emit(s.get("x")?).await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    },
                    none(),
                ])?,
            )?;

            s.set("first", {
                let value = s.get("first")?;
                if value.truth()? {
                    value
                } else {
                    s.get("next")?.call(vec![
                        {
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("episodes")?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("x", item?)?;
                                    if !(!(s
                                        .get("x")?
                                        .m("get", vec![v("UserData"), dict(vec![])?])?
                                        .m("get", vec![v("Played")])?
                                        .truth()?))
                                    {
                                        continue;
                                    }
                                    io.emit(s.get("x")?).await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        },
                        none(),
                    ])?
                }
            })?;
        }
        if !(s.get("first")?.truth()?) {
            return Ok(Flow::Return(combine(vec![
                v("Все доступные серии «"),
                format_field(s.get("item")?.at(v("Name"))?, "", v(""))?,
                v("» уже просмотрены."),
            ])?));
        }
        // Очередь содержит только непросмотренные серии начиная с NextUp.
        s.set(
            "start",
            s.get("next")?.call(vec![
                {
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("enumerate")?.call(vec![s.get("episodes")?])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            {
                                let [part0, part1] = item?.unpack()?;
                                s.set("i", part0)?;
                                s.set("x", part1)?;
                            }
                            if !(op(
                                "eq",
                                vec![s.get("x")?.at(v("Id"))?, s.get("first")?.at(v("Id"))?],
                            )?
                            .truth()?)
                            {
                                continue;
                            }
                            io.emit(s.get("i")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                },
                v(0i64),
            ])?,
        )?;

        s.set(
            "queue",
            op(
                "add",
                vec![list(vec![s.get("first")?])?, {
                    let source = s
                        .get("episodes")?
                        .at(slice(s.get("start")?, none(), none())?)?;
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        s.set("x", item?)?;
                        if !(op(
                            "ne",
                            vec![s.get("x")?.at(v("Id"))?, s.get("first")?.at(v("Id"))?],
                        )?
                        .truth()?
                            && (tuple(vec![v("episode"), v("season")])?
                                .has(s.get("command")?.attr("action")?)?
                                || !(s
                                    .get("x")?
                                    .m("get", vec![v("UserData"), dict(vec![])?])?
                                    .m("get", vec![v("Played")])?
                                    .truth()?)))
                        {
                            continue;
                        }
                        out.m("append", vec![s.get("x")?])?;
                    }
                    out
                }],
            )?,
        )?;

        s.set(
            "label",
            combine(vec![
                format_field(s.get("item")?.at(v("Name"))?, "", v(""))?,
                v(", сезон "),
                format_field(
                    s.get("first")?
                        .m("get", vec![v("ParentIndexNumber"), v(1i64)])?,
                    "",
                    v(""),
                )?,
                v(", серия "),
                format_field(
                    s.get("first")?.m("get", vec![v("IndexNumber"), v(1i64)])?,
                    "",
                    v(""),
                )?,
            ])?,
        )?;
    } else {
        {
            let [part0, part1, part2] = tuple(vec![
                s.get("item")?,
                list(vec![s.get("item")?])?,
                s.get("item")?.at(v("Name"))?,
            ])?
            .unpack()?;
            s.set("first", part0)?;
            s.set("queue", part1)?;
            s.set("label", part2)?;
        }
    }
    s.set("offset", {
        if s.get("command")?.attr("from_start")?.truth()? {
            v(0i64)
        } else {
            s.get("int")?.call(vec![
                s.get("first")?
                    .m("get", vec![v("UserData"), dict(vec![])?])?
                    .m("get", vec![v("PlaybackPositionTicks"), v(0i64)])?,
            ])?
        }
    })?;

    s.set("series_id", {
        if s.get("self")?.attr("last_series")?.truth()? {
            s.get("self")?
                .attr("last_series")?
                .m("get", vec![v("Id")])?
        } else {
            none()
        }
    })?;

    s.set(
        "audio_title",
        s.get("SERIES_AUDIO_DEFAULTS")?
            .m("get", vec![s.get("series_id")?])?,
    )?;

    s.set("audio_index", none())?;

    if s.get("audio_title")?.truth()? {
        match (match async {
            s.set(
                "audio_index",
                io.wait(s.get("self")?.m(
                    "_preferred_audio_index",
                    vec![s.get("first")?, s.get("audio_title")?],
                )?)
                .await?,
            )?;

            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure)
                if matches(
                    &failure,
                    tuple(vec![
                        s.get("OSError")?,
                        s.get("ValueError")?,
                        s.get("httpx")?.attr("HTTPError")?,
                    ])?,
                ) =>
            {
                (|| -> Body {
                    let _ = s
                        .get("log")?
                        .m("info", vec![v("Emby preferred audio metadata unavailable")])?;
                    Ok(Flow::Next)
                })()
            }
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
    }
    // Preparation, PlayNow and confirmation share the same absolute deadline.
    match (match async {
        {
            let [part0, part1] = io
                .wait(
                    s.get("self")?
                        .m("_prepare_playback", vec![s.get("on_wait")?])?,
                )
                .await?
                .unpack()?;
            s.set("session", part0)?;
            s.set("deadline", part1)?;
        }
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("RuntimeError")?,
                    s.get("OSError")?,
                    s.get("ValueError")?,
                    s.get("httpx")?.attr("HTTPError")?,
                    s.get("asyncio")?.attr("TimeoutError")?,
                    s.get("WebSocketException")?,
                ])?,
            ) =>
        {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Emby playback session unavailable after catalogue selection: %s"),
                        s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                    ],
                )?;
                return Ok(Flow::Return(combine(vec![
                    v("Нашла: "),
                    format_field(s.get("label")?, "", v(""))?,
                    v(
                        ". Emby на телевизоре не готов к управлению. Открой Emby на телевизоре вручную и повтори. Воспроизведение не подтверждено.",
                    ),
                ])?));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    s.set("current", {
        let value = s.get("session")?.m("get", vec![v("NowPlayingItem")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    if op(
        "eq",
        vec![
            s.get("current")?.m("get", vec![v("Id")])?,
            s.get("first")?.at(v("Id"))?,
        ],
    )?
    .truth()?
    {
        s.set("sid", s.get("session")?.at(v("Id"))?)?;

        s.set("exhausted", v(false))?;

        if s.get("command")?.attr("from_start")?.truth()? {
            match (match async {
                let _ = io
                    .wait(s.get("self")?.m(
                        "_within_budget",
                        vec![
                            s.get("self")?.attr("_request")?.kw(
                                vec![
                                    v("POST"),
                                    combine(vec![
                                        v("/Sessions/"),
                                        format_field(s.get("sid")?, "", v(""))?,
                                        v("/Playing/Seek"),
                                    ])?,
                                ],
                                vec![(
                                    "body",
                                    dict(vec![
                                        (v("Command"), v("Seek")),
                                        (v("SeekPositionTicks"), v(0i64)),
                                    ])?,
                                )],
                            )?,
                            s.get("deadline")?,
                        ],
                    )?)
                    .await?;
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure) if matches(&failure, s.get("asyncio")?.attr("TimeoutError")?) => {
                    (|| -> Body {
                        s.set("exhausted", v(true))?;

                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
        if (s
            .get("session")?
            .m("get", vec![v("PlayState"), dict(vec![])?])?
            .m("get", vec![v("IsPaused")])?
            .truth()?
            && !(s.get("exhausted")?.truth()?))
        {
            match (match async {
                let _ = io
                    .wait(s.get("self")?.m(
                        "_within_budget",
                        vec![
                            s.get("self")?.attr("_request")?.kw(
                                vec![
                                    v("POST"),
                                    combine(vec![
                                        v("/Sessions/"),
                                        format_field(s.get("sid")?, "", v(""))?,
                                        v("/Playing/Unpause"),
                                    ])?,
                                ],
                                vec![("body", dict(vec![(v("Command"), v("Unpause"))])?)],
                            )?,
                            s.get("deadline")?,
                        ],
                    )?)
                    .await?;
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure) if matches(&failure, s.get("asyncio")?.attr("TimeoutError")?) => {
                    (|| -> Body {
                        s.set("exhausted", v(true))?;

                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
        if (!(s.get("exhausted")?.truth()?)
            && io
                .wait(s.get("self")?.attr("_confirm")?.kw(
                    vec![s.get("_make_Emby_play_callback_3")?.call(vec![s.captures()?])?],
                    vec![("deadline", s.get("deadline")?)],
                )?)
                .await?
                .truth()?)
        {
            s.set("answer", {
                if !(s.get("command")?.attr("from_start")?.truth()?) {
                    combine(vec![
                        v("Продолжаю: "),
                        format_field(s.get("label")?, "", v(""))?,
                        v("."),
                    ])?
                } else {
                    combine(vec![
                        v("Включаю сначала: "),
                        format_field(s.get("label")?, "", v(""))?,
                        v("."),
                    ])?
                }
            })?;

            if (s.get("audio_title")?.truth()?
                && op(
                    "ne",
                    vec![
                        {
                            let value = s.get("session")?.m("get", vec![v("PlayState")])?;
                            if value.truth()? { value } else { dict(vec![])? }
                        }
                        .m("get", vec![v("AudioStreamIndex")])?,
                        s.get("audio_index")?,
                    ],
                )?
                .truth()?)
            {
                if !(io
                    .wait(s.get("self")?.attr("_apply_preferred_audio")?.kw(
                        vec![
                            s.get("session")?,
                            s.get("first")?.at(v("Id"))?,
                            s.get("audio_title")?,
                        ],
                        vec![("deadline", s.get("deadline")?)],
                    )?)
                    .await?
                    .truth()?)
                {
                    s.set(
                        "answer",
                        op(
                            "iadd",
                            vec![
                                s.get("answer")?,
                                combine(vec![
                                    v(" Телевизор не подтвердил озвучку "),
                                    format_field(s.get("audio_title")?, "", v(""))?,
                                    v("."),
                                ])?,
                            ],
                        )?,
                    )?;
                }
            }
            return Ok(Flow::Return(s.get("answer")?));
        }
        return Ok(Flow::Return(v(
            "Телевизор пока не подтвердил воспроизведение.",
        )));
    }
    s.set(
        "play_request",
        dict(vec![
            (v("ItemIds"), {
                let source = s.get("queue")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("x", item?)?;
                    out.m("append", vec![s.get("x")?.at(v("Id"))?])?;
                }
                out
            }),
            (v("PlayCommand"), v("PlayNow")),
            (v("StartPositionTicks"), s.get("offset")?),
        ])?,
    )?;

    if !s.get("audio_index")?.is(none()) {
        {
            let value = s.get("audio_index")?;
            s.get("play_request")?.put(v("AudioStreamIndex"), value)?;
        }
    }
    if op(
        "le",
        vec![
            op(
                "sub",
                vec![s.get("deadline")?, s.get("time")?.m("monotonic", vec![])?],
            )?,
            v(0i64),
        ],
    )?
    .truth()?
    {
        // Бюджет исчерпался до отправки: запрос не отправлен — понятная подсказка.
        return Ok(Flow::Return(combine(vec![
            v("Нашла: "),
            format_field(s.get("label")?, "", v(""))?,
            v(
                ". Телевизор не успел подготовиться к запуску — ничего не отправлял. Открой Emby на телевизоре вручную и повтори.",
            ),
        ])?));
    }
    s.set("issued", s.get("time")?.m("time", vec![])?)?;

    {
        let value = none();
        s.get("self")?.field("audio_queue", value)?;
    }
    match (match async {
        let _ = io
            .wait(s.get("self")?.m(
                "_within_budget",
                vec![
                    s.get("self")?.attr("_request")?.kw(
                        vec![
                            v("POST"),
                            combine(vec![
                                v("/Sessions/"),
                                format_field(s.get("session")?.at(v("Id"))?, "", v(""))?,
                                v("/Playing"),
                            ])?,
                        ],
                        vec![("body", s.get("play_request")?)],
                    )?,
                    s.get("deadline")?,
                ],
            )?)
            .await?;
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("asyncio")?.attr("TimeoutError")?,
                    s.get("httpx")?.attr("HTTPError")?,
                ])?,
            ) =>
        {
            (|| -> Body {
                // PlayNow мог уйти, но результат неизвестен: не обещаем тишины, без дублей.
                let _ = s.get("log")?.m(
                    "warning",
                    vec![v(
                        "Emby PlayNow: ответ потерян, состояние запуска неизвестно",
                    )],
                )?;
                return Ok(Flow::Return(v(
                    "Команда могла быть отправлена, но запуск не подтверждён: проверь экран телевизора.",
                )));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    for item in s.get("range")?.call(vec![v(24i64)])?.items()? {
        s.set("_", item?)?;
        s.set(
            "left",
            op(
                "sub",
                vec![s.get("deadline")?, s.get("time")?.m("monotonic", vec![])?],
            )?,
        )?;

        if op("le", vec![s.get("left")?, v(0i64)])?.truth()? {
            break;
        }
        let _ = io
            .wait(s.get("asyncio")?.m(
                "sleep",
                vec![s.get("min")?.call(vec![v(0.5f64), s.get("left")?])?],
            )?)
            .await?;
        s.set(
            "left",
            op(
                "sub",
                vec![s.get("deadline")?, s.get("time")?.m("monotonic", vec![])?],
            )?,
        )?;

        if op("le", vec![s.get("left")?, v(0i64)])?.truth()? {
            break;
        }
        match (match async {
            s.set("actual", {
                let value = s.get("self")?.m(
                    "select_session",
                    vec![
                        io.wait(s.get("self")?.m(
                            "_within_budget",
                            vec![
                                    s.get("self")?
                                        .m("_request", vec![v("GET"), v("/Sessions")])?,
                                    s.get("deadline")?,
                                ],
                        )?)
                        .await?,
                    ],
                )?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure)
                if matches(
                    &failure,
                    tuple(vec![
                        s.get("asyncio")?.attr("TimeoutError")?,
                        s.get("httpx")?.attr("HTTPError")?,
                    ])?,
                ) =>
            {
                (|| -> Body {
                    return Ok(Flow::Break);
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
        if (op(
            "eq",
            vec![
                s.get("actual")?.m("get", vec![v("Id")])?,
                s.get("session")?.at(v("Id"))?,
            ],
        )?
        .truth()?
            && op(
                "eq",
                vec![
                    s.get("actual")?.m("get", vec![v("UserId")])?,
                    s.get("session")?.m("get", vec![v("UserId")])?,
                ],
            )?
            .truth()?
            && op(
                "eq",
                vec![
                    s.get("actual")?
                        .m("get", vec![v("NowPlayingItem"), dict(vec![])?])?
                        .m("get", vec![v("Id")])?,
                    s.get("first")?.at(v("Id"))?,
                ],
            )?
            .truth()?
            && !(s
                .get("actual")?
                .m("get", vec![v("PlayState"), dict(vec![])?])?
                .m("get", vec![v("IsPaused")])?
                .truth()?)
            && op(
                "ge",
                vec![
                    s.get("self")?.m("_activity", vec![s.get("actual")?])?,
                    op("sub", vec![s.get("issued")?, v(0.25f64)])?,
                ],
            )?
            .truth()?
            && op(
                "le",
                vec![
                    s.get("abs")?.call(vec![op(
                        "sub",
                        vec![
                            s.get("self")?.m("_position", vec![s.get("actual")?])?,
                            s.get("offset")?,
                        ],
                    )?])?,
                    op(
                        "mul",
                        vec![
                            op(
                                "add",
                                vec![
                                    op(
                                        "sub",
                                        vec![s.get("time")?.m("time", vec![])?, s.get("issued")?],
                                    )?,
                                    v(5i64),
                                ],
                            )?,
                            s.get("TICKS")?,
                        ],
                    )?,
                ],
            )?
            .truth()?)
        {
            s.set("suffix", v(""))?;

            if s.get("audio_title")?.truth()? {
                if op(
                    "gt",
                    vec![s.get("len")?.call(vec![s.get("queue")?])?, v(1i64)],
                )?
                .truth()?
                {
                    {
                        let value = s.get("AudioQueue")?.call(vec![
                            s.get("session")?.at(v("Id"))?,
                            s.get("session")?.at(v("UserId"))?,
                            s.get("frozenset")?
                                .call(vec![s.get("play_request")?.at(v("ItemIds"))?])?,
                            s.get("audio_title")?,
                            s.get("first")?.at(v("Id"))?,
                            s.get("time")?.m("monotonic", vec![])?,
                        ])?;
                        s.get("self")?.field("audio_queue", value)?;
                    }
                }
                s.set("actual_state", {
                    let value = s.get("actual")?.m("get", vec![v("PlayState")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                })?;

                if (s.get("audio_index")?.is(none())
                    || op(
                        "ne",
                        vec![
                            s.get("actual_state")?
                                .m("get", vec![v("AudioStreamIndex")])?,
                            s.get("audio_index")?,
                        ],
                    )?
                    .truth()?)
                {
                    s.set(
                        "confirmed",
                        io.wait(s.get("self")?.attr("_apply_preferred_audio")?.kw(
                            vec![
                                s.get("actual")?,
                                s.get("first")?.at(v("Id"))?,
                                s.get("audio_title")?,
                            ],
                            vec![("deadline", s.get("deadline")?)],
                        )?)
                        .await?,
                    )?;

                    if !(s.get("confirmed")?.truth()?) {
                        s.set("suffix", {
                            if s.get("audio_index")?.is(none()) {
                                combine(vec![
                                    v(" Дорожку "),
                                    format_field(s.get("audio_title")?, "", v(""))?,
                                    v(" для этой серии не нашла."),
                                ])?
                            } else {
                                combine(vec![
                                    v(" Телевизор не подтвердил озвучку "),
                                    format_field(s.get("audio_title")?, "", v(""))?,
                                    v("."),
                                ])?
                            }
                        })?;
                    }
                }
            }
            return Ok(Flow::Return(op(
                "add",
                vec![
                    combine(vec![
                        format_field(
                            {
                                if s.get("offset")?.truth()? {
                                    v("Продолжаю")
                                } else {
                                    v("Включаю")
                                }
                            },
                            "",
                            v(""),
                        )?,
                        v(": "),
                        format_field(s.get("label")?, "", v(""))?,
                        v("."),
                    ])?,
                    s.get("suffix")?,
                ],
            )?));
        }
    }
    return Ok(Flow::Return(v(
        "Команда отправлена, но телевизор пока не подтвердил воспроизведение — проверь экран телевизора.",
    )));
    Ok(Flow::Next)
}

fn handle_emby_activity(s: Scope) -> Body {
    match (match (|| -> Body {
        return Ok(Flow::Return(
            s.get("datetime")?
                .m(
                    "fromisoformat",
                    vec![
                        s.get("session")?
                            .at(v("LastActivityDate"))?
                            .m("replace", vec![v("Z"), v("+00:00")])?,
                    ],
                )?
                .m("timestamp", vec![])?,
        ));
        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("KeyError")?,
                    s.get("ValueError")?,
                    s.get("TypeError")?,
                ])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(v(0i64))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_emby_position(s: Scope) -> Body {
    s.set("state", {
        let value = s.get("session")?.m("get", vec![v("PlayState")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set(
        "position",
        s.get("int")?.call(vec![
            s.get("state")?
                .m("get", vec![v("PositionTicks"), v(0i64)])?,
        ])?,
    )?;

    s.set(
        "activity",
        s.get("cls")?.m("_activity", vec![s.get("session")?])?,
    )?;

    if (s.get("activity")?.truth()? && !(s.get("state")?.m("get", vec![v("IsPaused")])?.truth()?)) {
        // PositionTicks — последняя отчётная позиция, а не часы плеера.
        s.set(
            "elapsed",
            s.get("min")?.call(vec![
                v(15i64),
                s.get("max")?.call(vec![
                    v(0i64),
                    op(
                        "sub",
                        vec![s.get("time")?.m("time", vec![])?, s.get("activity")?],
                    )?,
                ])?,
            ])?,
        )?;

        s.set(
            "position",
            op(
                "iadd",
                vec![
                    s.get("position")?,
                    s.get("int")?.call(vec![op(
                        "mul",
                        vec![
                            op(
                                "mul",
                                vec![
                                    s.get("elapsed")?,
                                    s.get("float")?.call(vec![
                                        s.get("state")?
                                            .m("get", vec![v("PlaybackRate"), v(1i64)])?,
                                    ])?,
                                ],
                            )?,
                            s.get("TICKS")?,
                        ],
                    )?])?,
                ],
            )?,
        )?;
    }
    Ok(Flow::Return(s.get("position")?))
}

async fn handle_emby_confirm(s: Scope, io: Events) -> Body {
    s.set(
        "end",
        op(
            "add",
            vec![s.get("time")?.m("monotonic", vec![])?, s.get("timeout")?],
        )?,
    )?;

    if !s.get("deadline")?.is(none()) {
        s.set(
            "end",
            s.get("min")?
                .call(vec![s.get("end")?, s.get("deadline")?])?,
        )?;
    }
    while v(true).truth()? {
        s.set(
            "left",
            op(
                "sub",
                vec![s.get("end")?, s.get("time")?.m("monotonic", vec![])?],
            )?,
        )?;

        if op("le", vec![s.get("left")?, v(0i64)])?.truth()? {
            return Ok(Flow::Return(v(false)));
        }
        match (match async {
            s.set("actual", {
                let value = s.get("self")?.m(
                    "select_session",
                    vec![
                        io.wait(s.get("self")?.m(
                            "_within_budget",
                            vec![
                                    s.get("self")?
                                        .m("_request", vec![v("GET"), v("/Sessions")])?,
                                    s.get("end")?,
                                ],
                        )?)
                        .await?,
                    ],
                )?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure)
                if matches(
                    &failure,
                    tuple(vec![
                        s.get("asyncio")?.attr("TimeoutError")?,
                        s.get("httpx")?.attr("HTTPError")?,
                    ])?,
                ) =>
            {
                (|| -> Body { Ok(Flow::Return(v(false))) })()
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
        if s.get("predicate")?.call(vec![s.get("actual")?])?.truth()? {
            return Ok(Flow::Return(v(true)));
        }
        let _ = io
            .wait(s.get("asyncio")?.m(
                "sleep",
                vec![s.get("min")?.call(vec![
                    v(0.25f64),
                    s.get("max")?.call(vec![
                        v(0.0f64),
                        op(
                            "sub",
                            vec![s.get("end")?, s.get("time")?.m("monotonic", vec![])?],
                        )?,
                    ])?,
                ])?],
            )?)
            .await?;
    }
    Ok(Flow::Next)
}

async fn handle_emby_full_item(s: Scope, io: Events) -> Body {
    if !(s.get("item")?.m("get", vec![v("Id")])?.truth()?) {
        return Err(error(
            s.get("RuntimeError")?
                .call(vec![v("Сейчас на телевизоре ничего не играет.")])?,
        ));
    }
    s.set(
        "uid",
        s.get("json")?
            .m(
                "loads",
                vec![s.get("self")?.attr("account")?.m("read_text", vec![])?],
            )?
            .at(v("user_id"))?,
    )?;

    return Ok(Flow::Return(
        io.wait(s.get("self")?.attr("_request")?.kw(
            vec![
                v("GET"),
                combine(vec![
                    v("/Users/"),
                    format_field(s.get("uid")?, "", v(""))?,
                    v("/Items/"),
                    format_field(s.get("item")?.at(v("Id"))?, "", v(""))?,
                ])?,
            ],
            vec![(
                "params",
                dict(vec![(v("Fields"), v("MediaStreams,MediaSources,Chapters"))])?,
            )],
        )?)
        .await?,
    ));
    Ok(Flow::Next)
}

async fn handle_emby_execute(s: Scope, io: Events) -> Body {
    {
        let manager = s.get("self")?.attr("_command_lock")?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            {
                let value = list(vec![])?;
                s.get("self")?.field("last_choices", value)?;
            }
            {
                let value = none();
                s.get("self")?.field("last_series", value)?;
            }
            {
                let value = none();
                s.get("self")?.field("last_track_item", value)?;
            }
            return Ok(Flow::Return(
                io.wait(s.get("self")?.attr("_execute")?.kw(
                    vec![s.get("command")?, s.get("device")?],
                    vec![("on_wait", s.get("on_wait")?)],
                )?)
                .await?,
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
    Ok(Flow::Next)
}

fn handle_emby_execute_callback_4(s: Scope) -> Body {
    return Ok(Flow::Return(tuple(vec![
        s.get("x")?
            .m("get", vec![v("ParentIndexNumber"), v(0i64)])?,
        s.get("x")?.m("get", vec![v("IndexNumber"), v(0i64)])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_emby_execute_callback_5(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("bool")?.call(vec![
            s.get("s")?
                .m("get", vec![v("PlayState"), dict(vec![])?])?
                .m("get", vec![v("IsPaused")])?,
        ])?));
    Ok(Flow::Next)
}

fn handle_emby_execute_callback_6(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = s
            .get("bool")?
            .call(vec![s.get("s")?.m("get", vec![v("NowPlayingItem")])?])?;
        if !value.truth()? {
            value
        } else {
            v(!(s
                .get("s")?
                .m("get", vec![v("PlayState"), dict(vec![])?])?
                .m("get", vec![v("IsPaused")])?
                .truth()?))
        }
    }));
    Ok(Flow::Next)
}

fn handle_emby_execute_callback_7(s: Scope) -> Body {
    return Ok(Flow::Return(v(!(s
        .get("s")?
        .m("get", vec![v("NowPlayingItem")])?
        .truth()?))));
    Ok(Flow::Next)
}

fn handle_emby_execute_callback_8(s: Scope) -> Body {
    return Ok(Flow::Return(v(!tuple(vec![
        none(),
        s.get("item")?.m("get", vec![v("Id")])?,
    ])?
    .has(
        s.get("s")?
            .m("get", vec![v("NowPlayingItem"), dict(vec![])?])?
            .m("get", vec![v("Id")])?,
    )?)));
    Ok(Flow::Next)
}

fn handle_emby_execute_callback_9(s: Scope) -> Body {
    return Ok(Flow::Return(v(!tuple(vec![
        none(),
        s.get("item")?.m("get", vec![v("Id")])?,
    ])?
    .has(
        s.get("s")?
            .m("get", vec![v("NowPlayingItem"), dict(vec![])?])?
            .m("get", vec![v("Id")])?,
    )?)));
    Ok(Flow::Next)
}

fn handle_emby_execute_confirmed(s: Scope) -> Body {
    if s.get("current")?.truth()? {
        if (!(s.get("actual")?.truth()?)
            || op(
                "ne",
                vec![s.get("actual")?.m("get", vec![v("Id")])?, s.get("sid")?],
            )?
            .truth()?
            || op(
                "ne",
                vec![
                    s.get("actual")?.m("get", vec![v("UserId")])?,
                    s.get("session")?.m("get", vec![v("UserId")])?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(v(false)));
        }
        if op("ne", vec![s.get("command")?.attr("action")?, v("stop")])?.truth()? {
            if op(
                "ne",
                vec![
                    {
                        let value = s.get("actual")?.m("get", vec![v("NowPlayingItem")])?;
                        if value.truth()? { value } else { dict(vec![])? }
                    }
                    .m("get", vec![v("Id")])?,
                    s.get("item")?.m("get", vec![v("Id")])?,
                ],
            )?
            .truth()?
            {
                return Ok(Flow::Return(v(false)));
            }
            return Ok(Flow::Return(v({
                let value = s.get("actual")?.m("get", vec![v("PlayState")])?;
                if value.truth()? { value } else { dict(vec![])? }
            }
            .m("get", vec![v("IsPaused")])?
            .is(op(
                "eq",
                vec![s.get("command")?.attr("action")?, v("pause")],
            )?))));
        }
    }
    return Ok(Flow::Return(
        s.get("predicates")?
            .at(s.get("command")?.attr("action")?)?
            .call(vec![s.get("actual")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_emby_execute_reached(s: Scope) -> Body {
    if (s.get("current")?.truth()?
        && (!(s.get("actual")?.truth()?)
            || op(
                "ne",
                vec![s.get("actual")?.m("get", vec![v("Id")])?, s.get("sid")?],
            )?
            .truth()?
            || op(
                "ne",
                vec![
                    s.get("actual")?.m("get", vec![v("UserId")])?,
                    s.get("session")?.m("get", vec![v("UserId")])?,
                ],
            )?
            .truth()?
            || op(
                "ne",
                vec![
                    {
                        let value = s.get("actual")?.m("get", vec![v("NowPlayingItem")])?;
                        if value.truth()? { value } else { dict(vec![])? }
                    }
                    .m("get", vec![v("Id")])?,
                    s.get("item")?.m("get", vec![v("Id")])?,
                ],
            )?
            .truth()?
            || {
                let value = s.get("actual")?.m("get", vec![v("PlayState")])?;
                if value.truth()? { value } else { dict(vec![])? }
            }
            .m("get", vec![v("PositionTicks")])?
            .is(none())))
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return(op(
        "lt",
        vec![
            s.get("abs")?.call(vec![op(
                "sub",
                vec![
                    s.get("self")?.m("_position", vec![s.get("actual")?])?,
                    s.get("position")?,
                ],
            )?])?,
            op(
                "mul",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "sub",
                                vec![s.get("time")?.m("monotonic", vec![])?, s.get("issued")?],
                            )?,
                            v(3i64),
                        ],
                    )?,
                    s.get("TICKS")?,
                ],
            )?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_emby_execute_callback_10(s: Scope) -> Body {
    return Ok(Flow::Return(op(
        "lt",
        vec![
            s.get("abs")?.call(vec![op(
                "sub",
                vec![
                    s.get("float")?.call(vec![
                        s.get("s")?
                            .m("get", vec![v("PlayState"), dict(vec![])?])?
                            .m("get", vec![v("PlaybackRate"), v(1i64)])?,
                    ])?,
                    s.get("command")?.attr("value")?,
                ],
            )?])?,
            v(0.01f64),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_emby_execute_callback_11(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("x")?.m("get", vec![v("Index"), v(0i64)])?,
    ));
    Ok(Flow::Next)
}

fn handle_emby_execute_callback_12(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = op(
            "eq",
            vec![s.get("s")?.m("get", vec![v("Id")])?, s.get("sid")?],
        )?;
        if !value.truth()? {
            value
        } else {
            {
                let value = op(
                    "eq",
                    vec![
                        s.get("s")?.m("get", vec![v("UserId")])?,
                        s.get("session")?.m("get", vec![v("UserId")])?,
                    ],
                )?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = op(
                            "eq",
                            vec![
                                {
                                    let value = s.get("s")?.m("get", vec![v("NowPlayingItem")])?;
                                    if value.truth()? { value } else { dict(vec![])? }
                                }
                                .m("get", vec![v("Id")])?,
                                s.get("item")?.at(v("Id"))?,
                            ],
                        )?;
                        if !value.truth()? {
                            value
                        } else {
                            op(
                                "eq",
                                vec![
                                    {
                                        let value = s.get("s")?.m("get", vec![v("PlayState")])?;
                                        if value.truth()? { value } else { dict(vec![])? }
                                    }
                                    .m("get", vec![s.get("stream_key")?])?,
                                    s.get("index")?,
                                ],
                            )?
                        }
                    }
                }
            }
        }
    }));
    Ok(Flow::Next)
}

async fn handle_emby_execute_inner(s: Scope, io: Events) -> Body {
    match (match async{s.set("shared",s.import("torrmon",1,"shared")?)?;
if s.bind("answer", io.wait(s.get("shared")?.call(vec![s.get("command")?.attr("action")?,s.get("getattr")?.call(vec![s.get("self")?,v("account"),none()])?])?).await?)?.truth()?{
return Ok(Flow::Return(s.get("answer")?));

}
if tuple(vec![v("play"),v("episode"),v("season")])?.has(s.get("command")?.attr("action")?)?{
s.set("result", {
if s.get("on_wait")?.is(none()) { io.wait(s.get("self")?.m("play",vec![s.get("command")?])?).await? } else { io.wait(s.get("self")?.attr("play")?.kw(vec![s.get("command")?],vec![("on_wait",s.get("on_wait")?)])?).await? }
})?;

if s.get("result")?.m("startswith",vec![tuple(vec![v("Включаю:"),v("Включаю сначала:"),v("Продолжаю:")])?])?.truth()?{
let _ = s.get("self")?.m("target",vec![s.get("device")?,v(true)])?;

}
return Ok(Flow::Return(s.get("result")?));

}
if op("eq",vec![s.get("command")?.attr("action")?,v("on")])?.truth()?{
match (match async{let _ = io.wait(s.get("self")?.attr("session")?.kw(vec![],vec![("wake",v(true)),("deadline",op("add",vec![s.get("time")?.m("monotonic",vec![])?,s.get("PLAY_VOICE_LIMIT_S")?])?)])?).await?;
Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,tuple(vec![s.get("RuntimeError")?,s.get("TimeoutError")?])?)=>{s.set("exc",exception(&failure))?;async{match (match async{s.set("state", io.wait(s.get("self")?.attr("tv")?.m("power_state",vec![])?).await?)?;

Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,s.get("Exception")?)=>{(||->Body{s.set("state", none())?;

Ok(Flow::Next)})()},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}
if op("eq",vec![s.get("state")?,v("on")])?.truth()?{
return Ok(Flow::Return(combine(vec![v("Телевизор включён, но Emby не открылся: "),format_field({
let value=s.get("str")?.call(vec![s.get("exc")?])?;if value.truth()? {value} else { v("превышено время ожидания") }
},"",v(""))?])?));

}
return Ok(Flow::Return(combine(vec![v("Emby не открылся: "),format_field({
let value=s.get("str")?.call(vec![s.get("exc")?])?;if value.truth()? {value} else { v("превышено время ожидания") }
},"",v(""))?])?));
Ok::<Flow,PyErr>(Flow::Next)}.await},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}
let _ = s.get("self")?.m("target",vec![s.get("device")?,v(true)])?;
return Ok(Flow::Return(v("Телевизор включён. Emby открыт.")));

}
if op("eq",vec![s.get("command")?.attr("action")?,v("off")])?.truth()?{
if io.wait(s.get("self")?.attr("tv")?.m("power_off",vec![])?).await?.is(v(false)){
return Ok(Flow::Return(v("Телевизор сейчас не отвечает по сети. Возможно, он уже выключен.")));

}
let _ = s.get("self")?.m("target",vec![s.get("device")?,v(false)])?;
return Ok(Flow::Return(v("Выключаю телевизор.")));

}
if op("eq",vec![s.get("command")?.attr("action")?,v("restart")])?.truth()?{
let _ = io.wait(s.get("self")?.attr("tv")?.m("restart_emby",vec![])?).await?;
let _ = s.get("self")?.m("target",vec![s.get("device")?,v(true)])?;
return Ok(Flow::Return(v("Перезапускаю Emby на телевизоре.")));

}
if op("eq",vec![s.get("command")?.attr("action")?,v("input")])?.truth()?{
return Ok(Flow::Return(v("Переключать вход телевизора я пока не умею — извини. Могу включить, выключить или изменить громкость.")));

}
if op("eq",vec![s.get("command")?.attr("action")?,v("help")])?.truth()?{
return Ok(Flow::Return(v("Могу включить фильм или сериал, продолжить просмотр, выбрать серию и сезон, перемотать вперёд или назад, переключить озвучку и субтитры, изменить громкость и скорость.")));

}
if (op("eq",vec![s.get("command")?.attr("action")?,v("clarify")])?.truth()? && op("eq",vec![s.get("command")?.attr("kind")?,v("Series")])?.truth()?){
return Ok(Flow::Return(v("Уточните один номер сезона и одну серию.")));

}
if op("eq",vec![s.get("command")?.attr("action")?,v("clarify")])?.truth()?{
return Ok(Flow::Return(v("Уточни команду для телевизора: включить фильм, пауза, продолжить, остановить или перемотать на нужное время.")));

}
if tuple(vec![v("volume"),v("volume_get"),v("louder"),v("quieter"),v("mute"),v("unmute")])?.has(s.get("command")?.attr("action")?)?{
s.set("actual", io.wait(s.get("self")?.attr("tv")?.m("sound",vec![s.get("command")?.attr("action")?,s.get("command")?.attr("value")?])?).await?)?;

let _ = s.get("self")?.m("target",vec![s.get("device")?,v(true)])?;
if tuple(vec![v("mute"),v("unmute")])?.has(s.get("command")?.attr("action")?)?{
return Ok(Flow::Return({
if s.get("actual")?.truth()? { v("Звук выключен.") } else { v("Звук включён.") }
}));

}
return Ok(Flow::Return(combine(vec![v("Громкость телевизора "),format_field(s.get("actual")?,"",v(""))?,v(".")])?));

}
if op("eq",vec![s.get("command")?.attr("action")?,v("find")])?.truth()?{
return Ok(Flow::Return(io.wait(s.get("self")?.m("search",vec![s.get("command")?])?).await?));

}
// A request about the film on screen must not turn on the TV
// or silently select the last title from viewing history.
s.set("current", op("eq",vec![s.get("command")?.attr("kind")?,v("current")])?)?;

s.set("session", io.wait(s.get("self")?.attr("session")?.kw(vec![],vec![("wake",{
let value=op("eq",vec![s.get("command")?.attr("action")?,v("resume")])?;if !value.truth()? {value} else { v(!(s.get("current")?.truth()?)) }
}),("deadline",op("add",vec![s.get("time")?.m("monotonic",vec![])?,s.get("PLAY_VOICE_LIMIT_S")?])?)])?).await?)?;

s.set("sid", s.get("session")?.at(v("Id"))?)?;

s.set("state", {
let value=s.get("session")?.m("get",vec![v("PlayState")])?;if value.truth()? {value} else { dict(vec![])? }
})?;

s.set("item", {
let value=s.get("session")?.m("get",vec![v("NowPlayingItem")])?;if value.truth()? {value} else { dict(vec![])? }
})?;

if (s.get("current")?.truth()? && !(s.get("item")?.truth()?)){
return Ok(Flow::Return(v("Сейчас на телевизоре ничего не играет.")));

}
if (s.get("current")?.truth()? && tuple(vec![v("Audio"),v("AudioBook")])?.has(s.get("item")?.m("get",vec![v("Type")])?)?){
return Ok(Flow::Return(v("Сейчас фильм не идёт.")));

}
if (op("eq",vec![s.get("command")?.attr("action")?,v("resume")])?.truth()? && !(s.get("item")?.truth()?)){
s.set("cfg", s.get("json")?.m("loads",vec![s.get("self")?.attr("account")?.m("read_text",vec![])?])?)?;

s.set("recent", io.wait(s.get("self")?.attr("_request")?.kw(vec![v("GET"),combine(vec![v("/Users/"),format_field(s.get("cfg")?.at(v("user_id"))?,"",v(""))?,v("/Items/Resume")])?],vec![("params",dict(vec![(v("IncludeItemTypes"),v("Movie,Episode")),(v("Limit"),v(1i64))])?)])?).await?.m("get",vec![v("Items"),list(vec![])?])?)?;

if !(s.get("recent")?.truth()?){
return Ok(Flow::Return(v("Нет незаконченного просмотра. Назови фильм или сериал.")));

}
s.set("last", s.get("recent")?.at(v(0i64))?)?;

s.set("is_episode", op("eq",vec![s.get("last")?.m("get",vec![v("Type")])?,v("Episode")])?)?;

s.set("title", {
if s.get("is_episode")?.truth()? { s.get("last")?.m("get",vec![v("SeriesName")])? } else { s.get("last")?.m("get",vec![v("Name")])? }
})?;

if !(s.get("title")?.truth()?){
return Ok(Flow::Return(v("Назови фильм или сериал, который нужно продолжить.")));

}
return Ok(Flow::Return(io.wait(s.get("self")?.m("_execute",vec![s.get("Command")?.call(vec![v("play"),s.get("normal")?.call(vec![s.get("title")?])?,{
if s.get("is_episode")?.truth()? { v("Series") } else { v("Movie") }
}])?,s.get("device")?])?).await?));

}
if op("eq",vec![s.get("command")?.attr("action")?,v("what")])?.truth()?{
s.set("label", s.get("item")?.m("get",vec![v("Name"),v("ничего")])?)?;

if s.get("item")?.m("get",vec![v("SeriesName")])?.truth()?{
s.set("label", combine(vec![format_field(s.get("item")?.at(v("SeriesName"))?,"",v(""))?,v(", сезон "),format_field(s.get("item")?.m("get",vec![v("ParentIndexNumber"),v(1i64)])?,"",v(""))?,v(", серия "),format_field(s.get("item")?.m("get",vec![v("IndexNumber"),v(1i64)])?,"",v(""))?])?)?;


}
if (s.get("current")?.truth()? && s.get("state")?.m("get",vec![v("IsPaused")])?.truth()?){
return Ok(Flow::Return(op("add",vec![op("add",vec![v("На паузе «"),s.get("label")?])?,v("».")])?));

}
return Ok(Flow::Return(op("add",vec![op("add",vec![v("Сейчас идёт: "),s.get("label")?])?,v(".")])?));

}
if (s.get("current")?.truth()? && op("eq",vec![s.get("command")?.attr("action")?,v("duration")])?.truth()?){
s.set("duration", s.get("int")?.call(vec![{
let value=s.get("item")?.m("get",vec![v("RunTimeTicks")])?;if value.truth()? {value} else { v(0i64) }
}])?)?;

if op("le",vec![s.get("duration")?,v(0i64)])?.truth()?{
return Ok(Flow::Return(v("Длительность фильма пока неизвестна.")));

}
return Ok(Flow::Return(op("add",vec![op("add",vec![v("Фильм длится "),s.get("say_duration")?.kw(vec![op("truediv",vec![s.get("duration")?,s.get("TICKS")?])?],vec![("accusative",v(true))])?])?,v(".")])?));

}
if (s.get("current")?.truth()? && op("eq",vec![s.get("command")?.attr("action")?,v("rate")])?.truth()?){
s.set("speed", s.get("float")?.call(vec![{
let value=s.get("state")?.m("get",vec![v("PlaybackRate"),v(1i64)])?;if value.truth()? {value} else { v(0i64) }
}])?)?;

if !({
let left=v(0i64);let right=s.get("speed")?;if op("lt",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=v(16i64);if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
}.truth()?){
return Ok(Flow::Return(v("Не удалось определить скорость просмотра.")));

}
if op("eq",vec![s.get("speed")?,v(1i64)])?.truth()?{
return Ok(Flow::Return(v("Фильм идёт на обычной скорости.")));

}
return Ok(Flow::Return(op("add",vec![op("add",vec![v("Скорость фильма "),combine(vec![format_field(s.get("speed")?,"",combine(vec![v("g")])?)?])?.m("replace",vec![v("."),v(",")])?])?,v(" от обычной.")])?));

}
if (tuple(vec![v("position"),v("remaining")])?.has(s.get("command")?.attr("action")?)? && s.get("current")?.truth()?){
if s.get("state")?.m("get",vec![v("PositionTicks")])?.is(none()){
return Ok(Flow::Return(v("Телевизор не сообщил текущую позицию.")));

}
s.set("position", s.get("max")?.call(vec![v(0i64),s.get("self")?.m("_position",vec![s.get("session")?])?])?)?;

if op("eq",vec![s.get("command")?.attr("action")?,v("position")])?.truth()?{
if !(s.get("position")?.truth()?){
return Ok(Flow::Return(v("Фильм в самом начале.")));

}
return Ok(Flow::Return(op("add",vec![op("add",vec![v("От начала фильма прошло "),s.get("say_duration")?.call(vec![op("truediv",vec![s.get("position")?,s.get("TICKS")?])?])?])?,v(".")])?));

}
s.set("duration", s.get("int")?.call(vec![{
let value=s.get("item")?.m("get",vec![v("RunTimeTicks")])?;if value.truth()? {value} else { v(0i64) }
}])?)?;

if op("le",vec![s.get("duration")?,v(0i64)])?.truth()?{
return Ok(Flow::Return(v("Длительность фильма пока неизвестна.")));

}
s.set("speed", s.get("float")?.call(vec![{
let value=s.get("state")?.m("get",vec![v("PlaybackRate")])?;if value.truth()? {value} else { v(1i64) }
}])?)?;

if !({
let left=v(0i64);let right=s.get("speed")?;if op("lt",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=v(16i64);if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
}.truth()?){
return Ok(Flow::Return(v("Не удалось определить скорость просмотра.")));

}
if op("ge",vec![s.get("position")?,s.get("duration")?])?.truth()?{
return Ok(Flow::Return(v("Фильм уже закончился.")));

}
s.set("prefix", {
if s.get("state")?.m("get",vec![v("IsPaused")])?.truth()? { v("Фильм на паузе. ") } else { v("") }
})?;

return Ok(Flow::Return(op("add",vec![op("add",vec![op("add",vec![s.get("prefix")?,v("До конца просмотра примерно ")])?,s.get("say_duration")?.call(vec![op("truediv",vec![op("truediv",vec![op("sub",vec![s.get("duration")?,s.get("position")?])?,s.get("TICKS")?])?,s.get("speed")?])?])?])?,v(".")])?));

}
if op("eq",vec![s.get("command")?.attr("action")?,v("remaining")])?.truth()?{
s.set("minutes", s.get("max")?.call(vec![v(0i64),s.get("round")?.call(vec![op("truediv",vec![op("truediv",vec![op("sub",vec![s.get("int")?.call(vec![s.get("item")?.m("get",vec![v("RunTimeTicks"),v(0i64)])?])?,s.get("self")?.m("_position",vec![s.get("session")?])?])?,s.get("TICKS")?])?,v(60i64)])?])?])?)?;

return Ok(Flow::Return({
if s.get("item")?.truth()? { combine(vec![v("До конца примерно "),format_field(s.get("minutes")?,"",v(""))?,v(" минут.")])? } else { v("Сейчас ничего не играет.") }
}));

}
s.set("simple", dict(vec![(v("pause"),v("Pause")),(v("resume"),v("Unpause")),(v("stop"),v("Stop")),(v("next"),v("NextTrack")),(v("prev"),v("PreviousTrack"))])?)?;

if s.get("simple")?.has(s.get("command")?.attr("action")?)?{
if !(s.get("item")?.truth()?){
if op("eq",vec![s.get("command")?.attr("action")?,v("stop")])?.truth()?{
return Ok(Flow::Return(v("Просмотр уже остановлен.")));

}
return Ok(Flow::Return(v("Сейчас на телевизоре ничего не играет. Назови фильм или сериал.")));

}
s.set("boundary", {
if op("eq",vec![s.get("command")?.attr("action")?,v("prev")])?.truth()? { op("eq",vec![s.get("int")?.call(vec![s.get("session")?.m("get",vec![v("PlaylistIndex"),v(0i64)])?])?,v(0i64)])? } else { op("ge",vec![s.get("int")?.call(vec![s.get("session")?.m("get",vec![v("PlaylistIndex"),v(0i64)])?])?,op("sub",vec![s.get("int")?.call(vec![s.get("session")?.m("get",vec![v("PlaylistLength"),v(0i64)])?])?,v(1i64)])?])? }
})?;

if (tuple(vec![v("next"),v("prev")])?.has(s.get("command")?.attr("action")?)? && s.get("boundary")?.truth()?){
if !(s.get("item")?.m("get",vec![v("SeriesId")])?.truth()?){
return Ok(Flow::Return(v("В очереди нет другой серии. Назови сериал или номер серии.")));

}
s.set("uid", s.get("json")?.m("loads",vec![s.get("self")?.attr("account")?.m("read_text",vec![])?])?.at(v("user_id"))?)?;

s.set("episodes", io.wait(s.get("self")?.attr("_request")?.kw(vec![v("GET"),combine(vec![v("/Shows/"),format_field(s.get("item")?.at(v("SeriesId"))?,"",v(""))?,v("/Episodes")])?],vec![("params",dict(vec![(v("UserId"),s.get("uid")?),(v("IsMissing"),v("false"))])?)])?).await?.m("get",vec![v("Items"),list(vec![])?])?)?;

s.set("episodes", s.get("sorted")?.kw(vec![{
let s_gen=s.get("_rust_iter")?;let source=s.get("episodes")?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("x", item?)?;
if !((op("gt",vec![s.get("x")?.m("get",vec![v("ParentIndexNumber"),v(0i64)])?,v(0i64)])?.truth()? && !(s.get("any")?.call(vec![{
let s_gen=s.get("_rust_iter")?;let source=tuple(vec![v("IsVirtualItem"),v("IsMissing"),v("IsVirtualUnaired")])?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("k", item?)?;
io.emit(s.get("x")?.m("get",vec![s.get("k")?])?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}])?.truth()?))){continue;}io.emit(s.get("x")?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}],vec![("key",s.get("_make_Emby__execute_callback_4")?.call(vec![s.captures()?])?)])?)?;

s.set("current_index", s.get("next")?.call(vec![{
let s_gen=s.get("_rust_iter")?;let source=s.get("enumerate")?.call(vec![s.get("episodes")?])?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
{
let [part0,part1]=item?.unpack()?;s.set("i", part0)?;
s.set("x", part1)?;

}if !(op("eq",vec![s.get("x")?.at(v("Id"))?,s.get("item")?.at(v("Id"))?])?.truth()?){continue;}io.emit(s.get("i")?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
},none()])?)?;

s.set("target", {
if !s.get("current_index")?.is(none()) { op("add",vec![s.get("current_index")?,{
if op("eq",vec![s.get("command")?.attr("action")?,v("next")])?.truth()? { v(1i64) } else { op("neg",vec![v(1i64)])? }
}])? } else { op("neg",vec![v(1i64)])? }
})?;

if !({
let left=v(0i64);let right=s.get("target")?;if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=s.get("len")?.call(vec![s.get("episodes")?])?;if op("lt",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
}.truth()?){
return Ok(Flow::Return(v("Другой серии в этом направлении нет.")));

}
s.set("episode", s.get("episodes")?.at(s.get("target")?)?)?;

return Ok(Flow::Return(io.wait(s.get("self")?.m("_execute",vec![s.get("Command")?.kw(vec![v("episode")],vec![("kind",v("Series")),("season",s.get("episode")?.at(v("ParentIndexNumber"))?),("episode",s.get("episode")?.at(v("IndexNumber"))?),("from_start",v(true))])?,s.get("device")?])?).await?));

}
if (s.get("current")?.truth()? && !(s.get("item")?.m("get",vec![v("Id")])?.truth()?)){
return Ok(Flow::Return(v("Не удалось определить текущее видео.")));

}
if (s.get("current")?.truth()? && tuple(vec![v("pause"),v("resume")])?.has(s.get("command")?.attr("action")?)?){
if s.get("state")?.m("get",vec![v("IsPaused")])?.is(op("eq",vec![s.get("command")?.attr("action")?,v("pause")])?){
return Ok(Flow::Return({
if op("eq",vec![s.get("command")?.attr("action")?,v("pause")])?.truth()? { v("Фильм уже на паузе.") } else { v("Фильм уже идёт.") }
}));

}

}
s.set("name", s.get("simple")?.at(s.get("command")?.attr("action")?)?)?;

let _ = io.wait(s.get("self")?.attr("_request")?.kw(vec![v("POST"),combine(vec![v("/Sessions/"),format_field(s.get("sid")?,"",v(""))?,v("/Playing/"),format_field(s.get("name")?,"",v(""))?])?],vec![("body",dict(vec![(v("Command"),s.get("name")?)])?)])?).await?;
s.set("predicates", dict(vec![(v("pause"),s.get("_make_Emby__execute_callback_5")?.call(vec![s.captures()?])?),(v("resume"),s.get("_make_Emby__execute_callback_6")?.call(vec![s.captures()?])?),(v("stop"),s.get("_make_Emby__execute_callback_7")?.call(vec![s.captures()?])?),(v("next"),s.get("_make_Emby__execute_callback_8")?.call(vec![s.captures()?])?),(v("prev"),s.get("_make_Emby__execute_callback_9")?.call(vec![s.captures()?])?)])?)?;

s.set("confirmed",s.get("_make_Emby__execute_confirmed")?.call(vec![s.captures()?])?)?;
if !(io.wait(s.get("self")?.attr("_confirm")?.kw(vec![s.get("confirmed")?],vec![("timeout",{
if tuple(vec![v("next"),v("prev")])?.has(s.get("command")?.attr("action")?)? { v(10i64) } else { v(4i64) }
})])?).await?.truth()?){
return Ok(Flow::Return(v("Телевизор пока не подтвердил команду. Попробуй ещё раз.")));

}

}else{
if tuple(vec![v("seek"),v("seek_absolute"),v("start"),v("middle"),v("chapter_next"),v("chapter_prev"),v("intro")])?.has(s.get("command")?.attr("action")?)?{
if !(s.get("state")?.m("get",vec![v("CanSeek")])?.truth()?){
return Ok(Flow::Return(v("Сейчас перемотка недоступна.")));

}
if (s.get("current")?.truth()? && !(s.get("item")?.m("get",vec![v("Id")])?.truth()?)){
return Ok(Flow::Return(v("Не удалось определить текущее видео.")));

}
if (s.get("current")?.truth()? && op("eq",vec![s.get("command")?.attr("action")?,v("seek")])?.truth()? && s.get("state")?.m("get",vec![v("PositionTicks")])?.is(none())){
return Ok(Flow::Return(v("Телевизор не сообщил текущую позицию.")));

}
s.set("position", {
if op("eq",vec![s.get("command")?.attr("action")?,v("seek")])?.truth()? { s.get("max")?.call(vec![v(0i64),op("add",vec![s.get("self")?.m("_position",vec![s.get("session")?])?,s.get("int")?.call(vec![op("mul",vec![s.get("command")?.attr("value")?,s.get("TICKS")?])?])?])?])? } else { s.get("int")?.call(vec![op("mul",vec![s.get("command")?.attr("value")?,s.get("TICKS")?])?])? }
})?;

if tuple(vec![v("chapter_next"),v("chapter_prev"),v("intro")])?.has(s.get("command")?.attr("action")?)?{
s.set("full", io.wait(s.get("self")?.attr("_request")?.kw(vec![v("GET"),combine(vec![v("/Users/"),format_field(s.get("json")?.m("loads",vec![s.get("self")?.attr("account")?.m("read_text",vec![])?])?.at(v("user_id"))?,"",v(""))?,v("/Items/"),format_field(s.get("item")?.at(v("Id"))?,"",v(""))?])?],vec![("params",dict(vec![(v("Fields"),v("Chapters"))])?)])?).await?)?;

s.set("chapters", {
let value=s.get("full")?.m("get",vec![v("Chapters")])?;if value.truth()? {value} else { list(vec![])? }
})?;

s.set("now", s.get("self")?.m("_position",vec![s.get("session")?])?)?;

if op("eq",vec![s.get("command")?.attr("action")?,v("intro")])?.truth()?{
s.set("positions", {
let source=s.get("chapters")?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("x", item?)?;
if !((op("eq",vec![s.get("x")?.m("get",vec![v("MarkerType")])?,v("IntroEnd")])?.truth()? && op("gt",vec![s.get("int")?.call(vec![s.get("x")?.at(v("StartPositionTicks"))?])?,s.get("now")?])?.truth()?)){continue;}out.m("append",vec![s.get("int")?.call(vec![s.get("x")?.at(v("StartPositionTicks"))?])?])?;
}out
})?;


}else{
s.set("positions", {
let source=s.get("chapters")?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("x", item?)?;
if !({
if op("eq",vec![s.get("command")?.attr("action")?,v("chapter_next")])?.truth()? { op("gt",vec![s.get("int")?.call(vec![s.get("x")?.at(v("StartPositionTicks"))?])?,op("add",vec![s.get("now")?,s.get("TICKS")?])?])? } else { op("lt",vec![s.get("int")?.call(vec![s.get("x")?.at(v("StartPositionTicks"))?])?,op("sub",vec![s.get("now")?,op("mul",vec![v(3i64),s.get("TICKS")?])?])?])? }
}.truth()?){continue;}out.m("append",vec![s.get("int")?.call(vec![s.get("x")?.at(v("StartPositionTicks"))?])?])?;
}out
})?;


}
if !(s.get("positions")?.truth()?){
return Ok(Flow::Return(v("В этом видео нет подходящей метки главы или заставки.")));

}
s.set("position", {
if op("eq",vec![s.get("command")?.attr("action")?,v("chapter_prev")])?.truth()? { s.get("max")?.call(vec![s.get("positions")?])? } else { s.get("min")?.call(vec![s.get("positions")?])? }
})?;


}
s.set("duration", s.get("item")?.m("get",vec![v("RunTimeTicks")])?)?;

if op("eq",vec![s.get("command")?.attr("action")?,v("middle")])?.truth()?{
if op("le",vec![s.get("int")?.call(vec![{
let value=s.get("duration")?;if value.truth()? {value} else { v(0i64) }
}])?,v(0i64)])?.truth()?{
return Ok(Flow::Return(v("Длительность фильма пока неизвестна.")));

}
s.set("position", op("floordiv",vec![s.get("int")?.call(vec![s.get("duration")?])?,v(2i64)])?)?;


}
if (s.get("current")?.truth()? && op("eq",vec![s.get("command")?.attr("action")?,v("seek")])?.truth()? && s.get("duration")?.truth()? && op("ge",vec![s.get("position")?,s.get("int")?.call(vec![s.get("duration")?])?])?.truth()?){
return Ok(Flow::Return(v("Это уже за пределами фильма. Перемотку не выполняю.")));

}
if s.get("duration")?.truth()?{
s.set("position", s.get("min")?.call(vec![s.get("position")?,s.get("max")?.call(vec![v(0i64),op("sub",vec![s.get("int")?.call(vec![s.get("duration")?])?,s.get("TICKS")?])?])?])?)?;


}
let _ = io.wait(s.get("self")?.attr("_request")?.kw(vec![v("POST"),combine(vec![v("/Sessions/"),format_field(s.get("sid")?,"",v(""))?,v("/Playing/Seek")])?],vec![("body",dict(vec![(v("Command"),v("Seek")),(v("SeekPositionTicks"),s.get("position")?)])?)])?).await?;
s.set("issued", s.get("time")?.m("monotonic",vec![])?)?;

s.set("reached",s.get("_make_Emby__execute_reached")?.call(vec![s.captures()?])?)?;
if !(io.wait(s.get("self")?.m("_confirm",vec![s.get("reached")?])?).await?.truth()?){
return Ok(Flow::Return(v("Телевизор пока не подтвердил перемотку. Попробуй ещё раз.")));

}

}else{
if tuple(vec![v("favorite"),v("unfavorite"),v("watched"),v("unwatched")])?.has(s.get("command")?.attr("action")?)?{
if !(s.get("item")?.truth()?){
return Ok(Flow::Return(v("Сначала включи фильм или серию.")));

}
s.set("uid", s.get("json")?.m("loads",vec![s.get("self")?.attr("account")?.m("read_text",vec![])?])?.at(v("user_id"))?)?;

s.set("favorite", v(tuple(vec![v("favorite"),v("unfavorite")])?.has(s.get("command")?.attr("action")?)?))?;

s.set("enabled", v(tuple(vec![v("favorite"),v("watched")])?.has(s.get("command")?.attr("action")?)?))?;

s.set("collection", {
if s.get("favorite")?.truth()? { v("FavoriteItems") } else { v("PlayedItems") }
})?;

s.set("result", io.wait(s.get("self")?.m("_request",vec![{
if s.get("enabled")?.truth()? { v("POST") } else { v("DELETE") }
},combine(vec![v("/Users/"),format_field(s.get("uid")?,"",v(""))?,v("/"),format_field(s.get("collection")?,"",v(""))?,v("/"),format_field(s.get("item")?.at(v("Id"))?,"",v(""))?])?])?).await?)?;

if op("ne",vec![s.get("result")?.m("get",vec![{
if s.get("favorite")?.truth()? { v("IsFavorite") } else { v("Played") }
}])?,s.get("enabled")?])?.truth()?{
return Ok(Flow::Return(v("Emby не подтвердил изменение.")));

}
return Ok(Flow::Return(dict(vec![(v("favorite"),v("Добавила в избранное.")),(v("unfavorite"),v("Убрала из избранного.")),(v("watched"),v("Отметила просмотренным.")),(v("unwatched"),v("Отметила непросмотренным."))])?.at(s.get("command")?.attr("action")?)?));

}else{
s.set("general", dict(vec![(v("home"),v("GoHome")),(v("back"),v("Back")),(v("search"),v("GoToSearch")),(v("select"),v("Select")),(v("speed"),v("SetPlaybackRate")),(v("up"),v("MoveUp")),(v("down"),v("MoveDown")),(v("left"),v("MoveLeft")),(v("right"),v("MoveRight")),(v("settings"),v("GoToSettings"))])?)?;

s.set("arguments", dict(vec![])?)?;

s.set("check", none())?;

if op("eq",vec![s.get("command")?.attr("action")?,v("speed")])?.truth()?{
if !({
let left=v(0.25f64);let right=s.get("command")?.attr("value")?;if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=v(2i64);if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
}.truth()?){
return Ok(Flow::Return(v("Скорость можно выбрать от четверти до двух.")));

}
s.set("arguments", dict(vec![(v("PlaybackRate"),s.get("str")?.call(vec![s.get("command")?.attr("value")?])?)])?)?;

s.set("check", s.get("_make_Emby__execute_callback_10")?.call(vec![s.captures()?])?)?;


}
if tuple(vec![v("audio"),v("audio_name"),v("sub_on"),v("sub_eng"),v("sub_off"),v("audio_index"),v("subtitle_index"),v("audio_list"),v("sub_list")])?.has(s.get("command")?.attr("action")?)?{
if !(s.get("item")?.m("get",vec![v("Id")])?.truth()?){
return Ok(Flow::Return(v("Сейчас на телевизоре ничего не играет.")));

}
s.set("streams", io.wait(s.get("self")?.m("_media_streams",vec![s.get("item")?,s.get("state")?])?).await?)?;

s.set("kind", {
if s.get("command")?.attr("action")?.m("startswith",vec![v("audio")])?.truth()? { v("Audio") } else { v("Subtitle") }
})?;

s.set("available", s.get("sorted")?.kw(vec![{
let s_gen=s.get("_rust_iter")?;let source=s.get("streams")?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("x", item?)?;
if !(op("eq",vec![s.get("x")?.m("get",vec![v("Type")])?,s.get("kind")?])?.truth()?){continue;}io.emit(s.get("x")?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}],vec![("key",s.get("_make_Emby__execute_callback_11")?.call(vec![s.captures()?])?)])?)?;

if (s.get("command")?.attr("item_id")?.truth()? && op("ne",vec![s.get("command")?.attr("item_id")?,s.get("item")?.at(v("Id"))?])?.truth()?){
return Ok(Flow::Return(v("Видео сменилось. Спроси ещё раз, какие дорожки есть.")));

}
if tuple(vec![v("audio_list"),v("sub_list")])?.has(s.get("command")?.attr("action")?)?{
if !(s.get("available")?.truth()?){
return Ok(Flow::Return(v("В этом видео нет доступных дорожек.")));

}
{
let value=s.get("item")?.at(v("Id"))?;s.get("self")?.field("last_track_item",value)?;
}
s.set("heading", {
if op("eq",vec![s.get("kind")?,v("Audio")])?.truth()? { v("Доступны озвучки.") } else { v("Доступны субтитры.") }
})?;

s.set("labels", {
let source=s.get("zip")?.call(vec![s.get("TRACK_ORDINALS")?,s.get("available")?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
{
let [part0,part1]=item?.unpack()?;s.set("ordinal", part0)?;
s.set("stream", part1)?;

}out.m("append",vec![combine(vec![format_field(s.get("ordinal")?,"",v(""))?,v(" дорожка. "),format_field(s.get("_spoken_track_name")?.call(vec![s.get("stream")?])?,"",v(""))?,v(".")])?])?;
}out
})?;

if op("gt",vec![s.get("len")?.call(vec![s.get("available")?])?,s.get("len")?.call(vec![s.get("TRACK_ORDINALS")?])?])?.truth()?{
let _ = s.get("labels")?.m("append",vec![combine(vec![v("Перечислила первые восемь из "),format_field(s.get("len")?.call(vec![s.get("available")?])?,"",v(""))?,v(".")])?])?;

}
s.set("question", v("Какую дорожку включить? Скажи номер."))?;

return Ok(Flow::Return(v("\n").m("join",vec![list({
let mut args=Vec::new();args.push(s.get("heading")?);for item in s.get("labels")?.items()?{args.push(item?);}args.push(s.get("question")?);args
})?])?));

}
s.set("language", {
let value=s.get("command")?.attr("title")?;if value.truth()? {value} else { {
if op("eq",vec![s.get("command")?.attr("action")?,v("sub_eng")])?.truth()? { v("eng") } else { v("rus") }
} }
})?;

s.set("language_codes", dict(vec![(v("rus"),tuple(vec![v("rus"),v("ru")])?),(v("eng"),tuple(vec![v("eng"),v("en")])?)])?.m("get",vec![s.get("language")?,tuple(vec![s.get("language")?])?])?)?;

s.set("choices", {
let source=s.get("available")?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("x", item?)?;
if !(s.get("language_codes")?.has(s.get("str")?.call(vec![s.get("x")?.m("get",vec![v("Language"),v("")])?])?.m("lower",vec![])?)?){continue;}out.m("append",vec![s.get("x")?])?;
}out
})?;

if op("eq",vec![s.get("command")?.attr("action")?,v("audio_name")])?.truth()?{
s.set("choices", s.get("_named_audio")?.call(vec![s.get("available")?,s.get("command")?.attr("title")?])?)?;

if op("gt",vec![s.get("len")?.call(vec![s.get("choices")?])?,v(1i64)])?.truth()?{
return Ok(Flow::Return(v("Есть несколько дорожек с таким названием. Скажи номер нужной озвучки.")));

}

}else{
if tuple(vec![v("audio_index"),v("subtitle_index")])?.has(s.get("command")?.attr("action")?)?{
s.set("choices", {
if op("ge",vec![s.get("command")?.attr("value")?,v(1i64)])?.truth()? { s.get("available")?.at(slice(op("sub",vec![s.get("int")?.call(vec![s.get("command")?.attr("value")?])?,v(1i64)])?,s.get("int")?.call(vec![s.get("command")?.attr("value")?])?,none())?)? } else { list(vec![])? }
})?;


}else{
if (op("eq",vec![s.get("command")?.attr("action")?,v("sub_on")])?.truth()? && !(s.get("command")?.attr("title")?.truth()?) && !(s.get("choices")?.truth()?)){
s.set("choices", s.get("available")?)?;


}

}

}
if (!(s.get("choices")?.truth()?) && op("ne",vec![s.get("command")?.attr("action")?,v("sub_off")])?.truth()?){
return Ok(Flow::Return(v("В этом видео нет нужной звуковой дорожки или субтитров.")));

}
s.set("index", {
if op("eq",vec![s.get("command")?.attr("action")?,v("sub_off")])?.truth()? { op("neg",vec![v(1i64)])? } else { s.get("choices")?.at(v(0i64))?.at(v("Index"))? }
})?;

s.set("name", {
if op("eq",vec![s.get("kind")?,v("Audio")])?.truth()? { v("SetAudioStreamIndex") } else { v("SetSubtitleStreamIndex") }
})?;

s.set("arguments", dict(vec![(v("Index"),s.get("str")?.call(vec![s.get("index")?])?)])?)?;

s.set("stream_key", {
if op("eq",vec![s.get("kind")?,v("Audio")])?.truth()? { v("AudioStreamIndex") } else { v("SubtitleStreamIndex") }
})?;

s.set("check", s.get("_make_Emby__execute_callback_12")?.call(vec![s.captures()?])?)?;


}else{
s.set("name", s.get("general")?.at(s.get("command")?.attr("action")?)?)?;


}
if !s.get("session")?.m("get",vec![v("SupportedCommands"),list(vec![])?])?.has(s.get("name")?)?{
return Ok(Flow::Return(v("Emby на телевизоре не поддерживает эту команду.")));

}
let _ = io.wait(s.get("self")?.attr("_request")?.kw(vec![v("POST"),combine(vec![v("/Sessions/"),format_field(s.get("sid")?,"",v(""))?,v("/Command")])?],vec![("body",dict(vec![(v("Name"),s.get("name")?),(v("Arguments"),s.get("arguments")?)])?)])?).await?;
if (s.get("check")?.truth()? && !(io.wait(s.get("self")?.m("_confirm",vec![s.get("check")?])?).await?.truth()?)){
return Ok(Flow::Return(v("Телевизор не подтвердил изменение. Возможно, этот режим недоступен для текущего видео.")));

}
if tuple(vec![v("audio"),v("audio_name"),v("audio_index")])?.has(s.get("command")?.attr("action")?)?{
s.set("queue", s.get("self")?.attr("audio_queue")?)?;

if (s.get("queue")?.truth()? && op("eq",vec![s.get("queue")?.attr("session_id")?,s.get("sid")?])?.truth()? && op("eq",vec![s.get("queue")?.attr("profile_id")?,s.get("session")?.m("get",vec![v("UserId")])?])?.truth()? && s.get("queue")?.attr("items")?.has(s.get("item")?.at(v("Id"))?)?){
{
let value=s.get("item")?.at(v("Id"))?;s.get("queue")?.field("current_id",value)?;
}

}
s.set("label", s.get("_spoken_track_name")?.call(vec![s.get("choices")?.at(v(0i64))?])?)?;

let _ = s.get("self")?.m("target",vec![s.get("device")?,v(true)])?;
return Ok(Flow::Return(combine(vec![v("Озвучка: "),format_field(s.get("label")?,"",v(""))?,v(".")])?));

}

}

}

}
let _ = s.get("self")?.m("target",vec![s.get("device")?,v(true)])?;
return Ok(Flow::Return(dict(vec![(v("pause"),v("Пауза.")),(v("resume"),v("Продолжаю.")),(v("stop"),v("Просмотр остановлен.")),(v("next"),v("Включаю следующую серию.")),(v("prev"),v("Включаю предыдущую серию.")),(v("seek"),v("Перематываю.")),(v("middle"),v("Перематываю на середину.")),(v("seek_absolute"),v("Перематываю.")),(v("start"),v("Включаю сначала."))])?.m("get",vec![s.get("command")?.attr("action")?,v("Готово.")])?));
Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,s.get("RuntimeError")?)=>{s.set("exc",exception(&failure))?;(||->Body{return Ok(Flow::Return(s.get("str")?.call(vec![s.get("exc")?])?));
Ok(Flow::Next)})()},Err(failure) if matches(&failure,tuple(vec![s.get("OSError")?,s.get("ValueError")?,s.get("KeyError")?,s.get("TypeError")?,s.get("IndexError")?,s.get("AttributeError")?,s.get("httpx")?.attr("HTTPError")?,s.get("asyncio")?.attr("TimeoutError")?,s.get("WebSocketException")?])?)=>{(||->Body{let _ = s.get("log")?.attr("exception")?.kw(vec![v("Ошибка управления Emby")], vec![("exc_info",exception(&failure))])?;
return Ok(Flow::Return(v("Не удалось выполнить команду на телевизоре. Попробуй ещё раз.")));
Ok(Flow::Next)})()},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}
    Ok(Flow::Next)
}
