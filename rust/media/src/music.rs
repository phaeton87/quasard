use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "music.Session_current" => finish(handle_session_current(s)),
        "music._track_info" => finish(handle_track_info(s)),
        "music.Music___init__" => finish(handle_music_init(s)),
        "music.Music__token" => finish(handle_music_token(s)),
        "music.Music_enabled" => finish(handle_music_enabled(s)),
        "music.Music_client" => task(io.clone(), handle_music_client(s, io)),
        "music.Music_start_wave" => task(io.clone(), handle_music_start_wave(s, io)),
        "music.Music__radio_more" => task(io.clone(), handle_music_radio_more(s, io)),
        "music.Music_start_search" => task(io.clone(), handle_music_start_search(s, io)),
        "music.Music_step" => task(io.clone(), handle_music_step(s, io)),
        "music.Music_stream_url_callback" => finish(handle_music_stream_url_callback(s)),
        "music.Music_stream_url" => task(io.clone(), handle_music_stream_url(s, io)),
        "music.Music_rate" => task(io.clone(), handle_music_rate(s, io)),
        "music.Music_track_started" => task(io.clone(), handle_music_track_started(s, io)),
        "music.Music_play_directives_cb" => finish(handle_music_play_directives_cb(s)),
        "music.Music_play_directives" => task(io.clone(), handle_music_play_directives(s, io)),
        "music._final_url" => task(io.clone(), handle_final_url(s, io)),
        "music.say_track" => finish(handle_say_track(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_session_current(s: Scope) -> Body {
    return Ok(Flow::Return({
        if {
            let left = v(0i64);
            let right = s.get("self")?.attr("pos")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("len")?.call(vec![s.get("self")?.attr("queue")?])?;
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
        .truth()?
        {
            s.get("self")?
                .attr("queue")?
                .at(s.get("self")?.attr("pos")?)?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_track_info(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("TrackInfo")?.kw(
        vec![],
        vec![
            ("id", s.get("str")?.call(vec![s.get("t")?.attr("id")?])?),
            ("title", {
                let value = s.get("t")?.attr("title")?;
                if value.truth()? { value } else { v("") }
            }),
            (
                "artists",
                v(", ").m(
                    "join",
                    vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = {
                            let value = s.get("t")?.attr("artists")?;
                            if value.truth()? { value } else { list(vec![])? }
                        };
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("a", item?)?;
                                if !(s.get("a")?.attr("name")?.truth()?) {
                                    continue;
                                }
                                io.emit(s.get("a")?.attr("name")?).await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }],
                )?,
            ),
            (
                "duration_ms",
                s.get("int")?.call(vec![{
                    let value = s.get("t")?.attr("duration_ms")?;
                    if value.truth()? { value } else { v(0i64) }
                }])?,
            ),
            ("cover", {
                let value = s.get("t")?.attr("cover_uri")?;
                if value.truth()? { value } else { v("") }
            }),
            ("album_id", {
                if s.get("t")?.attr("albums")?.truth()? {
                    s.get("str")?
                        .call(vec![s.get("t")?.attr("albums")?.at(v(0i64))?.attr("id")?])?
                } else {
                    v("")
                }
            }),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_music_init(s: Scope) -> Body {
    {
        let value = s.get("cfg")?;
        s.get("self")?.field("cfg", value)?;
    }
    {
        let value = op("truediv", vec![s.get("data_dir")?, v("music_token.json")])?;
        s.get("self")?.field("token_file", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("_client", value)?;
    }
    {
        let value = s.get("asyncio")?.m("Lock", vec![])?;
        s.get("self")?.field("_lock", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("sessions", value)?;
    }
    Ok(Flow::Next)
}

fn handle_music_token(s: Scope) -> Body {
    if s.get("self")?.attr("cfg")?.attr("token")?.truth()? {
        return Ok(Flow::Return(s.get("self")?.attr("cfg")?.attr("token")?));
    }
    if s.get("self")?
        .attr("token_file")?
        .m("exists", vec![])?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("json")?
                .m(
                    "loads",
                    vec![
                        s.get("self")?
                            .attr("token_file")?
                            .attr("read_text")?
                            .kw(vec![], vec![("encoding", v("utf-8"))])?,
                    ],
                )?
                .m("get", vec![v("access_token"), v("")])?,
        ));
    }
    Ok(Flow::Return(v("")))
}

fn handle_music_enabled(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = s.get("self")?.attr("cfg")?.attr("enabled")?;
        if !value.truth()? {
            value
        } else {
            s.get("bool")?
                .call(vec![s.get("self")?.m("_token", vec![])?])?
        }
    }));
    Ok(Flow::Next)
}

async fn handle_music_client(s: Scope, io: Events) -> Body {
    {
        let manager = s.get("self")?.attr("_lock")?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            if s.get("self")?.attr("_client")?.is(none()) {
                s.set("ClientAsync", s.import("yandex_music", 0, "ClientAsync")?)?;
                {
                    let value = io
                        .wait(
                            s.get("ClientAsync")?
                                .kw(
                                    vec![s.get("self")?.m("_token", vec![])?],
                                    vec![("language", v("ru"))],
                                )?
                                .m("init", vec![])?,
                        )
                        .await?;
                    s.get("self")?.field("_client", value)?;
                }
                let _ = s.get("log")?.m(
                    "info",
                    vec![
                        v("Яндекс Музыка: вход выполнен (uid=%s)"),
                        s.get("self")?
                            .attr("_client")?
                            .attr("me")?
                            .attr("account")?
                            .attr("uid")?,
                    ],
                )?;
            }
            return Ok(Flow::Return(s.get("self")?.attr("_client")?));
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

async fn handle_music_start_wave(s: Scope, io: Events) -> Body {
    s.set("c", io.wait(s.get("self")?.m("client", vec![])?).await?)?;

    s.set(
        "s",
        s.get("Session")?.kw(
            vec![],
            vec![
                ("kind", v("radio")),
                ("title", v("Моя волна")),
                ("station", s.get("WAVE")?),
            ],
        )?,
    )?;

    let _ = io
        .wait(
            s.get("self")?
                .m("_radio_more", vec![s.get("c")?, s.get("s")?])?,
        )
        .await?;
    match (match async {
        let _ = io
            .wait(s.get("c")?.m(
                "rotor_station_feedback_radio_started",
                vec![
                    s.get("WAVE")?,
                    v("alice"),
                    s.get("s")?.attr("batch_id")?,
                    s.get("time")?.m("time", vec![])?,
                ],
            )?)
            .await?;
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body { Ok(Flow::Next) })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    {
        let value = s.get("s")?;
        s.get("self")?
            .attr("sessions")?
            .put(s.get("device")?, value)?;
    }
    Ok(Flow::Return(s.get("s")?))
}

async fn handle_music_radio_more(s: Scope, io: Events) -> Body {
    s.set("last", {
        if s.get("s")?.attr("queue")?.truth()? {
            s.get("s")?
                .attr("queue")?
                .at(op("neg", vec![v(1i64)])?)?
                .attr("id")?
        } else {
            none()
        }
    })?;

    s.set(
        "res",
        io.wait(s.get("c")?.attr("rotor_station_tracks")?.kw(
            vec![s.get("s")?.attr("station")?],
            vec![("queue", s.get("last")?)],
        )?)
        .await?,
    )?;

    {
        let value = {
            let value = s.get("res")?.attr("batch_id")?;
            if value.truth()? {
                value
            } else {
                s.get("s")?.attr("batch_id")?
            }
        };
        s.get("s")?.field("batch_id", value)?;
    }
    {
        let value = op(
            "iadd",
            vec![s.get("s")?.attr("queue")?, {
                let source = s.get("res")?.attr("sequence")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("x", item?)?;
                    if !(s.get("x")?.attr("track")?.truth()?) {
                        continue;
                    }
                    out.m(
                        "append",
                        vec![
                            s.get("_track_info")?
                                .call(vec![s.get("x")?.attr("track")?])?,
                        ],
                    )?;
                }
                out
            }],
        )?;
        s.get("s")?.field("queue", value)?;
    }
    Ok(Flow::Next)
}

async fn handle_music_start_search(s: Scope, io: Events) -> Body {
    s.set("c", io.wait(s.get("self")?.m("client", vec![])?).await?)?;

    s.set(
        "r",
        io.wait(
            s.get("c")?
                .attr("search")?
                .kw(vec![s.get("query")?], vec![("type_", v("all"))])?,
        )
        .await?,
    )?;

    if s.get("r")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    s.set("best", s.get("r")?.attr("best")?)?;

    {
        let [part0, part1] = tuple(vec![list(vec![])?, s.get("query")?])?.unpack()?;
        s.set("tracks", part0)?;
        s.set("title", part1)?;
    }
    if !s.get("best")?.is(none()) {
        s.set("obj", s.get("best")?.attr("result")?)?;

        if op("eq", vec![s.get("best")?.attr("type")?, v("artist")])?.truth()? {
            s.set("title", s.get("obj")?.attr("name")?)?;

            s.set(
                "tracks",
                io.wait(s.get("c")?.attr("artists_tracks")?.kw(
                    vec![s.get("obj")?.attr("id")?],
                    vec![("page_size", v(50i64))],
                )?)
                .await?
                .attr("tracks")?,
            )?;
        } else {
            if op("eq", vec![s.get("best")?.attr("type")?, v("track")])?.truth()? {
                s.set(
                    "title",
                    combine(vec![format_field(s.get("obj")?.attr("title")?, "", v(""))?])?,
                )?;

                s.set("tracks", list(vec![s.get("obj")?])?)?;

                if s.get("obj")?.attr("artists")?.truth()? {
                    s.set(
                        "more",
                        io.wait(s.get("c")?.attr("artists_tracks")?.kw(
                            vec![s.get("obj")?.attr("artists")?.at(v(0i64))?.attr("id")?],
                            vec![("page_size", v(30i64))],
                        )?)
                        .await?
                        .attr("tracks")?,
                    )?;

                    s.set(
                        "tracks",
                        op(
                            "iadd",
                            vec![s.get("tracks")?, {
                                let source = s.get("more")?;
                                let s = s.child()?;
                                let out = list(vec![])?;
                                for item in source.items()? {
                                    s.set("t", item?)?;
                                    if !(op(
                                        "ne",
                                        vec![
                                            s.get("str")?.call(vec![s.get("t")?.attr("id")?])?,
                                            s.get("str")?.call(vec![s.get("obj")?.attr("id")?])?,
                                        ],
                                    )?
                                    .truth()?)
                                    {
                                        continue;
                                    }
                                    out.m("append", vec![s.get("t")?])?;
                                }
                                out
                            }],
                        )?,
                    )?;
                }
            } else {
                if op("eq", vec![s.get("best")?.attr("type")?, v("album")])?.truth()? {
                    s.set("title", s.get("obj")?.attr("title")?)?;

                    s.set(
                        "album",
                        io.wait(
                            s.get("c")?
                                .m("albums_with_tracks", vec![s.get("obj")?.attr("id")?])?,
                        )
                        .await?,
                    )?;

                    s.set("tracks", {
                        let source = {
                            let value = s.get("album")?.attr("volumes")?;
                            if value.truth()? { value } else { list(vec![])? }
                        };
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("vol", item?)?;
                            for item in s.get("vol")?.items()? {
                                s.set("t", item?)?;
                                out.m("append", vec![s.get("t")?])?;
                            }
                        }
                        out
                    })?;
                } else {
                    if op("eq", vec![s.get("best")?.attr("type")?, v("playlist")])?.truth()? {
                        s.set("title", s.get("obj")?.attr("title")?)?;

                        s.set(
                            "pl",
                            io.wait(s.get("c")?.m(
                                "users_playlists",
                                vec![
                                    s.get("obj")?.attr("kind")?,
                                    s.get("obj")?.attr("owner")?.attr("uid")?,
                                ],
                            )?)
                            .await?,
                        )?;

                        s.set("tracks", {
                            let source = {
                                let value = s.get("pl")?.attr("tracks")?;
                                if value.truth()? { value } else { list(vec![])? }
                            }
                            .at(slice(none(), v(100i64), none())?)?;
                            let s = s.child()?;
                            let out = list(vec![])?;
                            for item in source.items()? {
                                s.set("x", item?)?;
                                out.m(
                                    "append",
                                    vec![{
                                        let value = s.get("x")?.attr("track")?;
                                        if value.truth()? {
                                            value
                                        } else {
                                            io.wait(s.get("x")?.m("fetch_track_async", vec![])?)
                                                .await?
                                        }
                                    }],
                                )?;
                            }
                            out
                        })?;
                    }
                }
            }
        }
    }
    if (!(s.get("tracks")?.truth()?)
        && s.get("r")?.attr("tracks")?.truth()?
        && s.get("r")?.attr("tracks")?.attr("results")?.truth()?)
    {
        s.set(
            "tracks",
            s.get("r")?
                .attr("tracks")?
                .attr("results")?
                .at(slice(none(), v(20i64), none())?)?,
        )?;
    }
    s.set("tracks", {
        let source = s.get("tracks")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("t", item?)?;
            if !(s.get("t")?.truth()? && !s.get("t")?.attr("available")?.is(v(false))) {
                continue;
            }
            out.m("append", vec![s.get("t")?])?;
        }
        out
    })?;

    if !(s.get("tracks")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "s",
        s.get("Session")?.kw(
            vec![],
            vec![
                ("kind", v("list")),
                ("title", s.get("title")?),
                ("queue", {
                    let source = s.get("tracks")?;
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        s.set("t", item?)?;
                        out.m(
                            "append",
                            vec![s.get("_track_info")?.call(vec![s.get("t")?])?],
                        )?;
                    }
                    out
                }),
            ],
        )?,
    )?;

    {
        let value = s.get("s")?;
        s.get("self")?
            .attr("sessions")?
            .put(s.get("device")?, value)?;
    }
    Ok(Flow::Return(s.get("s")?))
}

async fn handle_music_step(s: Scope, io: Events) -> Body {
    s.set(
        "s",
        s.get("self")?
            .attr("sessions")?
            .m("get", vec![s.get("device")?])?,
    )?;

    if s.get("s")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    s.set("c", io.wait(s.get("self")?.m("client", vec![])?).await?)?;

    if (op("eq", vec![s.get("s")?.attr("kind")?, v("radio")])?.truth()?
        && !s.get("s")?.attr("current")?.is(none()))
    {
        s.set(
            "played",
            s.get("max")?.call(vec![
                v(0.0f64),
                op(
                    "sub",
                    vec![
                        s.get("time")?.m("time", vec![])?,
                        s.get("s")?.attr("started_at")?,
                    ],
                )?,
            ])?,
        )?;

        match (match async {
            if s.get("skipped")?.truth()? {
                let _ = io
                    .wait(s.get("c")?.m(
                        "rotor_station_feedback_skip",
                        vec![
                            s.get("s")?.attr("station")?,
                            s.get("s")?.attr("current")?.attr("id")?,
                            s.get("played")?,
                            s.get("s")?.attr("batch_id")?,
                        ],
                    )?)
                    .await?;
            } else {
                let _ = io
                    .wait(s.get("c")?.m(
                        "rotor_station_feedback_track_finished",
                        vec![
                            s.get("s")?.attr("station")?,
                            s.get("s")?.attr("current")?.attr("id")?,
                            s.get("played")?,
                            s.get("s")?.attr("batch_id")?,
                        ],
                    )?)
                    .await?;
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => {
                (|| -> Body { Ok(Flow::Next) })()
            }
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
    }
    {
        let value = s.get("max")?.call(vec![
            v(0i64),
            op("add", vec![s.get("s")?.attr("pos")?, s.get("delta")?])?,
        ])?;
        s.get("s")?.field("pos", value)?;
    }
    if (op("eq", vec![s.get("s")?.attr("kind")?, v("radio")])?.truth()?
        && op(
            "ge",
            vec![
                s.get("s")?.attr("pos")?,
                op(
                    "sub",
                    vec![
                        s.get("len")?.call(vec![s.get("s")?.attr("queue")?])?,
                        v(1i64),
                    ],
                )?,
            ],
        )?
        .truth()?)
    {
        let _ = io
            .wait(
                s.get("self")?
                    .m("_radio_more", vec![s.get("c")?, s.get("s")?])?,
            )
            .await?;
    }
    if op(
        "ge",
        vec![
            s.get("s")?.attr("pos")?,
            s.get("len")?.call(vec![s.get("s")?.attr("queue")?])?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    Ok(Flow::Return(s.get("s")?.attr("current")?))
}

fn handle_music_stream_url_callback(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = s.get("i")?.attr("bitrate_in_kbps")?;
        if value.truth()? { value } else { v(0i64) }
    }));
    Ok(Flow::Next)
}

async fn handle_music_stream_url(s: Scope, io: Events) -> Body {
    s.set("c", io.wait(s.get("self")?.m("client", vec![])?).await?)?;

    s.set(
        "infos",
        io.wait(s.get("c")?.attr("tracks_download_info")?.kw(
            vec![s.get("track")?.attr("id")?],
            vec![("get_direct_links", v(true))],
        )?)
        .await?,
    )?;

    s.set(
        "mp3",
        s.get("sorted")?.kw(
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("infos")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("i", item?)?;
                        if !(op("eq", vec![s.get("i")?.attr("codec")?, v("mp3")])?.truth()?) {
                            continue;
                        }
                        io.emit(s.get("i")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
            vec![(
                "key",
                s.get("_make_Music_stream_url_callback")?
                    .call(vec![s.captures()?])?,
            )],
        )?,
    )?;

    if !(s.get("mp3")?.truth()?) {
        return Err(error(s.get("RuntimeError")?.call(vec![combine(vec![
            v("нет mp3 для трека "),
            format_field(s.get("track")?.attr("id")?, "", v(""))?,
        ])?])?));
    }
    s.set("pick", {
        if op(
            "eq",
            vec![s.get("self")?.attr("cfg")?.attr("quality")?, v("high")],
        )?
        .truth()?
        {
            s.get("mp3")?.at(op("neg", vec![v(1i64)])?)?
        } else {
            s.get("mp3")?.at(v(0i64))?
        }
    })?;

    s.set("url", {
        let value = s.get("pick")?.attr("direct_link")?;
        if value.truth()? {
            value
        } else {
            io.wait(s.get("pick")?.m("get_direct_link_async", vec![])?)
                .await?
        }
    })?;

    return Ok(Flow::Return(tuple(vec![
        io.wait(s.get("_final_url")?.call(vec![s.get("url")?])?)
            .await?,
        s.get("int")?.call(vec![{
            let value = s.get("pick")?.attr("bitrate_in_kbps")?;
            if value.truth()? { value } else { v(192i64) }
        }])?,
    ])?));
    Ok(Flow::Next)
}

// Лайк / дизлайк текущего трека в аккаунте Яндекс Музыки (влияет на «Мою волну»).
async fn handle_music_rate(s: Scope, io: Events) -> Body {
    s.set(
        "s",
        s.get("self")?
            .attr("sessions")?
            .m("get", vec![s.get("device")?])?,
    )?;

    if (s.get("s")?.is(none()) || s.get("s")?.attr("current")?.is(none())) {
        return Ok(Flow::Return(none()));
    }
    s.set("c", io.wait(s.get("self")?.m("client", vec![])?).await?)?;

    if s.get("like")?.truth()? {
        let _ = io
            .wait(s.get("c")?.m(
                "users_likes_tracks_add",
                vec![s.get("s")?.attr("current")?.attr("id")?],
            )?)
            .await?;
    } else {
        let _ = io
            .wait(s.get("c")?.m(
                "users_dislikes_tracks_add",
                vec![s.get("s")?.attr("current")?.attr("id")?],
            )?)
            .await?;
    }
    Ok(Flow::Return(s.get("s")?.attr("current")?))
}

async fn handle_music_track_started(s: Scope, io: Events) -> Body {
    s.set(
        "s",
        s.get("self")?
            .attr("sessions")?
            .m("get", vec![s.get("device")?])?,
    )?;

    if (s.get("s")?.is(none()) || s.get("s")?.attr("current")?.is(none())) {
        return Ok(Flow::Return(none()));
    }
    {
        let value = s.get("time")?.m("time", vec![])?;
        s.get("s")?.field("started_at", value)?;
    }
    {
        let value = v(0i64);
        s.get("s")?.field("fail_streak", value)?;
    }
    if op("eq", vec![s.get("s")?.attr("kind")?, v("radio")])?.truth()? {
        match (match async {
            s.set("c", io.wait(s.get("self")?.m("client", vec![])?).await?)?;

            let _ = io
                .wait(s.get("c")?.m(
                    "rotor_station_feedback_track_started",
                    vec![
                        s.get("s")?.attr("station")?,
                        s.get("s")?.attr("current")?.attr("id")?,
                        s.get("s")?.attr("batch_id")?,
                        s.get("time")?.m("time", vec![])?,
                    ],
                )?)
                .await?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => {
                (|| -> Body { Ok(Flow::Next) })()
            }
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
    }
    Ok(Flow::Next)
}

fn handle_music_play_directives_cb(s: Scope) -> Body {
    return Ok(Flow::Return(dict(vec![
        (
            v("name"),
            op("add", vec![s.get("CB_PREFIX")?, s.get("name")?])?,
        ),
        (
            v("payload"),
            dict(vec![
                (v("track_id"), s.get("track")?.attr("id")?),
                (v("@request_id"), s.get("request_id")?),
            ])?,
        ),
        (v("ignore_answer"), s.get("ignore")?),
        (v("type"), v("server_action")),
        (v("is_led_silent"), v(true)),
    ])?));
    Ok(Flow::Next)
}

// audio_play + @@mm_stack_engine_get_next (как у Яндекса).
async fn handle_music_play_directives(s: Scope, io: Events) -> Body {
    s.set("s", s.get("self")?.attr("sessions")?.at(s.get("device")?)?)?;

    {
        let [part0, part1] = io
            .wait(s.get("self")?.m("stream_url", vec![s.get("track")?])?)
            .await?
            .unpack()?;
        s.set("url", part0)?;
        s.set("bitrate", part1)?;
    }
    s.set("nxt", {
        if op(
            "lt",
            vec![
                op("add", vec![s.get("s")?.attr("pos")?, v(1i64)])?,
                s.get("len")?.call(vec![s.get("s")?.attr("queue")?])?,
            ],
        )?
        .truth()?
        {
            s.get("s")?
                .attr("queue")?
                .at(op("add", vec![s.get("s")?.attr("pos")?, v(1i64)])?)?
        } else {
            none()
        }
    })?;

    s.set(
        "music_meta",
        dict(vec![
            (v("type"), {
                if op("eq", vec![s.get("s")?.attr("kind")?, v("radio")])?.truth()? {
                    v("Radio")
                } else {
                    v("Playlist")
                }
            }),
            (v("id"), {
                let value = s.get("s")?.attr("station")?;
                if value.truth()? {
                    value
                } else {
                    s.get("s")?.attr("title")?
                }
            }),
            (v("description"), v("")),
            (v("repeat_mode"), v("None")),
        ])?,
    )?;

    if s.get("nxt")?.truth()? {
        {
            let value = dict(vec![
                (v("type"), v("Track")),
                (v("id"), s.get("nxt")?.attr("id")?),
            ])?;
            s.get("music_meta")?.put(v("next_track_info"), value)?;
        }
    }
    s.set(
        "cb",
        s.get("_make_Music_play_directives_cb")?
            .call(vec![s.captures()?, v(true)])?,
    )?;
    s.set(
        "audio_play",
        dict(vec![
            (v("name"), v("audio_play")),
            (v("sub_name"), v("music")),
            (v("type"), v("client_action")),
            (v("is_led_silent"), v(true)),
            (
                v("payload"),
                dict(vec![
                    (
                        v("stream"),
                        dict(vec![
                            (v("id"), s.get("track")?.attr("id")?),
                            (v("type"), v("Track")),
                            (v("url"), s.get("url")?),
                            (v("format"), v("MP3")),
                            (v("codec"), v("Mp3")),
                            (v("bitrate"), s.get("bitrate")?),
                            (v("offset_ms"), v(0i64)),
                            (v("duration_ms"), s.get("track")?.attr("duration_ms")?),
                        ])?,
                    ),
                    (
                        v("metadata"),
                        dict(vec![
                            (v("title"), s.get("track")?.attr("title")?),
                            (v("subtitle"), s.get("track")?.attr("artists")?),
                            (v("art_image_url"), s.get("track")?.attr("cover")?),
                            (v("hide_progress_bar"), v(false)),
                            (
                                v("glagol_metadata"),
                                dict(vec![(v("music_metadata"), s.get("music_meta")?)])?,
                            ),
                        ])?,
                    ),
                    (
                        v("callbacks"),
                        dict(vec![
                            (v("on_started"), s.get("cb")?.call(vec![v("on_started")])?),
                            (v("on_stopped"), s.get("cb")?.call(vec![v("on_stopped")])?),
                            (v("on_finished"), s.get("cb")?.call(vec![v("on_finished")])?),
                            (
                                v("on_failed"),
                                s.get("cb")?
                                    .kw(vec![v("on_failed")], vec![("ignore", v(false))])?,
                            ),
                        ])?,
                    ),
                    (v("scenario_meta"), dict(vec![(v("owner"), v("music"))])?),
                    (v("background_mode"), v("Ducking")),
                    (v("screen_type"), v("Music")),
                    (v("provider_name"), v("")),
                    (v("set_pause"), v(false)),
                    (v("playback_speed"), v(1i64)),
                    (v("karaoke_mode"), v("Undefined")),
                ])?,
            ),
        ])?,
    )?;

    s.set(
        "get_next",
        dict(vec![
            (v("name"), s.get("GET_NEXT")?),
            (v("type"), v("server_action")),
            (v("is_led_silent"), v(true)),
            (
                v("payload"),
                dict(vec![
                    (v("@request_id"), s.get("request_id")?),
                    (v("stack_session_id"), s.get("request_id")?),
                    (v("@scenario_name"), v("HollywoodMusic")),
                    (v("stack_product_scenario_name"), v("music")),
                    (v("@recovery_params"), dict(vec![])?),
                    (v("aqw_device"), s.get("device")?),
                ])?,
            ),
        ])?,
    )?;

    return Ok(Flow::Return(list(vec![
        s.get("audio_play")?,
        s.get("get_next")?,
    ])?));
    Ok(Flow::Next)
}

// api.music.yandex.net/get-mp3/... отвечает 308 на strm-*.strm.yandex.net. Старый плеер станции
// (GStreamer 2022 г.) 308 не проходит — отдаём ему конечную ссылку, как это делает сервер Яндекса.
async fn handle_final_url(s: Scope, io: Events) -> Body {
    s.set("httpx", s.import("httpx", 0, "")?)?;
    {
        let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
            vec![],
            vec![("follow_redirects", v(false)), ("timeout", v(10i64))],
        )?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            s.set("h", entered)?;
            for item in s.get("range")?.call(vec![v(5i64)])?.items()? {
                s.set("_", item?)?;
                s.set(
                    "r",
                    io.wait(s.get("h")?.attr("get")?.kw(
                        vec![s.get("url")?],
                        vec![("headers", dict(vec![(v("Range"), v("bytes=0-0"))])?)],
                    )?)
                    .await?,
                )?;

                if (tuple(vec![v(301i64), v(302i64), v(303i64), v(307i64), v(308i64)])?
                    .has(s.get("r")?.attr("status_code")?)?
                    && s.get("r")?
                        .attr("headers")?
                        .m("get", vec![v("location")])?
                        .truth()?)
                {
                    s.set("url", s.get("r")?.attr("headers")?.at(v("location"))?)?;

                    continue;
                }
                break;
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
    Ok(Flow::Return(s.get("url")?))
}

fn handle_say_track(s: Scope) -> Body {
    return Ok(Flow::Return({
        if s.get("t")?.attr("artists")?.truth()? {
            combine(vec![
                format_field(s.get("t")?.attr("artists")?, "", v(""))?,
                v(", "),
                format_field(s.get("t")?.attr("title")?, "", v(""))?,
                v("."),
            ])?
        } else {
            combine(vec![
                format_field(s.get("t")?.attr("title")?, "", v(""))?,
                v("."),
            ])?
        }
    }));
    Ok(Flow::Next)
}
