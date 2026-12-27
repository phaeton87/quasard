use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "music_zgpd._find_token" => finish(handle_find_token(s)),
        "music_zgpd._norm" => finish(handle_norm(s)),
        "music_zgpd._score" => finish(handle_score(s)),
        "music_zgpd._event_session_start_s" => finish(handle_event_session_start_s(s)),
        "music_zgpd.Music___init__" => finish(handle_music_init(s)),
        "music_zgpd.Music__http" => finish(handle_music_http(s)),
        "music_zgpd.Music_enabled" => finish(handle_music_enabled(s)),
        "music_zgpd.Music__get" => task(io.clone(), handle_music_get(s, io)),
        "music_zgpd.Music_media_token" => task(io.clone(), handle_music_media_token(s, io)),
        "music_zgpd.Music__wave_batch" => task(io.clone(), handle_music_wave_batch(s, io)),
        "music_zgpd.Music__info" => finish(handle_music_info(s)),
        "music_zgpd.Music_start_wave" => task(io.clone(), handle_music_start_wave(s, io)),
        "music_zgpd.Music__search_all" => task(io.clone(), handle_music_search_all(s, io)),
        "music_zgpd.Music_song_candidates" => task(io.clone(), handle_music_song_candidates(s, io)),
        "music_zgpd.Music_has_exact_catalog_title" => {
            task(io.clone(), handle_music_has_exact_catalog_title(s, io))
        }
        "music_zgpd.Music__playlist_by_name" => {
            task(io.clone(), handle_music_playlist_by_name(s, io))
        }
        "music_zgpd.Music__radio_station_callback" => {
            finish(handle_music_radio_station_callback(s))
        }
        "music_zgpd.Music__radio_station" => task(io.clone(), handle_music_radio_station(s, io)),
        "music_zgpd.Music__radio_track" => finish(handle_music_radio_track(s)),
        "music_zgpd.Music_start_search_make" => {
            task(io.clone(), handle_music_start_search_make(s, io))
        }
        "music_zgpd.Music_start_search" => task(io.clone(), handle_music_start_search(s, io)),
        "music_zgpd.Music__resolve_tracks_best_callback_2" => {
            finish(handle_music_resolve_tracks_best_callback_2(s))
        }
        "music_zgpd.Music__resolve_tracks_best" => finish(handle_music_resolve_tracks_best(s)),
        "music_zgpd.Music__resolve_tracks" => task(io.clone(), handle_music_resolve_tracks(s, io)),
        "music_zgpd.Music_enqueue" => task(io.clone(), handle_music_enqueue(s, io)),
        "music_zgpd.Music_step" => task(io.clone(), handle_music_step(s, io)),
        "music_zgpd.Music_stream_url" => task(io.clone(), handle_music_stream_url(s, io)),
        "music_zgpd.Music_pause_directives" => {
            task(io.clone(), handle_music_pause_directives(s, io))
        }
        "music_zgpd.Music_observe_player_state" => finish(handle_music_observe_player_state(s)),
        "music_zgpd.Music_resume_directives" => {
            task(io.clone(), handle_music_resume_directives(s, io))
        }
        "music_zgpd.Music_rate" => task(io.clone(), handle_music_rate(s, io)),
        "music_zgpd.Music_track_started" => task(io.clone(), handle_music_track_started(s, io)),
        "music_zgpd.Music_note_playback_started" => finish(handle_music_note_playback_started(s)),
        "music_zgpd.Music_wait_playback_started" => {
            task(io.clone(), handle_music_wait_playback_started(s, io))
        }
        "music_zgpd.Music_play_directives_cb" => finish(handle_music_play_directives_cb(s)),
        "music_zgpd.Music_play_directives" => task(io.clone(), handle_music_play_directives(s, io)),
        "music_zgpd.say_track" => finish(handle_say_track(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_find_token(s: Scope) -> Body {
    s.set(
        "env",
        s.get("os")?
            .attr("environ")?
            .m("get", vec![v("ZGPD_TOKEN"), v("")])?
            .m("strip", vec![])?,
    )?;

    if s.get("env")?.truth()? {
        return Ok(Flow::Return(s.get("env")?));
    }
    // Match the stream proxy. Never pick up another user's file from cwd.
    s.set(
        "configured",
        s.get("os")?
            .attr("environ")?
            .m("get", vec![v("ZGPD_TOKEN_FILE"), v("")])?
            .m("strip", vec![])?,
    )?;

    s.set("path", {
        if s.get("configured")?.truth()? {
            s.get("Path")?.call(vec![s.get("configured")?])?
        } else {
            op(
                "truediv",
                vec![
                    s.get("Path")?.call(vec![s.get("data_dir")?])?,
                    v("zgpd_token.txt"),
                ],
            )?
        }
    })?;

    match (match (|| -> Body {
        return Ok(Flow::Return(
            s.get("path")?
                .attr("read_text")?
                .kw(vec![], vec![("encoding", v("utf-8"))])?
                .m("strip", vec![])?,
        ));
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("FileNotFoundError")?) => {
            (|| -> Body { Ok(Flow::Return(v(""))) })()
        }
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("OSError")?, s.get("UnicodeError")?])?,
            ) =>
        {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Не удалось прочитать настройки ЗГПД (%s)"),
                        s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                    ],
                )?;
                Ok(Flow::Return(v("")))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_norm(s: Scope) -> Body {
    s.set(
        "s",
        {
            let value = s.get("s")?;
            if value.truth()? { value } else { v("") }
        }
        .m("lower", vec![])?
        .m("replace", vec![v("ё"), v("е")])?,
    )?;

    return Ok(Flow::Return(
        s.get("re")?
            .m("sub", vec![v("[^а-яa-z0-9\\s]+"), v(" "), s.get("s")?])?
            .m("strip", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_score(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        return Ok(Flow::Return(s.get("core")?.m(
            "music_score",
            vec![
                {
                    let value = s.get("q")?;
                    if value.truth()? { value } else { v("") }
                },
                {
                    let value = s.get("name")?;
                    if value.truth()? { value } else { v("") }
                },
            ],
        )?));
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("_norm")?.call(vec![s.get("q")?])?,
            s.get("_norm")?.call(vec![s.get("name")?])?,
        ])?
        .unpack()?;
        s.set("q", part0)?;
        s.set("n", part1)?;
    }
    if (!(s.get("q")?.truth()?) || !(s.get("n")?.truth()?)) {
        return Ok(Flow::Return(v(0i64)));
    }
    if op("eq", vec![s.get("q")?, s.get("n")?])?.truth()? {
        return Ok(Flow::Return(v(100i64)));
    }
    if s.get("n")?.m("startswith", vec![s.get("q")?])?.truth()? {
        return Ok(Flow::Return(v(80i64)));
    }
    if s.get("n")?.has(s.get("q")?)? {
        return Ok(Flow::Return(v(60i64)));
    }
    return Ok(Flow::Return({
        if s.get("all")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("q")?.m("split", vec![])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("w", item?)?;
                        io.emit(v(s.get("n")?.has(s.get("w")?)?)).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
        {
            v(20i64)
        } else {
            v(0i64)
        }
    }));
    Ok(Flow::Next)
}

// Исходная метка события: LastPlayTimestamp (начало сессии) в секундах эпохи.
//
// 0.0 — метка отсутствует или нечитаема: снимок тогда неразличим и доказательством не служит.
fn handle_event_session_start_s(s: Scope) -> Body {
    s.set("current", {
        let value = s.get("state")?.m("get", vec![v("CurrentlyPlaying")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set("raw", {
        let value = s.get("state")?.m("get", vec![v("LastPlayTimestamp")])?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("current")?.m("get", vec![v("LastPlayTimestamp")])?;
                if value.truth()? { value } else { v(0i64) }
            }
        }
    })?;

    match (match (|| -> Body {
        s.set("value", s.get("float")?.call(vec![s.get("raw")?])?)?;

        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(v(0.0f64))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if op("le", vec![s.get("value")?, v(0i64)])?.truth()? {
        return Ok(Flow::Return(v(0.0f64)));
    }
    return Ok(Flow::Return({
        if op("gt", vec![s.get("value")?, v(100000000000.0f64)])?.truth()? {
            op("truediv", vec![s.get("value")?, v(1000.0f64)])?
        } else {
            s.get("value")?
        }
    }));
    Ok(Flow::Next)
}

fn handle_music_init(s: Scope) -> Body {
    {
        let value = s.get("cfg")?;
        s.get("self")?.field("cfg", value)?;
    }
    {
        let value = s.get("data_dir")?;
        s.get("self")?.field("data_dir", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("sessions", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("player_states", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("player_state_ts", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("player_state_src_ts", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("playback_starts", value)?;
    }
    {
        let value = s.get("_find_token")?.call(vec![s.get("data_dir")?])?;
        s.get("self")?.field("_token", value)?;
    }
    {
        let value = v("");
        s.get("self")?.field("_media", value)?;
    }
    {
        let value = v(0.0f64);
        s.get("self")?.field("_media_ts", value)?;
    }
    {
        let value = dict(vec![
            (
                v("Authorization"),
                op("add", vec![v("Bearer "), s.get("self")?.attr("_token")?])?,
            ),
            (v("User-Agent"), v("yandex-station-mini")),
        ])?;
        s.get("self")?.field("_headers", value)?;
    }
    Ok(Flow::Next)
}

fn handle_music_http(s: Scope) -> Body {
    // клиент на каждый запрос: uvicorn держит два event loop, общий клиент ломается
    return Ok(Flow::Return(s.get("httpx")?.attr("AsyncClient")?.kw(
        vec![],
        vec![
            ("base_url", s.get("BASE")?),
            ("timeout", v(20i64)),
            ("follow_redirects", v(true)),
            ("headers", s.get("self")?.attr("_headers")?),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_music_enabled(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("bool")?.call(vec![s.get("self")?.attr("_token")?])?,
    ));
    Ok(Flow::Next)
}

async fn handle_music_get(s: Scope, io: Events) -> Body {
    {
        let manager = s.get("self")?.m("_http", vec![])?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            s.set("c", entered)?;
            s.set(
                "r",
                io.wait(s.get("c")?.m("get", vec![s.get("path")?])?).await?,
            )?;

            let _ = s.get("r")?.m("raise_for_status", vec![])?;
            return Ok(Flow::Return(s.get("r")?.m("json", vec![])?));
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

async fn handle_music_media_token(s: Scope, io: Events) -> Body {
    if (!(s.get("self")?.attr("_media")?.truth()?)
        || op(
            "gt",
            vec![
                op(
                    "sub",
                    vec![
                        s.get("time")?.m("time", vec![])?,
                        s.get("self")?.attr("_media_ts")?,
                    ],
                )?,
                v(300i64),
            ],
        )?
        .truth()?)
    {
        s.set(
            "data",
            io.wait(s.get("self")?.m("_get", vec![v("/api/auth/media-token")])?)
                .await?,
        )?;

        {
            let value = s.get("data")?.m("get", vec![v("token"), v("")])?;
            s.get("self")?.field("_media", value)?;
        }
        {
            let value = s.get("time")?.m("time", vec![])?;
            s.get("self")?.field("_media_ts", value)?;
        }
    }
    Ok(Flow::Return(s.get("self")?.attr("_media")?))
}

async fn handle_music_wave_batch(s: Scope, io: Events) -> Body {
    s.set(
        "data",
        io.wait(s.get("self")?.m("_get", vec![v("/api/recommend/wave")])?)
            .await?,
    )?;

    s.set("tracks", {
        let value = s.get("data")?.m("get", vec![v("tracks")])?;
        if value.truth()? { value } else { list(vec![])? }
    })?;

    return Ok(Flow::Return({
        let source = s.get("tracks")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("t", item?)?;
            out.m(
                "append",
                vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
            )?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_music_info(s: Scope) -> Body {
    s.set("artists", {
        let value = s.get("t")?.m("get", vec![v("artist_name")])?;
        if value.truth()? {
            value
        } else {
            v(", ").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = {
                        let value = s.get("t")?.m("get", vec![v("artists")])?;
                        if value.truth()? { value } else { list(vec![])? }
                    };
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("a", item?)?;
                            io.emit(s.get("a")?.m("get", vec![v("name"), v("")])?)
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?
        }
    })?;

    s.set("cover", {
        let value = s.get("t")?.m("get", vec![v("cover_path")])?;
        if value.truth()? { value } else { v("") }
    })?;

    if (s.get("cover")?.truth()? && !(s.get("cover")?.m("startswith", vec![v("http")])?.truth()?)) {
        s.set(
            "cover",
            combine(vec![
                format_field(s.get("BASE")?, "", v(""))?,
                v("/api/artwork/"),
                format_field(s.get("cover")?, "", v(""))?,
            ])?,
        )?;
    }
    return Ok(Flow::Return(s.get("TrackInfo")?.kw(
        vec![],
        vec![
            (
                "id",
                s.get("str")?.call(vec![{
                    let value = s.get("t")?.m("get", vec![v("id")])?;
                    if value.truth()? { value } else { v("") }
                }])?,
            ),
            ("title", {
                let value = s.get("t")?.m("get", vec![v("title")])?;
                if value.truth()? { value } else { v("") }
            }),
            ("artists", s.get("artists")?),
            (
                "duration_ms",
                s.get("int")?.call(vec![op(
                    "mul",
                    vec![
                        {
                            let value = s.get("t")?.m("get", vec![v("duration")])?;
                            if value.truth()? { value } else { v(0i64) }
                        },
                        v(1000i64),
                    ],
                )?])?,
            ),
            ("cover", s.get("cover")?),
            (
                "album_id",
                s.get("str")?.call(vec![{
                    let value = s.get("t")?.m("get", vec![v("album_id")])?;
                    if value.truth()? { value } else { v("") }
                }])?,
            ),
        ],
    )?));
    Ok(Flow::Next)
}

async fn handle_music_start_wave(s: Scope, io: Events) -> Body {
    s.set(
        "s",
        s.get("Session")?.kw(
            vec![],
            vec![("kind", v("radio")), ("title", v("Волна ЗГПД"))],
        )?,
    )?;

    {
        let value = io.wait(s.get("self")?.m("_wave_batch", vec![])?).await?;
        s.get("s")?.field("queue", value)?;
    }
    {
        let value = s.get("s")?;
        s.get("self")?
            .attr("sessions")?
            .put(s.get("device")?, value)?;
    }
    Ok(Flow::Return(s.get("s")?))
}

async fn handle_music_search_all(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(
        io.wait(s.get("self")?.m(
            "_get",
            vec![op(
                "add",
                vec![
                        v("/api/search?q="),
                        s.get("urllib")?
                            .attr("parse")?
                            .m("quote", vec![s.get("q")?])?,
                    ],
            )?],
        )?)
        .await?,
    ));
    Ok(Flow::Next)
}

// Resolve a named song without replacing the current queue or starting a player.
async fn handle_music_song_candidates(s: Scope, io: Events) -> Body {
    s.set(
        "found",
        io.wait(s.get("self")?.m("_search_all", vec![s.get("query")?])?)
            .await?,
    )?;

    s.set("title", s.get("_norm")?.call(vec![s.get("query")?])?)?;

    s.set("tracks", {
        let source = {
            let value = s.get("found")?.m("get", vec![v("tracks")])?;
            if value.truth()? { value } else { list(vec![])? }
        };
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("t", item?)?;
            if !(s.get("t")?.m("get", vec![v("id")])?.truth()?
                && s.get("t")?.m("get", vec![v("title")])?.truth()?)
            {
                continue;
            }
            out.m(
                "append",
                vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
            )?;
        }
        out
    })?;

    s.set("exact", {
        let source = s.get("tracks")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("t", item?)?;
            if !(op(
                "eq",
                vec![
                    s.get("_norm")?.call(vec![s.get("t")?.attr("title")?])?,
                    s.get("title")?,
                ],
            )?
            .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("t")?])?;
        }
        out
    })?;

    if !(s.get("exact")?.truth()?) {
        // Search may also include the artist, e.g. «Северный ветер Рассвет».
        s.set(
            "words",
            s.get("set")?
                .call(vec![s.get("title")?.m("split", vec![])?])?,
        )?;

        s.set("exact", {
            let source = s.get("tracks")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("t", item?)?;
                if !(op(
                    "le",
                    vec![
                        s.get("words")?,
                        s.get("set")?.call(vec![
                            s.get("_norm")?
                                .call(vec![op(
                                    "add",
                                    vec![
                                        op("add", vec![s.get("t")?.attr("title")?, v(" ")])?,
                                        s.get("t")?.attr("artists")?,
                                    ],
                                )?])?
                                .m("split", vec![])?,
                        ])?,
                    ],
                )?
                .truth()?)
                {
                    continue;
                }
                out.m("append", vec![s.get("t")?])?;
            }
            out
        })?;
    }
    s.set("by_id", dict(vec![])?)?;

    for item in s.get("exact")?.items()? {
        s.set("track", item?)?;
        let _ = s.get("by_id")?.m(
            "setdefault",
            vec![s.get("track")?.attr("id")?, s.get("track")?],
        )?;
    }
    return Ok(Flow::Return(
        s.get("list")?
            .call(vec![s.get("by_id")?.m("values", vec![])?])?
            .at(slice(none(), v(4i64), none())?)?,
    ));
    Ok(Flow::Next)
}

async fn handle_music_has_exact_catalog_title(s: Scope, io: Events) -> Body {
    s.set(
        "found",
        io.wait(s.get("self")?.m("_search_all", vec![s.get("title")?])?)
            .await?,
    )?;

    return Ok(Flow::Return(s.get("any")?.call(vec![{
        let s_gen = s.get("_rust_iter")?;
        let source = tuple(vec![
            tuple(vec![v("artists"), v("name")])?,
            tuple(vec![v("albums"), v("title")])?,
            tuple(vec![v("tracks"), v("title")])?,
        ])?;
        let s = s.child()?;
        let io = Events::default();
        let job = task(io.clone(), async move {
            for item in source.items()? {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("group", part0)?;
                    s.set("field", part1)?;
                }
                for item in {
                    let value = s.get("found")?.m("get", vec![s.get("group")?])?;
                    if value.truth()? { value } else { list(vec![])? }
                }
                .items()?
                {
                    s.set("item", item?)?;
                    io.emit(op(
                        "eq",
                        vec![
                            s.get("_norm")?.call(vec![{
                                let value = s.get("item")?.m("get", vec![s.get("field")?])?;
                                if value.truth()? { value } else { v("") }
                            }])?,
                            s.get("_norm")?.call(vec![s.get("title")?])?,
                        ],
                    )?)
                    .await?;
                }
            }
            Ok(Flow::Next)
        })?;
        s_gen.call(vec![job])?
    }])?));
    Ok(Flow::Next)
}

async fn handle_music_playlist_by_name(s: Scope, io: Events) -> Body {
    for item in tuple(vec![v("/api/playlists"), v("/api/playlists/public")])?.items()? {
        s.set("source", item?)?;
        s.set(
            "data",
            io.wait(s.get("self")?.m("_get", vec![s.get("source")?])?)
                .await?,
        )?;

        s.set("pls", {
            let value = s.get("data")?.m("get", vec![v("playlists")])?;
            if value.truth()? { value } else { list(vec![])? }
        })?;

        s.set("best_pl", none())?;

        s.set("best_score", v(0i64))?;

        for item in s.get("pls")?.items()? {
            s.set("pl", item?)?;
            s.set(
                "sc",
                s.get("_score")?.call(vec![
                    s.get("query")?,
                    s.get("pl")?.m("get", vec![v("name"), v("")])?,
                ])?,
            )?;

            if op("gt", vec![s.get("sc")?, s.get("best_score")?])?.truth()? {
                {
                    let [part0, part1] = tuple(vec![s.get("pl")?, s.get("sc")?])?.unpack()?;
                    s.set("best_pl", part0)?;
                    s.set("best_score", part1)?;
                }
            }
        }
        if (s.get("best_pl")?.truth()?
            && op("ge", vec![s.get("best_score")?, v(60i64)])?.truth()?)
        {
            s.set(
                "full",
                io.wait(s.get("self")?.m(
                    "_get",
                    vec![combine(vec![
                        v("/api/playlists/"),
                        format_field(s.get("best_pl")?.at(v("id"))?, "", v(""))?,
                    ])?],
                )?)
                .await?,
            )?;

            s.set("tracks", {
                let source = {
                    let value = s.get("full")?.m("get", vec![v("tracks")])?;
                    if value.truth()? { value } else { list(vec![])? }
                };
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("t", item?)?;
                    out.m(
                        "append",
                        vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                    )?;
                }
                out
            })?;

            if s.get("tracks")?.truth()? {
                return Ok(Flow::Return(tuple(vec![
                    s.get("best_pl")?
                        .m("get", vec![v("name"), s.get("query")?])?,
                    s.get("tracks")?,
                ])?));
            }
        }
    }
    Ok(Flow::Return(none()))
}

fn handle_music_radio_station_callback(s: Scope) -> Body {
    Ok(Flow::Return(s.get("x")?.at(v(0i64))?))
}

// Радио: станция по названию или по жанру. Возвращает один «трек»-поток.
async fn handle_music_radio_station(s: Scope, io: Events) -> Body {
    s.set("genres", {
        let value = io
            .wait(s.get("self")?.m("_get", vec![v("/api/radio/genres")])?)
            .await?
            .m("get", vec![v("genres")])?;
        if value.truth()? { value } else { list(vec![])? }
    })?;

    s.set("genre_key", none())?;

    for item in s.get("genres")?.items()? {
        s.set("g", item?)?;
        if (op(
            "ge",
            vec![
                s.get("_score")?.call(vec![
                    s.get("query")?,
                    s.get("g")?.m("get", vec![v("label"), v("")])?,
                ])?,
                v(80i64),
            ],
        )?
        .truth()?
            || op(
                "eq",
                vec![
                    s.get("_norm")?.call(vec![s.get("query")?])?,
                    s.get("_norm")?
                        .call(vec![s.get("g")?.m("get", vec![v("key"), v("")])?])?,
                ],
            )?
            .truth()?)
        {
            s.set("genre_key", s.get("g")?.at(v("key"))?)?;

            s.set(
                "genre_label",
                s.get("g")?.m("get", vec![v("label"), s.get("query")?])?,
            )?;

            break;
        }
    }
    if s.get("genre_key")?.truth()? {
        s.set("stations", {
            let value = io
                .wait(s.get("self")?.m(
                    "_get",
                    vec![combine(vec![
                        v("/api/radio/stations?genre="),
                        format_field(s.get("genre_key")?, "", v(""))?,
                    ])?],
                )?)
                .await?
                .m("get", vec![v("stations")])?;
            if value.truth()? { value } else { list(vec![])? }
        })?;

        if s.get("stations")?.truth()? {
            s.set("st", s.get("stations")?.at(v(0i64))?)?;

            return Ok(Flow::Return(tuple(vec![
                s.get("genre_label")?,
                list(vec![s.get("self")?.m("_radio_track", vec![s.get("st")?])?])?,
            ])?));
        }
        return Ok(Flow::Return(none()));
    }
    // поиск станции по названию: перебираем жанры, пока не найдём совпадение
    s.set(
        "_deadline",
        op(
            "add",
            vec![
                s.get("time")?.m("monotonic", vec![])?,
                s.get("_RADIO_DEADLINE_S")?,
            ],
        )?,
    )?;

    for item in s.get("genres")?.items()? {
        s.set("g", item?)?;
        if op(
            "gt",
            vec![s.get("time")?.m("monotonic", vec![])?, s.get("_deadline")?],
        )?
        .truth()?
        {
            break;
        }
        s.set("stations", {
            let value = io
                .wait(s.get("self")?.m(
                    "_get",
                    vec![combine(vec![
                        v("/api/radio/stations?genre="),
                        format_field(s.get("g")?.at(v("key"))?, "", v(""))?,
                    ])?],
                )?)
                .await?
                .m("get", vec![v("stations")])?;
            if value.truth()? { value } else { list(vec![])? }
        })?;

        s.set(
            "scored",
            s.get("sorted")?.kw(
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("stations")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("s", item?)?;
                            io.emit(tuple(vec![
                                s.get("_score")?.call(vec![
                                    s.get("query")?,
                                    s.get("s")?.m("get", vec![v("name"), v("")])?,
                                ])?,
                                s.get("s")?,
                            ])?)
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
                vec![
                    (
                        "key",
                        s.get("_make_Music__radio_station_callback")?
                            .call(vec![s.captures()?])?,
                    ),
                    ("reverse", v(true)),
                ],
            )?,
        )?;

        if (s.get("scored")?.truth()?
            && op(
                "ge",
                vec![s.get("scored")?.at(v(0i64))?.at(v(0i64))?, v(80i64)],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(tuple(vec![
                s.get("scored")?
                    .at(v(0i64))?
                    .at(v(1i64))?
                    .m("get", vec![v("name"), s.get("query")?])?,
                list(vec![s.get("self")?.m(
                    "_radio_track",
                    vec![s.get("scored")?.at(v(0i64))?.at(v(1i64))?],
                )?])?,
            ])?));
        }
    }
    Ok(Flow::Return(none()))
}

fn handle_music_radio_track(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("TrackInfo")?.kw(
        vec![],
        vec![
            (
                "id",
                op(
                    "add",
                    vec![
                            v("radio:"),
                            s.get("str")?
                                .call(vec![s.get("station")?.m("get", vec![v("id")])?])?,
                        ],
                )?,
            ),
            (
                "title",
                s.get("station")?.m("get", vec![v("name"), v("Радио")])?,
            ),
            ("artists", v("Радио")),
            ("duration_ms", v(0i64)),
            ("cover", {
                if s.get("station")?.m("get", vec![v("icon")])?.truth()? {
                    combine(vec![
                        format_field(s.get("BASE")?, "", v(""))?,
                        format_field(
                            s.get("station")?.m("get", vec![v("icon"), v("")])?,
                            "",
                            v(""),
                        )?,
                    ])?
                } else {
                    v("")
                }
            }),
        ],
    )?));
    Ok(Flow::Next)
}

async fn handle_music_start_search_make(s: Scope, io: Events) -> Body {
    if !(s.get("tracks")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "s",
        s.get("Session")?.kw(
            vec![],
            vec![
                ("kind", v("list")),
                ("title", s.get("kind_title")?),
                ("queue", s.get("tracks")?),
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

async fn handle_music_start_search(s: Scope, io: Events) -> Body {
    s.set("raw", s.get("_norm")?.call(vec![s.get("query")?])?)?;

    s.set(
        "raw",
        s.get("re")?
            .m(
                "sub",
                vec![
                    v("^(включи|поставь|запусти|вруби)\\s+"),
                    v(""),
                    s.get("raw")?,
                ],
            )?
            .m("strip", vec![v(" .")])?,
    )?;

    s.set("q", s.get("re")?.m("sub",vec![v("^(мне\\s+)?(группу|группа|артиста|артист|исполнителя|песню|песня|трек|композицию|альбом|плейлист|сборник|радио|жанр|музыку|музыка|волну|подборку)\\s+"),v(""),s.get("raw")?])?)?;

    s.set("q", s.get("q")?.m("strip", vec![v(" .")])?)?;

    let _ = s.get("log")?.m(
        "info",
        vec![
            v("музыкальный запрос: %r -> %r"),
            s.get("raw")?,
            s.get("q")?,
        ],
    )?;
    s.set(
        "make",
        s.get("_make_Music_start_search_make")?
            .call(vec![s.captures()?])?,
    )?;
    if ((s.get("raw")?.has(v("подборк"))? && s.get("raw")?.has(v("дн"))?)
        || tuple(vec![v("подборка дня"), v("дейли"), v("daily")])?.has(s.get("raw")?)?)
    {
        s.set(
            "data",
            io.wait(s.get("self")?.m("_get", vec![v("/api/recommend/daily")])?)
                .await?,
        )?;

        s.set(
            "s",
            io.wait(s.get("make")?.call(vec![v("Подборка дня"), {
                let source = {
                    let value = s.get("data")?.m("get", vec![v("tracks")])?;
                    if value.truth()? { value } else { list(vec![])? }
                };
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("t", item?)?;
                    out.m(
                        "append",
                        vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                    )?;
                }
                out
            }])?)
            .await?,
        )?;

        if s.get("s")?.truth()? {
            return Ok(Flow::Return(s.get("s")?));
        }
    }
    if tuple(vec![
        v("мои лайки"),
        v("лайки"),
        v("любимое"),
        v("мое любимое"),
        v("моя музыка"),
    ])?
    .has(s.get("raw")?)?
    {
        s.set(
            "data",
            io.wait(s.get("self")?.m("_get", vec![v("/api/likes?limit=50")])?)
                .await?,
        )?;

        s.set(
            "s",
            io.wait(s.get("make")?.call(vec![v("Мои лайки"), {
                let source = {
                    let value = s.get("data")?.m("get", vec![v("tracks")])?;
                    if value.truth()? { value } else { list(vec![])? }
                };
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("t", item?)?;
                    out.m(
                        "append",
                        vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                    )?;
                }
                out
            }])?)
            .await?,
        )?;

        if s.get("s")?.truth()? {
            return Ok(Flow::Return(s.get("s")?));
        }
    }
    if (s.get("q")?.has(v("новинк"))?
        || s.get("q")?.has(v("новые релизы"))?
        || op("eq", vec![v("new"), s.get("q")?])?.truth()?)
    {
        s.set(
            "data",
            io.wait(s.get("self")?.m("_get", vec![v("/api/new-releases")])?)
                .await?,
        )?;

        s.set(
            "s",
            io.wait(s.get("make")?.call(vec![v("Новинки"), {
                let source = {
                    let value = s.get("data")?.m("get", vec![v("tracks")])?;
                    if value.truth()? { value } else { list(vec![])? }
                };
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("t", item?)?;
                    out.m(
                        "append",
                        vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                    )?;
                }
                out
            }])?)
            .await?,
        )?;

        if s.get("s")?.truth()? {
            return Ok(Flow::Return(s.get("s")?));
        }
    }
    if s.get("q")?.has(v("премьер"))? {
        s.set(
            "data",
            io.wait(
                s.get("self")?
                    .m("_get", vec![v("/api/recommend/premiere-tracks")])?,
            )
            .await?,
        )?;

        s.set(
            "s",
            io.wait(s.get("make")?.call(vec![v("Премьеры"), {
                let source = {
                    let value = s.get("data")?.m("get", vec![v("tracks")])?;
                    if value.truth()? { value } else { list(vec![])? }
                };
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("t", item?)?;
                    out.m(
                        "append",
                        vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                    )?;
                }
                out
            }])?)
            .await?,
        )?;

        if s.get("s")?.truth()? {
            return Ok(Flow::Return(s.get("s")?));
        }
    }
    if (s.get("q")?.has(v("путешеств"))? || s.get("q")?.has(v("journey"))?) {
        s.set(
            "data",
            io.wait(
                s.get("self")?
                    .m("_get", vec![v("/api/recommend/journey")])?,
            )
            .await?,
        )?;

        s.set(
            "s",
            io.wait(s.get("make")?.call(vec![v("Путешествие по музыке"), {
                let source = {
                    let value = s.get("data")?.m("get", vec![v("tracks")])?;
                    if value.truth()? { value } else { list(vec![])? }
                };
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("t", item?)?;
                    out.m(
                        "append",
                        vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                    )?;
                }
                out
            }])?)
            .await?,
        )?;

        if s.get("s")?.truth()? {
            return Ok(Flow::Return(s.get("s")?));
        }
    }
    if (s.get("q")?.m("startswith", vec![v("похож")])?.truth()?
        || s.get("q")?.m("startswith", vec![v("similar")])?.truth()?)
    {
        s.set(
            "name",
            s.get("re")?.m(
                "sub",
                vec![
                    v("^(похожие на|похожий на|похожее на|похож на|similar)\\s+"),
                    v(""),
                    s.get("q")?,
                ],
            )?,
        )?;

        s.set(
            "data",
            io.wait(s.get("self")?.m(
                "_get",
                vec![op(
                    "add",
                    vec![
                            v("/api/recommend/similar?q="),
                            s.get("urllib")?
                                .attr("parse")?
                                .m("quote", vec![s.get("name")?])?,
                        ],
                )?],
            )?)
            .await?,
        )?;

        s.set(
            "s",
            io.wait(s.get("make")?.call(vec![
                combine(vec![
                    v("Похожее на "),
                    format_field(s.get("name")?, "", v(""))?,
                ])?,
                {
                    let source = {
                        let value = s.get("data")?.m("get", vec![v("tracks")])?;
                        if value.truth()? { value } else { list(vec![])? }
                    };
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        s.set("t", item?)?;
                        out.m(
                            "append",
                            vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                        )?;
                    }
                    out
                },
            ])?)
            .await?,
        )?;

        if s.get("s")?.truth()? {
            return Ok(Flow::Return(s.get("s")?));
        }
    }
    if (s.get("raw")?.has(v("плейлист"))? || s.get("raw")?.has(v("сборник"))?) {
        s.set(
            "name",
            s.get("re")?
                .m(
                    "sub",
                    vec![v(".*?(плейлист|сборник)\\s*"), v(""), s.get("raw")?],
                )?
                .m("strip", vec![])?,
        )?;

        s.set(
            "found",
            io.wait(
                s.get("self")?
                    .m("_playlist_by_name", vec![s.get("name")?])?,
            )
            .await?,
        )?;

        if s.get("found")?.truth()? {
            s.set(
                "s",
                io.wait(s.get("make")?.call(vec![
                    s.get("found")?.at(v(0i64))?,
                    s.get("found")?.at(v(1i64))?,
                ])?)
                .await?,
            )?;

            if s.get("s")?.truth()? {
                return Ok(Flow::Return(s.get("s")?));
            }
        }
    }
    if (s.get("raw")?.has(v("радио"))?
        || s.get("raw")?.m("startswith", vec![v("станция")])?.truth()?)
    {
        s.set(
            "name",
            s.get("re")?
                .m(
                    "sub",
                    vec![v(".*?(радио|станция)\\s*"), v(""), s.get("raw")?],
                )?
                .m("strip", vec![])?,
        )?;

        s.set(
            "found",
            io.wait(s.get("self")?.m("_radio_station", vec![s.get("name")?])?)
                .await?,
        )?;

        if s.get("found")?.truth()? {
            s.set(
                "s",
                io.wait(s.get("make")?.call(vec![
                    op("add", vec![v("Радио "), s.get("found")?.at(v(0i64))?])?,
                    s.get("found")?.at(v(1i64))?,
                ])?)
                .await?,
            )?;

            if s.get("s")?.truth()? {
                return Ok(Flow::Return(s.get("s")?));
            }
        }
    }
    {
        let [part0, part1] = io
            .wait(
                s.get("self")?
                    .m("_resolve_tracks", vec![s.get("q")?, s.get("query")?])?,
            )
            .await?
            .unpack()?;
        s.set("title", part0)?;
        s.set("tracks", part1)?;
    }
    if s.get("tracks")?.truth()? {
        return Ok(Flow::Return(
            io.wait(
                s.get("make")?
                    .call(vec![s.get("title")?, s.get("tracks")?])?,
            )
            .await?,
        ));
    }
    // поиск не дал результата — пробуем радио по жанру/названию станции
    s.set(
        "radio",
        io.wait(s.get("self")?.m("_radio_station", vec![s.get("q")?])?)
            .await?,
    )?;

    if s.get("radio")?.truth()? {
        return Ok(Flow::Return(
            io.wait(s.get("make")?.call(vec![
                op("add", vec![v("Радио "), s.get("radio")?.at(v(0i64))?])?,
                s.get("radio")?.at(v(1i64))?,
            ])?)
            .await?,
        ));
    }
    Ok(Flow::Return(none()))
}

fn handle_music_resolve_tracks_best_callback_2(s: Scope) -> Body {
    Ok(Flow::Return(s.get("x")?.at(v(0i64))?))
}

fn handle_music_resolve_tracks_best(s: Scope) -> Body {
    s.set(
        "scored",
        s.get("sorted")?.kw(
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("items")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("it", item?)?;
                        io.emit(tuple(vec![
                            s.get("_score")?.call(vec![
                                s.get("q")?,
                                s.get("it")?.m("get", vec![s.get("key")?, v("")])?,
                            ])?,
                            s.get("it")?,
                        ])?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
            vec![
                ("reverse", v(true)),
                (
                    "key",
                    s.get("_make_Music__resolve_tracks_best_callback_2")?
                        .call(vec![s.captures()?])?,
                ),
            ],
        )?,
    )?;

    return Ok(Flow::Return({
        if (s.get("scored")?.truth()?
            && op(
                "ge",
                vec![s.get("scored")?.at(v(0i64))?.at(v(0i64))?, v(60i64)],
            )?
            .truth()?)
        {
            s.get("scored")?.at(v(0i64))?.at(v(1i64))?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

async fn handle_music_resolve_tracks(s: Scope, io: Events) -> Body {
    s.set(
        "found",
        io.wait(s.get("self")?.m(
            "_search_all",
            vec![{
                let value = s.get("q")?;
                if value.truth()? {
                    value
                } else {
                    s.get("query")?
                }
            }],
        )?)
        .await?,
    )?;

    s.set("tracks", list(vec![])?)?;

    s.set("title", s.get("query")?)?;

    s.set(
        "best",
        s.get("_make_Music__resolve_tracks_best")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "artist",
        s.get("best")?.call(vec![
            {
                let value = s.get("found")?.m("get", vec![v("artists")])?;
                if value.truth()? { value } else { list(vec![])? }
            },
            v("name"),
        ])?,
    )?;

    if s.get("artist")?.truth()? {
        s.set(
            "data",
            io.wait(s.get("self")?.m(
                "_get",
                vec![combine(vec![
                    v("/api/artists/"),
                    format_field(s.get("artist")?.at(v("id"))?, "", v(""))?,
                    v("/tracks?limit=50"),
                ])?],
            )?)
            .await?,
        )?;

        s.set("tracks", {
            let source = s.get("data")?.m("get", vec![v("tracks"), list(vec![])?])?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("t", item?)?;
                out.m(
                    "append",
                    vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                )?;
            }
            out
        })?;

        s.set(
            "title",
            s.get("artist")?
                .m("get", vec![v("name"), s.get("query")?])?,
        )?;
    }
    if !(s.get("tracks")?.truth()?) {
        s.set(
            "album",
            s.get("best")?.call(vec![
                {
                    let value = s.get("found")?.m("get", vec![v("albums")])?;
                    if value.truth()? { value } else { list(vec![])? }
                },
                v("title"),
            ])?,
        )?;

        if s.get("album")?.truth()? {
            s.set(
                "data",
                io.wait(s.get("self")?.m(
                    "_get",
                    vec![combine(vec![
                        v("/api/albums/"),
                        format_field(s.get("album")?.at(v("id"))?, "", v(""))?,
                    ])?],
                )?)
                .await?,
            )?;

            s.set("tracks", {
                let source = s.get("data")?.m("get", vec![v("tracks"), list(vec![])?])?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("t", item?)?;
                    out.m(
                        "append",
                        vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                    )?;
                }
                out
            })?;

            s.set(
                "title",
                s.get("album")?
                    .m("get", vec![v("title"), s.get("query")?])?,
            )?;
        }
    }
    if !(s.get("tracks")?.truth()?) {
        s.set("tracks", {
            let source = {
                let value = s.get("found")?.m("get", vec![v("tracks")])?;
                if value.truth()? { value } else { list(vec![])? }
            }
            .at(slice(none(), v(20i64), none())?)?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("t", item?)?;
                out.m(
                    "append",
                    vec![s.get("self")?.m("_info", vec![s.get("t")?])?],
                )?;
            }
            out
        })?;

        if s.get("tracks")?.truth()? {
            s.set("title", s.get("tracks")?.at(v(0i64))?.attr("title")?)?;
        }
    }
    return Ok(Flow::Return(tuple(vec![
        s.get("title")?,
        s.get("tracks")?,
    ])?));
    Ok(Flow::Next)
}

// Ставит найденный трек следующим в очереди. Ничего не запускает.
async fn handle_music_enqueue(s: Scope, io: Events) -> Body {
    s.set(
        "s",
        s.get("self")?
            .attr("sessions")?
            .m("get", vec![s.get("device")?])?,
    )?;

    if (s.get("s")?.is(none()) || s.get("s")?.attr("current")?.is(none())) {
        return Ok(Flow::Return(v(
            "Сейчас ничего не играет. Включи музыку, и тогда поставлю трек следующим.",
        )));
    }
    s.set(
        "q",
        s.get("_norm")?.call(vec![{
            let value = s.get("query")?;
            if value.truth()? { value } else { v("") }
        }])?,
    )?;

    s.set(
        "q",
        s.get("re")?
            .m(
                "sub",
                vec![
                    v("^(включи|поставь|запусти|добавь)\\s+"),
                    v(""),
                    s.get("q")?,
                ],
            )?
            .m("strip", vec![v(" .")])?,
    )?;

    s.set(
        "q",
        s.get("self")?
            .attr("_KIND_PREFIX")?
            .m("sub", vec![v(""), s.get("q")?])?
            .m("strip", vec![v(" .")])?,
    )?;

    if s.get("self")?
        .attr("_CURRENT_TRACK")?
        .m("match", vec![s.get("q")?])?
        .truth()?
    {
        let _ = s.get("s")?.attr("queue")?.m(
            "insert",
            vec![
                op("add", vec![s.get("s")?.attr("pos")?, v(1i64)])?,
                s.get("s")?.attr("current")?,
            ],
        )?;
        return Ok(Flow::Return(combine(vec![
            v("Поставила «"),
            format_field(s.get("s")?.attr("current")?.attr("title")?, "", v(""))?,
            v("» следующим."),
        ])?));
    }
    if !(s.get("q")?.truth()?) {
        return Ok(Flow::Return(v("Назови трек, который поставить следующим.")));
    }
    {
        let [part0, part1] = io
            .wait(
                s.get("self")?
                    .m("_resolve_tracks", vec![s.get("q")?, s.get("query")?])?,
            )
            .await?
            .unpack()?;
        s.set("_", part0)?;
        s.set("tracks", part1)?;
    }
    if !(s.get("tracks")?.truth()?) {
        return Ok(Flow::Return(combine(vec![
            v("Не нашла «"),
            format_field(s.get("q")?, "", v(""))?,
            v("» в ЗГПД."),
        ])?));
    }
    {
        let value = s.get("tracks")?;
        s.get("s")?.attr("queue")?.put(
            slice(
                op("add", vec![s.get("s")?.attr("pos")?, v(1i64)])?,
                op("add", vec![s.get("s")?.attr("pos")?, v(1i64)])?,
                none(),
            )?,
            value,
        )?;
    }
    if op(
        "eq",
        vec![s.get("len")?.call(vec![s.get("tracks")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(combine(vec![
            v("Поставила «"),
            format_field(s.get("tracks")?.at(v(0i64))?.attr("title")?, "", v(""))?,
            v("» следующим."),
        ])?));
    }
    return Ok(Flow::Return(combine(vec![
        v("Поставила следующим: «"),
        format_field(s.get("tracks")?.at(v(0i64))?.attr("title")?, "", v(""))?,
        v("» и ещё "),
        format_field(
            op(
                "sub",
                vec![s.get("len")?.call(vec![s.get("tracks")?])?, v(1i64)],
            )?,
            "",
            v(""),
        )?,
        v(" после него."),
    ])?));
    Ok(Flow::Next)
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
        {
            let value = op(
                "iadd",
                vec![
                    s.get("s")?.attr("queue")?,
                    io.wait(s.get("self")?.m("_wave_batch", vec![])?).await?,
                ],
            )?;
            s.get("s")?.field("queue", value)?;
        }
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

async fn handle_music_stream_url(s: Scope, io: Events) -> Body {
    if op("eq", vec![s.get("track")?.attr("id")?, v("silence")])?.truth()? {
        return Ok(Flow::Return(tuple(vec![
            combine(vec![
                format_field(s.get("PUBLIC_BASE")?, "", v(""))?,
                v("/silence"),
            ])?,
            v(64i64),
        ])?));
    }
    let _ = io.wait(s.get("self")?.m("media_token", vec![])?).await?;
    // станция не умеет TLS к публичному домену ЗГПД: отдаём локальный HTTP-прокси
    if s.get("track")?
        .attr("id")?
        .m("startswith", vec![v("radio:")])?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![
            combine(vec![
                format_field(s.get("PUBLIC_BASE")?, "", v(""))?,
                v("/r/"),
                format_field(
                    s.get("track")?
                        .attr("id")?
                        .at(slice(v(6i64), none(), none())?)?,
                    "",
                    v(""),
                )?,
            ])?,
            v(128i64),
        ])?));
    }
    return Ok(Flow::Return(tuple(vec![
        combine(vec![
            format_field(s.get("PUBLIC_BASE")?, "", v(""))?,
            v("/t/"),
            format_field(s.get("track")?.attr("id")?, "", v(""))?,
            v("?bitrate=320"),
        ])?,
        v(320i64),
    ])?));
    Ok(Flow::Next)
}

// Настоящая пауза нового AudioPlayerCapability.
async fn handle_music_pause_directives(s: Scope, io: Events) -> Body {
    return Ok(Flow::Return(list(vec![
        s.get("client_action")?.call(vec![v("playback_pause")])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_music_observe_player_state(s: Scope) -> Body {
    if (s.get("state")?.truth()? && {
        let value = s.get("state")?.m("get", vec![v("CurrentlyPlaying")])?;
        if value.truth()? { value } else { dict(vec![])? }
    }
    .m("get", vec![v("StreamId")])?
    .truth()?)
    {
        {
            let value = s.get("state")?;
            s.get("self")?
                .attr("player_states")?
                .put(s.get("device")?, value)?;
        }
        {
            let value = s.get("time")?.m("time", vec![])?;
            s.get("self")?
                .attr("player_state_ts")?
                .put(s.get("device")?, value)?;
        }
        {
            let value = s
                .get("_event_session_start_s")?
                .call(vec![s.get("state")?])?;
            s.get("self")?
                .attr("player_state_src_ts")?
                .put(s.get("device")?, value)?;
        }
    }
    Ok(Flow::Next)
}

async fn handle_music_resume_directives(s: Scope, io: Events) -> Body {
    s.set("state", {
        let value = s
            .get("self")?
            .attr("player_states")?
            .m("get", vec![s.get("device")?])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set("current", {
        let value = s.get("state")?.m("get", vec![v("CurrentlyPlaying")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set(
        "track_id",
        s.get("str")?.call(vec![{
            let value = s.get("current")?.m("get", vec![v("StreamId")])?;
            if value.truth()? { value } else { v("") }
        }])?,
    )?;

    if (op(
        "eq",
        vec![
            s.get("state")?.m("get", vec![v("PlayerState")])?,
            v("Playing"),
        ],
    )?
    .truth()?
        && op("ne", vec![s.get("track_id")?, v("silence")])?.truth()?)
    {
        return Ok(Flow::Return(list(vec![])?));
    }
    if !(s.get("track_id")?.m("isdigit", vec![])?.truth()?) {
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set(
        "session",
        s.get("self")?
            .attr("sessions")?
            .m("get", vec![s.get("device")?])?,
    )?;

    if (s.get("session")?.is(none())
        || s.get("session")?.attr("current")?.is(none())
        || op(
            "ne",
            vec![
                s.get("session")?.attr("current")?.attr("id")?,
                s.get("track_id")?,
            ],
        )?
        .truth()?)
    {
        s.set(
            "track",
            s.get("TrackInfo")?.call(vec![
                s.get("track_id")?,
                s.get("current")?.m("get", vec![v("Title"), v("")])?,
                s.get("current")?.m("get", vec![v("SubTitle"), v("")])?,
                s.get("int")?.call(vec![{
                    let value = s.get("state")?.m("get", vec![v("DurationMs")])?;
                    if value.truth()? { value } else { v(0i64) }
                }])?,
                v(""),
            ])?,
        )?;

        s.set(
            "session",
            s.get("Session")?.kw(
                vec![],
                vec![
                    ("kind", v("list")),
                    ("title", v("Продолжение")),
                    ("queue", list(vec![s.get("track")?])?),
                    ("pos", v(0i64)),
                ],
            )?,
        )?;

        {
            let value = s.get("session")?;
            s.get("self")?
                .attr("sessions")?
                .put(s.get("device")?, value)?;
        }
    }
    s.set(
        "offset",
        s.get("max")?.call(vec![
            v(0i64),
            s.get("int")?.call(vec![{
                let value = s.get("state")?.m("get", vec![v("OffsetMs")])?;
                if value.truth()? { value } else { v(0i64) }
            }])?,
        ])?,
    )?;

    return Ok(Flow::Return(
        io.wait(s.get("self")?.attr("play_directives")?.kw(
            vec![
                s.get("device")?,
                s.get("request_id")?,
                s.get("session")?.attr("current")?,
            ],
            vec![("offset_ms", s.get("offset")?)],
        )?)
        .await?,
    ));
    Ok(Flow::Next)
}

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
    match (match async {
        s.set("endpoint", {
            if s.get("like")?.truth()? {
                v("likes")
            } else {
                v("dislikes")
            }
        })?;

        {
            let manager = s.get("self")?.m("_http", vec![])?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("c", entered)?;
                s.set(
                    "r",
                    io.wait(s.get("c")?.m(
                        "post",
                        vec![combine(vec![
                            v("/api/"),
                            format_field(s.get("endpoint")?, "", v(""))?,
                            v("/track/"),
                            format_field(s.get("s")?.attr("current")?.attr("id")?, "", v(""))?,
                        ])?],
                    )?)
                    .await?,
                )?;

                let _ = s.get("r")?.m("raise_for_status", vec![])?;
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
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("e", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![v("оценка трека не удалась: %r"), s.get("e")?],
                )?;
                Ok(Flow::Return(none()))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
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

    if !s.get("s")?.is(none()) {
        {
            let value = s.get("time")?.m("time", vec![])?;
            s.get("s")?.field("started_at", value)?;
        }
        {
            let value = v(0i64);
            s.get("s")?.field("fail_streak", value)?;
        }
    }
    Ok(Flow::Next)
}

fn handle_music_note_playback_started(s: Scope) -> Body {
    {
        let value = tuple(vec![
            s.get("request_id")?,
            s.get("track_id")?,
            s.get("time")?.m("time", vec![])?,
        ])?;
        s.get("self")?
            .attr("playback_starts")?
            .put(s.get("device")?, value)?;
    }
    Ok(Flow::Next)
}

// Ждёт доказательства, что именно этот трек начал играть на device в этой попытке.
//
// Только наблюдает — Play повторно не отправляется. Доказательства: on_started-колбэк
// с этим request_id и треком; либо свежее состояние целевого плеера: пришло после
// команды, Playing, точный StreamId и исходная метка события (LastPlayTimestamp)
// не раньше команды. Старый снимок, повтор прежней позиции/метки, продолжение старой
// попытки и поздние события отменённой попытки несут старую метку и не подтверждают;
// без метки снимок неразличим — тоже не подтверждает.
async fn handle_music_wait_playback_started(s: Scope, io: Events) -> Body {
    s.set(
        "deadline",
        op(
            "add",
            vec![s.get("time")?.m("monotonic", vec![])?, s.get("timeout")?],
        )?,
    )?;

    while v(true).truth()? {
        s.set(
            "started",
            s.get("self")?
                .attr("playback_starts")?
                .m("get", vec![s.get("device")?])?,
        )?;

        if (s.get("started")?.truth()?
            && op(
                "eq",
                vec![s.get("started")?.at(v(0i64))?, s.get("request_id")?],
            )?
            .truth()?
            && op(
                "eq",
                vec![s.get("started")?.at(v(1i64))?, s.get("track_id")?],
            )?
            .truth()?
            && op("ge", vec![s.get("started")?.at(v(2i64))?, s.get("since")?])?.truth()?)
        {
            return Ok(Flow::Return(v(true)));
        }
        s.set(
            "at",
            s.get("self")?
                .attr("player_state_ts")?
                .m("get", vec![s.get("device")?, v(0.0f64)])?,
        )?;

        if op("ge", vec![s.get("at")?, s.get("since")?])?.truth()? {
            s.set("state", {
                let value = s
                    .get("self")?
                    .attr("player_states")?
                    .m("get", vec![s.get("device")?])?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            s.set("current", {
                let value = s.get("state")?.m("get", vec![v("CurrentlyPlaying")])?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            if (op(
                "eq",
                vec![
                    s.get("state")?.m("get", vec![v("PlayerState")])?,
                    v("Playing"),
                ],
            )?
            .truth()?
                && op(
                    "eq",
                    vec![
                        s.get("current")?.m("get", vec![v("StreamId")])?,
                        s.get("track_id")?,
                    ],
                )?
                .truth()?
                && op(
                    "ge",
                    vec![
                        s.get("self")?
                            .attr("player_state_src_ts")?
                            .m("get", vec![s.get("device")?, v(0.0f64)])?,
                        s.get("since")?,
                    ],
                )?
                .truth()?)
            {
                return Ok(Flow::Return(v(true)));
            }
        }
        if op(
            "ge",
            vec![s.get("time")?.m("monotonic", vec![])?, s.get("deadline")?],
        )?
        .truth()?
        {
            return Ok(Flow::Return(v(false)));
        }
        let _ = io
            .wait(s.get("asyncio")?.m("sleep", vec![s.get("poll")?])?)
            .await?;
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
            (v("id"), s.get("s")?.attr("title")?),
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
                            (v("offset_ms"), s.get("offset_ms")?),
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
                    (v("provider_name"), v("ЗГПД")),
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
