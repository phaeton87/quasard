use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "uniproxy._check_track_request" => task(io.clone(), handle_check_track_request(s, io)),
        "uniproxy._check_pause_request" => task(io.clone(), handle_check_pause_request(s, io)),
        "uniproxy._speaker_female" => finish(handle_speaker_female(s)),
        "uniproxy.SpeechPreview_matches" => finish(handle_speechpreview_matches(s)),
        "uniproxy.VoiceRequest_discard_preview" => finish(handle_voicerequest_discard_preview(s)),
        "uniproxy.Services___init__" => finish(handle_services_init(s)),
        "uniproxy.Services_close_connections" => {
            task(io.clone(), handle_services_close_connections(s, io))
        }
        "uniproxy._prune_traffic" => finish(handle_prune_traffic(s)),
        "uniproxy._traffic_day" => finish(handle_traffic_day(s)),
        "uniproxy._traffic_path" => finish(handle_traffic_path(s)),
        "uniproxy.UniproxySession___init__" => finish(handle_uniproxysession_init(s)),
        "uniproxy.UniproxySession__log_traffic" => finish(handle_uniproxysession_log_traffic(s)),
        "uniproxy.UniproxySession_send_json" => {
            task(io.clone(), handle_uniproxysession_send_json(s, io))
        }
        "uniproxy.UniproxySession_send_bytes" => {
            task(io.clone(), handle_uniproxysession_send_bytes(s, io))
        }
        "uniproxy.UniproxySession__spawn" => finish(handle_uniproxysession_spawn(s)),
        "uniproxy.UniproxySession_run" => task(io.clone(), handle_uniproxysession_run(s, io)),
        "uniproxy.UniproxySession_close" => task(io.clone(), handle_uniproxysession_close(s, io)),
        "uniproxy.UniproxySession__on_text" => {
            task(io.clone(), handle_uniproxysession_on_text(s, io))
        }
        "uniproxy.UniproxySession__playing_now" => finish(handle_uniproxysession_playing_now(s)),
        "uniproxy.UniproxySession__note_player_state" => {
            finish(handle_uniproxysession_note_player_state(s))
        }
        "uniproxy.UniproxySession__on_message" => {
            task(io.clone(), handle_uniproxysession_on_message(s, io))
        }
        "uniproxy.UniproxySession__on_binary" => {
            task(io.clone(), handle_uniproxysession_on_binary(s, io))
        }
        "uniproxy.UniproxySession__prepare_question" => {
            finish(handle_uniproxysession_prepare_question(s))
        }
        "uniproxy.UniproxySession__speaker_busy" => finish(handle_uniproxysession_speaker_busy(s)),
        "uniproxy.UniproxySession__on_sync_state" => {
            task(io.clone(), handle_uniproxysession_on_sync_state(s, io))
        }
        "uniproxy.UniproxySession__on_log_spotter_callback" => {
            finish(handle_uniproxysession_on_log_spotter_callback(s))
        }
        "uniproxy.UniproxySession__on_log_spotter" => {
            task(io.clone(), handle_uniproxysession_on_log_spotter(s, io))
        }
        "uniproxy.UniproxySession__on_cancel" => {
            task(io.clone(), handle_uniproxysession_on_cancel(s, io))
        }
        "uniproxy.UniproxySession__thread" => finish(handle_uniproxysession_thread(s)),
        "uniproxy.UniproxySession__clear_offers" => finish(handle_uniproxysession_clear_offers(s)),
        "uniproxy.UniproxySession_cancel_dialog" => {
            task(io.clone(), handle_uniproxysession_cancel_dialog(s, io))
        }
        "uniproxy.UniproxySession__forget_reference" => {
            finish(handle_uniproxysession_forget_reference(s))
        }
        "uniproxy.UniproxySession__close_interrupted_output" => {
            finish(handle_uniproxysession_close_interrupted_output(s))
        }
        "uniproxy.UniproxySession__send_stream_close" => {
            task(io.clone(), handle_uniproxysession_send_stream_close(s, io))
        }
        "uniproxy.UniproxySession__on_echo" => {
            task(io.clone(), handle_uniproxysession_on_echo(s, io))
        }
        "uniproxy.UniproxySession__on_voice_input" => {
            task(io.clone(), handle_uniproxysession_on_voice_input(s, io))
        }
        "uniproxy.UniproxySession__partials_loop" => {
            task(io.clone(), handle_uniproxysession_partials_loop(s, io))
        }
        "uniproxy.UniproxySession_mark_wake" => finish(handle_uniproxysession_mark_wake(s)),
        "uniproxy.UniproxySession__on_stream_control" => {
            task(io.clone(), handle_uniproxysession_on_stream_control(s, io))
        }
        "uniproxy.UniproxySession__finalize_voice" => {
            task(io.clone(), handle_uniproxysession_finalize_voice(s, io))
        }
        "uniproxy.UniproxySession__process_voice" => {
            task(io.clone(), handle_uniproxysession_process_voice(s, io))
        }
        "uniproxy.UniproxySession__on_text_input" => {
            task(io.clone(), handle_uniproxysession_on_text_input(s, io))
        }
        "uniproxy.UniproxySession__track_time_snapshot" => {
            finish(handle_uniproxysession_track_time_snapshot(s))
        }
        "uniproxy.UniproxySession__track_time" => {
            task(io.clone(), handle_uniproxysession_track_time(s, io))
        }
        "uniproxy.UniproxySession__music_command" => {
            task(io.clone(), handle_uniproxysession_music_command(s, io))
        }
        "uniproxy.UniproxySession__queue_preview" => {
            finish(handle_uniproxysession_queue_preview(s))
        }
        "uniproxy.UniproxySession__confirm_playback" => {
            task(io.clone(), handle_uniproxysession_confirm_playback(s, io))
        }
        "uniproxy.UniproxySession__on_server_action" => {
            task(io.clone(), handle_uniproxysession_on_server_action(s, io))
        }
        "uniproxy.UniproxySession__respond_empty" => {
            task(io.clone(), handle_uniproxysession_respond_empty(s, io))
        }
        "uniproxy.UniproxySession__answer_music" => {
            task(io.clone(), handle_uniproxysession_answer_music(s, io))
        }
        "uniproxy.UniproxySession__ask_song" => {
            task(io.clone(), handle_uniproxysession_ask_song(s, io))
        }
        "uniproxy.UniproxySession__song_selection" => {
            finish(handle_uniproxysession_song_selection(s))
        }
        "uniproxy.UniproxySession__end_speech" => {
            task(io.clone(), handle_uniproxysession_end_speech(s, io))
        }
        "uniproxy.UniproxySession__remember_command" => {
            finish(handle_uniproxysession_remember_command(s))
        }
        "uniproxy.UniproxySession__answer_take_offer" => {
            finish(handle_uniproxysession_answer_take_offer(s))
        }
        "uniproxy.UniproxySession__answer" => {
            task(io.clone(), handle_uniproxysession_answer(s, io))
        }
        "uniproxy.UniproxySession__answer_chain" => {
            task(io.clone(), handle_uniproxysession_answer_chain(s, io))
        }
        "uniproxy.UniproxySession__run_robot" => {
            task(io.clone(), handle_uniproxysession_run_robot(s, io))
        }
        "uniproxy.UniproxySession__dispatch_waiting" => {
            task(io.clone(), handle_uniproxysession_dispatch_waiting(s, io))
        }
        "uniproxy.UniproxySession__dispatch" => {
            task(io.clone(), handle_uniproxysession_dispatch(s, io))
        }
        "uniproxy.UniproxySession__conversation_llm_sentences" => task(
            io.clone(),
            handle_uniproxysession_conversation_llm_sentences(s, io),
        ),
        "uniproxy.UniproxySession__conversation" => {
            task(io.clone(), handle_uniproxysession_conversation(s, io))
        }
        "uniproxy.UniproxySession__speak_sentences_producer" => task(
            io.clone(),
            handle_uniproxysession_speak_sentences_producer(s, io),
        ),
        "uniproxy.UniproxySession__speak_sentences" => {
            task(io.clone(), handle_uniproxysession_speak_sentences(s, io))
        }
        "uniproxy.UniproxySession__send_audio" => {
            task(io.clone(), handle_uniproxysession_send_audio(s, io))
        }
        "uniproxy.UniproxySession__on_tts_generate" => {
            task(io.clone(), handle_uniproxysession_on_tts_generate(s, io))
        }
        "uniproxy.UniproxySession_speak_directives" => {
            task(io.clone(), handle_uniproxysession_speak_directives(s, io))
        }
        "uniproxy.UniproxySession_say_unsolicited" => {
            task(io.clone(), handle_uniproxysession_say_unsolicited(s, io))
        }
        "uniproxy.UniproxySession_stream_tts" => {
            task(io.clone(), handle_uniproxysession_stream_tts(s, io))
        }
        "uniproxy._aiter" => task(io.clone(), handle_aiter(s, io)),
        "uniproxy._strip_wake_word" => finish(handle_strip_wake_word(s)),
        "uniproxy._strip_leading_mat" => finish(handle_strip_leading_mat(s)),
        "uniproxy._log_task_error" => finish(handle_log_task_error(s)),
        _ => Err(unknown(name)),
    }
}

// Retry only a short, ambiguous transport request with two local readings.
async fn handle_check_track_request(s: Scope, io: Events) -> Body {
    s.set("skip", {
        let value = s.get("music_filtered")?;
        if !value.truth()? {
            value
        } else {
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("запусти (?:эту песню|этот трек)[.!]?"),
                    s.get("text")?,
                    s.get("re")?.attr("I")?,
                ],
            )?
        }
    })?;

    s.set("track", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![
                v("следующий трик[.!]?"),
                s.get("text")?,
                s.get("re")?.attr("I")?,
            ],
        )?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("music_filtered")?;
                if !value.truth()? {
                    value
                } else {
                    s.get("re")?.m(
                        "fullmatch",
                        vec![
                            v("следующий (?:клик|крик)[.!]?"),
                            s.get("text")?,
                            s.get("re")?.attr("I")?,
                        ],
                    )?
                }
            }
        }
    })?;

    if (!(s.get("skip")?.truth()? || s.get("track")?.truth()?)
        || !(s
            .get("_is_russian")?
            .call(vec![s.get("recognizer")?.attr("cfg")?.attr("language")?])?
            .truth()?)
        || !({
            let left = s.get("ASR_RATE")?;
            let right = s.get("pcm")?.attr("size")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = op("mul", vec![v(4i64), s.get("ASR_RATE")?])?;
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
        return Ok(Flow::Return(s.get("text")?));
    }
    s.set(
        "context",
        s.get("store")?.m("context", vec![s.get("device")?])?,
    )?;

    if s.get("context")?.m("get", vec![v("pending")])?.truth()? {
        return Ok(Flow::Return(s.get("text")?));
    }
    if s.get("skip")?.truth()? {
        s.set("expected", v("пропусти (?:эту песню|этот трек)[.!]?"))?;

        s.set(
            "variants",
            tuple(vec![
                tuple(vec![s.get("pcm")?, v(0.93f64), v(2400i64)])?,
                tuple(vec![s.get("pcm")?, v(1.14f64), v(2400i64)])?,
            ])?,
        )?;
    } else {
        s.set("expected", v("следующий трек[.!]?"))?;

        // The original reading includes the complete command. Vary only the
        // padding and tempo of the local rechecks, with a full-length vote too.
        s.set(
            "short",
            s.get("pcm")?
                .at(slice(v(3200i64), op("neg", vec![v(3200i64)])?, none())?)?,
        )?;

        s.set(
            "variants",
            tuple(vec![
                tuple(vec![s.get("short")?, v(0.93f64), v(0i64)])?,
                tuple(vec![s.get("pcm")?, v(1.16f64), v(0i64)])?,
                tuple(vec![s.get("short")?, v(1.08f64), v(0i64)])?,
            ])?,
        )?;
    }
    match (match async {
        s.set("votes", list(vec![])?)?;

        for item in s.get("variants")?.items()? {
            {
                let [part0, part1, part2] = item?.unpack()?;
                s.set("samples", part0)?;
                s.set("speed", part1)?;
                s.set("pad", part2)?;
            }
            s.set(
                "alt",
                io.wait(s.get("asyncio")?.attr("to_thread")?.kw(
                    vec![
                        s.get("recognizer")?.attr("local_variant")?,
                        s.get("samples")?,
                    ],
                    vec![("speed", s.get("speed")?), ("pad", s.get("pad")?)],
                )?)
                .await?,
            )?;

            if s.get("re")?
                .m(
                    "fullmatch",
                    vec![s.get("expected")?, s.get("alt")?, s.get("re")?.attr("I")?],
                )?
                .truth()?
            {
                let _ = s.get("votes")?.m("append", vec![s.get("alt")?])?;
            } else {
                if (!(s.get("track")?.truth()?)
                    || !(s
                        .get("re")?
                        .m(
                            "fullmatch",
                            vec![
                                v("следующий (?:трик|клик|крик)[.!]?"),
                                s.get("alt")?,
                                s.get("re")?.attr("I")?,
                            ],
                        )?
                        .truth()?))
                {
                    return Ok(Flow::Return(s.get("text")?));
                }
            }
            if op(
                "eq",
                vec![s.get("len")?.call(vec![s.get("votes")?])?, v(2i64)],
            )?
            .truth()?
            {
                return Ok(Flow::Return({
                    if op(
                        "eq",
                        vec![
                            s.get("store")?.m("context", vec![s.get("device")?])?,
                            s.get("context")?,
                        ],
                    )?
                    .truth()?
                    {
                        s.get("votes")?.at(v(0i64))?
                    } else {
                        s.get("text")?
                    }
                }));
            }
        }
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
                        v("Пропускаю перепроверку трека (%s)"),
                        s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                    ],
                )?;
                Ok(Flow::Return(s.get("text")?))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Return(s.get("text")?))
}

// Distinguish a clipped «поставишь» from an uncertain imperative.
async fn handle_check_pause_request(s: Scope, io: Events) -> Body {
    if (op(
        "ne",
        vec![
            s.get("text")?.m("casefold", vec![])?,
            v("поставь фильм на паузу?"),
        ],
    )?
    .truth()?
        || !(s
            .get("_is_russian")?
            .call(vec![s.get("recognizer")?.attr("cfg")?.attr("language")?])?
            .truth()?)
        || !({
            let left = op("floordiv", vec![s.get("ASR_RATE")?, v(5i64)])?;
            let right = s.get("pcm")?.attr("size")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = op("mul", vec![s.get("ASR_RATE")?, v(7i64)])?;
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
        return Ok(Flow::Return(s.get("text")?));
    }
    s.set(
        "context",
        s.get("store")?.m("context", vec![s.get("device")?])?,
    )?;

    if !tuple(vec![none(), v("media_choice")])?
        .has(s.get("context")?.m("get", vec![v("pending")])?)?
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    match (match async {
        // Only accept a direct second-person request in both local readings.
        for item in tuple(vec![
            s.get("dict")?.kw(vec![], vec![("pad", v(320i64))])?,
            s.get("dict")?.kw(vec![], vec![("speed", v(1.08f64))])?,
        ])?
        .items()?
        {
            s.set("settings", item?)?;
            s.set(
                "alt",
                io.wait(s.get("asyncio")?.attr("to_thread")?.kw(
                    vec![s.get("recognizer")?.attr("local_variant")?, s.get("pcm")?],
                    vec![("", s.get("settings")?)],
                )?)
                .await?,
            )?;

            if !(s
                .get("re")?
                .m(
                    "fullmatch",
                    vec![
                        v("поставишь фильм на паузу[?.!]?"),
                        s.get("alt")?,
                        s.get("re")?.attr("I")?,
                    ],
                )?
                .truth()?)
            {
                return Ok(Flow::Return(s.get("text")?));
            }
        }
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
                        v("Пропускаю перепроверку паузы (%s)"),
                        s.get("type")?.call(vec![s.get("exc")?])?.attr("__name__")?,
                    ],
                )?;
                Ok(Flow::Return(s.get("text")?))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    return Ok(Flow::Return({
        if op(
            "eq",
            vec![
                s.get("store")?.m("context", vec![s.get("device")?])?,
                s.get("context")?,
            ],
        )?
        .truth()?
        {
            s.get("alt")?
        } else {
            s.get("text")?
        }
    }));
    Ok(Flow::Next)
}

// Женский голос по основному тону речи (автокорреляция по самому громкому окну).
//
// Тихий шум или неустойчивый тон дают False — тогда остаётся обычный стиль обращений.
fn handle_speaker_female(s: Scope) -> Body {
    s.set("data", {
        if s.get("hasattr")?
            .call(vec![s.get("pcm")?, v("tobytes")])?
            .truth()?
        {
            s.get("pcm")?.m("tobytes", vec![])?
        } else {
            s.get("bytes")?.call(vec![s.get("pcm")?])?
        }
    })?;

    if s.get("core")?.truth()? {
        return Ok(Flow::Return(
            s.get("core")?
                .m("speaker_female", vec![s.get("data")?, s.get("threshold")?])?,
        ));
    }
    if op(
        "lt",
        vec![s.get("len")?.call(vec![s.get("data")?])?, v(6400i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v(false)));
    }
    s.set("samples", s.get("array")?.m("array", vec![v("h")])?)?;

    let _ = s.get("samples")?.m(
        "frombytes",
        vec![s.get("data")?.at(slice(
            none(),
            op(
                "sub",
                vec![
                    s.get("len")?.call(vec![s.get("data")?])?,
                    op(
                        "mod",
                        vec![s.get("len")?.call(vec![s.get("data")?])?, v(2i64)],
                    )?,
                ],
            )?,
            none(),
        )?)?],
    )?;
    s.set(
        "low",
        s.get("samples")?.at(slice(none(), none(), v(2i64))?)?,
    )?;

    if op(
        "lt",
        vec![s.get("len")?.call(vec![s.get("low")?])?, v(4096i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v(false)));
    }
    s.set("win", v(2048i64))?;

    {
        let [part0, part1] = tuple(vec![v(0i64), op("neg", vec![v(1.0f64)])?])?.unpack()?;
        s.set("best_pos", part0)?;
        s.set("best_energy", part1)?;
    }
    for item in s
        .get("range")?
        .call(vec![
            v(0i64),
            op(
                "sub",
                vec![s.get("len")?.call(vec![s.get("low")?])?, s.get("win")?],
            )?,
            op("floordiv", vec![s.get("win")?, v(2i64)])?,
        ])?
        .items()?
    {
        s.set("pos", item?)?;
        s.set(
            "energy",
            s.get("sum")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("low")?.at(slice(
                    s.get("pos")?,
                    op("add", vec![s.get("pos")?, s.get("win")?])?,
                    none(),
                )?)?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("x", item?)?;
                        io.emit(op("mul", vec![s.get("x")?, s.get("x")?])?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?,
        )?;

        if op("gt", vec![s.get("energy")?, s.get("best_energy")?])?.truth()? {
            {
                let [part0, part1] = tuple(vec![s.get("pos")?, s.get("energy")?])?.unpack()?;
                s.set("best_pos", part0)?;
                s.set("best_energy", part1)?;
            }
        }
    }
    if op("lt", vec![s.get("best_energy")?, v(4000000.0f64)])?.truth()? {
        return Ok(Flow::Return(v(false)));
    }
    s.set(
        "window",
        s.get("low")?.at(slice(
            s.get("best_pos")?,
            op("add", vec![s.get("best_pos")?, s.get("win")?])?,
            none(),
        )?)?,
    )?;

    {
        let [part0, part1] = tuple(vec![v(0i64), v(0.0f64)])?.unpack()?;
        s.set("best_lag", part0)?;
        s.set("best", part1)?;
    }
    for item in s.get("range")?.call(vec![v(31i64), v(101i64)])?.items()? {
        s.set("lag", item?)?;
        s.set("s", v(0.0f64))?;

        for item in s
            .get("range")?
            .call(vec![op("sub", vec![s.get("win")?, s.get("lag")?])?])?
            .items()?
        {
            s.set("i", item?)?;
            s.set(
                "s",
                op(
                    "iadd",
                    vec![
                        s.get("s")?,
                        op(
                            "mul",
                            vec![
                                s.get("window")?.at(s.get("i")?)?,
                                s.get("window")?
                                    .at(op("add", vec![s.get("i")?, s.get("lag")?])?)?,
                            ],
                        )?,
                    ],
                )?,
            )?;
        }
        if op("gt", vec![s.get("s")?, s.get("best")?])?.truth()? {
            {
                let [part0, part1] = tuple(vec![s.get("s")?, s.get("lag")?])?.unpack()?;
                s.set("best", part0)?;
                s.set("best_lag", part1)?;
            }
        }
    }
    if (!(s.get("best_lag")?.truth()?)
        || op(
            "lt",
            vec![
                op("truediv", vec![s.get("best")?, s.get("best_energy")?])?,
                v(0.3f64),
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return(op(
        "ge",
        vec![
            op("truediv", vec![v(8000i64), s.get("best_lag")?])?,
            s.get("threshold")?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_speechpreview_matches(s: Scope) -> Body {
    // Only a whitelisted question may come from a shorter recording.
    if s.get("self")?.attr("complete")?.truth()? {
        return Ok(Flow::Return({
            let value = op("eq", vec![s.get("engine")?, v("gigaam")])?;
            if !value.truth()? {
                value
            } else {
                s.get("np")?.m(
                    "array_equal",
                    vec![s.get("self")?.attr("pcm")?, s.get("pcm")?],
                )?
            }
        }));
    }
    return Ok(Flow::Return(s.get("np")?.m(
        "array_equal",
        vec![
            s.get("self")?.attr("pcm")?,
            s.get("pcm")?.at(slice(
                none(),
                s.get("self")?.attr("pcm")?.attr("size")?,
                none(),
            )?)?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_voicerequest_discard_preview(s: Scope) -> Body {
    if !s.get("self")?.attr("preview")?.is(none()) {
        let _ = s
            .get("self")?
            .attr("preview")?
            .attr("task")?
            .m("cancel", vec![])?;
        {
            let value = none();
            s.get("self")?.field("preview", value)?;
        }
    }
    Ok(Flow::Next)
}

fn handle_services_init(s: Scope) -> Body {
    {
        let value = s.get("cfg")?;
        s.get("self")?.field("cfg", value)?;
    }
    {
        let value = s.get("Recognizer")?.kw(
            vec![s.get("cfg")?.attr("asr")?],
            vec![("state_dir", s.get("cfg")?.attr("data_path")?)],
        )?;
        s.get("self")?.field("recognizer", value)?;
    }
    {
        let value = s.get("Dialog")?.call(vec![
            s.get("cfg")?.attr("llm")?,
            s.get("cfg")?.attr("device")?.attr("timezone")?,
        ])?;
        s.get("self")?.field("dialog", value)?;
    }
    {
        let value = s.get("Synthesizer")?.call(vec![
            s.get("cfg")?.attr("tts")?,
            s.get("cfg")?.attr("data_path")?,
        ])?;
        s.get("self")?.field("tts", value)?;
    }
    {
        let value = s.get("Music")?.call(vec![
            s.get("cfg")?.attr("music")?,
            s.get("cfg")?.attr("data_path")?,
        ])?;
        s.get("self")?.field("music", value)?;
    }
    {
        let value = s.get("vacuum")?.m("Vacuum", vec![])?;
        s.get("self")?.field("vacuum", value)?;
    }
    {
        let value = s.get("lotok")?.m("Lotok", vec![])?;
        s.get("self")?.field("lotok", value)?;
    }
    {
        let value = s.get("emby")?.m("Emby", vec![])?;
        s.get("self")?.field("emby", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("connections", value)?;
    }
    s.set("Assistant", s.import("assistant", 1, "Assistant")?)?;
    {
        let value = s.get("Assistant")?.call(vec![s.get("self")?])?;
        s.get("self")?.field("assistant", value)?;
    }
    {
        let value = s.get("self")?.attr("assistant")?;
        s.get("self")?.attr("dialog")?.field("assistant", value)?;
    }
    Ok(Flow::Next)
}

// Закрывать соединения станций при остановке сервиса.
//
// Иначе graceful shutdown ждёт, пока станция сама оборвёт WebSocket,
// а systemd через несколько секунд добивает процесс SIGKILL-ом.
async fn handle_services_close_connections(s: Scope, io: Events) -> Body {
    for item in s
        .get("list")?
        .call(vec![
            s.get("self")?.attr("connections")?.m("values", vec![])?,
        ])?
        .items()?
    {
        s.set("sessions", item?)?;
        for item in s.get("list")?.call(vec![s.get("sessions")?])?.items()? {
            s.set("sess", item?)?;
            match (match async {
                let _ = io.wait(s.get("sess")?.m("close", vec![])?).await?;
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                    let _ = s.get("log")?.attr("warning")?.kw(
                        vec![
                            v("Не удалось закрыть соединение %s при остановке"),
                            s.get("getattr")?.call(vec![
                                s.get("sess")?,
                                v("session_id"),
                                v("?"),
                            ])?,
                        ],
                        vec![("exc_info", exception(&failure))],
                    )?;
                    Ok(Flow::Next)
                })(),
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
    Ok(Flow::Next)
}

// Удаляет *.jsonl трафика старше keep_days; возвращает число удалённых.
fn handle_prune_traffic(s: Scope) -> Body {
    s.set(
        "cutoff",
        op(
            "sub",
            vec![
                {
                    if s.get("now")?.is(none()) {
                        s.get("time")?.m("time", vec![])?
                    } else {
                        s.get("now")?
                    }
                },
                op("mul", vec![s.get("keep_days")?, v(86400i64)])?,
            ],
        )?,
    )?;

    s.set("removed", v(0i64))?;

    for item in s.get("d")?.m("glob", vec![v("*.jsonl")])?.items()? {
        s.set("p", item?)?;
        match (match (|| -> Body {
            if (s.get("p")?.m("is_file", vec![])?.truth()?
                && op(
                    "lt",
                    vec![
                        s.get("p")?.m("stat", vec![])?.attr("st_mtime")?,
                        s.get("cutoff")?,
                    ],
                )?
                .truth()?)
            {
                let _ = s.get("p")?.m("unlink", vec![])?;
                s.set("removed", op("iadd", vec![s.get("removed")?, v(1i64)])?)?;
            }
            Ok(Flow::Next)
        })() {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                return Ok(Flow::Continue);
                Ok(Flow::Next)
            })(),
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
    Ok(Flow::Return(s.get("removed")?))
}

fn handle_traffic_day(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("time")?.m(
        "strftime",
        vec![
            v("%Y%m%d"),
            s.get("time")?.m(
                "localtime",
                vec![{
                    if s.get("ts")?.is(none()) {
                        s.get("time")?.m("time", vec![])?
                    } else {
                        s.get("ts")?
                    }
                }],
            )?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_traffic_path(s: Scope) -> Body {
    return Ok(Flow::Return(op(
        "truediv",
        vec![
            s.get("d")?,
            combine(vec![
                format_field(s.get("_traffic_day")?.call(vec![s.get("ts")?])?, "", v(""))?,
                v("_"),
                format_field(s.get("device_id")?, "", v(""))?,
                v(".jsonl"),
            ])?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_uniproxysession_init(s: Scope) -> Body {
    {
        let value = s.get("ws")?;
        s.get("self")?.field("ws", value)?;
    }
    {
        let value = s.get("svc")?;
        s.get("self")?.field("svc", value)?;
    }
    {
        let value = s.get("svc")?.attr("cfg")?;
        s.get("self")?.field("cfg", value)?;
    }
    s.set("h", s.get("ws")?.attr("headers")?)?;

    {
        let value = s
            .get("h")?
            .m("get", vec![v("x-uprx-device-id"), v("unknown")])?;
        s.get("self")?.field("device_id", value)?;
    }
    {
        let value = {
            let value = s.get("h")?.m("get", vec![v("x-uprx-ssid")])?;
            if value.truth()? {
                value
            } else {
                s.get("str")?
                    .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?
            }
        };
        s.get("self")?.field("session_id", value)?;
    }
    {
        let value = s.get("h")?.m("get", vec![v("x-uprx-uuid"), v("")])?;
        s.get("self")?.field("uuid", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("state", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("proto", value)?;
    }
    {
        let value = s.get("asyncio")?.m("Lock", vec![])?;
        s.get("self")?.field("_send_lock", value)?;
    }
    {
        let value = v(2i64);
        s.get("self")?.field("_next_out_stream", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("_voice", value)?;
    }
    {
        let value = s.get("set")?.call(vec![])?;
        s.get("self")?.field("_tasks", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("_current", value)?;
    }
    {
        let value = v(false);
        s.get("self")?.field("_last_female", value)?;
    }
    // Последний audio_player_state этой станции с меткой времени — только он
    // подтверждает «играет»; устаревшая телеметрия текущим треком не считается.
    {
        let value = dict(vec![])?;
        s.get("self")?.field("_last_player_state", value)?;
    }
    {
        let value = v(0.0f64);
        s.get("self")?.field("_last_player_state_at", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("_answer_users", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("_active_out", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("_traffic", value)?;
    }
    if s.get("self")?
        .attr("cfg")?
        .attr("server")?
        .attr("log_traffic")?
        .truth()?
    {
        s.set(
            "d",
            op(
                "truediv",
                vec![s.get("self")?.attr("cfg")?.attr("data_path")?, v("traffic")],
            )?,
        )?;

        let _ = s
            .get("d")?
            .attr("mkdir")?
            .kw(vec![], vec![("parents", v(true)), ("exist_ok", v(true))])?;
        match (match (|| -> Body {
            let _ = s.get("_prune_traffic")?.call(vec![s.get("d")?])?;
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
        {
            let value = s.get("_traffic_day")?.call(vec![])?;
            s.get("self")?.field("_traffic_date", value)?;
        }
        {
            let value = s.get("open")?.kw(
                vec![
                    s.get("_traffic_path")?
                        .call(vec![s.get("d")?, s.get("self")?.attr("device_id")?])?,
                    v("a"),
                ],
                vec![("encoding", v("utf-8"))],
            )?;
            s.get("self")?.field("_traffic", value)?;
        }
    }
    Ok(Flow::Next)
}

fn handle_uniproxysession_log_traffic(s: Scope) -> Body {
    if s.get("self")?.attr("_traffic")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    s.set("_today", s.get("_traffic_day")?.call(vec![])?)?;

    if op(
        "ne",
        vec![
            s.get("_today")?,
            s.get("getattr")?
                .call(vec![s.get("self")?, v("_traffic_date"), s.get("_today")?])?,
        ],
    )?
    .truth()?
    {
        {
            let value = s.get("_today")?;
            s.get("self")?.field("_traffic_date", value)?;
        }
        match (match (|| -> Body {
            let _ = s.get("self")?.attr("_traffic")?.m("close", vec![])?;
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
        s.set(
            "_tdir",
            op(
                "truediv",
                vec![s.get("self")?.attr("cfg")?.attr("data_path")?, v("traffic")],
            )?,
        )?;

        {
            let value = s.get("open")?.kw(
                vec![
                    s.get("_traffic_path")?
                        .call(vec![s.get("_tdir")?, s.get("self")?.attr("device_id")?])?,
                    v("a"),
                ],
                vec![("encoding", v("utf-8"))],
            )?;
            s.get("self")?.field("_traffic", value)?;
        }
        match (match (|| -> Body {
            let _ = s.get("_prune_traffic")?.call(vec![s.get("_tdir")?])?;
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
    s.set(
        "assistant",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("assistant"), none()])?,
    )?;

    if (s.get("assistant")?.truth()?
        && s.get("assistant")?
            .attr("store")?
            .m(
                "setting",
                vec![s.get("self")?.attr("device_id")?, v("private"), v(false)],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "rec",
        dict(vec![
            (v("t"), s.get("time")?.m("time", vec![])?),
            (v("dir"), s.get("direction")?),
            (v("ssid"), s.get("self")?.attr("session_id")?),
        ])?,
    )?;

    {
        let value = {
            if s.get("isinstance")?
                .call(vec![s.get("msg")?, s.get("dict")?])?
                .truth()?
            {
                s.get("msg")?
            } else {
                s.get("len")?.call(vec![s.get("msg")?])?
            }
        };
        s.get("rec")?.put(
            {
                if s.get("isinstance")?
                    .call(vec![s.get("msg")?, s.get("dict")?])?
                    .truth()?
                {
                    v("msg")
                } else {
                    v("bin")
                }
            },
            value,
        )?;
    }
    let _ = s.get("self")?.attr("_traffic")?.m(
        "write",
        vec![op(
            "add",
            vec![
                s.get("json")?
                    .attr("dumps")?
                    .kw(vec![s.get("rec")?], vec![("ensure_ascii", v(false))])?,
                v("\n"),
            ],
        )?],
    )?;
    let _ = s.get("self")?.attr("_traffic")?.m("flush", vec![])?;
    Ok(Flow::Next)
}

// Отправка сообщения сервера. Внутри всё в JSON-формате 1.56; для прошивок 3.x — в proto.
async fn handle_uniproxysession_send_json(s: Scope, io: Events) -> Body {
    let _ = s
        .get("self")?
        .m("_log_traffic", vec![v("out"), s.get("msg")?])?;
    if s.get("self")?.attr("proto")?.truth()? {
        s.set(
            "data",
            s.get("aliceapi")?.m("to_station", vec![s.get("msg")?])?,
        )?;

        if s.get("data")?.is(none()) {
            return Ok(Flow::Return(none()));
        }
        {
            let manager = s.get("self")?.attr("_send_lock")?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                let _ = io
                    .wait(
                        s.get("self")?
                            .attr("ws")?
                            .m("send_bytes", vec![s.get("data")?])?,
                    )
                    .await?;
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
        return Ok(Flow::Return(none()));
    }
    {
        let manager = s.get("self")?.attr("_send_lock")?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            let _ = io
                .wait(s.get("self")?.attr("ws")?.m(
                    "send_text",
                    vec![
                            s.get("json")?
                                .attr("dumps")?
                                .kw(vec![s.get("msg")?], vec![("ensure_ascii", v(false))])?,
                        ],
                )?)
                .await?;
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

async fn handle_uniproxysession_send_bytes(s: Scope, io: Events) -> Body {
    {
        let manager = s.get("self")?.attr("_send_lock")?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            let _ = io
                .wait(
                    s.get("self")?
                        .attr("ws")?
                        .m("send_bytes", vec![s.get("data")?])?,
                )
                .await?;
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

fn handle_uniproxysession_spawn(s: Scope) -> Body {
    s.set(
        "t",
        s.get("asyncio")?.m("create_task", vec![s.get("coro")?])?,
    )?;

    let _ = s.get("self")?.attr("_tasks")?.m("add", vec![s.get("t")?])?;
    let _ = s.get("t")?.m(
        "add_done_callback",
        vec![s.get("self")?.attr("_tasks")?.attr("discard")?],
    )?;
    let _ = s
        .get("t")?
        .m("add_done_callback", vec![s.get("_log_task_error")?])?;
    Ok(Flow::Return(s.get("t")?))
}

async fn handle_uniproxysession_run(s: Scope, io: Events) -> Body {
    let _ = s.get("log")?.m(
        "info",
        vec![
            v("WS подключение: device=%s ssid=%s"),
            s.get("self")?.attr("device_id")?,
            s.get("self")?.attr("session_id")?,
        ],
    )?;
    let _ = s
        .get("self")?
        .attr("svc")?
        .attr("connections")?
        .m(
            "setdefault",
            vec![
                s.get("self")?.attr("device_id")?,
                s.get("set")?.call(vec![])?,
            ],
        )?
        .m("add", vec![s.get("self")?])?;
    match ({
        let pending: Body = match async {
            while v(true).truth()? {
                s.set(
                    "msg",
                    io.wait(s.get("self")?.attr("ws")?.m("receive", vec![])?)
                        .await?,
                )?;

                if op(
                    "eq",
                    vec![s.get("msg")?.at(v("type"))?, v("websocket.disconnect")],
                )?
                .truth()?
                {
                    break;
                }
                if !s.get("msg")?.m("get", vec![v("text")])?.is(none()) {
                    let _ = io
                        .wait(
                            s.get("self")?
                                .m("_on_text", vec![s.get("msg")?.at(v("text"))?])?,
                        )
                        .await?;
                } else {
                    if !s.get("msg")?.m("get", vec![v("bytes")])?.is(none()) {
                        let _ = io
                            .wait(
                                s.get("self")?
                                    .m("_on_binary", vec![s.get("msg")?.at(v("bytes"))?])?,
                            )
                            .await?;
                    }
                }
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("WebSocketDisconnect")?) => {
                (|| -> Body { Ok(Flow::Next) })()
            }
            value => value,
        };
        match (|| -> Body {
            for item in s
                .get("list")?
                .call(vec![s.get("self")?.attr("_tasks")?])?
                .items()?
            {
                s.set("t", item?)?;
                let _ = s.get("t")?.m("cancel", vec![])?;
            }
            let _ = s.get("self")?.m("_forget_reference", vec![])?;
            s.set(
                "sessions",
                s.get("self")?
                    .attr("svc")?
                    .attr("connections")?
                    .m("get", vec![s.get("self")?.attr("device_id")?])?,
            )?;

            if !s.get("sessions")?.is(none()) {
                let _ = s.get("sessions")?.m("discard", vec![s.get("self")?])?;
                if !(s.get("sessions")?.truth()?) {
                    s.get("self")?
                        .attr("svc")?
                        .attr("connections")?
                        .remove(s.get("self")?.attr("device_id")?)?;
                }
            }
            if s.get("self")?.attr("_traffic")?.truth()? {
                let _ = s.get("self")?.attr("_traffic")?.m("close", vec![])?;
            }
            let _ = s.get("log")?.m(
                "info",
                vec![
                    v("WS отключение: device=%s ssid=%s"),
                    s.get("self")?.attr("device_id")?,
                    s.get("self")?.attr("session_id")?,
                ],
            )?;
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
}

async fn handle_uniproxysession_close(s: Scope, io: Events) -> Body {
    match (match async {
        let _ = io
            .wait(s.get("self")?.attr("ws")?.m("close", vec![])?)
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
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_text(s: Scope, io: Events) -> Body {
    match (match (|| -> Body {
        s.set("msg", s.get("json")?.m("loads", vec![s.get("text")?])?)?;

        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("json")?.attr("JSONDecodeError")?) => {
            (|| -> Body {
                let _ = s
                    .get("log")?
                    .m("warning", vec![v("Не JSON: %.200s"), s.get("text")?])?;
                Ok(Flow::Return(none()))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    let _ = io
        .wait(s.get("self")?.m("_on_message", vec![s.get("msg")?])?)
        .await?;
    Ok(Flow::Next)
}

fn handle_uniproxysession_playing_now(s: Scope) -> Body {
    // Roughly two status intervals. Do not infer playback from a queue.
    return Ok(Flow::Return({
        let value = op(
            "eq",
            vec![
                s.get("getattr")?
                    .call(vec![s.get("self")?, v("_last_player_state"), dict(vec![])?])?
                    .m("get", vec![v("PlayerState")])?,
                v("Playing"),
            ],
        )?;
        if !value.truth()? {
            value
        } else {
            {
                let left = v(0i64);
                let right = op(
                    "sub",
                    vec![
                        s.get("time")?.m("time", vec![])?,
                        s.get("getattr")?.call(vec![
                            s.get("self")?,
                            v("_last_player_state_at"),
                            v(0i64),
                        ])?,
                    ],
                )?;
                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = v(25i64);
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
        }
    }));
    Ok(Flow::Next)
}

fn handle_uniproxysession_note_player_state(s: Scope) -> Body {
    if s.get("player_state")?.truth()? {
        {
            let value = s.get("player_state")?;
            s.get("self")?.field("_last_player_state", value)?;
        }
        {
            let value = s.get("time")?.m("time", vec![])?;
            s.get("self")?.field("_last_player_state_at", value)?;
        }
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_message(s: Scope, io: Events) -> Body {
    let _ = s
        .get("self")?
        .m("_log_traffic", vec![v("in"), s.get("msg")?])?;
    if s.get("msg")?.has(v("streamcontrol"))? {
        let _ = io
            .wait(s.get("self")?.m(
                "_on_stream_control",
                vec![s.get("msg")?.at(v("streamcontrol"))?],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    s.set("event", s.get("msg")?.m("get", vec![v("event")])?)?;

    if !(s.get("event")?.truth()?) {
        let _ = s.get("log")?.m(
            "info",
            vec![
                v("Неизвестное сообщение: %.300s"),
                s.get("json")?
                    .attr("dumps")?
                    .kw(vec![s.get("msg")?], vec![("ensure_ascii", v(false))])?,
            ],
        )?;
        return Ok(Flow::Return(none()));
    }
    s.set(
        "header",
        s.get("event")?.m("get", vec![v("header"), dict(vec![])?])?,
    )?;

    s.set(
        "name",
        combine(vec![
            format_field(s.get("header")?.m("get", vec![v("namespace")])?, "", v(""))?,
            v("."),
            format_field(s.get("header")?.m("get", vec![v("name")])?, "", v(""))?,
        ])?,
    )?;

    s.set(
        "payload",
        s.get("event")?
            .m("get", vec![v("payload"), dict(vec![])?])?,
    )?;

    s.set("player_state", {
        let value = s.get("payload")?.m("get", vec![v("audio_player_state")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    let _ = s.get("self")?.attr("svc")?.attr("music")?.m(
        "observe_player_state",
        vec![s.get("self")?.attr("device_id")?, s.get("player_state")?],
    )?;
    let _ = s
        .get("self")?
        .m("_note_player_state", vec![s.get("player_state")?])?;
    s.set(
        "state_name",
        s.get("str")?.call(vec![{
            let value = s.get("player_state")?.m("get", vec![v("PlayerState")])?;
            if value.truth()? { value } else { v("") }
        }])?,
    )?;

    if op("eq", vec![s.get("state_name")?, v("Playing")])?.truth()? {
        let _ = s.get("self")?.m(
            "_speaker_busy",
            vec![
                op("add", vec![s.get("time")?.m("time", vec![])?, v(20i64)])?,
                v("music"),
            ],
        )?;
    } else {
        if tuple(vec![v("Paused"), v("Stopped")])?.has(s.get("state_name")?)? {
            let _ = s.get("self")?.m(
                "_speaker_busy",
                vec![s.get("time")?.m("time", vec![])?, v("music")],
            )?;
        }
    }
    s.set("req_event", {
        let value = {
            let value = s.get("payload")?.m("get", vec![v("request")])?;
            if value.truth()? { value } else { dict(vec![])? }
        }
        .m("get", vec![v("event")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    if (op(
        "eq",
        vec![s.get("header")?.m("get", vec![v("namespace")])?, v("Vins")],
    )?
    .truth()?
        && op(
            "eq",
            vec![
                s.get("req_event")?.m("get", vec![v("type")])?,
                v("server_action"),
            ],
        )?
        .truth()?)
    {
        // колбэки плеера и @@mm_stack_engine_get_next — станция возвращает нам server_action-директивы
        let _ = io
            .wait(s.get("self")?.m(
                "_on_server_action",
                vec![s.get("header")?, s.get("payload")?, s.get("req_event")?],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    s.set(
        "handler",
        dict(vec![
            (
                v("System.SynchronizeState"),
                s.get("self")?.attr("_on_sync_state")?,
            ),
            (v("System.Ack"), none()),
            (v("System.Ping"), none()),
            (v("System.EchoRequest"), s.get("self")?.attr("_on_echo")?),
            (v("Vins.CancelRequest"), s.get("self")?.attr("_on_cancel")?),
            (v("Log.Spotter"), s.get("self")?.attr("_on_log_spotter")?),
            (
                v("Vins.VoiceInput"),
                s.get("self")?.attr("_on_voice_input")?,
            ),
            (v("ASR.Recognize"), s.get("self")?.attr("_on_voice_input")?),
            (v("Vins.TextInput"), s.get("self")?.attr("_on_text_input")?),
            (
                v("Vins.VinsRequest"),
                s.get("self")?.attr("_on_text_input")?,
            ),
            (
                v("Vins.CustomInput"),
                s.get("self")?.attr("_on_text_input")?,
            ),
            (v("TTS.Generate"), s.get("self")?.attr("_on_tts_generate")?),
        ])?
        .m("get", vec![s.get("name")?, v("unknown")])?,
    )?;

    if s.get("handler")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    if op("eq", vec![s.get("handler")?, v("unknown")])?.truth()? {
        if op(
            "eq",
            vec![
                s.get("header")?.m("get", vec![v("name")])?,
                v("RequestStat"),
            ],
        )?
        .truth()?
        {
            s.set("timestamps", {
                let value = s.get("payload")?.m("get", vec![v("timestamps")])?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            let _ = s.get("log")?.m(
                "info",
                vec![
                    v("RequestStat: ref=%s sound_start=%s"),
                    s.get("payload")?.m("get", vec![v("refMessageId"), v("")])?,
                    s.get("timestamps")?
                        .m("get", vec![v("onSoundPlayerBeginTime"), v("нет")])?,
                ],
            )?;
            s.set(
                "assistant",
                s.get("getattr")?.call(vec![
                    s.get("self")?.attr("svc")?,
                    v("assistant"),
                    none(),
                ])?,
            )?;

            if s.get("assistant")?.truth()? {
                let _ = s.get("assistant")?.m(
                    "receipt",
                    vec![
                        s.get("self")?.attr("device_id")?,
                        s.get("payload")?.m("get", vec![v("refMessageId"), v("")])?,
                        s.get("timestamps")?,
                    ],
                )?;
            }
            // без подтверждения станция повторяет RequestStat
            let _ = io
                .wait(s.get("self")?.m(
                    "send_json",
                    vec![s.get("P")?.attr("directive")?.kw(
                        vec![v("Log"), v("RequestStatAck"), dict(vec![])?],
                        vec![("ref", s.get("header")?.m("get", vec![v("messageId")])?)],
                    )?],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        if (s.get("name")?.m("startswith", vec![v("Log.")])?.truth()?
            || s.get("name")?
                .m("startswith", vec![v("Spotter.")])?
                .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        if s.get("name")?.m("startswith", vec![v("Proto.")])?.truth()? {
            // фоновые protobuf-события станции (MatchedUser и т.п.) — не ошибки, не шумим
            let _ = s.get("log")?.m(
                "debug",
                vec![v("Пропущено Proto-событие: %s"), s.get("name")?],
            )?;
            return Ok(Flow::Return(none()));
        }
        let _ = s.get("log")?.m(
            "info",
            vec![
                v("Необработанное событие %s: %.500s"),
                s.get("name")?,
                s.get("json")?
                    .attr("dumps")?
                    .kw(vec![s.get("payload")?], vec![("ensure_ascii", v(false))])?,
            ],
        )?;
        if op(
            "eq",
            vec![s.get("header")?.m("get", vec![v("namespace")])?, v("Vins")],
        )?
        .truth()?
        {
            let _ = io
                .wait(s.get("self")?.m(
                    "_respond_empty",
                    vec![
                        s.get("header")?.m("get", vec![v("messageId"), v("")])?,
                        s.get("payload")?,
                    ],
                )?)
                .await?;
        }
        return Ok(Flow::Return(none()));
    }
    let _ = io
        .wait(
            s.get("handler")?
                .call(vec![s.get("header")?, s.get("payload")?])?,
        )
        .await?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_binary(s: Scope, io: Events) -> Body {
    if op(
        "lt",
        vec![s.get("len")?.call(vec![s.get("data")?])?, v(4i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("data")?
        .m("startswith", vec![s.get("aliceapi")?.attr("MAGIC")?])?
        .truth()?
    {
        // прошивка 3.x: события идут protobuf-ом — переключаем сессию и переводим в JSON-вид
        if !(s.get("self")?.attr("proto")?.truth()?) {
            let _ = s.get("log")?.m(
                "info",
                vec![v("Станция говорит protobuf-протоколом (AAPI)")],
            )?;
            {
                let value = v(true);
                s.get("self")?.field("proto", value)?;
            }
        }
        match (match (|| -> Body {
            s.set(
                "msg",
                s.get("aliceapi")?.m("from_station", vec![s.get("data")?])?,
            )?;

            Ok(Flow::Next)
        })() {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                let _ = s.get("log")?.attr("exception")?.kw(
                    vec![v("Не удалось разобрать AAPI-сообщение")],
                    vec![("exc_info", exception(&failure))],
                )?;
                Ok(Flow::Return(none()))
            })(),
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
        if !s.get("msg")?.is(none()) {
            let _ = io
                .wait(s.get("self")?.m("_on_message", vec![s.get("msg")?])?)
                .await?;
        }
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1] = s
            .get("parse_stream_frame")?
            .call(vec![s.get("data")?])?
            .unpack()?;
        s.set("stream_id", part0)?;
        s.set("chunk", part1)?;
    }
    s.set(
        "req",
        s.get("self")?
            .attr("_voice")?
            .m("get", vec![s.get("stream_id")?])?,
    )?;

    if (s.get("req")?.is(none()) || s.get("req")?.attr("finalized")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    match (match (|| -> Body {
        let _ = s.get("req")?.attr("detector")?.m(
            "feed",
            vec![
                s.get("req")?
                    .attr("decoder")?
                    .m("feed", vec![s.get("chunk")?])?,
            ],
        )?;
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s.get("log")?.attr("exception")?.kw(
                vec![v("Ошибка обработки аудио")],
                vec![("exc_info", exception(&failure))],
            )?;
            Ok(Flow::Return(none()))
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if s.get("req")?
        .attr("detector")?
        .m("is_end", vec![])?
        .truth()?
    {
        let _ = io
            .wait(
                s.get("self")?
                    .attr("_finalize_voice")?
                    .kw(vec![s.get("req")?], vec![("reason", v("vad"))])?,
            )
            .await?;
    } else {
        if s.get("self")?
            .attr("cfg")?
            .attr("asr")?
            .attr("preview_questions")?
            .truth()?
        {
            let _ = s.get("self")?.m("_prepare_question", vec![s.get("req")?])?;
        }
    }
    Ok(Flow::Next)
}

fn handle_uniproxysession_prepare_question(s: Scope) -> Body {
    s.set("previous", s.get("req")?.attr("preview")?)?;

    if (s.get("req")?.attr("interrupted")?.truth()?
        || !s.get("req")?.attr("reference")?.is(none())
        || s.get("self")?.m("_playing_now", vec![])?.truth()?)
    {
        let _ = s.get("req")?.m("discard_preview", vec![])?;
        return Ok(Flow::Return(none()));
    }
    if (!(s
        .get("req")?
        .attr("detector")?
        .attr("speech_started")?
        .truth()?)
        || (s.get("previous")?.is(none()) && s.get("req")?.attr("preview_attempted")?.truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "marker",
        s.get("req")?.attr("detector")?.m("pause_marker", vec![])?,
    )?;

    if !s.get("previous")?.is(none()) {
        if op(
            "ne",
            vec![s.get("marker")?, s.get("previous")?.attr("marker")?],
        )?
        .truth()?
        {
            let _ = s.get("req")?.m("discard_preview", vec![])?;
            return Ok(Flow::Return(none()));
        }
        // A local command already needs a second decode of the full clip.
        // Move it into the pause only once, without starting two decoders at once.
        if (s.get("previous")?.attr("complete")?.truth()?
            || op(
                "ne",
                vec![
                    s.get("self")?.attr("cfg")?.attr("asr")?.attr("engine")?,
                    v("gigaam"),
                ],
            )?
            .truth()?
            || !(s
                .get("previous")?
                .attr("task")?
                .m("done", vec![])?
                .truth()?)
            || s.get("previous")?
                .attr("task")?
                .m("cancelled", vec![])?
                .truth()?
            || s.get("previous")?
                .attr("task")?
                .m("exception", vec![])?
                .truth()?
            || s.get("previous")?
                .attr("task")?
                .m("result", vec![])?
                .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
    }
    if (s.get("marker")?.is(none())
        || !(s
            .get("self")?
            .attr("svc")?
            .attr("recognizer")?
            .m("can_prepare", vec![])?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    s.set("complete", {
        let value = op(
            "eq",
            vec![
                s.get("self")?.attr("cfg")?.attr("asr")?.attr("engine")?,
                v("gigaam"),
            ],
        )?;
        if !value.truth()? {
            value
        } else {
            s.get("req")?
                .attr("detector")?
                .m("tail_complete", vec![s.get("marker")?])?
        }
    })?;

    if (!s.get("previous")?.is(none()) && !(s.get("complete")?.truth()?)) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "pcm",
        s.get("req")?.attr("detector")?.m(
            "speech_only",
            vec![s.get("req")?.attr("decoder")?.attr("pcm")?],
        )?,
    )?;

    if {
        let left = op("floordiv", vec![s.get("ASR_RATE")?, v(2i64)])?;
        let right = s.get("pcm")?.attr("size")?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = op("mul", vec![v(7i64), s.get("ASR_RATE")?])?;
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
        {
            let value = v(true);
            s.get("req")?.field("preview_attempted", value)?;
        }
        s.set("rec", s.get("self")?.attr("svc")?.attr("recognizer")?)?;

        s.set(
            "task",
            s.get("self")?.m(
                "_spawn",
                vec![{
                    if s.get("complete")?.truth()? {
                        s.get("rec")?.m("prepare_local", vec![s.get("pcm")?])?
                    } else {
                        s.get("rec")?.m("prepare_question", vec![s.get("pcm")?])?
                    }
                }],
            )?,
        )?;

        {
            let value = s.get("SpeechPreview")?.call(vec![
                s.get("marker")?,
                s.get("pcm")?,
                s.get("task")?,
                s.get("complete")?,
            ])?;
            s.get("req")?.field("preview", value)?;
        }
    }
    Ok(Flow::Next)
}

// Состояние «колонка говорит/играет» для kolonka-wake: не ловить собственное эхо.
fn handle_uniproxysession_speaker_busy(s: Scope) -> Body {
    match (match (|| -> Body {
        s.set(
            "path",
            op(
                "truediv",
                vec![
                    s.get("self")?.attr("cfg")?.attr("data_path")?,
                    v("speaker_state.json"),
                ],
            )?,
        )?;

        s.set("current", dict(vec![])?)?;

        match (match (|| -> Body {
            s.set(
                "current",
                s.get("json")?
                    .m("loads", vec![s.get("path")?.m("read_text", vec![])?])?,
            )?;

            Ok(Flow::Next)
        })() {
            Err(failure)
                if matches(
                    &failure,
                    tuple(vec![s.get("OSError")?, s.get("ValueError")?])?,
                ) =>
            {
                (|| -> Body { Ok(Flow::Next) })()
            }
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
        if (op("eq", vec![s.get("reason")?, v("music")])?.truth()?
            && op(
                "eq",
                vec![s.get("current")?.m("get", vec![v("reason")])?, v("tts")],
            )?
            .truth()?
            && op(
                "gt",
                vec![
                    s.get("current")?.m("get", vec![v("until"), v(0i64)])?,
                    s.get("time")?.m("time", vec![])?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        let _ = s.get("path")?.m(
            "write_text",
            vec![s.get("json")?.m(
                "dumps",
                vec![dict(vec![
                    (v("until"), s.get("until")?),
                    (v("reason"), s.get("reason")?),
                    (v("t"), s.get("time")?.m("time", vec![])?),
                ])?],
            )?],
        )?;
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("OSError")?) => (|| -> Body { Ok(Flow::Next) })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_sync_state(s: Scope, io: Events) -> Body {
    {
        let value = s.get("payload")?;
        s.get("self")?.field("state", value)?;
    }
    s.set(
        "ref",
        s.get("header")?.m("get", vec![v("messageId"), v("")])?,
    )?;

    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.m(
                "sync_state_response",
                vec![s.get("ref")?, s.get("self")?.attr("session_id")?],
            )?],
        )?)
        .await?;
    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.m("push_notify", vec![s.get("ref")?])?],
        )?)
        .await?;
    Ok(Flow::Next)
}

fn handle_uniproxysession_on_log_spotter_callback(s: Scope) -> Body {
    Ok(Flow::Return(s.get("x")?.at(v(0i64))?))
}

async fn handle_uniproxysession_on_log_spotter(s: Scope, io: Events) -> Body {
    // станция присылает запись фразы активации (отдельный поток PCM) и ждёт подтверждения
    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.attr("directive")?.kw(
                vec![v("Log"), v("Ack"), dict(vec![])?],
                vec![("ref", s.get("header")?.m("get", vec![v("messageId")])?)],
            )?],
        )?)
        .await?;
    // Отдельный Log.Spotter может прийти по соседнему websocket соединению.
    // Сопоставляем только со свежим, ещё открытым голосовым запросом станции.
    s.set("candidates", {
        let source = s.get("self")?.attr("svc")?.attr("connections")?.m(
            "get",
            vec![s.get("self")?.attr("device_id")?, tuple(vec![])?],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("session", item?)?;
            for item in s
                .get("session")?
                .attr("_voice")?
                .m("values", vec![])?
                .items()?
            {
                s.set("req", item?)?;
                if !(!(s.get("req")?.attr("finalized")?.truth()?) && {
                    let left = v(0i64);
                    let right = op(
                        "sub",
                        vec![
                            s.get("time")?.m("monotonic", vec![])?,
                            s.get("req")?.attr("started")?,
                        ],
                    )?;
                    if op("le", vec![left.clone(), right.clone()])?.truth()? {
                        let left = right;
                        let right = v(2i64);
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
                .truth()?)
                {
                    continue;
                }
                out.m(
                    "append",
                    vec![tuple(vec![
                        s.get("req")?.attr("started")?,
                        s.get("session")?,
                        s.get("req")?,
                    ])?],
                )?;
            }
        }
        out
    })?;

    if s.get("candidates")?.truth()? {
        {
            let [part0, part1, part2] = s
                .get("max")?
                .kw(
                    vec![s.get("candidates")?],
                    vec![(
                        "key",
                        s.get("_make_UniproxySession__on_log_spotter_callback")?
                            .call(vec![s.captures()?])?,
                    )],
                )?
                .unpack()?;
            s.set("_", part0)?;
            s.set("session", part1)?;
            s.set("req", part2)?;
        }
        let _ = s.get("session")?.m("mark_wake", vec![s.get("req")?])?;
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_cancel(s: Scope, io: Events) -> Body {
    let _ = io.wait(s.get("self")?.m("cancel_dialog", vec![])?).await?;
    Ok(Flow::Next)
}

fn handle_uniproxysession_thread(s: Scope) -> Body {
    s.set(
        "thread",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_speech_thread"), none()])?,
    )?;

    if (!(s.get("thread")?.truth()?)
        || op(
            "ne",
            vec![
                tuple(vec![
                    s.get("thread")?.attr("device")?,
                    s.get("thread")?.attr("dialog")?,
                ])?,
                tuple(vec![
                    s.get("self")?.attr("device_id")?,
                    s.get("self")?.attr("session_id")?,
                ])?,
            ],
        )?
        .truth()?)
    {
        {
            let value = s.get("SpokenDialogue")?.call(vec![
                s.get("self")?.attr("device_id")?,
                s.get("self")?.attr("session_id")?,
            ])?;
            {
                let value = value.clone();
                s.get("self")?.field("_speech_thread", value)?;
            }
            s.set("thread", value.clone())?;
        }
    }
    Ok(Flow::Return(s.get("thread")?))
}

fn handle_uniproxysession_clear_offers(s: Scope) -> Body {
    if s.bind(
        "thread",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_speech_thread"), none()])?,
    )?
    .truth()?
    {
        {
            let value = none();
            s.get("thread")?.field("clip", value)?;
        }
        {
            let value = none();
            s.get("thread")?.attr("automatic")?.field("focus", value)?;
        }
        if s.get("cancel")?.truth()? {
            let _ = s.get("thread")?.m("clear", vec![])?;
        }
    }
    {
        let value = none();
        {
            let value = value.clone();
            s.get("self")?.field("_media_domain_offer", value)?;
        }
        {
            let value = value.clone();
            s.get("self")?.field("_player_offer", value)?;
        }
        {
            let value = value.clone();
            s.get("self")?.field("_song_offer", value)?;
        }
    }
    {
        let value = none();
        {
            let value = value.clone();
            s.get("self")?.field("_timer_offer", value)?;
        }
        {
            let value = value.clone();
            s.get("self")?.field("_track_offer", value)?;
        }
        {
            let value = value.clone();
            s.get("self")?.field("_cleaning_offer", value)?;
        }
    }
    {
        let value = none();
        {
            let value = value.clone();
            s.get("self")?.field("_command_offer", value)?;
        }
        {
            let value = value.clone();
            s.get("self")?.field("_command_turn", value)?;
        }
        {
            let value = value.clone();
            s.get("self")?.field("_search_offer", value)?;
        }
    }
    s.set(
        "assistant",
        s.get("getattr")?.call(vec![
            s.get("getattr")?
                .call(vec![s.get("self")?, v("svc"), none()])?,
            v("assistant"),
            none(),
        ])?,
    )?;

    if !(s.get("assistant")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "ctx",
        s.get("assistant")?
            .attr("store")?
            .m("context", vec![s.get("self")?.attr("device_id")?])?,
    )?;

    s.set("pending", s.get("ctx")?.m("get", vec![v("pending")])?)?;

    if (op(
        "eq",
        vec![
            s.get("ctx")?.m("get", vec![v("dialog")])?,
            s.get("self")?.attr("session_id")?,
        ],
    )?
    .truth()?
        && (s.get("ctx")?.m("get", vec![v("schedule_focus")])?.truth()?
            || s.get("ctx")?.m("get", vec![v("shopping_focus")])?.truth()?
            || s.get("ctx")?.m("get", vec![v("work_draft")])?.truth()?
            || s.get("ctx")?.m("get", vec![v("memory_focus")])?.truth()?
            || s.get("ctx")?.m("get", vec![v("memory_list")])?.truth()?
            || {
                let value = s.get("pending")?;
                if value.truth()? { value } else { v("") }
            }
            .m("startswith", vec![v("memory_")])?
            .truth()?
            || tuple(vec![
                v("schedule_time"),
                v("schedule_label"),
                v("alarm_confirm"),
                v("note_text"),
                v("media_choice"),
                v("emby_episode"),
                v("timer_choice"),
                v("job_choice"),
                v("vacuum_room"),
            ])?
            .has(s.get("pending")?)?
            || (s.get("cancel")?.truth()?
                && s.get("pending")?.truth()?
                && op("ne", vec![s.get("pending")?, v("scenario_draft")])?.truth()?)))
    {
        let _ = s
            .get("assistant")?
            .attr("store")?
            .m("set_context", vec![s.get("self")?.attr("device_id")?])?;
    }
    s.set(
        "series",
        s.get("assistant")?
            .attr("media_dialogue")?
            .attr("pending")?
            .m("get", vec![s.get("self")?.attr("device_id")?])?,
    )?;

    if (s.get("series")?.truth()?
        && op(
            "eq",
            vec![
                s.get("series")?.attr("dialog")?,
                s.get("self")?.attr("session_id")?,
            ],
        )?
        .truth()?)
    {
        let _ = s
            .get("assistant")?
            .attr("media_dialogue")?
            .attr("pending")?
            .m("pop", vec![s.get("self")?.attr("device_id")?, none()])?;
    }
    Ok(Flow::Next)
}

// Прервать ASR/LLM/TTS и не открывать продолжение диалога.
async fn handle_uniproxysession_cancel_dialog(s: Scope, io: Events) -> Body {
    for item in s
        .get("self")?
        .attr("_voice")?
        .m("values", vec![])?
        .items()?
    {
        s.set("req", item?)?;
        {
            let value = v(true);
            s.get("req")?.field("finalized", value)?;
        }
    }
    let _ = s.get("self")?.attr("_voice")?.m("clear", vec![])?;
    s.set("current", s.get("asyncio")?.m("current_task", vec![])?)?;

    s.set("tasks", {
        let source = s.get("self")?.attr("_tasks")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("t", item?)?;
            if !(!s.get("t")?.is(s.get("current")?) && !(s.get("t")?.m("done", vec![])?.truth()?)) {
                continue;
            }
            out.m("add", vec![s.get("t")?])?;
        }
        out
    })?;

    if (s.get("self")?.attr("_current")?.truth()?
        && !s.get("self")?.attr("_current")?.is(s.get("current")?)
        && !(s
            .get("self")?
            .attr("_current")?
            .m("done", vec![])?
            .truth()?))
    {
        let _ = s
            .get("tasks")?
            .m("add", vec![s.get("self")?.attr("_current")?])?;
    }
    for item in s.get("tasks")?.items()? {
        s.set("task", item?)?;
        let _ = s.get("task")?.m("cancel", vec![])?;
    }
    if s.get("tasks")?.truth()? {
        let _ = io
            .wait(s.get("asyncio")?.attr("gather")?.kw(
                {
                    let mut args = Vec::new();
                    for item in s.get("tasks")?.items()? {
                        args.push(item?);
                    }
                    args
                },
                vec![("return_exceptions", v(true))],
            )?)
            .await?;
    }
    {
        let value = none();
        s.get("self")?.field("_current", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("_speech_until", value)?;
    }
    let _ = s.get("self")?.m("_forget_reference", vec![])?;
    let _ = s
        .get("self")?
        .attr("_clear_offers")?
        .kw(vec![], vec![("cancel", v(true))])?;
    let _ = s
        .get("getattr")?
        .call(vec![s.get("self")?, v("_answer_users"), dict(vec![])?])?
        .m("clear", vec![])?;
    let _ = s.get("self")?.m("_close_interrupted_output", vec![])?;
    let _ = s.get("log")?.m(
        "info",
        vec![v("Диалог отменён на %s"), s.get("self")?.attr("device_id")?],
    )?;
    Ok(Flow::Next)
}

fn handle_uniproxysession_forget_reference(s: Scope) -> Body {
    s.set(
        "handle",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_speech_expiry"), none()])?,
    )?;

    if !s.get("handle")?.is(none()) {
        let _ = s.get("handle")?.m("cancel", vec![])?;
    }
    {
        let value = none();
        s.get("self")?.field("_speech_expiry", value)?;
    }
    {
        let value = none();
        s.get("self")?.field("_speech_reference", value)?;
    }
    Ok(Flow::Next)
}

// Закрыть оборванный на перебое output-поток, чтобы станция не играла хвост.
fn handle_uniproxysession_close_interrupted_output(s: Scope) -> Body {
    s.set(
        "info",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_active_out"), none()])?,
    )?;

    {
        let value = none();
        s.get("self")?.field("_active_out", value)?;
    }
    if !(s.get("info")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    let _ = s.get("self")?.attr("_answer_users")?.m(
        "pop",
        vec![
            tuple(vec![
                s.get("info")?.at(v("ref"))?,
                s.get("info")?.at(v("request_id"))?,
            ])?,
            none(),
        ],
    )?;
    let _ = s.get("self")?.m(
        "_spawn",
        vec![
            s.get("self")?
                .m("_send_stream_close", vec![s.get("info")?.at(v("sid"))?])?,
        ],
    )?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_send_stream_close(s: Scope, io: Events) -> Body {
    match (match async {
        let _ = io
            .wait(s.get("self")?.m(
                "send_json",
                vec![s.get("P")?.m("stream_control", vec![s.get("sid")?])?],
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
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_echo(s: Scope, io: Events) -> Body {
    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.attr("directive")?.kw(
                vec![v("System"), v("EchoResponse"), s.get("payload")?],
                vec![("ref", s.get("header")?.m("get", vec![v("messageId")])?)],
            )?],
        )?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_voice_input(s: Scope, io: Events) -> Body {
    s.set("ref", s.get("header")?.at(v("messageId"))?)?;

    s.set(
        "stream_id",
        s.get("int")?.call(vec![
            s.get("header")?.m("get", vec![v("streamId"), v(1i64)])?,
        ])?,
    )?;

    s.set("hdr", {
        let value = s.get("payload")?.m("get", vec![v("header")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set(
        "req",
        s.get("VoiceRequest")?.kw(
            vec![],
            vec![
                ("ref", s.get("ref")?),
                ("stream_id", s.get("stream_id")?),
                ("request_id", {
                    let value = s.get("hdr")?.m("get", vec![v("request_id")])?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("str")?
                            .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?
                    }
                }),
                (
                    "sequence_number",
                    s.get("int")?.call(vec![{
                        let value = s.get("hdr")?.m("get", vec![v("sequence_number")])?;
                        if value.truth()? { value } else { v(0i64) }
                    }])?,
                ),
                (
                    "spotter_validation",
                    s.get("bool")?.call(vec![
                        s.get("payload")?
                            .m("get", vec![v("enable_spotter_validation")])?,
                    ])?,
                ),
                ("decoder", s.get("OpusStreamDecoder")?.call(vec![])?),
                (
                    "detector",
                    s.get("EndpointDetector")?
                        .call(vec![s.get("self")?.attr("cfg")?.attr("asr")?])?,
                ),
            ],
        )?,
    )?;

    // Remember the interruption before cancelling the producer. Some audio
    // can still be queued on the speaker after the last packet was sent.
    {
        let value = s.get("bool")?.call(vec![{
            let value = s
                .get("getattr")?
                .call(vec![s.get("self")?, v("_active_out"), none()])?;
            if value.truth()? {
                value
            } else {
                {
                    let value = op(
                        "gt",
                        vec![
                            s.get("getattr")?.call(vec![
                                s.get("self")?,
                                v("_speech_until"),
                                v(0i64),
                            ])?,
                            s.get("time")?.m("monotonic", vec![])?,
                        ],
                    )?;
                    if value.truth()? {
                        value
                    } else {
                        {
                            let value = s.get("self")?.attr("_current")?;
                            if !value.truth()? {
                                value
                            } else {
                                v(!(s
                                    .get("self")?
                                    .attr("_current")?
                                    .m("done", vec![])?
                                    .truth()?))
                            }
                        }
                    }
                }
            }
        }])?;
        s.get("req")?.field("interrupted", value)?;
    }
    if (s.get("req")?.attr("interrupted")?.truth()?
        && s.bind(
            "thread",
            s.get("getattr")?
                .call(vec![s.get("self")?, v("_speech_thread"), none()])?,
        )?
        .truth()?)
    {
        let _ = s.get("thread")?.m("interrupt", vec![])?;
    }
    if op(
        "gt",
        vec![
            s.get("getattr")?
                .call(vec![s.get("self")?, v("_speech_until"), v(0i64)])?,
            s.get("time")?.m("monotonic", vec![])?,
        ],
    )?
    .truth()?
    {
        {
            let value =
                s.get("getattr")?
                    .call(vec![s.get("self")?, v("_speech_reference"), none()])?;
            s.get("req")?.field("reference", value)?;
        }
    }
    let _ = s.get("self")?.m("_forget_reference", vec![])?;
    {
        let value = v(0i64);
        s.get("self")?.field("_speech_until", value)?;
    }
    // новый запрос отменяет текущий ответ
    if (s.get("self")?.attr("_current")?.truth()?
        && !(s
            .get("self")?
            .attr("_current")?
            .m("done", vec![])?
            .truth()?))
    {
        let _ = s.get("self")?.attr("_current")?.m("cancel", vec![])?;
    }
    let _ = s.get("self")?.m("_close_interrupted_output", vec![])?;
    for item in s
        .get("self")?
        .attr("_voice")?
        .m("values", vec![])?
        .items()?
    {
        s.set("old", item?)?;
        {
            let value = v(true);
            s.get("old")?.field("finalized", value)?;
        }
        if s.get("isinstance")?
            .call(vec![s.get("old")?, s.get("VoiceRequest")?])?
            .truth()?
        {
            let _ = s.get("old")?.m("discard_preview", vec![])?;
        }
    }
    {
        let value = dict(vec![(s.get("stream_id")?, s.get("req")?)])?;
        s.get("self")?.field("_voice", value)?;
    }
    let _ = s.get("log")?.m(
        "info",
        vec![
            v("Голосовой запрос: stream=%d ref=%s"),
            s.get("stream_id")?,
            s.get("ref")?,
        ],
    )?;
    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.m("input_start_ack", vec![s.get("ref")?])?],
        )?)
        .await?;
    let _ = s.get("self")?.m(
        "_spawn",
        vec![s.get("self")?.m("_partials_loop", vec![s.get("req")?])?],
    )?;
    Ok(Flow::Next)
}

// Пустые промежуточные ASR.Result + страховка по времени (как делает uniproxy).
async fn handle_uniproxysession_partials_loop(s: Scope, io: Events) -> Body {
    s.set(
        "interval",
        op(
            "truediv",
            vec![
                s.get("self")?
                    .attr("cfg")?
                    .attr("asr")?
                    .attr("partial_interval_ms")?,
                v(1000i64),
            ],
        )?,
    )?;

    s.set(
        "hard_limit",
        op(
            "add",
            vec![
                op(
                    "truediv",
                    vec![
                        s.get("self")?
                            .attr("cfg")?
                            .attr("asr")?
                            .attr("max_utterance_ms")?,
                        v(1000i64),
                    ],
                )?,
                v(3i64),
            ],
        )?,
    )?;

    while !(s.get("req")?.attr("finalized")?.truth()?) {
        let _ = io
            .wait(s.get("asyncio")?.m("sleep", vec![s.get("interval")?])?)
            .await?;
        if s.get("req")?.attr("finalized")?.truth()? {
            return Ok(Flow::Return(none()));
        }
        if op(
            "gt",
            vec![
                op(
                    "sub",
                    vec![
                        s.get("time")?.m("monotonic", vec![])?,
                        s.get("req")?.attr("started")?,
                    ],
                )?,
                s.get("hard_limit")?,
            ],
        )?
        .truth()?
        {
            let _ = io
                .wait(
                    s.get("self")?
                        .attr("_finalize_voice")?
                        .kw(vec![s.get("req")?], vec![("reason", v("timeout"))])?,
                )
                .await?;
            return Ok(Flow::Return(none()));
        }
        let _ = io
            .wait(s.get("self")?.m(
                "send_json",
                vec![s.get("P")?.m(
                    "asr_result",
                    vec![
                        s.get("req")?.attr("ref")?,
                        v(""),
                        s.get("req")?.attr("partial_no")?,
                        v(false),
                        s.get("req")?.attr("detector")?.attr("duration_ms")?,
                    ],
                )?],
            )?)
            .await?;
        {
            let value = op("iadd", vec![s.get("req")?.attr("partial_no")?, v(1i64)])?;
            s.get("req")?.field("partial_no", value)?;
        }
    }
    Ok(Flow::Next)
}

// Keep the original input open until the normal voice endpoint, even after a pause.
fn handle_uniproxysession_mark_wake(s: Scope) -> Body {
    if (!(s.get("req")?.attr("finalized")?.truth()?)
        && s.get("self")?
            .attr("_voice")?
            .m("get", vec![s.get("req")?.attr("stream_id")?])?
            .is(s.get("req")?))
    {
        {
            let value = v(true);
            s.get("req")?.field("wake_ack", value)?;
        }
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_stream_control(s: Scope, io: Events) -> Body {
    s.set("stream_id", s.get("sc")?.m("get", vec![v("streamId")])?)?;

    s.set(
        "req",
        s.get("self")?
            .attr("_voice")?
            .m("get", vec![s.get("stream_id")?])?,
    )?;

    if s.get("req")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    s.set("action", s.get("sc")?.m("get", vec![v("action")])?)?;

    s.set("reason", s.get("sc")?.m("get", vec![v("reason")])?)?;

    if s.get("core")?.truth()? {
        if !tuple(vec![s.get("STREAM_SPOTTER_END")?, s.get("STREAM_CLOSE")?])?
            .has(s.get("action")?)?
        {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "decision",
            s.get("core")?.m(
                "stream_transition",
                vec![
                    s.get("bool")?
                        .call(vec![s.get("req")?.attr("finalized")?])?,
                    s.get("int")?.call(vec![s.get("action")?])?,
                    {
                        if tuple(vec![s.get("REASON_CANCEL")?, s.get("REASON_NO_SPEECH")?])?
                            .has(s.get("reason")?)?
                        {
                            s.get("reason")?
                        } else {
                            none()
                        }
                    },
                ],
            )?,
        )?;
    } else {
        if (op("eq", vec![s.get("action")?, s.get("STREAM_SPOTTER_END")?])?.truth()?
            && !(s.get("req")?.attr("finalized")?.truth()?))
        {
            s.set("decision", v("spotter"))?;
        } else {
            if op("ne", vec![s.get("action")?, s.get("STREAM_CLOSE")?])?.truth()? {
                s.set("decision", v("ignore"))?;
            } else {
                if s.get("req")?.attr("finalized")?.truth()? {
                    s.set("decision", v("remove"))?;
                } else {
                    s.set(
                        "decision",
                        dict(vec![
                            (s.get("REASON_CANCEL")?, v("cancel")),
                            (s.get("REASON_NO_SPEECH")?, v("no_speech")),
                        ])?
                        .m("get", vec![s.get("reason")?, v("final")])?,
                    )?;
                }
            }
        }
    }
    if op("eq", vec![s.get("decision")?, v("ignore")])?.truth()? {
        return Ok(Flow::Return(none()));
    }
    if (tuple(vec![v("spotter"), v("cancel")])?.has(s.get("decision")?)?
        && s.get("isinstance")?
            .call(vec![s.get("req")?, s.get("VoiceRequest")?])?
            .truth()?)
    {
        let _ = s.get("req")?.m("discard_preview", vec![])?;
    }
    if op("eq", vec![s.get("decision")?, v("spotter")])?.truth()? {
        let _ = s
            .get("req")?
            .attr("detector")?
            .m("mark_spotter_end", vec![])?;
        return Ok(Flow::Return(none()));
    }
    if op("eq", vec![s.get("decision")?, v("cancel")])?.truth()? {
        {
            let value = v(true);
            s.get("req")?.field("finalized", value)?;
        }
        let _ = s
            .get("log")?
            .m("info", vec![v("Запрос отменён станцией")])?;
    } else {
        if op("eq", vec![s.get("decision")?, v("no_speech")])?.truth()? {
            // A quiet command missed on the station can still be recognized locally.
            let _ = io
                .wait(
                    s.get("self")?
                        .attr("_finalize_voice")?
                        .kw(vec![s.get("req")?], vec![("reason", v("client_no_speech"))])?,
                )
                .await?;
        } else {
            if op("eq", vec![s.get("decision")?, v("final")])?.truth()? {
                let _ = io
                    .wait(s.get("self")?.attr("_finalize_voice")?.kw(
                        vec![s.get("req")?],
                        vec![(
                            "reason",
                            combine(vec![
                                v("client_close:"),
                                format_field(s.get("reason")?, "", v(""))?,
                            ])?,
                        )],
                    )?)
                    .await?;
            }
        }
    }
    let _ = s
        .get("self")?
        .attr("_voice")?
        .m("pop", vec![s.get("stream_id")?, none()])?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_finalize_voice(s: Scope, io: Events) -> Body {
    if s.get("req")?.attr("finalized")?.truth()? {
        return Ok(Flow::Return(none()));
    }
    {
        let value = v(true);
        s.get("req")?.field("finalized", value)?;
    }
    {
        let value = s.get("time")?.m("monotonic", vec![])?;
        s.get("req")?.field("ended", value)?;
    }
    let _ = s.get("log")?.m(
        "info",
        vec![
            v("Конец фразы (%s), %.1f c аудио, req=%s"),
            s.get("reason")?,
            op(
                "truediv",
                vec![
                    s.get("req")?.attr("decoder")?.attr("pcm")?.attr("size")?,
                    v(16000i64),
                ],
            )?,
            s.get("req")?
                .attr("request_id")?
                .at(slice(none(), v(8i64), none())?)?,
        ],
    )?;
    s.set(
        "prev",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_current"), none()])?,
    )?;

    if (!s.get("prev")?.is(none()) && !(s.get("prev")?.m("done", vec![])?.truth()?)) {
        let _ = s.get("prev")?.m("cancel", vec![])?;
        let _ = io
            .wait(
                s.get("asyncio")?
                    .attr("gather")?
                    .kw(vec![s.get("prev")?], vec![("return_exceptions", v(true))])?,
            )
            .await?;
    }
    {
        let value = s.get("self")?.m(
            "_spawn",
            vec![
                s.get("self")?
                    .m("_process_voice", vec![s.get("req")?, s.get("reason")?])?,
            ],
        )?;
        s.get("self")?.field("_current", value)?;
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_process_voice(s: Scope, io: Events) -> Body {
    s.set("processing_started", {
        let value = s
            .get("getattr")?
            .call(vec![s.get("req")?, v("ended"), none()])?;
        if value.truth()? {
            value
        } else {
            s.get("time")?.m("monotonic", vec![])?
        }
    })?;

    s.set("raw", s.get("req")?.attr("decoder")?.attr("pcm")?)?;

    s.set("detector", s.get("req")?.attr("detector")?)?;

    s.set(
        "reference",
        s.get("getattr")?
            .call(vec![s.get("req")?, v("reference"), none()])?,
    )?;

    s.set("playing", s.get("self")?.m("_playing_now", vec![])?)?;

    s.set("music_filtered", v(false))?;

    s.set("pcm", none())?;

    if (!s.get("reference")?.is(none()) || s.get("playing")?.truth()?) {
        // Work before VAD trimming so that playback delay stays constant.
        // Recheck the residual independently, excluding the wake buffer.
        match (match async {
            {
                let [part0, part1] = io
                    .wait(s.get("asyncio")?.m(
                        "to_thread",
                        vec![
                            s.get("overlap")?.attr("clean")?,
                            s.get("raw")?,
                            s.get("reference")?,
                            s.get("playing")?,
                        ],
                    )?)
                    .await?
                    .unpack()?;
                s.set("fixed", part0)?;
                s.set("matched", part1)?;
            }
            if !s.get("fixed")?.is(none()) {
                s.set(
                    "fresh",
                    s.get("EndpointDetector")?
                        .call(vec![s.get("self")?.attr("cfg")?.attr("asr")?])?,
                )?;

                s.set(
                    "samples",
                    s.get("fixed")?.at(slice(
                        op(
                            "mul",
                            vec![
                                s.get("detector")?.attr("_start_window")?,
                                s.get("detector")?.attr("_win")?,
                            ],
                        )?,
                        none(),
                        none(),
                    )?)?,
                )?;

                if (s.get("samples")?.attr("size")?.truth()? && s.get("matched")?.truth()?) {
                    s.set(
                        "samples",
                        s.get("Recognizer")?
                            .m("_normalize", vec![s.get("samples")?])?,
                    )?;
                }
                let _ = s.get("fresh")?.m("feed", vec![s.get("samples")?])?;
                s.set(
                    "trimmed",
                    s.get("fresh")?.m("speech_only", vec![s.get("samples")?])?,
                )?;

                if (!(s.get("matched")?.truth()?)
                    && !(s.get("fresh")?.m("has_speech", vec![])?.truth()?)
                    && s.get("samples")?.attr("size")?.truth()?
                    && s.get("fresh")?.attr("_silero")?.truth()?)
                {
                    // Some quiet consonants only survive after gain. Require
                    // a voice decision from Silero, never energy alone.
                    s.set(
                        "fresh",
                        s.get("EndpointDetector")?
                            .call(vec![s.get("self")?.attr("cfg")?.attr("asr")?])?,
                    )?;

                    s.set(
                        "samples",
                        s.get("Recognizer")?
                            .m("_normalize", vec![s.get("samples")?])?,
                    )?;

                    let _ = s.get("fresh")?.m("feed", vec![s.get("samples")?])?;
                    s.set(
                        "trimmed",
                        s.get("fresh")?.m("speech_only", vec![s.get("samples")?])?,
                    )?;
                }
                if (s.get("matched")?.truth()?
                    || s.get("fresh")?.m("has_speech", vec![])?.truth()?)
                {
                    {
                        let [part0, part1] =
                            tuple(vec![s.get("trimmed")?, s.get("fresh")?])?.unpack()?;
                        s.set("pcm", part0)?;
                        s.set("detector", part1)?;
                    }
                    s.set("music_filtered", s.get("playing")?)?;
                }
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                let _ = s.get("log")?.attr("exception")?.kw(
                    vec![v("Не удалось отделить фоновый звук")],
                    vec![("exc_info", exception(&failure))],
                )?;
                Ok(Flow::Next)
            })(),
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
    }
    if s.get("pcm")?.is(none()) {
        s.set(
            "pcm",
            s.get("detector")?.m("speech_only", vec![s.get("raw")?])?,
        )?;
    }
    s.set(
        "preview",
        s.get("getattr")?
            .call(vec![s.get("req")?, v("preview"), none()])?,
    )?;

    if !s.get("preview")?.is(none()) {
        {
            let value = none();
            s.get("req")?.field("preview", value)?;
        }
        if (op("ne", vec![s.get("reason")?, v("vad")])?.truth()?
            || !s.get("reference")?.is(none())
            || s.get("playing")?.truth()?
            || s.get("req")?.attr("interrupted")?.truth()?
            || op(
                "ne",
                vec![
                    s.get("preview")?.attr("marker")?,
                    s.get("detector")?.m("pause_marker", vec![])?,
                ],
            )?
            .truth()?
            || !(s
                .get("preview")?
                .m(
                    "matches",
                    vec![
                        s.get("pcm")?,
                        s.get("self")?.attr("cfg")?.attr("asr")?.attr("engine")?,
                    ],
                )?
                .truth()?))
        {
            let _ = s.get("preview")?.attr("task")?.m("cancel", vec![])?;
            s.set("preview", none())?;
        }
    }
    s.set("quiet_speech", {
        let value = v(!(s.get("detector")?.attr("speech_started")?.truth()?));
        if !value.truth()? {
            value
        } else {
            s.get("detector")?.m("has_speech", vec![])?
        }
    })?;

    s.set("stats", dict(vec![])?)?;

    match (match async {
        if (s.get("detector")?.attr("speech_started")?.truth()?
            || s.get("quiet_speech")?.truth()?)
        {
            if (s.get("music_filtered")?.truth()?
                && op(
                    "lt",
                    vec![
                        s.get("pcm")?.attr("size")?,
                        op("mul", vec![v(2i64), s.get("ASR_RATE")?])?,
                    ],
                )?
                .truth()?)
            {
                s.set(
                    "pcm",
                    s.get("np")?.m(
                        "pad",
                        vec![s.get("pcm")?, tuple(vec![v(2400i64), v(2400i64)])?],
                    )?,
                )?;
            }
            s.set(
                "recognizer",
                s.get("self")?.attr("svc")?.attr("recognizer")?,
            )?;

            s.set("options", {
                if s.get("isinstance")?
                    .call(vec![s.get("recognizer")?, s.get("Recognizer")?])?
                    .truth()?
                {
                    dict(vec![(v("stats"), s.get("stats")?)])?
                } else {
                    dict(vec![])?
                }
            })?;

            if !s.get("preview")?.is(none()) {
                {
                    let value = s.get("preview")?.attr("task")?;
                    s.get("options")?.put(v("prepared"), value)?;
                }
            }
            if (s.get("preview")?.is(none())
                && s.get("getattr")?
                    .call(vec![s.get("req")?, v("preview_attempted"), v(false)])?
                    .truth()?
                && s.get("isinstance")?
                    .call(vec![s.get("recognizer")?, s.get("Recognizer")?])?
                    .truth()?
                && op(
                    "eq",
                    vec![
                        s.get("recognizer")?.attr("cfg")?.attr("engine")?,
                        v("openai"),
                    ],
                )?
                .truth()?)
            {
                // A continuation invalidated the short question. Give the configured
                // final decoder priority over a second local guess of that question.
                // transcribe_sync retains the normal local fallback on failure.
                s.set(
                    "text",
                    io.wait(s.get("asyncio")?.attr("to_thread")?.kw(
                        vec![s.get("recognizer")?.attr("transcribe_sync")?, s.get("pcm")?],
                        vec![("stats", s.get("stats")?)],
                    )?)
                    .await?,
                )?;
            } else {
                s.set(
                    "text",
                    io.wait(
                        s.get("recognizer")?
                            .attr("transcribe")?
                            .kw(vec![s.get("pcm")?], vec![("", s.get("options")?)])?,
                    )
                    .await?,
                )?;
            }
        } else {
            s.set("text", v(""))?;
        }
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s.get("log")?.attr("exception")?.kw(
                vec![v("Ошибка ASR")],
                vec![("exc_info", exception(&failure))],
            )?;
            s.set("text", v(""))?;

            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if (s.get("req")?.attr("wake_ack")?.truth()?
        && op(
            "lt",
            vec![
                s.get("req")?.attr("decoder")?.attr("pcm")?.attr("size")?,
                v(19200i64),
            ],
        )?
        .truth()?
        && s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("\\s*(?:ну|но)[\\s,.!?]*"),
                    s.get("text")?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?)
    {
        s.set("text", v(""))?;
    }
    s.set(
        "text",
        s.get("_strip_wake_word")?.call(vec![s.get("text")?])?,
    )?;

    s.set(
        "assistant",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("assistant"), none()])?,
    )?;

    if (s.get("text")?.truth()?
        && op(
            "eq",
            vec![s.get("stats")?.m("get", vec![v("backend")])?, v("gigaam")],
        )?
        .truth()?
        && !(s.get("assistant")?.truth()?
            && s.get("assistant")?
                .attr("store")?
                .m("context", vec![s.get("self")?.attr("device_id")?])?
                .m("get", vec![v("pending")])?
                .truth()?))
    {
        s.set(
            "text",
            s.get("local_transcript")?.call(vec![s.get("text")?])?,
        )?;
    }
    if s.get("text")?.truth()? {
        {
            let value = io
                .wait(
                    s.get("asyncio")?
                        .m("to_thread", vec![s.get("_speaker_female")?, s.get("pcm")?])?,
                )
                .await?;
            s.get("self")?.field("_last_female", value)?;
        }
        if (s.get("assistant")?.truth()?
            && s.get("isinstance")?
                .call(vec![
                    s.get("self")?.attr("svc")?.attr("recognizer")?,
                    s.get("Recognizer")?,
                ])?
                .truth()?)
        {
            s.set(
                "text",
                io.wait(s.get("timer_speech")?.m(
                    "refine",
                    vec![
                        s.get("self")?.attr("svc")?.attr("recognizer")?,
                        s.get("pcm")?,
                        s.get("text")?,
                        s.get("assistant")?.attr("store")?,
                        s.get("self")?.attr("device_id")?,
                    ],
                )?)
                .await?,
            )?;

            s.set(
                "text",
                io.wait(s.get("_check_pause_request")?.call(vec![
                    s.get("self")?.attr("svc")?.attr("recognizer")?,
                    s.get("pcm")?,
                    s.get("text")?,
                    s.get("assistant")?.attr("store")?,
                    s.get("self")?.attr("device_id")?,
                ])?)
                .await?,
            )?;

            s.set(
                "text",
                io.wait(s.get("_check_track_request")?.kw(
                    vec![
                        s.get("self")?.attr("svc")?.attr("recognizer")?,
                        s.get("pcm")?,
                        s.get("text")?,
                        s.get("assistant")?.attr("store")?,
                        s.get("self")?.attr("device_id")?,
                    ],
                    vec![("music_filtered", s.get("music_filtered")?)],
                )?)
                .await?,
            )?;
        }
    }
    if !(s
        .get("getattr")?
        .call(vec![s.get("self")?.attr("svc")?, v("assistant"), none()])?
        .truth()?
        && s.get("self")?
            .attr("svc")?
            .attr("assistant")?
            .attr("store")?
            .m(
                "setting",
                vec![s.get("self")?.attr("device_id")?, v("private"), v(false)],
            )?
            .truth()?)
    {
        if s.get("text")?.truth()? {
            let _ = s
                .get("log")?
                .m("info", vec![v("ASR: %r"), s.get("text")?])?;
        } else {
            if (s
                .get("req")?
                .attr("detector")?
                .attr("speech_started")?
                .truth()?
                || s.get("quiet_speech")?.truth()?)
            {
                let _ = s.get("log")?.m(
                    "info",
                    vec![
                        v("ASR: пусто — речь была, транскрипция пуста (%s)"),
                        {
                            let value = s.get("reason")?;
                            if value.truth()? {
                                value
                            } else {
                                v("без причины")
                            }
                        },
                    ],
                )?;
            } else {
                let _ = s.get("log")?.m(
                    "info",
                    vec![v("ASR: пусто — речи не было (%s)"), {
                        let value = s.get("reason")?;
                        if value.truth()? {
                            value
                        } else {
                            v("без причины")
                        }
                    }],
                )?;
            }
        }
    }
    // An empty *final* ASR result can trigger the station's own error prompt.
    // The non-command status is protocol-only. No assistant turn, card or TTS.
    s.set("recognized", {
        let value = s.get("text")?;
        if value.truth()? {
            value
        } else {
            v("Тишина")
        }
    })?;

    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.m(
                "asr_result",
                vec![
                    s.get("req")?.attr("ref")?,
                    s.get("recognized")?,
                    s.get("req")?.attr("partial_no")?,
                    v(true),
                    s.get("req")?.attr("detector")?.attr("duration_ms")?,
                ],
            )?],
        )?)
        .await?;
    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.m("stream_control",vec![s.get("req")?.attr("stream_id")?])?],
        )?)
        .await?;
    if s.get("req")?.attr("spotter_validation")?.truth()? {
        let _ = io
            .wait(s.get("self")?.m(
                "send_json",
                vec![s.get("P")?.m(
                    "spotter_validation",
                    vec![
                        s.get("req")?.attr("ref")?,
                        s.get("self")?.attr("device_id")?,
                        v(true),
                    ],
                )?],
            )?)
            .await?;
    }
    if !(s.get("text")?.truth()?) {
        if s.get("assistant")?.truth()? {
            let _ = s.get("assistant")?.m(
                "conversation_silence",
                vec![s.get("self")?.attr("device_id")?],
            )?;
        }
        let _ = s.get("self")?.m("_clear_offers", vec![])?;
        let _ = io
            .wait(s.get("self")?.m(
                "send_json",
                vec![s.get("P")?.attr("vins_response")?.kw(
                    vec![
                        s.get("req")?.attr("ref")?,
                        s.get("req")?.attr("request_id")?,
                        s.get("self")?.attr("session_id")?,
                        s.get("req")?.attr("sequence_number")?,
                        v(""),
                    ],
                    vec![("speech", v("")), ("should_listen", v(false))],
                )?],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    if (s
        .get("getattr")?
        .call(vec![s.get("req")?, v("interrupted"), v(false)])?
        .truth()?
        && s.get("intents")?
            .m("is_end_dialog", vec![s.get("text")?])?
            .truth()?)
    {
        let _ = io.wait(s.get("self")?.m("_end_speech", vec![])?).await?;
        return Ok(Flow::Return(none()));
    }
    s.set("_wl", none())?;

    match (match (|| -> Body {
        s.set("_wl", s.import("wake_listener", 0, "")?)?;
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body { Ok(Flow::Next) })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if !s.get("_wl")?.is(none()) {
        s.set("_tokens", {
            let source = s.get("text")?.m("split", vec![])?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("t", item?)?;
                out.m("append", vec![s.get("t")?.m("strip", vec![v(".,!?;:—-")])?])?;
            }
            out
        })?;

        if s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("_tokens")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("t", item?)?;
                        io.emit(v(s
                            .get("_wl")?
                            .attr("WAKE_WORDS")?
                            .has(s.get("t")?.m("lower", vec![])?)?))
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
        {
            s.set(
                "_max",
                s.get("getattr")?
                    .call(vec![s.get("_wl")?, v("MAX_WAKE_WORDS"), v(5i64)])?,
            )?;

            if (op(
                "le",
                vec![s.get("len")?.call(vec![s.get("_tokens")?])?, s.get("_max")?],
            )?
            .truth()?
                && s.get("intents")?
                    .m("match", vec![s.get("text")?])?
                    .is(none())
                && s.get("intents")?
                    .m("match_music", vec![s.get("text")?])?
                    .is(none())
                && !(s
                    .get("intents")?
                    .m("is_end_dialog", vec![s.get("text")?])?
                    .truth()?))
            {
                // Обращение: wake-слово + короткая фраза + нет команды и не конец речи —
                // не уводим в LLM, просто замолкаем со should_listen=False.
                let _ = io
                    .wait(s.get("self")?.m(
                        "send_json",
                        vec![s.get("P")?.attr("vins_response")?.kw(
                            vec![
                                s.get("req")?.attr("ref")?,
                                s.get("req")?.attr("request_id")?,
                                s.get("self")?.attr("session_id")?,
                                s.get("req")?.attr("sequence_number")?,
                                v(""),
                            ],
                            vec![("speech", v("")), ("should_listen", v(false))],
                        )?],
                    )?)
                    .await?;
                return Ok(Flow::Return(none()));
            }
        }
    }
    s.set("timing", none())?;

    if s.get("stats")?.truth()? {
        if (!s.get("preview")?.is(none())
            && s.get("preview")?.attr("complete")?.truth()?
            && s.get("stats")?.m("get", vec![v("prepared")])?.truth()?)
        {
            {
                let value = v(true);
                s.get("stats")?.put(v("full_clip"), value)?;
            }
        }
        if (op("eq", vec![s.get("reason")?, v("vad")])?.truth()?
            && s.get("detector")?.is(s.get("req")?.attr("detector")?)
            && s.get("isinstance")?
                .call(vec![s.get("detector")?, s.get("EndpointDetector")?])?
                .truth()?)
        {
            s.set(
                "quiet_ms",
                s.get("detector")?.m("trailing_quiet_ms", vec![])?,
            )?;

            if !s.get("quiet_ms")?.is(none()) {
                {
                    let value = s.get("quiet_ms")?;
                    s.get("stats")?.put(v("quiet_ms"), value)?;
                }
            }
        }
        s.set(
            "timing",
            s.get("ReplyTiming")?.call(vec![
                s.get("req")?.attr("ref")?,
                s.get("req")?.attr("request_id")?,
                s.get("processing_started")?,
                s.get("stats")?,
            ])?,
        )?;
    }
    {
        let value = s.get("timing")?;
        s.get("self")?.field("_voice_timing", value)?;
    }
    match ({
        let pending: Body = async {
            let _ = io
                .wait(s.get("self")?.m(
                    "_answer",
                    vec![
                        s.get("req")?.attr("ref")?,
                        s.get("req")?.attr("request_id")?,
                        s.get("req")?.attr("sequence_number")?,
                        s.get("text")?,
                    ],
                )?)
                .await?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match (|| -> Body {
            if s.get("self")?.attr("_voice_timing")?.is(s.get("timing")?) {
                {
                    let value = none();
                    s.get("self")?.field("_voice_timing", value)?;
                }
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
}

async fn handle_uniproxysession_on_text_input(s: Scope, io: Events) -> Body {
    {
        let value = v(false);
        s.get("self")?.field("_last_female", value)?;
    }
    s.set(
        "ref",
        s.get("header")?.m("get", vec![v("messageId"), v("")])?,
    )?;

    s.set("request", {
        let value = s.get("payload")?.m("get", vec![v("request")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set("event", {
        let value = s.get("request")?.m("get", vec![v("event")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set("hdr", {
        let value = s.get("payload")?.m("get", vec![v("header")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set("text", {
        let value = s.get("event")?.m("get", vec![v("text")])?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("payload")?.m("get", vec![v("text")])?;
                if value.truth()? { value } else { v("") }
            }
        }
    })?;

    if (!tuple(vec![none(), v("text_input")])?.has(s.get("event")?.m("get", vec![v("type")])?)?
        || !(s.get("text")?.truth()?))
    {
        let _ = s.get("log")?.m(
            "info",
            vec![
                v("Vins-событие без текста (%s %s) — пустой ответ"),
                s.get("event")?.m("get", vec![v("type")])?,
                s.get("event")?.m("get", vec![v("name")])?,
            ],
        )?;
        let _ = io
            .wait(
                s.get("self")?
                    .m("_respond_empty", vec![s.get("ref")?, s.get("payload")?])?,
            )
            .await?;
        return Ok(Flow::Return(none()));
    }
    if (s.get("self")?.attr("_current")?.truth()?
        && !(s
            .get("self")?
            .attr("_current")?
            .m("done", vec![])?
            .truth()?))
    {
        let _ = s.get("self")?.attr("_current")?.m("cancel", vec![])?;
    }
    {
        let value = s.get("self")?.m(
            "_spawn",
            vec![s.get("self")?.m(
                "_answer",
                vec![
                    s.get("ref")?,
                    {
                        let value = s.get("hdr")?.m("get", vec![v("request_id")])?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("str")?
                                .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?
                        }
                    },
                    s.get("int")?.call(vec![{
                        let value = s.get("hdr")?.m("get", vec![v("sequence_number")])?;
                        if value.truth()? { value } else { v(0i64) }
                    }])?,
                    s.get("text")?,
                ],
            )?],
        )?;
        s.get("self")?.field("_current", value)?;
    }
    Ok(Flow::Next)
}

fn handle_uniproxysession_track_time_snapshot(s: Scope) -> Body {
    s.set("state", {
        let value =
            s.get("getattr")?
                .call(vec![s.get("self")?, v("_last_player_state"), dict(vec![])?])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set(
        "age",
        op(
            "sub",
            vec![
                s.get("time")?.m("time", vec![])?,
                s.get("getattr")?.call(vec![
                    s.get("self")?,
                    v("_last_player_state_at"),
                    v(0i64),
                ])?,
            ],
        )?,
    )?;

    s.set(
        "stream",
        s.get("str")?.call(vec![{
            let value = {
                let value = s.get("state")?.m("get", vec![v("CurrentlyPlaying")])?;
                if value.truth()? { value } else { dict(vec![])? }
            }
            .m("get", vec![v("StreamId")])?;
            if value.truth()? { value } else { v("") }
        }])?,
    )?;

    if (!(s.get("track")?.truth()?)
        || !(s.get("stream")?.m("isdigit", vec![])?.truth()?)
        || op("ne", vec![s.get("track")?.attr("id")?, s.get("stream")?])?.truth()?
        || !({
            let left = v(0i64);
            let right = s.get("age")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(25i64);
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
        || !s
            .get("music")?
            .attr("sessions")?
            .m("get", vec![s.get("self")?.attr("device_id")?])?
            .is(s.get("session")?)
        || !s.get("session")?.attr("current")?.is(s.get("track")?)
        || !tuple(vec![v("Playing"), v("Paused")])?
            .has(s.get("state")?.m("get", vec![v("PlayerState")])?)?)
    {
        return Ok(Flow::Return(none()));
    }
    Ok(Flow::Return(s.get("state")?))
}

// Use the current stream only. Preserve the list and position in the queue.
async fn handle_uniproxysession_track_time(s: Scope, io: Events) -> Body {
    s.set(
        "say_duration",
        s.import("assistant_time", 1, "say_duration")?,
    )?;
    s.set("music", s.get("self")?.attr("svc")?.attr("music")?)?;

    s.set(
        "session",
        s.get("music")?
            .attr("sessions")?
            .m("get", vec![s.get("self")?.attr("device_id")?])?,
    )?;

    s.set("track", {
        if s.get("session")?.truth()? {
            s.get("session")?.attr("current")?
        } else {
            none()
        }
    })?;

    s.set(
        "snapshot",
        s.get("_make_UniproxySession__track_time_snapshot")?
            .call(vec![s.captures()?])?,
    )?;
    s.set("state", s.get("snapshot")?.call(vec![])?)?;

    if !(s.get("state")?.truth()?) {
        return Ok(Flow::Return(tuple(vec![
            v("Не могу подтвердить текущий трек."),
            list(vec![])?,
            none(),
        ])?));
    }
    match (match (|| -> Body {
        s.set(
            "offset",
            s.get("int")?
                .call(vec![s.get("state")?.m("get", vec![v("OffsetMs")])?])?,
        )?;

        s.set(
            "length",
            s.get("int")?.call(vec![{
                let value = s.get("state")?.m("get", vec![v("DurationMs")])?;
                if value.truth()? {
                    value
                } else {
                    s.get("track")?.attr("duration_ms")?
                }
            }])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("ValueError")?,
                    s.get("TypeError")?,
                    s.get("OverflowError")?,
                ])?,
            ) =>
        {
            (|| -> Body {
                {
                    let [part0, part1] =
                        tuple(vec![op("neg", vec![v(1i64)])?, v(0i64)])?.unpack()?;
                    s.set("offset", part0)?;
                    s.set("length", part1)?;
                }
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if !({
        let left = v(0i64);
        let right = s.get("offset")?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = s.get("length")?;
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
    .truth()?)
    {
        return Ok(Flow::Return(tuple(vec![
            v("У меня нет точной позиции песни."),
            list(vec![])?,
            none(),
        ])?));
    }
    if op("eq", vec![s.get("action")?, v("remaining")])?.truth()? {
        return Ok(Flow::Return(tuple(vec![
            op(
                "add",
                vec![
                    op(
                        "add",
                        vec![
                            v("До конца песни осталось "),
                            s.get("say_duration")?.call(vec![op(
                                "truediv",
                                vec![
                                    op("sub", vec![s.get("length")?, s.get("offset")?])?,
                                    v(1000i64),
                                ],
                            )?])?,
                        ],
                    )?,
                    v("."),
                ],
            )?,
            list(vec![])?,
            none(),
        ])?));
    }
    if op("eq", vec![s.get("action")?, v("position")])?.truth()? {
        s.set("elapsed", {
            if s.get("offset")?.truth()? {
                s.get("say_duration")?
                    .call(vec![op("truediv", vec![s.get("offset")?, v(1000i64)])?])?
            } else {
                v("меньше секунды")
            }
        })?;

        return Ok(Flow::Return(tuple(vec![
            op(
                "add",
                vec![
                    op("add", vec![v("С начала песни прошло "), s.get("elapsed")?])?,
                    v("."),
                ],
            )?,
            list(vec![])?,
            none(),
        ])?));
    }
    if op(
        "ne",
        vec![s.get("state")?.at(v("PlayerState"))?, v("Playing")],
    )?
    .truth()?
    {
        return Ok(Flow::Return(tuple(vec![
            v("Песня на паузе. Сначала продолжи музыку."),
            list(vec![])?,
            none(),
        ])?));
    }
    s.set("delta", s.get("int")?.call(vec![s.get("query")?])?)?;

    s.set("target", {
        if s.get("delta")?.truth()? {
            s.get("max")?.call(vec![
                v(0i64),
                op(
                    "add",
                    vec![
                        s.get("offset")?,
                        op("mul", vec![s.get("delta")?, v(1000i64)])?,
                    ],
                )?,
            ])?
        } else {
            v(0i64)
        }
    })?;

    if op("ge", vec![s.get("target")?, s.get("length")?])?.truth()? {
        return Ok(Flow::Return(tuple(vec![
            v("Это уже за концом песни."),
            list(vec![])?,
            none(),
        ])?));
    }
    s.set(
        "directives",
        io.wait(s.get("music")?.attr("play_directives")?.kw(
            vec![
                s.get("self")?.attr("device_id")?,
                s.get("request_id")?,
                s.get("track")?,
            ],
            vec![("offset_ms", s.get("target")?)],
        )?)
        .await?,
    )?;

    // Fetching the stream URL can yield while the player switches tracks.
    s.set("latest", s.get("snapshot")?.call(vec![])?)?;

    if (!(s.get("latest")?.truth()?)
        || op(
            "ne",
            vec![s.get("latest")?.at(v("PlayerState"))?, v("Playing")],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(tuple(vec![
            v("Плеер уже сменил состояние. Не перематываю."),
            list(vec![])?,
            none(),
        ])?));
    }
    return Ok(Flow::Return(tuple(vec![
        v(""),
        s.get("directives")?,
        none(),
    ])?));
    Ok(Flow::Next)
}

// Голосовая музыкальная команда -> (что сказать, директивы, данные подтверждения запуска).
async fn handle_uniproxysession_music_command(s: Scope, io: Events) -> Body {
    s.set("m", s.get("self")?.attr("svc")?.attr("music")?)?;

    if op("eq", vec![s.get("action")?, v("pause")])?.truth()? {
        let _ = s
            .get("log")?
            .m("info", vec![v("Музыка: пауза по просьбе пользователя")])?;
        // Штатная пауза сохраняет позицию текущего трека.
        return Ok(Flow::Return(tuple(vec![
            v(""),
            io.wait(s.get("m")?.m(
                "pause_directives",
                vec![s.get("self")?.attr("device_id")?, s.get("request_id")?],
            )?)
            .await?,
            none(),
        ])?));
    }
    if op("eq", vec![s.get("action")?, v("resume")])?.truth()? {
        return Ok(Flow::Return(tuple(vec![
            v(""),
            io.wait(s.get("m")?.m(
                "resume_directives",
                vec![s.get("self")?.attr("device_id")?, s.get("request_id")?],
            )?)
            .await?,
            none(),
        ])?));
    }
    if !(s.get("m")?.attr("enabled")?.truth()?) {
        return Ok(Flow::Return(tuple(vec![
            v("Музыка сейчас недоступна: нет токена доступа к ЗГПД."),
            list(vec![])?,
            none(),
        ])?));
    }
    if op("eq", vec![s.get("action")?, v("queue")])?.truth()? {
        return Ok(Flow::Return(tuple(vec![
            s.get("self")?.m("_queue_preview", vec![])?,
            list(vec![])?,
            none(),
        ])?));
    }
    if op("eq", vec![s.get("action")?, v("enqueue")])?.truth()? {
        match (match async {
            return Ok(Flow::Return(tuple(vec![
                io.wait(s.get("m")?.m(
                    "enqueue",
                    vec![s.get("self")?.attr("device_id")?, s.get("query")?],
                )?)
                .await?,
                list(vec![])?,
                none(),
            ])?));
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                let _ = s.get("log")?.attr("exception")?.kw(
                    vec![v("Ошибка очереди (ЗГПД)")],
                    vec![("exc_info", exception(&failure))],
                )?;
                return Ok(Flow::Return(tuple(vec![
                    v("Не получилось поставить трек следующим."),
                    list(vec![])?,
                    none(),
                ])?));
                Ok(Flow::Next)
            })(),
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
    }
    match (match async {
        if tuple(vec![v("seek"), v("position"), v("remaining")])?.has(s.get("action")?)? {
            return Ok(Flow::Return(
                io.wait(s.get("self")?.m(
                    "_track_time",
                    vec![s.get("request_id")?, s.get("action")?, s.get("query")?],
                )?)
                .await?,
            ));
        }
        if op("eq", vec![s.get("action")?, v("what")])?.truth()? {
            // Ответ — только по свежей телеметрии реального плеера этой станции;
            // очередь сервера — оптимистичная запись (принятый запрос не запуска).
            s.set("state", {
                let value = s.get("self")?.attr("_last_player_state")?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            s.set(
                "player_state",
                s.get("str")?.call(vec![{
                    let value = s.get("state")?.m("get", vec![v("PlayerState")])?;
                    if value.truth()? { value } else { v("") }
                }])?,
            )?;

            s.set(
                "fresh",
                op(
                    "le",
                    vec![
                        op(
                            "sub",
                            vec![s.get("time")?.m("time", vec![])?, {
                                let value = s.get("self")?.attr("_last_player_state_at")?;
                                if value.truth()? { value } else { v(0.0f64) }
                            }],
                        )?,
                        s.get("WHAT_STATE_FRESH_S")?,
                    ],
                )?,
            )?;

            s.set("current", {
                let value = s.get("state")?.m("get", vec![v("CurrentlyPlaying")])?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            s.set(
                "stream_id",
                s.get("str")?.call(vec![{
                    let value = s.get("current")?.m("get", vec![v("StreamId")])?;
                    if value.truth()? { value } else { v("") }
                }])?,
            )?;

            s.set(
                "title",
                s.get("str")?
                    .call(vec![{
                        let value = s.get("current")?.m("get", vec![v("Title")])?;
                        if value.truth()? { value } else { v("") }
                    }])?
                    .m("strip", vec![])?,
            )?;

            s.set(
                "artists",
                s.get("str")?
                    .call(vec![{
                        let value = s.get("current")?.m("get", vec![v("SubTitle")])?;
                        if value.truth()? { value } else { v("") }
                    }])?
                    .m("strip", vec![])?,
            )?;

            s.set("track", {
                if (s.get("stream_id")?.truth()?
                    && op("ne", vec![s.get("stream_id")?, v("silence")])?.truth()?
                    && (s.get("title")?.truth()? || s.get("artists")?.truth()?))
                {
                    s.get("TrackInfo")?.call(vec![
                        s.get("stream_id")?,
                        s.get("title")?,
                        s.get("artists")?,
                        v(0i64),
                        v(""),
                    ])?
                } else {
                    none()
                }
            })?;

            if (op("eq", vec![s.get("player_state")?, v("Playing")])?.truth()?
                && s.get("fresh")?.truth()?)
            {
                if s.get("track")?.is(none()) {
                    return Ok(Flow::Return(tuple(vec![
                        v("Сейчас ничего не играет."),
                        list(vec![])?,
                        none(),
                    ])?));
                }
                s.set(
                    "session",
                    s.get("m")?
                        .attr("sessions")?
                        .m("get", vec![s.get("self")?.attr("device_id")?])?,
                )?;

                s.set("queued", {
                    if !s.get("session")?.is(none()) {
                        s.get("session")?.attr("current")?
                    } else {
                        none()
                    }
                })?;

                if (!s.get("queued")?.is(none())
                    && op(
                        "ne",
                        vec![s.get("queued")?.attr("id")?, s.get("track")?.attr("id")?],
                    )?
                    .truth()?)
                {
                    // Два подходящих источника расходятся — короткий вопрос вместо угадывания.
                    return Ok(Flow::Return(tuple(vec![
                        combine(vec![
                            v("Плеер сообщает: "),
                            format_field(
                                s.get("say_track")?.call(vec![s.get("track")?])?,
                                "",
                                v(""),
                            )?,
                            v(" Очередь обещает: "),
                            format_field(
                                s.get("say_track")?.call(vec![s.get("queued")?])?,
                                "",
                                v(""),
                            )?,
                            v(" Что считать текущим?"),
                        ])?,
                        list(vec![])?,
                        none(),
                    ])?));
                }
                s.set("spoken", s.get("say_track")?.call(vec![s.get("track")?])?)?;

                s.set(
                    "offset",
                    s.get("int")?.call(vec![{
                        let value = s.get("state")?.m("get", vec![v("OffsetMs")])?;
                        if value.truth()? { value } else { v(0i64) }
                    }])?,
                )?;

                s.set(
                    "total",
                    s.get("int")?.call(vec![{
                        let value = s.get("state")?.m("get", vec![v("DurationMs")])?;
                        if value.truth()? { value } else { v(0i64) }
                    }])?,
                )?;

                if (op("ge", vec![s.get("offset")?, v(45000i64)])?.truth()?
                    && op("gt", vec![s.get("total")?, s.get("offset")?])?.truth()?)
                {
                    s.set(
                        "spoken",
                        op(
                            "iadd",
                            vec![
                                s.get("spoken")?,
                                combine(vec![
                                    v(" Прошло "),
                                    format_field(
                                        op("floordiv", vec![s.get("offset")?, v(60000i64)])?,
                                        "",
                                        v(""),
                                    )?,
                                    v(" минут из "),
                                    format_field(
                                        op("floordiv", vec![s.get("total")?, v(60000i64)])?,
                                        "",
                                        v(""),
                                    )?,
                                    v("."),
                                ])?,
                            ],
                        )?,
                    )?;
                }
                return Ok(Flow::Return(tuple(vec![
                    s.get("spoken")?,
                    list(vec![])?,
                    none(),
                ])?));
            }
            if op("eq", vec![s.get("player_state")?, v("Paused")])?.truth()? {
                return Ok(Flow::Return(tuple(vec![
                    {
                        if !s.get("track")?.is(none()) {
                            op(
                                "add",
                                vec![
                                    v("На паузе: "),
                                    s.get("say_track")?.call(vec![s.get("track")?])?,
                                ],
                            )?
                        } else {
                            v("Музыка на паузе.")
                        }
                    },
                    list(vec![])?,
                    none(),
                ])?));
            }
            if op("eq", vec![s.get("player_state")?, v("Stopped")])?.truth()? {
                return Ok(Flow::Return(tuple(vec![
                    v("Сейчас ничего не играет."),
                    list(vec![])?,
                    none(),
                ])?));
            }
            return Ok(Flow::Return(tuple(vec![
                v("Сейчас нет свежих данных о плеере — не могу подтвердить, что играет."),
                list(vec![])?,
                none(),
            ])?));
        }
        if op("eq", vec![s.get("action")?, v("like")])?.truth()? {
            return Ok(Flow::Return(tuple(vec![
                {
                    if io
                        .wait(
                            s.get("m")?
                                .m("rate", vec![s.get("self")?.attr("device_id")?, v(true)])?,
                        )
                        .await?
                        .truth()?
                    {
                        v("Поставила лайк.")
                    } else {
                        v("Сейчас ничего не играет.")
                    }
                },
                list(vec![])?,
                none(),
            ])?));
        }
        if op("eq", vec![s.get("action")?, v("dislike")])?.truth()? {
            // как у Яндекса: дизлайк и сразу следующий трек
            if io
                .wait(
                    s.get("m")?
                        .m("rate", vec![s.get("self")?.attr("device_id")?, v(false)])?,
                )
                .await?
                .is(none())
            {
                return Ok(Flow::Return(tuple(vec![
                    v("Сейчас ничего не играет."),
                    list(vec![])?,
                    none(),
                ])?));
            }
            s.set("action", v("next"))?;
        }
        if op("eq", vec![s.get("action")?, v("song")])?.truth()? {
            s.set("track", s.get("query")?)?;

            {
                let value = s.get("music")?.attr("Session")?.kw(
                    vec![v("list"), s.get("track")?.attr("title")?],
                    vec![("queue", list(vec![s.get("track")?])?), ("pos", v(0i64))],
                )?;
                s.get("m")?
                    .attr("sessions")?
                    .put(s.get("self")?.attr("device_id")?, value)?;
            }
        } else {
            if tuple(vec![v("next"), v("prev")])?.has(s.get("action")?)? {
                if !s
                    .get("m")?
                    .attr("sessions")?
                    .has(s.get("self")?.attr("device_id")?)?
                {
                    let _ = io
                        .wait(
                            s.get("m")?
                                .m("start_wave", vec![s.get("self")?.attr("device_id")?])?,
                        )
                        .await?;
                }
                s.set(
                    "track",
                    io.wait(s.get("m")?.attr("step")?.kw(
                        vec![s.get("self")?.attr("device_id")?, {
                            if op("eq", vec![s.get("action")?, v("next")])?.truth()? {
                                v(1i64)
                            } else {
                                op("neg", vec![v(1i64)])?
                            }
                        }],
                        vec![("skipped", op("eq", vec![s.get("action")?, v("next")])?)],
                    )?)
                    .await?,
                )?;
            } else {
                s.set(
                    "s",
                    io.wait({
                        if op("eq", vec![s.get("action")?, v("wave")])?.truth()? {
                            s.get("m")?
                                .m("start_wave", vec![s.get("self")?.attr("device_id")?])?
                        } else {
                            s.get("m")?.m(
                                "start_search",
                                vec![s.get("self")?.attr("device_id")?, s.get("query")?],
                            )?
                        }
                    })
                    .await?,
                )?;

                if s.get("s")?.is(none()) {
                    return Ok(Flow::Return(tuple(vec![
                        combine(vec![
                            v("Не нашла «"),
                            format_field(s.get("query")?, "", v(""))?,
                            v("» в ЗГПД."),
                        ])?,
                        list(vec![])?,
                        none(),
                    ])?));
                }
                s.set(
                    "track",
                    io.wait(
                        s.get("m")?
                            .m("step", vec![s.get("self")?.attr("device_id")?, v(1i64)])?,
                    )
                    .await?,
                )?;
            }
        }
        if s.get("track")?.is(none()) {
            return Ok(Flow::Return(tuple(vec![
                v("Треки закончились."),
                list(vec![])?,
                none(),
            ])?));
        }
        let _ = s.get("log")?.m(
            "info",
            vec![
                v("Музыка: %s — %s (%s)"),
                s.get("track")?.attr("artists")?,
                s.get("track")?.attr("title")?,
                s.get("track")?.attr("id")?,
            ],
        )?;
        s.set(
            "directives",
            io.wait(s.get("m")?.m(
                "play_directives",
                vec![
                    s.get("self")?.attr("device_id")?,
                    s.get("request_id")?,
                    s.get("track")?,
                ],
            )?)
            .await?,
        )?;

        if tuple(vec![v("search"), v("wave"), v("song")])?.has(s.get("action")?)? {
            // приём команды не равен запуску: «Включила» — только после доказательства
            s.set("label", {
                if op("eq", vec![s.get("action")?, v("wave")])?.truth()? {
                    v("Включила «Мою волну».")
                } else {
                    combine(vec![
                        v("Включила: "),
                        format_field(s.get("say_track")?.call(vec![s.get("track")?])?, "", v(""))?,
                    ])?
                }
            })?;

            return Ok(Flow::Return(tuple(vec![
                v(""),
                s.get("directives")?,
                tuple(vec![s.get("track")?, s.get("label")?])?,
            ])?));
        }
        return Ok(Flow::Return(tuple(vec![
            v(""),
            s.get("directives")?,
            none(),
        ])?));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s.get("log")?.attr("exception")?.kw(
                vec![v("Ошибка музыки (ЗГПД)")],
                vec![("exc_info", exception(&failure))],
            )?;
            return Ok(Flow::Return(tuple(vec![
                v("Не получилось включить музыку."),
                list(vec![])?,
                none(),
            ])?));
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

// Read-only вопрос об очереди: реальный порядок и позиция текущей сессии.
//
// Без POST, без воспроизведения и без переключения: читаем queue/pos сессии
// и свежую телеметрию плеера этой же станции; без свежего контекста не угадываем.
fn handle_uniproxysession_queue_preview(s: Scope) -> Body {
    s.set("m", s.get("self")?.attr("svc")?.attr("music")?)?;

    s.set(
        "s",
        s.get("m")?
            .attr("sessions")?
            .m("get", vec![s.get("self")?.attr("device_id")?])?,
    )?;

    if s.get("s")?.is(none()) {
        return Ok(Flow::Return(v(
            "Сейчас ничего не играет — очереди ЗГПД нет.",
        )));
    }
    s.set("state", {
        let value = s.get("self")?.attr("_last_player_state")?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set(
        "fresh",
        op(
            "le",
            vec![
                op(
                    "sub",
                    vec![s.get("time")?.m("time", vec![])?, {
                        let value = s.get("self")?.attr("_last_player_state_at")?;
                        if value.truth()? { value } else { v(0.0f64) }
                    }],
                )?,
                s.get("WHAT_STATE_FRESH_S")?,
            ],
        )?,
    )?;

    s.set(
        "player",
        s.get("str")?.call(vec![{
            let value = s.get("state")?.m("get", vec![v("PlayerState")])?;
            if value.truth()? { value } else { v("") }
        }])?,
    )?;

    if (!(s.get("fresh")?.truth()?)
        || !tuple(vec![v("Playing"), v("Paused")])?.has(s.get("player")?)?)
    {
        return Ok(Flow::Return(v(
            "Нет свежих данных о плеере — очередь не подтверждаю.",
        )));
    }
    if s.get("s")?.attr("current")?.is(none()) {
        return Ok(Flow::Return(v("Очередь пуста — сейчас ничего не играет.")));
    }
    if (op("eq", vec![s.get("s")?.attr("kind")?, v("radio")])?.truth()?
        || s.get("s")?
            .attr("current")?
            .attr("id")?
            .m("startswith", vec![v("radio:")])?
            .truth()?)
    {
        return Ok(Flow::Return(v(
            "Сейчас волна или радио — порядок не гарантирован, следующий трек подберётся при воспроизведении.",
        )));
    }
    s.set(
        "upcoming",
        s.get("s")?.attr("queue")?.at(slice(
            op("add", vec![s.get("s")?.attr("pos")?, v(1i64)])?,
            op("add", vec![s.get("s")?.attr("pos")?, v(4i64)])?,
            none(),
        )?)?,
    )?;

    if !(s.get("upcoming")?.truth()?) {
        return Ok(Flow::Return(v(
            "Это последний трек в очереди — дальше пусто.",
        )));
    }
    s.set(
        "names",
        v("; ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("upcoming")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("t", item?)?;
                        io.emit(
                            s.get("say_track")?
                                .call(vec![s.get("t")?])?
                                .m("rstrip", vec![v(".")])?,
                        )
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?,
    )?;

    return Ok(Flow::Return(combine(vec![
        v("Дальше в очереди: "),
        format_field(s.get("names")?, "", v(""))?,
        v("."),
    ])?));
    Ok(Flow::Next)
}

// Директивы уходят сразу; «Включила» — только по доказанному запуску этого трека.
async fn handle_uniproxysession_confirm_playback(s: Scope, io: Events) -> Body {
    {
        let [part0, part1] = s.get("attempt")?.unpack()?;
        s.set("track", part0)?;
        s.set("label", part1)?;
    }
    s.set("since", s.get("time")?.m("time", vec![])?)?;

    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.attr("vins_response")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("self")?.attr("session_id")?,
                    s.get("seq")?,
                    v(""),
                ],
                vec![("speech", v("")), ("directives", s.get("directives")?)],
            )?],
        )?)
        .await?;
    s.set(
        "started",
        io.wait(s.get("self")?.attr("svc")?.attr("music")?.m(
            "wait_playback_started",
            vec![
                s.get("self")?.attr("device_id")?,
                s.get("request_id")?,
                s.get("track")?.attr("id")?,
                s.get("since")?,
            ],
        )?)
        .await?,
    )?;

    s.set("message", {
        if s.get("started")?.truth()? {
            s.get("label")?
        } else {
            v("Команда отправлена, запуск не подтверждён.")
        }
    })?;

    let _ = io
        .wait(s.get("self")?.m(
            "say_unsolicited",
            vec![v(" ").m(
                "join",
                vec![list({
                    let mut args = Vec::new();
                    for item in s.get("prefix")?.items()? {
                        args.push(item?);
                    }
                    args.push(s.get("message")?);
                    args
                })?],
            )?],
        )?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_server_action(s: Scope, io: Events) -> Body {
    s.set(
        "ref",
        s.get("header")?.m("get", vec![v("messageId"), v("")])?,
    )?;

    s.set("hdr", {
        let value = s.get("payload")?.m("get", vec![v("header")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    s.set("request_id", {
        let value = s.get("hdr")?.m("get", vec![v("request_id")])?;
        if value.truth()? {
            value
        } else {
            s.get("str")?
                .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?
        }
    })?;

    s.set(
        "seq",
        s.get("int")?.call(vec![{
            let value = s.get("hdr")?.m("get", vec![v("sequence_number")])?;
            if value.truth()? { value } else { v(0i64) }
        }])?,
    )?;

    s.set("name", {
        let value = s.get("event")?.m("get", vec![v("name")])?;
        if value.truth()? { value } else { v("") }
    })?;

    let _ = s.get("log")?.m(
        "info",
        vec![v("server_action от станции: %s"), s.get("name")?],
    )?;
    s.set("directives", list(vec![])?)?;

    s.set("speech", v(""))?;

    s.set("m", s.get("self")?.attr("svc")?.attr("music")?)?;

    match (match async {
        if op(
            "eq",
            vec![
                s.get("name")?,
                op(
                    "add",
                    vec![s.get("music")?.attr("CB_PREFIX")?, v("on_failed")],
                )?,
            ],
        )?
        .truth()?
        {
            s.set(
                "s",
                s.get("m")?
                    .attr("sessions")?
                    .m("get", vec![s.get("self")?.attr("device_id")?])?,
            )?;

            if !s.get("s")?.is(none()) {
                {
                    let value = op("iadd", vec![s.get("s")?.attr("fail_streak")?, v(1i64)])?;
                    s.get("s")?.field("fail_streak", value)?;
                }
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Станция не смогла проиграть трек %s (подряд: %d)"),
                        {
                            let value = s.get("event")?.m("get", vec![v("payload")])?;
                            if value.truth()? { value } else { dict(vec![])? }
                        }
                        .m("get", vec![v("track_id")])?,
                        s.get("s")?.attr("fail_streak")?,
                    ],
                )?;
                if op("ge", vec![s.get("s")?.attr("fail_streak")?, v(3i64)])?.truth()? {
                    let _ = s
                        .get("m")?
                        .attr("sessions")?
                        .m("pop", vec![s.get("self")?.attr("device_id")?, none()])?;
                    let _ = io
                        .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                            vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                s.get("_aiter")?.call(vec![list(vec![v(
                                    "Музыка не грузится, станция не может скачать трек.",
                                )])?])?,
                                list(vec![])?,
                            ],
                            vec![("listen_on_question", v(false))],
                        )?)
                        .await?;
                    return Ok(Flow::Return(none()));
                }
            }
        }
        if op(
            "eq",
            vec![
                s.get("name")?,
                op(
                    "add",
                    vec![s.get("music")?.attr("CB_PREFIX")?, v("on_started")],
                )?,
            ],
        )?
        .truth()?
        {
            s.set("cb", {
                let value = s.get("event")?.m("get", vec![v("payload")])?;
                if value.truth()? { value } else { dict(vec![])? }
            })?;

            let _ = s.get("m")?.m(
                "note_playback_started",
                vec![
                    s.get("self")?.attr("device_id")?,
                    {
                        let value = s.get("cb")?.m("get", vec![v("@request_id")])?;
                        if value.truth()? { value } else { v("") }
                    },
                    {
                        let value = s.get("cb")?.m("get", vec![v("track_id")])?;
                        if value.truth()? { value } else { v("") }
                    },
                ],
            )?;
            let _ = io
                .wait(
                    s.get("m")?
                        .m("track_started", vec![s.get("self")?.attr("device_id")?])?,
                )
                .await?;
        } else {
            if (tuple(vec![
                s.get("music")?.attr("GET_NEXT")?,
                v("music_thin_client_recovery"),
                op(
                    "add",
                    vec![s.get("music")?.attr("CB_PREFIX")?, v("on_failed")],
                )?,
            ])?
            .has(s.get("name")?)?
                && s.get("m")?.attr("enabled")?.truth()?)
            {
                if s.get("m")?
                    .attr("sessions")?
                    .has(s.get("self")?.attr("device_id")?)?
                {
                    s.set(
                        "track",
                        io.wait(
                            s.get("m")?
                                .m("step", vec![s.get("self")?.attr("device_id")?, v(1i64)])?,
                        )
                        .await?,
                    )?;

                    if !s.get("track")?.is(none()) {
                        let _ = s.get("log")?.m(
                            "info",
                            vec![
                                v("Музыка (дальше): %s — %s"),
                                s.get("track")?.attr("artists")?,
                                s.get("track")?.attr("title")?,
                            ],
                        )?;
                        s.set(
                            "directives",
                            io.wait(s.get("m")?.m(
                                "play_directives",
                                vec![
                                    s.get("self")?.attr("device_id")?,
                                    s.get("request_id")?,
                                    s.get("track")?,
                                ],
                            )?)
                            .await?,
                        )?;
                    }
                }
            }
        }
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s.get("log")?.attr("exception")?.kw(
                vec![v("Ошибка обработки server_action %s"), s.get("name")?],
                vec![("exc_info", exception(&failure))],
            )?;
            if tuple(vec![
                s.get("music")?.attr("GET_NEXT")?,
                v("music_thin_client_recovery"),
                op(
                    "add",
                    vec![s.get("music")?.attr("CB_PREFIX")?, v("on_failed")],
                )?,
            ])?
            .has(s.get("name")?)?
            {
                s.set("speech", v("Не получилось включить следующий трек."))?;
            }
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.attr("vins_response")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("self")?.attr("session_id")?,
                    s.get("seq")?,
                    v(""),
                ],
                vec![
                    ("speech", s.get("speech")?),
                    ("directives", s.get("directives")?),
                ],
            )?],
        )?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_respond_empty(s: Scope, io: Events) -> Body {
    s.set("hdr", {
        let value = s.get("payload")?.m("get", vec![v("header")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.attr("vins_response")?.kw(
                vec![
                    s.get("ref")?,
                    {
                        let value = s.get("hdr")?.m("get", vec![v("request_id")])?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("str")?
                                .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?
                        }
                    },
                    s.get("self")?.attr("session_id")?,
                    s.get("int")?.call(vec![{
                        let value = s.get("hdr")?.m("get", vec![v("sequence_number")])?;
                        if value.truth()? { value } else { v(0i64) }
                    }])?,
                    v(""),
                ],
                vec![("speech", v(""))],
            )?],
        )?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_answer_music(s: Scope, io: Events) -> Body {
    s.set(
        "assistant",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("assistant"), none()])?,
    )?;

    s.set(
        "tv",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("emby"), none()])?,
    )?;

    if s.get("assistant")?.truth()? {
        let _ = s.get("assistant")?.attr("store")?.m(
            "set_setting",
            vec![
                s.get("self")?.attr("device_id")?,
                v("last_domain"),
                v("music"),
            ],
        )?;
    }
    {
        let [part0, part1, part2] = io
            .wait(s.get("self")?.m("_music_command", {
                let mut args = Vec::new();
                args.push(s.get("request_id")?);
                for item in s.get("music_cmd")?.items()? {
                    args.push(item?);
                }
                args
            })?)
            .await?
            .unpack()?;
        s.set("speech", part0)?;
        s.set("directives", part1)?;
        s.set("attempt", part2)?;
    }
    if (s.get("tv")?.truth()?
        && !tuple(vec![
            v("what"),
            v("like"),
            v("dislike"),
            v("enqueue"),
            v("queue"),
            v("position"),
            v("remaining"),
            v("seek"),
        ])?
        .has(s.get("music_cmd")?.at(v(0i64))?)?)
    {
        let _ = s
            .get("tv")?
            .m("target", vec![s.get("self")?.attr("device_id")?, v(false)])?;
    }
    if (!s.get("attempt")?.is(none()) && s.get("directives")?.truth()?) {
        // музыка уходит сразу, «Включила» — только после доказанного запуска
        let _ = io
            .wait(s.get("self")?.m(
                "_confirm_playback",
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("directives")?,
                    s.get("attempt")?,
                ],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    let _ = io
        .wait(s.get("self")?.attr("_speak_sentences")?.kw(
            vec![
                s.get("ref")?,
                s.get("request_id")?,
                s.get("seq")?,
                s.get("_aiter")?.call(vec![{
                    if s.get("speech")?.truth()? {
                        list(vec![s.get("speech")?])?
                    } else {
                        list(vec![])?
                    }
                }])?,
                s.get("directives")?,
            ],
            vec![("listen_on_question", {
                let value = s.get("bool")?.call(vec![s.get("speech")?])?;
                if !value.truth()? {
                    value
                } else {
                    s.get("speech")?
                        .m("rstrip", vec![])?
                        .m("endswith", vec![v("?")])?
                }
            })],
        )?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_ask_song(s: Scope, io: Events) -> Body {
    {
        let value = tuple(vec![
            s.get("self")?.attr("session_id")?,
            op(
                "add",
                vec![s.get("time")?.m("monotonic", vec![])?, v(60i64)],
            )?,
            s.get("tracks")?,
            s.get("explicit")?,
        ])?;
        s.get("self")?.field("_song_offer", value)?;
    }
    s.set(
        "options",
        v("; ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("enumerate")?.call(vec![s.get("tracks")?, v(1i64)])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        {
                            let [part0, part1] = item?.unpack()?;
                            s.set("i", part0)?;
                            s.set("t", part1)?;
                        }
                        io.emit(combine(vec![
                            format_field(s.get("i")?, "", v(""))?,
                            v(": "),
                            format_field(
                                s.get("say_track")?
                                    .call(vec![s.get("t")?])?
                                    .m("rstrip", vec![v(".")])?,
                                "",
                                v(""),
                            )?,
                        ])?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?,
    )?;

    s.set("prompt", {
        if s.get("explicit")?.truth()? {
            v("Скажи «включи» и номер. ")
        } else {
            v("")
        }
    })?;

    let _ = io
        .wait(s.get("self")?.attr("_speak_sentences")?.kw(
            vec![
                s.get("ref")?,
                s.get("request_id")?,
                s.get("seq")?,
                s.get("_aiter")?.call(vec![list(vec![combine(vec![
                    v("Нашла несколько песен: "),
                    format_field(s.get("options")?, "", v(""))?,
                    v(". "),
                    format_field(s.get("prompt")?, "", v(""))?,
                    v("Какую включить?"),
                ])?])?])?,
                list(vec![])?,
            ],
            vec![("listen_on_question", v(false)), ("force_listen", v(true))],
        )?)
        .await?;
    Ok(Flow::Next)
}

fn handle_uniproxysession_song_selection(s: Scope) -> Body {
    // Parse a single ordinal. Do not sum two numbers or treat a question as confirmation.
    if s.get("media_choices")?
        .m("uncertain", vec![s.get("text")?])?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "answer",
        s.get("emby")?
            .m("normal", vec![s.get("text")?])?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    if (s.get("explicit")?.truth()?
        && !(s
            .get("re")?
            .m(
                "match",
                vec![v("^(?:включи|поставь|запусти) "), s.get("answer")?],
            )?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    s.set("ordinal", s.get("re")?.m("fullmatch",vec![v("(?:(?:включи|поставь|запусти|выбери|давай) )?(?:номер |вариант )?(\\w+)(?: песню| трек| вариант)?(?: давай)?"),s.get("answer")?])?)?;

    if s.get("ordinal")?.truth()? {
        s.set(
            "number",
            s.get("emby")?
                .m("spoken_numbers", vec![s.get("ordinal")?.at(v(1i64))?])?,
        )?;

        if (s
            .get("re")?
            .m("fullmatch", vec![v("[1-9]"), s.get("number")?])?
            .truth()?
            && op(
                "le",
                vec![
                    s.get("int")?.call(vec![s.get("number")?])?,
                    s.get("len")?.call(vec![s.get("tracks")?])?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("tracks")?.at(op(
                "sub",
                vec![s.get("int")?.call(vec![s.get("number")?])?, v(1i64)],
            )?)?));
        }
    }
    s.set(
        "artist",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:включи|поставь|запусти|выбери|давай) "),
                v(""),
                s.get("answer")?,
            ],
        )?,
    )?;

    s.set("matches", {
        let source = s.get("tracks")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("t", item?)?;
            if !(s.get("t")?.attr("artists")?.truth()?
                && op(
                    "eq",
                    vec![
                        s.get("emby")?
                            .m("normal", vec![s.get("t")?.attr("artists")?])?,
                        s.get("artist")?,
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

    return Ok(Flow::Return({
        if op(
            "eq",
            vec![s.get("len")?.call(vec![s.get("matches")?])?, v(1i64)],
        )?
        .truth()?
        {
            s.get("matches")?.at(v(0i64))?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

// End this exchange without speaking, resuming listening or pausing a player.
async fn handle_uniproxysession_end_speech(s: Scope, io: Events) -> Body {
    s.set("cli_send", s.import("station_cli", 1, "send")?)?;
    let _ = io.wait(s.get("self")?.m("cancel_dialog", vec![])?).await?;
    s.set(
        "assistant",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("assistant"), none()])?,
    )?;

    if s.get("assistant")?.truth()? {
        let _ = s
            .get("assistant")?
            .m("stop", vec![s.get("self")?.attr("device_id")?])?;
    }
    let _ = io.wait(s.get("cli_send")?.call(vec![v("cancel")])?).await?;
    Ok(Flow::Next)
}

fn handle_uniproxysession_remember_command(s: Scope) -> Body {
    // Record before the first await in the actual handler. A replay may
    // arrive while an adapter is still waiting for the device.
    if !(s
        .get("hasattr")?
        .call(vec![s.get("self")?, v("_command_receipts")])?
        .truth()?)
    {
        {
            let value = {
                if s.get("core")?.truth()? {
                    s.get("core")?.m("Receipts", vec![])?
                } else {
                    s.get("deque")?.kw(vec![], vec![("maxlen", v(64i64))])?
                }
            };
            s.get("self")?.field("_command_receipts", value)?;
        }
    }
    if s.get("core")?.truth()? {
        let _ = s.get("self")?.attr("_command_receipts")?.m(
            "remember",
            vec![s.get("self")?.attr("session_id")?, {
                let source = s.get("events")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("key", item?)?;
                    if !(s.get("key")?.truth()?) {
                        continue;
                    }
                    out.m("append", vec![s.get("key")?])?;
                }
                out
            }],
        )?;
    } else {
        let _ = s.get("self")?.attr("_command_receipts")?.m(
            "extend",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("events")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("key", item?)?;
                        if !(s.get("key")?.truth()?) {
                            continue;
                        }
                        io.emit(tuple(vec![
                            s.get("self")?.attr("session_id")?,
                            s.get("key")?,
                        ])?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?;
    }
    Ok(Flow::Next)
}

fn handle_uniproxysession_answer_take_offer(s: Scope) -> Body {
    s.set(
        "offer",
        s.get("getattr")?
            .call(vec![s.get("self")?, s.get("name")?, none()])?,
    )?;

    let _ = s
        .get("setattr")?
        .call(vec![s.get("self")?, s.get("name")?, none()])?;
    if (s.get("offer")?.truth()?
        && op(
            "eq",
            vec![
                s.get("offer")?.at(v(0i64))?,
                s.get("self")?.attr("session_id")?,
            ],
        )?
        .truth()?
        && op(
            "lt",
            vec![
                s.get("time")?.m("monotonic", vec![])?,
                s.get("offer")?.at(v(1i64))?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(s.get("offer")?));
    }
    Ok(Flow::Return(none()))
}

async fn handle_uniproxysession_answer(s: Scope, io: Events) -> Body {
    s.set(
        "assistant",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("assistant"), none()])?,
    )?;

    s.set("event_id", {
        let value = s.get("ref")?;
        if value.truth()? {
            value
        } else {
            s.get("request_id")?
        }
    })?;

    s.set(
        "receipts",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_command_receipts"), none()])?,
    )?;

    if (s.get("receipts")?.truth()?
        && s.get("event_id")?.truth()?
        && s.get("receipts")?.has(tuple(vec![
            s.get("self")?.attr("session_id")?,
            s.get("event_id")?,
        ])?)?)
    {
        let _ = io
            .wait(s.get("self")?.m(
                "_speak_sentences",
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![list(vec![])?])?,
                    list(vec![])?,
                    v(false),
                ],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    // A proposal belongs to one turn on this connection only. A newer
    // input or cancellation also invalidates a prediction still in flight.
    {
        let value = s.get("object")?.call(vec![])?;
        s.set("turn", value.clone())?;
        {
            let value = value.clone();
            s.get("self")?.field("_command_turn", value)?;
        }
    }
    s.set(
        "cleaning",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_cleaning_offer"), none()])?,
    )?;

    {
        let value = none();
        s.get("self")?.field("_cleaning_offer", value)?;
    }
    s.set(
        "search",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_search_offer"), none()])?,
    )?;

    if (s.get("search")?.truth()?
        && !(op(
            "eq",
            vec![
                s.get("search")?.at(v(0i64))?,
                s.get("self")?.attr("session_id")?,
            ],
        )?
        .truth()?
            && op(
                "lt",
                vec![
                    s.get("time")?.m("monotonic", vec![])?,
                    s.get("search")?.at(v(1i64))?,
                ],
            )?
            .truth()?))
    {
        {
            let value = none();
            s.get("self")?.field("_search_offer", value)?;
        }
        s.set("search", none())?;
    }
    s.set(
        "offer",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_command_offer"), none()])?,
    )?;

    if (s.get("offer")?.truth()?
        && !(op(
            "eq",
            vec![
                s.get("offer")?.at(v(0i64))?,
                s.get("self")?.attr("session_id")?,
            ],
        )?
        .truth()?
            && op(
                "lt",
                vec![
                    s.get("time")?.m("monotonic", vec![])?,
                    s.get("offer")?.at(v(1i64))?,
                ],
            )?
            .truth()?))
    {
        {
            let value = none();
            s.get("self")?.field("_command_offer", value)?;
        }
        s.set("offer", none())?;
    }
    if s.get("assistant")?.truth()? {
        s.set(
            "notification",
            io.wait(s.get("assistant")?.m(
                "notification",
                vec![
                    s.get("self")?.attr("device_id")?,
                    s.get("text")?,
                    s.get("ref")?,
                    s.get("request_id")?,
                ],
            )?)
            .await?,
        )?;

        if !s.get("notification")?.is(none()) {
            let _ = io
                .wait(s.get("self")?.m(
                    "_speak_sentences",
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?.call(vec![{
                            if s.get("notification")?.attr("text")?.truth()? {
                                list(vec![s.get("notification")?.attr("text")?])?
                            } else {
                                list(vec![])?
                            }
                        }])?,
                        list(vec![])?,
                        v(false),
                    ],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
    }
    s.set(
        "text",
        s.get("strip_wake_word")?.call(vec![s.get("text")?])?,
    )?;

    s.set(
        "store",
        s.get("getattr")?
            .call(vec![s.get("assistant")?, v("store"), none()])?,
    )?;

    s.set("ctx", {
        if s.get("store")?.truth()? {
            s.get("release_unrelated")?.call(vec![
                s.get("store")?,
                s.get("self")?.attr("device_id")?,
                s.get("text")?,
                s.get("self")?.attr("session_id")?,
            ])?
        } else {
            dict(vec![])?
        }
    })?;

    if (s.get("ctx")?.m("get", vec![v("work_draft")])?.truth()?
        && op(
            "eq",
            vec![
                s.get("ctx")?.m("get", vec![v("dialog")])?,
                s.get("self")?.attr("session_id")?,
            ],
        )?
        .truth()?)
    {
        s.set(
            "continues_draft",
            s.import("task_dialogue", 1, "continues_draft")?,
        )?;
        if !(s
            .get("continues_draft")?
            .call(vec![s.get("text")?])?
            .truth()?)
        {
            // Leaving this thread disarms its approval even if media or search
            // handles the next question before the ordinary task router.
            let _ = s
                .get("store")?
                .m("set_context", vec![s.get("self")?.attr("device_id")?])?;
            s.set("ctx", dict(vec![])?)?;
        }
    }
    // GigaAM can spell the standalone command in Latin letters. Never
    // substitute inside a title, question or dictated sentence.
    if (s
        .get("re")?
        .m(
            "fullmatch",
            vec![
                v("stop[.!]?"),
                s.get("text")?.m("strip", vec![])?,
                s.get("re")?.attr("I")?,
            ],
        )?
        .truth()?
        && !(tuple(vec![v("note_text"), v("schedule_label")])?
            .has(s.get("ctx")?.m("get", vec![v("pending")])?)?))
    {
        s.set("text", v("Стоп"))?;
    }
    // Handle explicit silence before questions, player routing and free chat.
    // Bare «стоп» still controls playback outside a conversation.
    if (s
        .get("intents")?
        .m("is_end_dialog", vec![s.get("text")?])?
        .truth()?
        && !(s
            .get("re")?
            .m(
                "fullmatch",
                vec![
                    v("stop[.!]?"),
                    s.get("text")?.m("strip", vec![])?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?))
    {
        if !(s
            .get("media_choices")?
            .m("stop_reply", vec![s.get("text")?])?
            .truth()?)
        {
            let _ = io.wait(s.get("self")?.m("_end_speech", vec![])?).await?;
            return Ok(Flow::Return(none()));
        }
    }
    if !(s.get("text")?.m("strip", vec![])?.truth()?) {
        let _ = io
            .wait(s.get("self")?.m(
                "send_json",
                vec![s.get("P")?.attr("vins_response")?.kw(
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("self")?.attr("session_id")?,
                        s.get("seq")?,
                        v(""),
                    ],
                    vec![("speech", v(""))],
                )?],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    // An empty transcript did not answer a search prompt. Any actual
    // utterance consumes it, even a local reply that exits this method early.
    {
        let value = none();
        s.get("self")?.field("_search_offer", value)?;
    }
    if !(s
        .get("hasattr")?
        .call(vec![s.get("self")?, v("_answer_users")])?
        .truth()?)
    {
        {
            let value = dict(vec![])?;
            s.get("self")?.field("_answer_users", value)?;
        }
    }
    {
        let value = s.get("text")?;
        s.get("self")?
            .attr("_answer_users")?
            .put(tuple(vec![s.get("ref")?, s.get("request_id")?])?, value)?;
    }
    // A reply belongs to one question in this conversation. Consume it before any await.
    s.set(
        "take_offer",
        s.get("_make_UniproxySession__answer_take_offer")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "title",
        s.get("take_offer")?.call(vec![v("_media_domain_offer")])?,
    )?;

    s.set(
        "player",
        s.get("take_offer")?.call(vec![v("_player_offer")])?,
    )?;

    s.set("timer", s.get("take_offer")?.call(vec![v("_timer_offer")])?)?;

    s.set("songs", s.get("take_offer")?.call(vec![v("_song_offer")])?)?;

    s.set(
        "track_offer",
        s.get("take_offer")?.call(vec![v("_track_offer")])?,
    )?;

    s.set(
        "media_offer",
        s.get("bool")?.call(vec![{
            let value = s.get("title")?;
            if value.truth()? {
                value
            } else {
                {
                    let value = s.get("player")?;
                    if value.truth()? {
                        value
                    } else {
                        {
                            let value = s.get("songs")?;
                            if value.truth()? {
                                value
                            } else {
                                s.get("track_offer")?
                            }
                        }
                    }
                }
            }
        }])?,
    )?;

    if (s.get("cleaning")?.truth()?
        && !(s.get("media_offer")?.truth()?
            || s.get("timer")?.truth()?
            || s.get("offer")?.truth()?)
        && op(
            "eq",
            vec![
                s.get("cleaning")?.at(v(0i64))?,
                s.get("self")?.attr("session_id")?,
            ],
        )?
        .truth()?
        && op(
            "lt",
            vec![
                s.get("time")?.m("monotonic", vec![])?,
                s.get("cleaning")?.at(v(1i64))?,
            ],
        )?
        .truth()?
        && s.get("assistant")?.truth()?
        && !(s.get("ctx")?.m("get", vec![v("pending")])?.truth()?))
    {
        s.set("text", {
            let value = s
                .get("next_room")?
                .call(vec![s.get("text")?, s.get("cleaning")?.at(v(2i64))?])?;
            if value.truth()? {
                value
            } else {
                s.get("text")?
            }
        })?;
    }
    if (s.get("offer")?.truth()?
        && (s.get("ctx")?.m("get", vec![v("memory_focus")])?.truth()? || {
            let value = s.get("ctx")?.m("get", vec![v("pending")])?;
            if value.truth()? { value } else { v("") }
        }
        .m("startswith", vec![v("memory_")])?
        .truth()?))
    {
        {
            let value = none();
            {
                let value = value.clone();
                s.get("self")?.field("_command_offer", value)?;
            }
            s.set("offer", value.clone())?;
        }
    }
    if (s.get("offer")?.truth()? && !(s.get("media_offer")?.truth()? || s.get("timer")?.truth()?)) {
        {
            let [part0, part1, part2, part3] = s.get("offer")?.unpack()?;
            s.set("session", part0)?;
            s.set("expires", part1)?;
            s.set("source_event", part2)?;
            s.set("plan", part3)?;
        }
        s.set(
            "yes",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("(?:да|подтверждаю|да[ ,]+(?:выполни|давай))[.!]?"),
                    s.get("text")?.m("strip", vec![])?,
                    s.get("re")?.attr("I")?,
                ],
            )?,
        )?;

        s.set(
            "no",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("(?:нет|отмена|не надо|не делай|отмени)[.!]?"),
                    s.get("text")?.m("strip", vec![])?,
                    s.get("re")?.attr("I")?,
                ],
            )?,
        )?;

        if (s.get("yes")?.truth()? || s.get("no")?.truth()?) {
            if (s.get("yes")?.truth()?
                && s.get("event_id")?.truth()?
                && s.get("turn")?.is(s.get("self")?.attr("_command_turn")?)
                && op(
                    "eq",
                    vec![s.get("session")?, s.get("self")?.attr("session_id")?],
                )?
                .truth()?
                && op(
                    "lt",
                    vec![s.get("time")?.m("monotonic", vec![])?, s.get("expires")?],
                )?
                .truth()?
                && op("ne", vec![s.get("event_id")?, s.get("source_event")?])?.truth()?
                && op(
                    "eq",
                    vec![
                        s.get("command_plan")?.m(
                            "bind",
                            vec![
                                s.get("assistant")?,
                                s.get("self")?.attr("device_id")?,
                                s.get("plan")?,
                            ],
                        )?,
                        s.get("plan")?,
                    ],
                )?
                .truth()?)
            {
                {
                    let value = none();
                    s.get("self")?.field("_command_offer", value)?;
                }
                let _ = s.get("self")?.m(
                    "_remember_command",
                    vec![s.get("source_event")?, s.get("event_id")?],
                )?;
                return Ok(Flow::Return(
                    io.wait(s.get("self")?.attr("_dispatch")?.kw(
                        vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("plan")?.attr("command")?,
                            none(),
                        ],
                        vec![("resolved", v(true))],
                    )?)
                    .await?,
                ));
            }
            if s.get("no")?.truth()? {
                {
                    let value = none();
                    s.get("self")?.field("_command_offer", value)?;
                }
                let _ = io
                    .wait(s.get("self")?.m(
                        "_speak_sentences",
                        vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                s.get("_aiter")?
                                    .call(vec![list(vec![v("Ничего не меняю.")])?])?,
                                list(vec![])?,
                                v(false),
                            ],
                    )?)
                    .await?;
            } else {
                let _ = io
                    .wait(s.get("self")?.m(
                        "_speak_sentences",
                        vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                s.get("_aiter")?
                                    .call(vec![list(vec![v("Сейчас не могу это выполнить.")])?])?,
                                list(vec![])?,
                                v(false),
                            ],
                    )?)
                    .await?;
            }
            return Ok(Flow::Return(none()));
        }
        // A new topic cannot leave a previous household confirmation
        // armed for the answer to a different question.
        {
            let value = none();
            {
                let value = value.clone();
                s.get("self")?.field("_command_offer", value)?;
            }
            s.set("offer", value.clone())?;
        }
    }
    if s.get("media_choices")?
        .m("stop_reply", vec![s.get("text")?])?
        .truth()?
    {
        s.set("stopped", {
            if s.get("assistant")?.truth()? {
                s.get("assistant")?.m(
                    "stop_pending_choice",
                    vec![
                        s.get("self")?.attr("device_id")?,
                        s.get("self")?.attr("session_id")?,
                        s.get("media_offer")?,
                    ],
                )?
            } else {
                s.get("media_offer")?
            }
        })?;

        s.set("talking", {
            let value = s.get("assistant")?;
            if !value.truth()? {
                value
            } else {
                s.get("assistant")?
                    .m("conversational", vec![s.get("self")?.attr("device_id")?])?
            }
        })?;

        s.set("_state", {
            let value = {
                let value = s.get("getattr")?.call(vec![
                    s.get("self")?.attr("svc")?.attr("music")?,
                    v("player_states"),
                    none(),
                ])?;
                if value.truth()? { value } else { dict(vec![])? }
            }
            .m("get", vec![s.get("self")?.attr("device_id")?])?;
            if value.truth()? { value } else { dict(vec![])? }
        })?;

        s.set(
            "_playing",
            op(
                "eq",
                vec![
                    s.get("_state")?.m("get", vec![v("PlayerState")])?,
                    v("Playing"),
                ],
            )?,
        )?;

        s.set(
            "_emby",
            s.get("getattr")?
                .call(vec![s.get("self")?.attr("svc")?, v("emby"), none()])?,
        )?;

        s.set(
            "_tv_active",
            s.get("bool")?.call(vec![{
                let value = s.get("_emby")?;
                if !value.truth()? {
                    value
                } else {
                    s.get("_emby")?
                        .m("active_for", vec![s.get("self")?.attr("device_id")?])?
                }
            }])?,
        )?;

        if (s.get("stopped")?.truth()?
            || s.get("talking")?.truth()?
            || (!(s.get("_playing")?.truth()?) && !(s.get("_tv_active")?.truth()?)))
        {
            let _ = s
                .get("self")?
                .attr("_clear_offers")?
                .kw(vec![], vec![("cancel", v(true))])?;
            if s.get("talking")?.truth()? {
                let _ = s
                    .get("assistant")?
                    .m("stop", vec![s.get("self")?.attr("device_id")?])?;
            }
            let _ = io
                .wait(s.get("self")?.m(
                    "_speak_sentences",
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?.call(vec![list(vec![])?])?,
                        list(vec![])?,
                        v(false),
                    ],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
    }
    if (s.get("media_offer")?.truth()?
        && s.get("media_cancel")?.call(vec![s.get("text")?])?.truth()?)
    {
        let _ = s.get("self")?.m("_clear_offers", vec![])?;
        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?
                            .call(vec![list(vec![v("Хорошо, ничего не меняю.")])?])?,
                        list(vec![])?,
                    ],
                vec![("listen_on_question", v(false))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    // A quoted fact or an answer about a previous discussion is data. Resolve
    // it before generic media searches, command splitting or device inference.
    if (s.get("assistant")?.truth()?
        && s.get("hasattr")?
            .call(vec![
                s.get("type")?.call(vec![s.get("assistant")?])?,
                v("memory_turn"),
            ])?
            .truth()?)
    {
        s.set("thread", s.get("self")?.m("_thread", vec![])?)?;

        s.set(
            "blocked",
            s.get("bool")?.call(vec![{
                let value = s.get("timer")?;
                if value.truth()? {
                    value
                } else {
                    {
                        let value = s.get("media_offer")?;
                        if value.truth()? {
                            value
                        } else {
                            {
                                let value = s.get("offer")?;
                                if value.truth()? {
                                    value
                                } else {
                                    {
                                        let value =
                                            s.get("ctx")?.m("get", vec![v("work_draft")])?;
                                        if value.truth()? {
                                            value
                                        } else {
                                            s.get("assistant")?
                                                .attr("ringing")?
                                                .m("get", vec![s.get("self")?.attr("device_id")?])?
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }])?,
        )?;

        s.set(
            "action",
            s.get("thread")?.attr("route")?.kw(
                vec![s.get("assistant")?, s.get("text")?, s.get("ctx")?],
                vec![("blocked", {
                    let value = s.get("blocked")?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("bool")?
                            .call(vec![s.get("ctx")?.m("get", vec![v("pending")])?])?
                    }
                })],
            )?,
        )?;

        if s.get("action")?.truth()? {
            if s.get("action")?.attr("style")?.truth()? {
                return Ok(Flow::Return(
                    io.wait(s.get("self")?.m(
                        "_conversation",
                        vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("text")?,
                            s.get("action")?,
                        ],
                    )?)
                    .await?,
                ));
            }
            let _ = s
                .get("self")?
                .m("_remember_command", vec![s.get("event_id")?])?;
            let _ = s.get("self")?.attr("_answer_users")?.m(
                "pop",
                vec![tuple(vec![s.get("ref")?, s.get("request_id")?])?, none()],
            )?;
            let _ = io
                .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                    vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("_aiter")?
                                .call(vec![list(vec![s.get("action")?.attr("reply")?])?])?,
                            list(vec![])?,
                            v(false),
                        ],
                    vec![("force_listen", s.get("action")?.attr("listen")?)],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        if (!(s.get("blocked")?.truth()?)
            && !(s.get("ctx")?.m("get", vec![v("pending")])?.truth()?)
            && !(s.get("search")?.truth()?)
            && !(s
                .get("is_memory_write")?
                .call(vec![s.get("text")?, s.get("ctx")?])?
                .truth()?))
        {
            s.set(
                "entries",
                s.get("observations")?
                    .call(vec![s.get("thread")?, s.get("text")?])?,
            )?;

            if (s.get("entries")?.truth()?
                || s.get("personal_drink_question")?
                    .call(vec![
                        s.get("assistant")?,
                        s.get("self")?.attr("device_id")?,
                        s.get("text")?,
                    ])?
                    .truth()?)
            {
                return Ok(Flow::Return(
                    io.wait(s.get("self")?.attr("_conversation")?.kw(
                        vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("text")?,
                        ],
                        vec![("entries", s.get("entries")?)],
                    )?)
                    .await?,
                ));
            }
        }
        {
            let value = v(false);
            s.get("thread")?.field("current", value)?;
        }
        if !(s.get("blocked")?.truth()?) {
            s.set(
                "answer",
                io.wait(s.get("assistant")?.m(
                    "memory_turn",
                    vec![
                        s.get("self")?.attr("device_id")?,
                        s.get("text")?,
                        s.get("ctx")?,
                        s.get("self")?.attr("session_id")?,
                    ],
                )?)
                .await?,
            )?;

            if !s.get("answer")?.is(none()) {
                let _ = s.get("thread")?.m("clear", vec![])?;
                let _ = s
                    .get("self")?
                    .m("_remember_command", vec![s.get("event_id")?])?;
                let _ = io
                    .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                        vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                s.get("_aiter")?
                                    .call(vec![list(vec![s.get("answer")?.attr("text")?])?])?,
                                list(vec![])?,
                                v(false),
                            ],
                        vec![("force_listen", {
                            let value = s.get("answer")?.attr("listen")?;
                            if value.truth()? {
                                value
                            } else {
                                {
                                    let value = s.get("assistant")?.m(
                                        "conversational",
                                        vec![s.get("self")?.attr("device_id")?],
                                    )?;
                                    if value.truth()? {
                                        value
                                    } else {
                                        op(
                                            "eq",
                                            vec![
                                                s.get("store")?
                                                    .m(
                                                        "context",
                                                        vec![s.get("self")?.attr("device_id")?],
                                                    )?
                                                    .m("get", vec![v("pending")])?,
                                                v("memory_fresh"),
                                            ],
                                        )?
                                    }
                                }
                            }
                        })],
                    )?)
                    .await?;
                return Ok(Flow::Return(none()));
            }
            if (s.get("ctx")?.m("get", vec![v("memory_focus")])?.truth()?
                && op(
                    "eq",
                    vec![
                        s.get("ctx")?.m("get", vec![v("dialog")])?,
                        s.get("self")?.attr("session_id")?,
                    ],
                )?
                .truth()?)
            {
                let _ = s
                    .get("store")?
                    .m("set_context", vec![s.get("self")?.attr("device_id")?])?;
                s.set("ctx", dict(vec![])?)?;
            }
        }
    }
    if (!(s.get("timer")?.truth()? || s.get("media_offer")?.truth()?)
        && s.get("webtools")?
            .m(
                "prefer_search",
                vec![
                    s.get("assistant")?,
                    s.get("self")?.attr("device_id")?,
                    s.get("text")?,
                ],
            )?
            .truth()?)
    {
        if !(s
            .get("webtools")?
            .m("_search_plan", vec![s.get("text")?])?
            .at(v(1i64))?
            .truth()?)
        {
            {
                let value = tuple(vec![
                    s.get("self")?.attr("session_id")?,
                    op(
                        "add",
                        vec![s.get("time")?.m("monotonic", vec![])?, v(30i64)],
                    )?,
                ])?;
                s.get("self")?.field("_search_offer", value)?;
            }
            let _ = io
                .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                    vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("_aiter")?
                                .call(vec![list(vec![v("Что поискать в интернете?")])?])?,
                            list(vec![])?,
                            v(true),
                        ],
                    vec![("force_listen", v(true))],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(
            io.wait(s.get("self")?.m(
                "_conversation",
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("text")?,
                ],
            )?)
            .await?,
        ));
    }
    if (s.get("title")?.truth()? || s.get("player")?.truth()?) {
        s.set(
            "domain",
            s.get("media_reply")?.kw(
                vec![s.get("text")?],
                vec![("players", s.get("bool")?.call(vec![s.get("player")?])?)],
            )?,
        )?;

        if (s
            .get("media_choices")?
            .m("repeat", vec![s.get("text")?])?
            .truth()?
            || (s.get("domain")?.truth()?
                && s.get("media_choices")?
                    .m("uncertain", vec![s.get("text")?])?
                    .truth()?))
        {
            // Repeat the same choice without extending its deadline or touching either player.
            {
                let [part0, part1] = tuple(vec![s.get("title")?, s.get("player")?])?.unpack()?;
                {
                    let value = part0;
                    s.get("self")?.field("_media_domain_offer", value)?;
                }
                {
                    let value = part1;
                    s.get("self")?.field("_player_offer", value)?;
                }
            }
            s.set("prompt", {
                if s.get("player")?.truth()? {
                    v("Музыку или телевизор?")
                } else {
                    v("Что включить: фильм или музыку?")
                }
            })?;

            let _ = io
                .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?.call(vec![list(vec![s.get("prompt")?])?])?,
                        list(vec![])?,
                        v(false),
                    ],
                    vec![("force_listen", v(true))],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        if (s.get("player")?.truth()?
            && op("eq", vec![s.get("player")?.at(v(2i64))?, v("seek")])?.truth()?)
        {
            if op("eq", vec![s.get("domain")?, v("music")])?.truth()? {
                s.set("current", {
                    let value = s
                        .get("getattr")?
                        .call(vec![s.get("self")?, v("_last_player_state"), dict(vec![])?])?
                        .m("get", vec![v("CurrentlyPlaying")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                })?;

                if (!(s.get("self")?.m("_playing_now", vec![])?.truth()?)
                    || op(
                        "ne",
                        vec![
                            s.get("str")?.call(vec![{
                                let value = s.get("current")?.m("get", vec![v("StreamId")])?;
                                if value.truth()? { value } else { v("") }
                            }])?,
                            s.get("player")?.at(v(4i64))?,
                        ],
                    )?
                    .truth()?)
                {
                    let _ = io
                        .wait(s.get("self")?.m(
                            "_speak_sentences",
                            vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                s.get("_aiter")?.call(vec![list(vec![v(
                                    "Трек уже сменился или остановлен. Не перематываю.",
                                )])?])?,
                                list(vec![])?,
                                v(false),
                            ],
                        )?)
                        .await?;
                    return Ok(Flow::Return(none()));
                }
                return Ok(Flow::Return(
                    io.wait(s.get("self")?.m(
                        "_answer_music",
                        vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            tuple(vec![
                                v("seek"),
                                s.get("str")?.call(vec![s.get("player")?.at(v(3i64))?])?,
                            ])?,
                        ],
                    )?)
                    .await?,
                ));
            }
            if op("eq", vec![s.get("domain")?, v("video")])?.truth()? {
                s.set("direction", {
                    if op("lt", vec![s.get("player")?.at(v(3i64))?, v(0i64)])?.truth()? {
                        v("назад")
                    } else {
                        v("вперед")
                    }
                })?;

                s.set(
                    "text",
                    combine(vec![
                        v("перемотай фильм на "),
                        format_field(
                            s.get("abs")?.call(vec![s.get("player")?.at(v(3i64))?])?,
                            "",
                            v(""),
                        )?,
                        v(" секунд "),
                        format_field(s.get("direction")?, "", v(""))?,
                    ])?,
                )?;
            }
        } else {
            if s.get("player")?.truth()? {
                if op("eq", vec![s.get("domain")?, v("video")])?.truth()? {
                    s.set(
                        "text",
                        dict(vec![
                            (v("pause"), v("пауза на телевизоре")),
                            (v("resume"), v("продолжи на телевизоре")),
                            (v("next"), v("дальше на телевизоре")),
                            (v("back"), v("назад на телевизоре")),
                        ])?
                        .m(
                            "get",
                            vec![s.get("player")?.at(v(2i64))?, v("продолжи на телевизоре")],
                        )?,
                    )?;
                } else {
                    if op("eq", vec![s.get("domain")?, v("music")])?.truth()? {
                        s.set(
                            "text",
                            dict(vec![
                                (v("pause"), v("останови музыку")),
                                (v("resume"), v("продолжи музыку")),
                                (v("next"), v("музыку дальше")),
                                (v("back"), v("предыдущий трек")),
                                (v("prev"), v("предыдущий трек")),
                            ])?
                            .m(
                                "get",
                                vec![s.get("player")?.at(v(2i64))?, v("продолжи музыку")],
                            )?,
                        )?;
                    }
                }
            } else {
                if op("eq", vec![s.get("domain")?, v("video")])?.truth()? {
                    s.set(
                        "text",
                        combine(vec![
                            v("включи видео "),
                            format_field(s.get("title")?.at(v(2i64))?, "", v(""))?,
                        ])?,
                    )?;
                } else {
                    if op("eq", vec![s.get("domain")?, v("music")])?.truth()? {
                        s.set(
                            "text",
                            combine(vec![
                                v("включи песню "),
                                format_field(s.get("title")?.at(v(2i64))?, "", v(""))?,
                            ])?,
                        )?;
                    }
                }
            }
        }
    }
    if (s.get("timer")?.truth()?
        && s.get("media_choices")?
            .m("repeat", vec![s.get("text")?])?
            .truth()?)
    {
        {
            let value = s.get("timer")?;
            s.get("self")?.field("_timer_offer", value)?;
        }
        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?
                            .call(vec![list(vec![v("На какое время поставить таймер?")])?])?,
                        list(vec![])?,
                    ],
                vec![("listen_on_question", v(false)), ("force_listen", v(true))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    // A dictated note can itself contain a command. Keep the original phrasing
    // until the assistant decides whether it is an answer or a new request.
    s.set("dictating", {
        let value = v(tuple(vec![v("note_text"), v("schedule_label")])?
            .has(s.get("ctx")?.m("get", vec![v("pending")])?)?);
        if !value.truth()? {
            value
        } else {
            op(
                "eq",
                vec![
                    s.get("ctx")?.m("get", vec![v("dialog")])?,
                    s.get("self")?.attr("session_id")?,
                ],
            )?
        }
    })?;

    if (s.get("store")?.truth()?
        && !(s.get("media_offer")?.truth()?
            || s.get("timer")?.truth()?
            || s.get("getattr")?
                .call(vec![s.get("assistant")?, v("ringing"), dict(vec![])?])?
                .m("get", vec![s.get("self")?.attr("device_id")?])?
                .truth()?))
    {
        if (!(s.get("dictating")?.truth()?)
            && !(s.get("ctx")?.m("get", vec![v("pending")])?.truth()?))
        {
            s.set("taskboard", s.import("", 1, "taskboard")?)?;
            s.set(
                "reply",
                io.wait(s.get("taskboard")?.m(
                    "voice",
                    vec![
                        s.get("assistant")?,
                        s.get("self")?.attr("device_id")?,
                        s.get("text")?,
                        s.get("self")?.attr("session_id")?,
                    ],
                )?)
                .await?,
            )?;

            if !s.get("reply")?.is(none()) {
                let _ = s
                    .get("self")?
                    .m("_remember_command", vec![s.get("event_id")?])?;
                let _ = io
                    .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                        vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("_aiter")?.call(vec![list(vec![s.get("reply")?])?])?,
                            list(vec![])?,
                            v(false),
                        ],
                        vec![("force_listen", v(true))],
                    )?)
                    .await?;
                return Ok(Flow::Return(none()));
            }
        }
        s.set(
            "batch",
            s.get("command_chain")?.m(
                "parse",
                vec![
                    s.get("text")?,
                    s.get("self")?
                        .attr("cfg")?
                        .attr("device")?
                        .attr("timezone")?,
                ],
            )?,
        )?;

        if (s.get("batch")?.truth()? && s.get("dictating")?.truth()?) {
            let _ = s
                .get("self")?
                .m("_remember_command", vec![s.get("event_id")?])?;
            s.set(
                "reply",
                s.get("assistant")?.m(
                    "dictated_chain",
                    vec![
                        s.get("self")?.attr("device_id")?,
                        s.get("text")?,
                        s.get("ctx")?,
                        s.get("self")?.attr("session_id")?,
                    ],
                )?,
            )?;

            let _ = io
                .wait(s.get("self")?.m(
                    "_speak_sentences",
                    vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("_aiter")?
                                .call(vec![list(vec![s.get("reply")?.attr("text")?])?])?,
                            list(vec![])?,
                            v(false),
                        ],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        if (s.get("batch")?.truth()? && !(s.get("ctx")?.m("get", vec![v("pending")])?.truth()?)) {
            return Ok(Flow::Return(
                io.wait(s.get("self")?.m(
                    "_answer_chain",
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("batch")?,
                        s.get("turn")?,
                    ],
                )?)
                .await?,
            ));
        }
    }
    s.set(
        "interpreted",
        s.get("timer_reply")?.call(vec![
            s.get("interpret_voice")?.kw(
                vec![s.get("text")?],
                vec![("dictating", s.get("dictating")?)],
            )?,
            s.get("bool")?.call(vec![s.get("timer")?])?,
        ])?,
    )?;

    if s.get("interpreted")?.is(none()) {
        let _ = s.get("self")?.m("_clear_offers", vec![])?;
        {
            let value = tuple(vec![
                s.get("self")?.attr("session_id")?,
                op(
                    "add",
                    vec![s.get("time")?.m("monotonic", vec![])?, v(60i64)],
                )?,
            ])?;
            s.get("self")?.field("_timer_offer", value)?;
        }
        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?
                            .call(vec![list(vec![v("На какое время поставить таймер?")])?])?,
                        list(vec![])?,
                    ],
                vec![("listen_on_question", v(false)), ("force_listen", v(true))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    // Normalization can discard a question mark after «пожалуйста».
    // Keep uncertainty when selecting or changing a timer.
    s.set(
        "question",
        s.get("text")?
            .m("rstrip", vec![])?
            .m("endswith", vec![v("?")])?,
    )?;

    s.set("text", s.get("interpreted")?.attr("text")?)?;

    if (s.get("question")?.truth()?
        && !s.get("text")?.has(v("?"))?
        && s.get("assistant")?.truth()?
        && (s
            .get("re")?
            .m(
                "search",
                vec![
                    v("\\bтаймер\\w*\\b"),
                    s.get("text")?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?
            || op(
                "eq",
                vec![
                    s.get("ctx")?.m("get", vec![v("pending")])?,
                    v("timer_choice"),
                ],
            )?
            .truth()?))
    {
        s.set("text", op("iadd", vec![s.get("text")?, v("?")])?)?;
    }
    if (s.get("interpreted")?.attr("declined")?.truth()?
        || s.get("interpreted")?.attr("multiple_actions")?.truth()?)
    {
        let _ = s.get("self")?.m("_clear_offers", vec![])?;
        s.set("speech", {
            if s.get("interpreted")?.attr("declined")?.truth()? {
                v("Хорошо, ничего не меняю.")
            } else {
                v("Я услышала несколько действий. Какое выполнить первым?")
            }
        })?;

        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![list(vec![s.get("speech")?])?])?,
                    list(vec![])?,
                ],
                vec![(
                    "listen_on_question",
                    s.get("interpreted")?.attr("multiple_actions")?,
                )],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    s.set("track_command", none())?;

    if s.get("track_offer")?.truth()? {
        if (s
            .get("media_choices")?
            .m("repeat", vec![s.get("text")?])?
            .truth()?
            && op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("track_offer")?])?, v(4i64)],
            )?
            .truth()?)
        {
            {
                let value = s.get("track_offer")?;
                s.get("self")?.field("_track_offer", value)?;
            }
            let _ = io
                .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                    vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("_aiter")?
                                .call(vec![s.get("track_offer")?.at(v(4i64))?])?,
                            list(vec![])?,
                            v(false),
                        ],
                    vec![("force_listen", v(true))],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        // Spoken numbers are additive. Two partial recognitions must not select a different track.
        s.set(
            "words",
            s.get("emby")?
                .m("normal", vec![s.get("text")?])?
                .m("removesuffix", vec![v(" пожалуйста")])?
                .m("split", vec![])?,
        )?;

        s.set(
            "numbered",
            v(" ").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("words")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("token", item?)?;
                            io.emit(s.get("emby")?.m("spoken_numbers", vec![s.get("token")?])?)
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?,
        )?;

        s.set(
            "number",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("(?:(?:выбери|включи) )?(?:номер )?(\\d+(?: \\d+)*)(?: дорожку)?"),
                    s.get("numbered")?,
                ],
            )?,
        )?;

        if s.get("number")?.truth()? {
            if (s
                .get("media_choices")?
                .m("uncertain", vec![s.get("text")?])?
                .truth()?
                || !(s
                    .get("re")?
                    .m(
                        "fullmatch",
                        vec![v("[1-9]\\d?"), s.get("number")?.at(v(1i64))?],
                    )?
                    .truth()?))
            {
                {
                    let value = s.get("track_offer")?;
                    s.get("self")?.field("_track_offer", value)?;
                }
                let _ = io
                    .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                        vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                s.get("_aiter")?
                                    .call(vec![list(vec![v("Назови один номер дорожки.")])?])?,
                                list(vec![])?,
                                v(false),
                            ],
                        vec![("force_listen", v(true))],
                    )?)
                    .await?;
                return Ok(Flow::Return(none()));
            }
            s.set(
                "track_command",
                s.get("emby")?.attr("Command")?.kw(
                    vec![s.get("track_offer")?.at(v(2i64))?],
                    vec![
                        (
                            "value",
                            s.get("int")?.call(vec![s.get("number")?.at(v(1i64))?])?,
                        ),
                        ("item_id", s.get("track_offer")?.at(v(3i64))?),
                    ],
                )?,
            )?;
        } else {
            if (s
                .get("intents")?
                .m(
                    "route",
                    vec![
                        s.get("text")?,
                        s.get("self")?
                            .attr("cfg")?
                            .attr("device")?
                            .attr("timezone")?,
                    ],
                )?
                .is(none())
                && s.get("intents")?
                    .m("match_music", vec![s.get("text")?])?
                    .is(none())
                && s.get("emby")?
                    .attr("match")?
                    .kw(vec![s.get("text")?], vec![("active", v(true))])?
                    .is(none()))
            {
                {
                    let value = s.get("track_offer")?;
                    s.get("self")?.field("_track_offer", value)?;
                }
                let _ = io
                    .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                        vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                s.get("_aiter")?.call(vec![list(vec![v(
                                    "Назови номер дорожки из списка.",
                                )])?])?,
                                list(vec![])?,
                                v(false),
                            ],
                        vec![("force_listen", v(true))],
                    )?)
                    .await?;
                return Ok(Flow::Return(none()));
            }
        }
    }
    if s.get("songs")?.truth()? {
        if s.get("media_choices")?
            .m("repeat", vec![s.get("text")?])?
            .truth()?
        {
            let _ = io
                .wait(s.get("self")?.attr("_ask_song")?.kw(
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("songs")?.at(v(2i64))?,
                    ],
                    vec![("explicit", v(true))],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        s.set(
            "song",
            s.get("self")?.m("_song_selection", {
                let mut args = Vec::new();
                args.push(s.get("text")?);
                for item in s
                    .get("songs")?
                    .at(slice(v(2i64), none(), none())?)?
                    .items()?
                {
                    args.push(item?);
                }
                args
            })?,
        )?;

        if s.get("song")?.truth()? {
            let _ = io
                .wait(s.get("self")?.m(
                    "_answer_music",
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        tuple(vec![v("song"), s.get("song")?])?,
                    ],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        // A correction or an invalid number must not become a fresh playback search.
        s.set(
            "numbered",
            s.get("emby")?
                .m(
                    "spoken_numbers",
                    vec![s.get("emby")?.m("normal", vec![s.get("text")?])?],
                )?
                .m("removesuffix", vec![v(" пожалуйста")])?,
        )?;

        if s.get("re")?.m("fullmatch",vec![v("(?:(?:включи|выбери|запусти|поставь|давай|только не|не|а) )?(?:номер |вариант )?\\d+(?: песню| трек| вариант)?(?: давай| а \\d+)?"),s.get("numbered")?])?.truth()?{
let _ = io.wait(s.get("self")?.attr("_ask_song")?.kw(vec![s.get("ref")?,s.get("request_id")?,s.get("seq")?,s.get("songs")?.at(v(2i64))?],vec![("explicit",v(true))])?).await?;
return Ok(Flow::Return(none()));

}
    }
    // Never reinterpret a response to a numbered choice or a dictation.
    s.set("source", {
        if !(s.get("timer")?.truth()? || s.get("media_offer")?.truth()?) {
            s.get("self")?.attr("_answer_users")?.m(
                "get",
                vec![tuple(vec![s.get("ref")?, s.get("request_id")?])?],
            )?
        } else {
            none()
        }
    })?;

    s.set(
        "topic",
        s.get("bool")?.call(vec![{
            let value = s.get("source")?;
            if !value.truth()? {
                value
            } else {
                {
                    let value = s.get("search")?;
                    if !value.truth()? {
                        value
                    } else {
                        {
                            let value = op(
                                "eq",
                                vec![
                                    s.get("search")?.at(v(0i64))?,
                                    s.get("self")?.attr("session_id")?,
                                ],
                            )?;
                            if !value.truth()? {
                                value
                            } else {
                                op(
                                    "lt",
                                    vec![
                                        s.get("time")?.m("monotonic", vec![])?,
                                        s.get("search")?.at(v(1i64))?,
                                    ],
                                )?
                            }
                        }
                    }
                }
            }
        }])?,
    )?;

    if s.get("timer")?.truth()? {
        {
            let value = s.get("timer")?;
            s.get("self")?.field("_timer_offer", value)?;
        }
    }
    let _ = io
        .wait(s.get("self")?.attr("_dispatch")?.kw(
            vec![
                s.get("ref")?,
                s.get("request_id")?,
                s.get("seq")?,
                s.get("text")?,
                s.get("track_command")?,
            ],
            vec![
                ("source", s.get("source")?),
                ("turn", s.get("turn")?),
                ("topic", s.get("topic")?),
            ],
        )?)
        .await?;
    Ok(Flow::Next)
}

// One station response for the batch. Never feed an individual step back into chat.
async fn handle_uniproxysession_answer_chain(s: Scope, io: Events) -> Body {
    s.set("assistant", s.get("self")?.attr("svc")?.attr("assistant")?)?;

    {
        let [part0, part1] = tuple(vec![
            s.get("self")?.attr("device_id")?,
            s.get("self")?.attr("session_id")?,
        ])?
        .unpack()?;
        s.set("device", part0)?;
        s.set("dialog", part1)?;
    }
    {
        let [part0, part1] = tuple(vec![list(vec![])?, list(vec![])?])?.unpack()?;
        s.set("answers", part0)?;
        s.set("directives", part1)?;
    }
    s.set("attempt", none())?;

    if s.get("batch")?.attr("error")?.truth()? {
        let _ = io
            .wait(s.get("self")?.m(
                "_speak_sentences",
                vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?
                            .call(vec![list(vec![s.get("batch")?.attr("error")?])?])?,
                        list(vec![])?,
                        v(true),
                    ],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    s.set("event", {
        let value = s.get("ref")?;
        if value.truth()? {
            value
        } else {
            s.get("request_id")?
        }
    })?;

    s.set(
        "receipts",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_command_receipts"), tuple(vec![])?])?,
    )?;

    if (s.get("event")?.truth()?
        && s.get("receipts")?
            .has(tuple(vec![s.get("dialog")?, s.get("event")?])?)?)
    {
        let _ = io
            .wait(s.get("self")?.m(
                "_speak_sentences",
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![list(vec![])?])?,
                    list(vec![])?,
                    v(false),
                ],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    let _ = s
        .get("self")?
        .m("_remember_command", vec![s.get("event")?])?;
    {
        let value = none();
        {
            let value = value.clone();
            s.get("self")?.field("_command_offer", value)?;
        }
        {
            let value = value.clone();
            s.get("self")?.field("_search_offer", value)?;
        }
    }
    s.set("started_at", s.get("time")?.m("time", vec![])?)?;

    for item in s
        .get("enumerate")?
        .call(vec![s.get("batch")?.attr("steps")?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("index", part0)?;
            s.set("step", part1)?;
        }
        if (!s.get("turn")?.is(s.get("self")?.attr("_command_turn")?)
            || op(
                "ne",
                vec![s.get("self")?.attr("session_id")?, s.get("dialog")?],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        {
            let [part0, part1] = tuple(vec![
                s.get("step")?.attr("kind")?,
                s.get("step")?.attr("value")?,
            ])?
            .unpack()?;
            s.set("kind", part0)?;
            s.set("value", part1)?;
        }
        match (match async {
            if op("eq", vec![s.get("kind")?, v("play")])?.truth()? {
                // The normal handler owns power-on, wait prompts and title choices.
                return Ok(Flow::Return(
                    io.wait(s.get("self")?.attr("_dispatch")?.kw(
                        vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            v(""),
                            s.get("value")?,
                        ],
                        vec![("prefix", s.get("answers")?)],
                    )?)
                    .await?,
                ));
            }
            if op("eq", vec![s.get("kind")?, v("robot")])?.truth()? {
                s.set(
                    "speech",
                    io.wait(s.get("self")?.m(
                        "_run_robot",
                        vec![s.get("value")?, s.get("assistant")?, s.get("turn")?],
                    )?)
                    .await?,
                )?;
            } else {
                if op("eq", vec![s.get("kind")?, v("tray")])?.truth()? {
                    let _ = s.get("assistant")?.attr("store")?.m(
                        "set_setting",
                        vec![s.get("device")?, v("last_domain"), v("lotok")],
                    )?;
                    s.set(
                        "speech",
                        io.wait(
                            s.get("self")?
                                .attr("svc")?
                                .attr("lotok")?
                                .m("clean", vec![])?,
                        )
                        .await?,
                    )?;
                } else {
                    if op("eq", vec![s.get("kind")?, v("tv")])?.truth()? {
                        let _ = s.get("assistant")?.attr("store")?.m(
                            "set_setting",
                            vec![s.get("device")?, v("last_domain"), v("tv")],
                        )?;
                        s.set(
                            "speech",
                            io.wait(
                                s.get("self")?
                                    .attr("svc")?
                                    .attr("emby")?
                                    .m("execute", vec![s.get("value")?, s.get("device")?])?,
                            )
                            .await?,
                        )?;
                    } else {
                        if op("eq", vec![s.get("kind")?, v("music")])?.truth()? {
                            let _ = s.get("assistant")?.attr("store")?.m(
                                "set_setting",
                                vec![s.get("device")?, v("last_domain"), v("music")],
                            )?;
                            {
                                let [part0, part1, part2] = io
                                    .wait(s.get("self")?.m("_music_command", {
                                        let mut args = Vec::new();
                                        args.push(s.get("request_id")?);
                                        for item in s.get("value")?.items()? {
                                            args.push(item?);
                                        }
                                        args
                                    })?)
                                    .await?
                                    .unpack()?;
                                s.set("speech", part0)?;
                                s.set("actions", part1)?;
                                s.set("started", part2)?;
                            }
                            let _ = s.get("directives")?.m("extend", vec![s.get("actions")?])?;
                            if (!s.get("started")?.is(none()) && s.get("actions")?.truth()?) {
                                s.set("attempt", s.get("started")?)?;
                            }
                        } else {
                            if op("eq", vec![s.get("kind")?, v("volume")])?.truth()? {
                                let _ = s.get("directives")?.m("extend", vec![s.get("value")?])?;
                                return Ok(Flow::Continue);
                            } else {
                                s.set(
                                    "speech",
                                    io.wait(s.get("command_chain")?.m(
                                        "local_step",
                                        vec![
                                            s.get("assistant")?,
                                            s.get("device")?,
                                            s.get("dialog")?,
                                            combine(vec![
                                                format_field(s.get("event")?, "", v(""))?,
                                                v("/"),
                                                format_field(s.get("index")?, "", v(""))?,
                                            ])?,
                                            s.get("step")?,
                                            s.get("started_at")?,
                                        ],
                                    )?)
                                    .await?,
                                )?;
                            }
                        }
                    }
                }
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                let _ = s.get("log")?.attr("exception")?.kw(
                    vec![
                        v("Не удался шаг %d (%s)"),
                        op("add", vec![s.get("index")?, v(1i64)])?,
                        s.get("kind")?,
                    ],
                    vec![("exc_info", exception(&failure))],
                )?;
                s.set(
                    "speech",
                    combine(vec![
                        v("Не получилось выполнить "),
                        format_field(op("add", vec![s.get("index")?, v(1i64)])?, "", v(""))?,
                        v("-ю команду."),
                    ])?,
                )?;

                Ok(Flow::Next)
            })(),
            value => value,
        })? {
            Flow::Next => {}
            Flow::Continue => continue,
            Flow::Break => {
                break;
            }
            other => return Ok(other),
        }
        if s.get("speech")?.truth()? {
            let _ = s.get("answers")?.m("append", vec![s.get("speech")?])?;
        }
    }
    if (!s.get("turn")?.is(s.get("self")?.attr("_command_turn")?)
        || op(
            "ne",
            vec![s.get("self")?.attr("session_id")?, s.get("dialog")?],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("attempt")?.truth()? {
        let _ = s.get("self")?.attr("_answer_users")?.m(
            "pop",
            vec![tuple(vec![s.get("ref")?, s.get("request_id")?])?, none()],
        )?;
        let _ = io
            .wait(s.get("self")?.attr("_confirm_playback")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("directives")?,
                    s.get("attempt")?,
                ],
                vec![("prefix", s.get("answers")?)],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    let _ = io
        .wait(s.get("self")?.attr("_speak_sentences")?.kw(
            vec![
                s.get("ref")?,
                s.get("request_id")?,
                s.get("seq")?,
                s.get("_aiter")?.call(vec![s.get("answers")?])?,
                s.get("directives")?,
                v(false),
            ],
            vec![("force_listen",s.get("assistant")?.m("conversational",vec![s.get("device")?])?)],
        )?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_run_robot(s: Scope, io: Events) -> Body {
    if s.get("assistant")?.truth()? {
        let _ = s.get("assistant")?.attr("store")?.m(
            "set_setting",
            vec![
                s.get("self")?.attr("device_id")?,
                v("last_domain"),
                v("vacuum"),
            ],
        )?;
    }
    s.set(
        "plans",
        s.get("getattr")?
            .call(vec![s.get("assistant")?, v("plans"), none()])?,
    )?;

    s.set("cancelled", {
        let value = s.get("plans")?;
        if !value.truth()? {
            value
        } else {
            {
                let value = v(
                    tuple(vec![v("stop"), v("dock")])?.has(s.get("command")?.attr("action")?)?
                );
                if !value.truth()? {
                    value
                } else {
                    s.get("plans")?.m(
                        "cancel_room_queues",
                        vec![s.get("self")?.attr("device_id")?],
                    )?
                }
            }
        }
    })?;

    s.set(
        "speech",
        io.wait(
            s.get("self")?
                .attr("svc")?
                .attr("vacuum")?
                .m("execute", vec![s.get("command")?])?,
        )
        .await?,
    )?;

    if s.get("cancelled")?.truth()? {
        s.set(
            "speech",
            op(
                "iadd",
                vec![s.get("speech")?, v(" Очередь комнат отменена.")],
            )?,
        )?;
    }
    if (s.get("assistant")?.truth()?
        && s.get("self")?
            .attr("svc")?
            .attr("vacuum")?
            .attr("last_ok")?
            .truth()?
        && op("eq", vec![s.get("command")?.attr("action")?, v("clean")])?.truth()?)
    {
        if (s.get("turn")?.is(s.get("self")?.attr("_command_turn")?)
            && !tuple(vec![none(), v("все")])?.has(s.get("command")?.attr("room")?)?)
        {
            {
                let value = tuple(vec![
                    s.get("self")?.attr("session_id")?,
                    op(
                        "add",
                        vec![s.get("time")?.m("monotonic", vec![])?, v(60i64)],
                    )?,
                    s.get("command")?.attr("mode")?,
                ])?;
                s.get("self")?.field("_cleaning_offer", value)?;
            }
        }
        let _ = s.get("assistant")?.attr("store")?.m(
            "set_setting",
            vec![
                s.get("self")?.attr("device_id")?,
                v("vacuum_last"),
                dict(vec![
                    (v("room"), s.get("command")?.attr("room")?),
                    (v("mode"), s.get("command")?.attr("mode")?),
                    (v("ts"), s.get("time")?.m("time", vec![])?),
                ])?,
            ],
        )?;
    }
    Ok(Flow::Return(s.get("speech")?))
}

async fn handle_uniproxysession_dispatch_waiting(s: Scope, io: Events) -> Body {
    s.set(
        "original",
        s.get("self")?.attr("_answer_users")?.m(
            "pop",
            vec![tuple(vec![s.get("ref")?, s.get("request_id")?])?, none()],
        )?,
    )?;

    let _ = io
        .wait(s.get("self")?.m(
            "_speak_sentences",
            vec![
                s.get("ref")?,
                s.get("request_id")?,
                s.get("seq")?,
                s.get("_aiter")?.call(vec![list({
                    let mut args = Vec::new();
                    for item in s.get("prefix")?.items()? {
                        args.push(item?);
                    }
                    args.push(v("Жду, пока телевизор откроет Эмби."));
                    args
                })?])?,
                list(vec![])?,
                v(false),
            ],
        )?)
        .await?;
    s.outer("prefix", tuple(vec![])?)?;

    {
        let [part0, part1, part2] = tuple(vec![
            v(""),
            s.get("str")?
                .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?,
            v(0i64),
        ])?
        .unpack()?;
        s.outer("ref", part0)?;
        s.outer("request_id", part1)?;
        s.outer("seq", part2)?;
    }
    if s.get("original")?.truth()? {
        {
            let value = s.get("original")?;
            s.get("self")?
                .attr("_answer_users")?
                .put(tuple(vec![s.get("ref")?, s.get("request_id")?])?, value)?;
        }
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_dispatch(s: Scope, io: Events) -> Body {
    s.set(
        "assistant",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("assistant"), none()])?,
    )?;

    s.set("can_plan", {
        let value = s.get("source")?;
        if !value.truth()? {
            value
        } else {
            {
                let value = v(s.get("turn")?.is(s.get("self")?.attr("_command_turn")?));
                if !value.truth()? {
                    value
                } else {
                    s.get("command_plan")?.m(
                        "available",
                        vec![s.get("assistant")?, s.get("self")?.attr("device_id")?],
                    )?
                }
            }
        }
    })?;

    if (s.get("assistant")?.truth()? && s.get("track_command")?.is(none())) {
        // event — идентификатор доставки события (messageId) для дедупликации
        // повторов одной и той же доставки; при его отсутствии каждая команда независима.
        s.set(
            "reply",
            io.wait(s.get("assistant")?.attr("handle")?.kw(
                vec![s.get("self")?.attr("device_id")?, s.get("text")?],
                vec![
                    ("dialog", s.get("self")?.attr("session_id")?),
                    ("event", {
                        let value = s.get("ref")?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("request_id")?
                        }
                    }),
                ],
            )?)
            .await?,
        )?;

        if !s.get("reply")?.is(none()) {
            let _ = io
                .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?.call(vec![{
                            if s.get("reply")?.attr("text")?.truth()? {
                                list(vec![s.get("reply")?.attr("text")?])?
                            } else {
                                list(vec![])?
                            }
                        }])?,
                        list(vec![])?,
                        v(false),
                    ],
                    vec![("force_listen", {
                        let value = s.get("reply")?.attr("listen")?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("assistant")?
                                .m("conversational", vec![s.get("self")?.attr("device_id")?])?
                        }
                    })],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
    }
    if (s.get("track_command")?.is(none())
        && s.get("media_choices")?
            .m("selection_request", vec![s.get("text")?])?
            .truth()?)
    {
        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![list(vec![v(
                        "Сейчас нет списка для выбора. Назови фильм или песню.",
                    )])?])?,
                    list(vec![])?,
                ],
                vec![("listen_on_question", v(false)), ("force_listen", v(true))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    s.set(
        "music_cmd",
        s.get("intents")?.m("match_music", vec![s.get("text")?])?,
    )?;

    if (s.get("music_cmd")?.truth()?
        && op("eq", vec![s.get("music_cmd")?.at(v(0i64))?, v("search")])?.truth()?
        && s.get("intents")?
            .m("named_song", vec![s.get("text")?])?
            .truth()?)
    {
        s.set(
            "finder",
            s.get("getattr")?.call(vec![
                s.get("self")?.attr("svc")?.attr("music")?,
                v("song_candidates"),
                none(),
            ])?,
        )?;

        if (s.get("finder")?.truth()?
            && s.get("self")?
                .attr("svc")?
                .attr("music")?
                .attr("enabled")?
                .truth()?)
        {
            let _ = s.get("self")?.m("_clear_offers", vec![])?;
            match (match async {
                s.set(
                    "tracks",
                    io.wait(s.get("asyncio")?.m(
                        "wait_for",
                        vec![
                                s.get("finder")?
                                    .call(vec![s.get("music_cmd")?.at(v(1i64))?])?,
                                v(3i64),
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
                            s.get("TimeoutError")?,
                            s.get("OSError")?,
                            s.get("ValueError")?,
                            s.get("httpx")?.attr("HTTPError")?,
                        ])?,
                    ) =>
                {
                    async {
                        let _ = io
                            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                                vec![
                                    s.get("ref")?,
                                    s.get("request_id")?,
                                    s.get("seq")?,
                                    s.get("_aiter")?.call(vec![list(vec![v(
                                        "Не удалось проверить песни в ЗГПД.",
                                    )])?])?,
                                    list(vec![])?,
                                ],
                                vec![("listen_on_question", v(false))],
                            )?)
                            .await?;
                        return Ok(Flow::Return(none()));
                        Ok::<Flow, PyErr>(Flow::Next)
                    }
                    .await
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            if op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("tracks")?])?, v(1i64)],
            )?
            .truth()?
            {
                let _ = io
                    .wait(s.get("self")?.m(
                        "_ask_song",
                        vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("tracks")?,
                        ],
                    )?)
                    .await?;
            } else {
                if s.get("tracks")?.truth()? {
                    let _ = io
                        .wait(s.get("self")?.m(
                            "_answer_music",
                            vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                tuple(vec![v("song"), s.get("tracks")?.at(v(0i64))?])?,
                            ],
                        )?)
                        .await?;
                } else {
                    let _ = io
                        .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                            vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                s.get("_aiter")?.call(vec![list(vec![combine(vec![
                                    v("Не нашла песню «"),
                                    format_field(s.get("music_cmd")?.at(v(1i64))?, "", v(""))?,
                                    v("» в ЗГПД."),
                                ])?])?])?,
                                list(vec![])?,
                            ],
                            vec![("listen_on_question", v(false))],
                        )?)
                        .await?;
                }
            }
            return Ok(Flow::Return(none()));
        }
    }
    if s.get("lotok")?.m("match", vec![s.get("text")?])?.truth()? {
        if s.get("assistant")?.truth()? {
            let _ = s.get("assistant")?.attr("store")?.m(
                "set_setting",
                vec![
                    s.get("self")?.attr("device_id")?,
                    v("last_domain"),
                    v("lotok"),
                ],
            )?;
        }
        s.set(
            "speech",
            io.wait(
                s.get("self")?
                    .attr("svc")?
                    .attr("lotok")?
                    .m("clean", vec![])?,
            )
            .await?,
        )?;

        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![list(vec![s.get("speech")?])?])?,
                    list(vec![])?,
                ],
                vec![("listen_on_question", v(false))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    s.set(
        "vacuum_command",
        s.get("vacuum")?.m("match", vec![s.get("text")?])?,
    )?;

    if !s.get("vacuum_command")?.is(none()) {
        // The legacy single-device control uses pause. An explicit stop during a
        // confirmed multi-room task also cancels the pending room dependencies.
        s.set(
            "plans",
            s.get("getattr")?
                .call(vec![s.get("assistant")?, v("plans"), none()])?,
        )?;

        if (op(
            "eq",
            vec![s.get("vacuum_command")?.attr("action")?, v("pause")],
        )?
        .truth()?
            && s.get("plans")?.truth()?
            && s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:останови|стоп|прекрати)\\b"),
                        s.get("text")?,
                        s.get("re")?.attr("I")?,
                    ],
                )?
                .truth()?
            && s.get("plans")?
                .m("current_cleaning", vec![s.get("self")?.attr("device_id")?])?
                .truth()?)
        {
            s.set(
                "vacuum_command",
                s.get("vacuum")?
                    .m("VacuumCommand", vec![none(), v("vacuum"), v("stop")])?,
            )?;
        }
        s.set(
            "speech",
            io.wait(s.get("self")?.m(
                "_run_robot",
                vec![
                    s.get("vacuum_command")?,
                    s.get("assistant")?,
                    s.get("turn")?,
                ],
            )?)
            .await?,
        )?;

        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![list(vec![s.get("speech")?])?])?,
                    list(vec![])?,
                ],
                vec![("listen_on_question", v(false))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    s.set(
        "tv",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("emby"), none()])?,
    )?;

    s.set(
        "tv_active",
        s.get("bool")?.call(vec![{
            let value = s.get("tv")?;
            if !value.truth()? {
                value
            } else {
                s.get("tv")?
                    .m("active_for", vec![s.get("self")?.attr("device_id")?])?
            }
        }])?,
    )?;

    if s.get("intents")?
        .m("resume_after_return", vec![s.get("text")?])?
        .truth()?
    {
        s.set(
            "state",
            s.get("getattr")?
                .call(vec![s.get("self")?, v("_last_player_state"), dict(vec![])?])?,
        )?;

        s.set(
            "stream",
            s.get("str")?.call(vec![{
                let value = {
                    let value = s.get("state")?.m("get", vec![v("CurrentlyPlaying")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                }
                .m("get", vec![v("StreamId")])?;
                if value.truth()? { value } else { v("") }
            }])?,
        )?;

        s.set(
            "current",
            s.get("self")?
                .attr("svc")?
                .attr("music")?
                .attr("sessions")?
                .m("get", vec![s.get("self")?.attr("device_id")?])?,
        )?;

        s.set("fresh", {
            let left = v(0i64);
            let right = op(
                "sub",
                vec![
                    s.get("time")?.m("time", vec![])?,
                    s.get("getattr")?.call(vec![
                        s.get("self")?,
                        v("_last_player_state_at"),
                        v(0i64),
                    ])?,
                ],
            )?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("WHAT_STATE_FRESH_S")?;
                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    v(true)
                } else {
                    v(false)
                }
            } else {
                v(false)
            }
        })?;

        s.set("player", {
            let value = s
                .get("self")?
                .attr("svc")?
                .attr("music")?
                .attr("player_states")?
                .m("get", vec![s.get("self")?.attr("device_id")?])?;
            if value.truth()? { value } else { dict(vec![])? }
        })?;

        if (!(s.get("tv_active")?.truth()?)
            && s.get("fresh")?.truth()?
            && {
                let left = s.get("state")?.m("get", vec![v("PlayerState")])?;
                let right = s.get("player")?.m("get", vec![v("PlayerState")])?;
                if op("eq", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = v("Paused");
                    if op("eq", vec![left.clone(), right.clone()])?.truth()? {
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
            && s.get("stream")?.m("isdigit", vec![])?.truth()?
            && op(
                "eq",
                vec![
                    s.get("str")?.call(vec![
                        {
                            let value = s.get("player")?.m("get", vec![v("CurrentlyPlaying")])?;
                            if value.truth()? { value } else { dict(vec![])? }
                        }
                        .m("get", vec![v("StreamId")])?,
                    ])?,
                    s.get("stream")?,
                ],
            )?
            .truth()?
            && s.get("current")?.truth()?
            && s.get("current")?.attr("current")?.truth()?
            && op(
                "eq",
                vec![
                    s.get("current")?.attr("current")?.attr("id")?,
                    s.get("stream")?,
                ],
            )?
            .truth()?)
        {
            s.set("music_cmd", tuple(vec![v("resume"), v("")])?)?;
        } else {
            let _ = io
                .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?.call(vec![list(vec![v(
                            "Что продолжить? Скажи, например, «продолжи музыку».",
                        )])?])?,
                        list(vec![])?,
                    ],
                    vec![("listen_on_question", v(false)), ("force_listen", v(true))],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
    }
    // A relative jump without a named player can address either stream.
    if (!(s.get("track_command")?.truth()?)
        && s.get("self")?.m("_playing_now", vec![])?.truth()?
        && s.bind("move", s.get("media_move")?.call(vec![s.get("text")?])?)?
            .truth()?
        && !(s.get("move")?.attr("target")?.truth()?))
    {
        s.set(
            "stream",
            s.get("str")?.call(vec![{
                let value = {
                    let value = s
                        .get("self")?
                        .attr("_last_player_state")?
                        .m("get", vec![v("CurrentlyPlaying")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                }
                .m("get", vec![v("StreamId")])?;
                if value.truth()? { value } else { v("") }
            }])?,
        )?;

        if s.get("tv_active")?.truth()? {
            {
                let value = tuple(vec![
                    s.get("self")?.attr("session_id")?,
                    op(
                        "add",
                        vec![s.get("time")?.m("monotonic", vec![])?, v(25i64)],
                    )?,
                    v("seek"),
                    s.get("move")?.attr("seconds")?,
                    s.get("stream")?,
                ])?;
                s.get("self")?.field("_player_offer", value)?;
            }
            let _ = io
                .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                    vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("_aiter")?
                                .call(vec![list(vec![v("Что перемотать, музыку или фильм?")])?])?,
                            list(vec![])?,
                            v(false),
                        ],
                    vec![("force_listen", v(true))],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(
            io.wait(s.get("self")?.m(
                "_answer_music",
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    tuple(vec![
                        v("seek"),
                        s.get("str")?.call(vec![s.get("move")?.attr("seconds")?])?,
                    ])?,
                ],
            )?)
            .await?,
        ));
    }
    s.set("tv_command", {
        let value = s.get("track_command")?;
        if value.truth()? {
            value
        } else {
            s.get("emby")?
                .attr("match")?
                .kw(vec![s.get("text")?], vec![("active", s.get("tv_active")?)])?
        }
    })?;

    if (s.get("tv_command")?.is(none())
        && s.get("track_command")?.is(none())
        && !(s.get("tv_active")?.truth()?)
        && s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("что (?:я )?(?:сейчас )?смотрю"),
                    s.get("text")?
                        .m("strip", vec![])?
                        .m("rstrip", vec![v("?.!")])?
                        .m("lower", vec![])?,
                ],
            )?
            .truth()?)
    {
        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![list(vec![v(
                        "Сейчас на телевизоре ничего не воспроизводится.",
                    )])?])?,
                    list(vec![])?,
                ],
                vec![("listen_on_question", v(false))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    // Emby also recognizes a bare "что играет" when a screen is active.
    // Explicit video questions never match the music status intent.
    if (s.get("tv_command")?.truth()?
        && op("eq", vec![s.get("tv_command")?.attr("action")?, v("what")])?.truth()?
        && op(
            "eq",
            vec![s.get("music_cmd")?, tuple(vec![v("what"), v("")])?],
        )?
        .truth()?
        && s.get("self")?.m("_playing_now", vec![])?.truth()?
        && s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("что (?:сейчас )?играет[?.!]?"),
                    s.get("text")?.m("strip", vec![])?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?)
    {
        s.set("tv_command", none())?;
    }
    // The TV parser can treat an arbitrary «поставь ...» as a video when TV is active.
    if (s.get("tv_command")?.truth()?
        && op("eq", vec![s.get("tv_command")?.attr("action")?, v("play")])?.truth()?
        && s.get("intents")?
            .m("volume_request", vec![s.get("text")?])?
            .truth()?)
    {
        s.set("tv_command", none())?;
    }
    s.set(
        "lookup",
        s.get("getattr")?
            .call(vec![s.get("tv")?, v("exact_playback_titles"), none()])?,
    )?;

    if (s.get("lookup")?.truth()?
        && s.get("track_command")?.is(none())
        && s.get("music_cmd")?.truth()?
        && op("eq", vec![s.get("music_cmd")?.at(v(0i64))?, v("search")])?.truth()?
        && s.get("emby")?.m("match", vec![s.get("text")?])?.is(none()))
    {
        s.set(
            "bare",
            s.get("emby")?
                .attr("match")?
                .kw(vec![s.get("text")?], vec![("active", v(true))])?,
        )?;

        if (s.get("bare")?.truth()?
            && op("eq", vec![s.get("bare")?.attr("action")?, v("play")])?.truth()?)
        {
            match (match async {
                s.set(
                    "candidates",
                    io.wait(s.get("asyncio")?.m(
                        "wait_for",
                        vec![
                            s.get("lookup")?.call(vec![s.get("bare")?.attr("title")?])?,
                            v(3i64),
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
                            s.get("TimeoutError")?,
                            s.get("OSError")?,
                            s.get("ValueError")?,
                            s.get("httpx")?.attr("HTTPError")?,
                        ])?,
                    ) =>
                {
                    (|| -> Body {
                        s.set("candidates", list(vec![])?)?;

                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            if s.get("candidates")?.truth()? {
                s.set(
                    "music_catalogue",
                    s.get("getattr")?.call(vec![
                        s.get("self")?.attr("svc")?.attr("music")?,
                        v("has_exact_catalog_title"),
                        none(),
                    ])?,
                )?;

                s.set("also_music", v(false))?;

                if (s
                    .get("getattr")?
                    .call(vec![
                        s.get("self")?.attr("svc")?.attr("music")?,
                        v("enabled"),
                        v(false),
                    ])?
                    .truth()?
                    && s.get("music_catalogue")?.truth()?)
                {
                    match (match async {
                        s.set(
                            "also_music",
                            io.wait(s.get("asyncio")?.m(
                                "wait_for",
                                vec![
                                        s.get("music_catalogue")?
                                            .call(vec![s.get("bare")?.attr("title")?])?,
                                        v(2i64),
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
                                    s.get("TimeoutError")?,
                                    s.get("OSError")?,
                                    s.get("ValueError")?,
                                    s.get("httpx")?.attr("HTTPError")?,
                                ])?,
                            ) =>
                        {
                            (|| -> Body {
                                s.set("also_music", v(true))?;

                                Ok(Flow::Next)
                            })()
                        }
                        value => value,
                    })? {
                        Flow::Next => {}
                        other => return Ok(other),
                    }
                }
                if s.get("also_music")?.truth()? {
                    {
                        let value = tuple(vec![
                            s.get("self")?.attr("session_id")?,
                            op(
                                "add",
                                vec![s.get("time")?.m("monotonic", vec![])?, v(60i64)],
                            )?,
                            s.get("bare")?.attr("title")?,
                        ])?;
                        s.get("self")?.field("_media_domain_offer", value)?;
                    }
                    let _ = io.wait(s.get("self")?.attr("_speak_sentences")?.kw(vec![s.get("ref")?,s.get("request_id")?,s.get("seq")?,s.get("_aiter")?.call(vec![list(vec![v("Что включить: видео в Эмби или музыку в ЗГПД? Можно ответить: фильм или музыка.")])?])?,list(vec![])?],vec![("listen_on_question",v(false)),("force_listen",v(true))])?).await?;
                    return Ok(Flow::Return(none()));
                }
                if op(
                    "gt",
                    vec![s.get("len")?.call(vec![s.get("candidates")?])?, v(1i64)],
                )?
                .truth()?
                {
                    s.set("picks", {
                        let source = s.get("candidates")?.at(slice(none(), v(4i64), none())?)?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("item", item?)?;
                            out.m(
                                "append",
                                vec![{
                                    let source = tuple(vec![
                                        v("Id"),
                                        v("Name"),
                                        v("Type"),
                                        v("ProductionYear"),
                                    ])?;
                                    let s = s.child()?;
                                    let out = dict(vec![])?;
                                    for item in source.items()? {
                                        s.set("k", item?)?;
                                        if !(s.get("item")?.has(s.get("k")?)?) {
                                            continue;
                                        }
                                        out.put(s.get("k")?, s.get("item")?.at(s.get("k")?)?)?;
                                    }
                                    out
                                }],
                            )?;
                        }
                        out
                    })?;

                    if s.get("assistant")?.truth()? {
                        let _ = s.get("assistant")?.attr("store")?.attr("set_context")?.kw(
                            vec![s.get("self")?.attr("device_id")?],
                            vec![
                                ("pending", v("media_choice")),
                                ("choices", s.get("picks")?),
                                ("media_command", dict(vec![(v("action"), v("find"))])?),
                                ("dialog", s.get("self")?.attr("session_id")?),
                            ],
                        )?;
                    }
                    s.set(
                        "choices",
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source =
                                    s.get("enumerate")?.call(vec![s.get("picks")?, v(1i64)])?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        {
                                            let [part0, part1] = item?.unpack()?;
                                            s.set("i", part0)?;
                                            s.set("item", part1)?;
                                        }
                                        io.emit(
                                            combine(vec![
                                                format_field(s.get("i")?, "", v(""))?,
                                                v(": "),
                                                format_field(
                                                    s.get("item")?.at(v("Name"))?,
                                                    "",
                                                    v(""),
                                                )?,
                                                v(" "),
                                                format_field(
                                                    {
                                                        let value = s
                                                            .get("item")?
                                                            .m("get", vec![v("ProductionYear")])?;
                                                        if value.truth()? { value } else { v("") }
                                                    },
                                                    "",
                                                    v(""),
                                                )?,
                                            ])?
                                            .m("rstrip", vec![])?,
                                        )
                                        .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                    )?;

                    let _ = io
                        .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                            vec![
                                s.get("ref")?,
                                s.get("request_id")?,
                                s.get("seq")?,
                                s.get("_aiter")?.call(vec![list(vec![combine(vec![
                                    v("Нашла несколько вариантов: "),
                                    format_field(s.get("choices")?, "", v(""))?,
                                    v(". Какой включить?"),
                                ])?])?])?,
                                list(vec![])?,
                            ],
                            vec![("listen_on_question", v(true))],
                        )?)
                        .await?;
                    return Ok(Flow::Return(none()));
                }
                s.set("item", s.get("candidates")?.at(v(0i64))?)?;

                s.set(
                    "tv_command",
                    s.get("emby")?.attr("Command")?.kw(
                        vec![
                            v("play"),
                            s.get("item")?.at(v("Name"))?,
                            s.get("item")?.at(v("Type"))?,
                        ],
                        vec![("item_id", s.get("item")?.at(v("Id"))?)],
                    )?,
                )?;
            } else {
                // No exact video match: keep normal music search, even if the TV was used earlier.
                s.set("tv_command", none())?;
            }
        }
    }
    s.set(
        "_amb_pair",
        dict(vec![
            (v("pause"), v("pause")),
            (v("resume"), v("resume")),
            (v("next"), v("next")),
            (v("back"), v("prev")),
        ])?,
    )?;

    if (!s.get("tv")?.is(none()) && !s.get("tv_command")?.is(none()) && !s.get("music_cmd")?.is(none()) && op("eq",vec![s.get("_amb_pair")?.m("get",vec![s.get("tv_command")?.attr("action")?])?,s.get("music_cmd")?.at(v(0i64))?])?.truth()? && {
if op("eq",vec![s.get("music_cmd")?.at(v(0i64))?,v("resume")])?.truth()? { tuple(vec![v("Playing"),v("Paused")])? } else { tuple(vec![v("Playing")])? }
}.has({
let value=s.get("self")?.attr("svc")?.attr("music")?.attr("player_states")?.m("get",vec![s.get("self")?.attr("device_id")?])?;if value.truth()? {value} else { dict(vec![])? }
}.m("get",vec![v("PlayerState")])?)? && !(s.get("re")?.m("search",vec![v("музык\\w*|музыч\\w*|песн\\w*|трек\\w*|волн\\w*|эмби|emby|телевизор\\w*|\\bтв\\b|фильм\\w*|сериал\\w*"),s.get("text")?.m("lower",vec![])?])?.truth()?)){
s.set("action", s.get("tv_command")?.attr("action")?)?;

{
let value=tuple(vec![s.get("self")?.attr("session_id")?,op("add",vec![s.get("time")?.m("monotonic",vec![])?,v(60i64)])?,s.get("action")?])?;s.get("self")?.field("_player_offer",value)?;
}
s.set("verb", dict(vec![(v("pause"),v("остановить")),(v("resume"),v("продолжить")),(v("next"),v("дальше")),(v("back"),v("назад"))])?.at(s.get("action")?)?)?;

let _ = io.wait(s.get("self")?.attr("_speak_sentences")?.kw(vec![s.get("ref")?,s.get("request_id")?,s.get("seq")?,s.get("_aiter")?.call(vec![list(vec![combine(vec![v("Что "),format_field(s.get("verb")?,"",v(""))?,v(": музыку или телевизор?")])?])?])?,list(vec![])?],vec![("listen_on_question",v(true))])?).await?;
return Ok(Flow::Return(none()));

}
    if (s.get("resolved")?.truth()? && s.get("tv_command")?.truth()? && s.get("tv")?.is(none())) {
        let _ = io
            .wait(s.get("self")?.m(
                "_speak_sentences",
                vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?
                            .call(vec![list(vec![v("Телевизор недоступен.")])?])?,
                        list(vec![])?,
                        v(false),
                    ],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    if (!s.get("tv_command")?.is(none()) && !s.get("tv")?.is(none())) {
        if s.get("assistant")?.truth()? {
            let _ = s.get("assistant")?.attr("store")?.m(
                "set_setting",
                vec![s.get("self")?.attr("device_id")?, v("last_domain"), v("tv")],
            )?;
        }
        if (s
            .get("isinstance")?
            .call(vec![s.get("tv")?, s.get("emby")?.attr("Emby")?])?
            .truth()?
            && tuple(vec![v("play"), v("episode"), v("season")])?
                .has(s.get("tv_command")?.attr("action")?)?)
        {
            // Close the station's initial request promptly on a slow start.
            // As with music, deliver the final result under a fresh request id.
            s.set(
                "waiting",
                s.get("_make_UniproxySession__dispatch_waiting")?
                    .call(vec![s.captures()?])?,
            )?;
            match (match async {
                s.set(
                    "speech",
                    io.wait(s.get("tv")?.attr("execute")?.kw(
                        vec![s.get("tv_command")?, s.get("self")?.attr("device_id")?],
                        vec![("on_wait", s.get("waiting")?)],
                    )?)
                    .await?,
                )?;

                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await
            {
                Err(failure) if matches(&failure, s.get("BaseException")?) => (|| -> Body {
                    let _ = s.get("self")?.attr("_answer_users")?.m(
                        "pop",
                        vec![tuple(vec![s.get("ref")?, s.get("request_id")?])?, none()],
                    )?;
                    return Err(failure);
                    Ok(Flow::Next)
                })(),
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
        } else {
            s.set(
                "speech",
                io.wait(s.get("tv")?.m(
                    "execute",
                    vec![s.get("tv_command")?, s.get("self")?.attr("device_id")?],
                )?)
                .await?,
            )?;
        }
        if (tuple(vec![v("audio_list"), v("sub_list")])?
            .has(s.get("tv_command")?.attr("action")?)?
            && s.get("getattr")?
                .call(vec![s.get("tv")?, v("last_track_item"), none()])?
                .truth()?)
        {
            s.set("index_action", {
                if op(
                    "eq",
                    vec![s.get("tv_command")?.attr("action")?, v("audio_list")],
                )?
                .truth()?
                {
                    v("audio_index")
                } else {
                    v("subtitle_index")
                }
            })?;

            s.set("_track_lines", s.get("speech")?.m("splitlines", vec![])?)?;

            {
                let value = tuple(vec![
                    s.get("self")?.attr("session_id")?,
                    op(
                        "add",
                        vec![s.get("time")?.m("monotonic", vec![])?, v(60i64)],
                    )?,
                    s.get("index_action")?,
                    s.get("tv")?.attr("last_track_item")?,
                    s.get("_track_lines")?,
                ])?;
                s.get("self")?.field("_track_offer", value)?;
            }
            let _ = io
                .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?.call(vec![s.get("_track_lines")?])?,
                        list(vec![])?,
                    ],
                    vec![("listen_on_question", v(false)), ("force_listen", v(true))],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
        if s.get("assistant")?.truth()? {
            let _ = s.get("assistant")?.attr("media_dialogue")?.m(
                "remember",
                vec![
                    s.get("self")?.attr("device_id")?,
                    s.get("self")?.attr("session_id")?,
                    s.get("getattr")?
                        .call(vec![s.get("tv")?, v("last_series"), none()])?,
                    s.get("tv_command")?,
                    s.get("bool")?.call(vec![
                        s.get("DENY_RE")?
                            .m("search", vec![s.get("text")?.m("lower", vec![])?])?,
                    ])?,
                ],
            )?;
        }
        s.set(
            "choices",
            s.get("getattr")?
                .call(vec![s.get("tv")?, v("last_choices"), list(vec![])?])?,
        )?;

        if (s.get("assistant")?.truth()?
            && s.get("choices")?.truth()?
            && tuple(vec![v("play"), v("episode"), v("season"), v("find")])?
                .has(s.get("tv_command")?.attr("action")?)?)
        {
            let _ = s.get("assistant")?.attr("store")?.attr("set_context")?.kw(
                vec![s.get("self")?.attr("device_id")?],
                vec![
                    ("pending", v("media_choice")),
                    ("choices", s.get("choices")?),
                    (
                        "media_command",
                        s.get("asdict")?.call(vec![s.get("tv_command")?])?,
                    ),
                    ("dialog", s.get("self")?.attr("session_id")?),
                    (
                        "require_explicit_play",
                        s.get("bool")?.call(vec![{
                            let value = s
                                .get("DENY_RE")?
                                .m("search", vec![s.get("text")?.m("lower", vec![])?])?;
                            if value.truth()? {
                                value
                            } else {
                                s.get("re")?
                                    .m("search", vec![v("[?…]|\\.{2,}"), s.get("text")?])?
                            }
                        }])?,
                    ),
                ],
            )?;
            if (op("eq", vec![s.get("tv_command")?.attr("action")?, v("play")])?.truth()?
                && op(
                    "gt",
                    vec![s.get("len")?.call(vec![s.get("choices")?])?, v(1i64)],
                )?
                .truth()?)
            {
                s.set(
                    "items",
                    v("; ").m(
                        "join",
                        vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("range")?.call(vec![
                                v(1i64),
                                op(
                                    "add",
                                    vec![s.get("len")?.call(vec![s.get("choices")?])?, v(1i64)],
                                )?,
                            ])?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("i", item?)?;
                                    io.emit(
                                        s.get("media_choices")?
                                            .m("describe", vec![s.get("choices")?, s.get("i")?])?,
                                    )
                                    .await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }],
                    )?,
                )?;

                s.set(
                    "speech",
                    combine(vec![
                        v("Нашла несколько вариантов: "),
                        format_field(s.get("items")?, "", v(""))?,
                        v(". Какой включить?"),
                    ])?,
                )?;
            } else {
                if op("ne", vec![s.get("tv_command")?.attr("action")?, v("find")])?.truth()? {
                    s.set(
                        "speech",
                        op(
                            "iadd",
                            vec![s.get("speech")?, v(" Какой вариант включить?")],
                        )?,
                    )?;
                }
            }
        }
        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![list({
                        let mut args = Vec::new();
                        for item in s.get("prefix")?.items()? {
                            args.push(item?);
                        }
                        args.push(s.get("speech")?);
                        args
                    })?])?,
                    list(vec![])?,
                ],
                vec![("listen_on_question", v(true))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    s.set(
        "intent",
        s.get("intents")?.attr("match")?.kw(
            vec![s.get("text")?],
            vec![(
                "timezone",
                s.get("self")?
                    .attr("cfg")?
                    .attr("device")?
                    .attr("timezone")?,
            )],
        )?,
    )?;

    if (!s.get("intent")?.is(none())
        && !(s.get("music_cmd")?.truth()?
            && tuple(vec![v("pause"), v("resume")])?.has(s.get("music_cmd")?.at(v(0i64))?)?))
    {
        if s.get("intent")?.attr("end_dialog")?.truth()? {
            let _ = io.wait(s.get("self")?.m("_end_speech", vec![])?).await?;
            return Ok(Flow::Return(none()));
        }
        if s.get("intent")?.attr("reset_dialog")?.truth()? {
            let _ = s
                .get("self")?
                .attr("_clear_offers")?
                .kw(vec![], vec![("cancel", v(true))])?;
            if (s.get("assistant")?.truth()?
                && s.get("hasattr")?
                    .call(vec![s.get("assistant")?, v("reset_conversation")])?
                    .truth()?)
            {
                let _ = s.get("assistant")?.m(
                    "reset_conversation",
                    vec![s.get("self")?.attr("device_id")?],
                )?;
            } else {
                let _ = s
                    .get("self")?
                    .attr("svc")?
                    .attr("dialog")?
                    .m("reset", vec![s.get("self")?.attr("device_id")?])?;
            }
        }
        s.set(
            "directives",
            s.get("list")?
                .call(vec![s.get("intent")?.attr("directives")?])?,
        )?;

        if s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("directives")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("d", item?)?;
                        io.emit(op(
                            "eq",
                            vec![s.get("d")?.m("get", vec![v("name")])?, v("player_pause")],
                        )?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
        {
            // «стоп/хватит» — глушим реальный плеер через локальный CLI станции
            s.set("cli_send", s.import("station_cli", 1, "send")?)?;
            if io
                .wait(s.get("cli_send")?.call(vec![v("pause")])?)
                .await?
                .truth()?
            {
                s.set("directives", {
                    let source = s.get("directives")?;
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        s.set("d", item?)?;
                        if !(op(
                            "ne",
                            vec![s.get("d")?.m("get", vec![v("name")])?, v("player_pause")],
                        )?
                        .truth()?)
                        {
                            continue;
                        }
                        out.m("append", vec![s.get("d")?])?;
                    }
                    out
                })?;
            }
        }
        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![{
                        if s.get("intent")?.attr("text")?.truth()? {
                            list(vec![s.get("intent")?.attr("text")?])?
                        } else {
                            list(vec![])?
                        }
                    }])?,
                    s.get("directives")?,
                ],
                vec![("listen_on_question", v(false))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    if (s.get("music_cmd")?.truth()?
        && tuple(vec![v("like"), v("dislike")])?.has(s.get("music_cmd")?.at(v(0i64))?)?
        && !s
            .get("self")?
            .attr("svc")?
            .attr("music")?
            .attr("sessions")?
            .has(s.get("self")?.attr("device_id")?)?)
    {
        s.set("music_cmd", none())?;
    }
    if !s.get("music_cmd")?.is(none()) {
        let _ = io
            .wait(s.get("self")?.m(
                "_answer_music",
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("music_cmd")?,
                ],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    if (s.get("topic")?.truth()?
        && s.get("turn")?.is(s.get("self")?.attr("_command_turn")?)
        && s.get("webtools")?
            .m("topic_reply", vec![s.get("source")?])?
            .truth()?)
    {
        return Ok(Flow::Return(
            io.wait(s.get("self")?.m(
                "_conversation",
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    op("add", vec![v("Поищи в интернете "), s.get("source")?])?,
                ],
            )?)
            .await?,
        ));
    }
    if (s.get("can_plan")?.truth()?
        && s.get("turn")?.is(s.get("self")?.attr("_command_turn")?)
        && s.get("command_plan")?
            .m("domains", vec![s.get("source")?])?
            .truth()?
        && s.get("command_plan")?
            .m(
                "available",
                vec![s.get("assistant")?, s.get("self")?.attr("device_id")?],
            )?
            .truth()?)
    {
        s.set("session", s.get("self")?.attr("session_id")?)?;

        s.set(
            "plan",
            io.wait(s.get("command_plan")?.m(
                "propose",
                vec![
                    s.get("source")?,
                    s.get("assistant")?.attr("svc")?.attr("cfg")?.attr("llm")?,
                ],
            )?)
            .await?,
        )?;

        if (!s.get("turn")?.is(s.get("self")?.attr("_command_turn")?)
            || op(
                "ne",
                vec![s.get("session")?, s.get("self")?.attr("session_id")?],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        if (s.get("plan")?.truth()?
            && s.bind(
                "plan",
                s.get("command_plan")?.m(
                    "bind",
                    vec![
                        s.get("assistant")?,
                        s.get("self")?.attr("device_id")?,
                        s.get("plan")?,
                    ],
                )?,
            )?
            .truth()?)
        {
            if !(s.get("plan")?.attr("confirm")?.truth()?) {
                if s.get("plan")?.attr("action")?.truth()? {
                    let _ = s.get("self")?.m(
                        "_remember_command",
                        vec![{
                            let value = s.get("ref")?;
                            if value.truth()? {
                                value
                            } else {
                                s.get("request_id")?
                            }
                        }],
                    )?;
                }
                return Ok(Flow::Return(
                    io.wait(s.get("self")?.attr("_dispatch")?.kw(
                        vec![
                            s.get("ref")?,
                            s.get("request_id")?,
                            s.get("seq")?,
                            s.get("plan")?.attr("command")?,
                            none(),
                        ],
                        vec![("resolved", v(true))],
                    )?)
                    .await?,
                ));
            }
            {
                let value = tuple(vec![
                    s.get("self")?.attr("session_id")?,
                    op(
                        "add",
                        vec![s.get("time")?.m("monotonic", vec![])?, v(45i64)],
                    )?,
                    {
                        let value = s.get("ref")?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("request_id")?
                        }
                    },
                    s.get("plan")?,
                ])?;
                s.get("self")?.field("_command_offer", value)?;
            }
            let _ = io
                .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("seq")?,
                        s.get("_aiter")?.call(vec![list(vec![combine(vec![
                            v("Я поняла так: «"),
                            format_field(s.get("plan")?.attr("command")?, "", v(""))?,
                            v("». Выполнить?"),
                        ])?])?])?,
                        list(vec![])?,
                        v(true),
                    ],
                    vec![("force_listen", v(true))],
                )?)
                .await?;
            return Ok(Flow::Return(none()));
        }
    }
    if (s.get("resolved")?.truth()?
        || s.get("unhandled_device_request")?
            .call(vec![s.get("text")?])?
            .truth()?)
    {
        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("_aiter")?.call(vec![list(vec![v(
                        "Не поняла, что выполнить. Скажи, какое действие нужно и с чем?",
                    )])?])?,
                    list(vec![])?,
                ],
                vec![("listen_on_question", v(true))],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    let _ = io
        .wait(s.get("self")?.m(
            "_conversation",
            vec![
                s.get("ref")?,
                s.get("request_id")?,
                s.get("seq")?,
                s.get("text")?,
            ],
        )?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_conversation_llm_sentences(s: Scope, io: Events) -> Body {
    if s.get("assistant")?.truth()? {
        let _ = s
            .get("assistant")?
            .attr("media_dialogue")?
            .attr("references")?
            .m("pop", vec![s.get("self")?.attr("device_id")?, none()])?;
        let _ = s
            .get("assistant")?
            .attr("media_dialogue")?
            .attr("pending")?
            .m("pop", vec![s.get("self")?.attr("device_id")?, none()])?;
    }
    s.set("spoken", v(false))?;

    match (match async {
        s.set("options", {
            if s.get("voice")?.truth()? {
                dict(vec![(v("voice"), s.get("voice")?)])?
            } else {
                dict(vec![])?
            }
        })?;

        let stream = builtin("aiter")?.call(vec![
            s.get("self")?
                .attr("svc")?
                .attr("dialog")?
                .attr("stream")?
                .kw(
                    vec![s.get("self")?.attr("device_id")?, s.get("text")?],
                    vec![
                        ("speaker", {
                            if s.get("self")?.attr("_last_female")?.truth()? {
                                v("f")
                            } else {
                                none()
                            }
                        }),
                        ("", s.get("options")?),
                    ],
                )?,
        ])?;
        while let Some(item) = stream.next_async(&io).await? {
            s.set("s", item)?;
            s.set("spoken", v(true))?;

            let _ = s.get("spoken_parts")?.m("append", vec![s.get("s")?])?;
            let _ = io.emit(s.get("s")?).await?;
        }
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s.get("log")?.attr("exception")?.kw(
                vec![v("Ошибка LLM")],
                vec![("exc_info", exception(&failure))],
            )?;
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if !(s.get("spoken")?.truth()?) {
        if (s.get("voice")?.truth()?
            && (s.get("voice")?.attr("selected")?.truth()?
                || s.get("voice")?.attr("followup")?.truth()?))
        {
            let _ = io
                .emit(v("Не получилось продолжить эту мысль. Попробуем ещё раз?"))
                .await?;
            return Ok(Flow::Return(none()));
        }
        if s.get("webtools")?
            .m("_search_plan", vec![s.get("text")?])?
            .at(v(0i64))?
            .truth()?
        {
            let _ = io
                .emit(v(
                    "Не получилось подготовить ответ по результатам поиска. Попробуй ещё раз.",
                ))
                .await?;
            return Ok(Flow::Return(none()));
        }
        // модель недоступна — хотя бы озвучим данные из интернета, если они есть
        match (match async {
            s.set("context_for", s.import("webtools", 1, "context_for")?)?;
            s.set(
                "ctx",
                io.wait(s.get("context_for")?.call(vec![s.get("text")?])?)
                    .await?,
            )?;

            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                s.set("ctx", none())?;

                Ok(Flow::Next)
            })(),
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
        let _ = io
            .emit({
                let value = s.get("ctx")?;
                if value.truth()? {
                    value
                } else {
                    v("Мозг сейчас недоступен, попробуй через минуту.")
                }
            })
            .await?;
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_conversation(s: Scope, io: Events) -> Body {
    s.set(
        "assistant",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("assistant"), none()])?,
    )?;

    s.set("thread", {
        if (s.get("assistant")?.truth()?
            && s.get("hasattr")?
                .call(vec![
                    s.get("type")?.call(vec![s.get("assistant")?])?,
                    v("memory_turn"),
                ])?
                .truth()?)
        {
            s.get("self")?.m("_thread", vec![])?
        } else {
            none()
        }
    })?;

    s.set(
        "private",
        s.get("bool")?.call(vec![{
            let value = s.get("thread")?;
            if !value.truth()? {
                value
            } else {
                s.get("assistant")?.attr("store")?.m(
                    "setting",
                    vec![s.get("self")?.attr("device_id")?, v("private"), v(false)],
                )?
            }
        }])?,
    )?;

    s.set("voice", {
        if s.get("thread")?.truth()? {
            s.get("thread")?.m(
                "begin",
                vec![
                    s.get("text")?,
                    s.get("self")?.attr("cfg")?.attr("llm")?,
                    s.get("action")?,
                    s.get("private")?,
                ],
            )?
        } else {
            none()
        }
    })?;

    if (s.get("voice")?.truth()? && !(s.get("private")?.truth()?) && !(s.get("action")?.truth()?)) {
        s.set(
            "original",
            s.get("getattr")?
                .call(vec![s.get("self")?, v("_answer_users"), dict(vec![])?])?
                .m(
                    "get",
                    vec![tuple(vec![s.get("ref")?, s.get("request_id")?])?],
                )?,
        )?;

        {
            let value = s.get("AutomaticTurn")?.m(
                "prepare",
                vec![
                    s.get("assistant")?,
                    s.get("self")?.attr("device_id")?,
                    s.get("original")?,
                    s.get("text")?,
                    s.get("entries")?,
                ],
            )?;
            s.get("voice")?.field("automatic", value)?;
        }
    }
    s.set("spoken_parts", list(vec![])?)?;

    s.set(
        "llm_sentences",
        s.get("_make_UniproxySession__conversation_llm_sentences")?
            .call(vec![s.captures()?])?,
    )?;
    // Свободная беседа продолжается после любого содержательного ответа, а
    // не только если модель закончила его вопросительным знаком.
    if s.get("assistant")?.truth()? {
        let _ = s.get("assistant")?.attr("continue_conversation")?.kw(
            vec![s.get("self")?.attr("device_id")?],
            vec![("update_domain", v(true))],
        )?;
    }
    // В режиме беседы не ждём всю модель: первая фраза озвучивается сразу,
    // а слушать дальше гарантирует режим беседы (force_listen).
    s.set(
        "conversing",
        s.get("bool")?.call(vec![{
            let value = s.get("assistant")?;
            if !value.truth()? {
                value
            } else {
                s.get("assistant")?
                    .m("conversational", vec![s.get("self")?.attr("device_id")?])?
            }
        }])?,
    )?;

    match (match async {
        let _ = io
            .wait(s.get("self")?.attr("_speak_sentences")?.kw(
                vec![
                    s.get("ref")?,
                    s.get("request_id")?,
                    s.get("seq")?,
                    s.get("llm_sentences")?.call(vec![])?,
                    list(vec![])?,
                ],
                vec![
                        (
                            "listen_on_question",
                            s.get("self")?
                                .attr("cfg")?
                                .attr("llm")?
                                .attr("listen_after_question")?,
                        ),
                        ("force_listen", s.get("conversing")?),
                        ("wait_for_complete", v(!(s.get("conversing")?.truth()?))),
                        ("notice_after", {
                            if s.get("conversing")?.truth()? {
                                s.get("_CONVERSATION_NOTICE_S")?
                            } else {
                                none()
                            }
                        }),
                    ],
            )?)
            .await?;
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("BaseException")?) => (|| -> Body {
            if (s.get("thread")?.truth()? && s.get("thread")?.attr("pending")?.is(s.get("voice")?))
            {
                let _ = s.get("thread")?.m("clear", vec![])?;
            }
            return Err(failure);
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if s.get("thread")?.truth()? {
        let _ = s.get("thread")?.m(
            "finish",
            vec![
                s.get("voice")?,
                v(" ").m("join", vec![s.get("spoken_parts")?])?,
                {
                    let value = s.get("private")?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("assistant")?.attr("store")?.m(
                            "setting",
                            vec![s.get("self")?.attr("device_id")?, v("private"), v(false)],
                        )?
                    }
                },
            ],
        )?;
        // Cancelled, replaced or interrupted replies cannot commit a late observation.
        if (s.get("thread")?.attr("last")?.is(s.get("voice")?)
            && s.get("voice")?.attr("automatic")?.truth()?)
        {
            if s.get("thread")?
                .attr("automatic")?
                .m(
                    "finish",
                    vec![
                        s.get("assistant")?,
                        s.get("self")?.attr("device_id")?,
                        s.get("voice")?.attr("automatic")?,
                    ],
                )?
                .truth()?
            {
                let _ = s.get("self")?.m(
                    "_remember_command",
                    vec![{
                        let value = s.get("ref")?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("request_id")?
                        }
                    }],
                )?;
            }
            {
                let value = none();
                s.get("voice")?.field("automatic", value)?;
            }
        }
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_speak_sentences_producer(s: Scope, io: Events) -> Body {
    match ({
        let pending: Body = async {
            let stream = builtin("aiter")?.call(vec![s.get("sentences")?])?;
            while let Some(item) = stream.next_async(&io).await? {
                s.set("s", item)?;
                // Модель любит начинать фразу с «бля» — зачин вырезается до озвучки.
                s.set("s", s.get("_strip_leading_mat")?.call(vec![s.get("s")?])?)?;

                let _ = s.get("collected")?.m("append", vec![s.get("s")?])?;
                for item in s.get("tts_list_parts")?.call(vec![s.get("s")?])?.items()? {
                    s.set("part", item?)?;
                    let _ = io
                        .wait(s.get("queue")?.m("put", vec![s.get("part")?])?)
                        .await?;
                }
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match async {
            let _ = s.get("llm_done")?.m("set", vec![])?;
            let _ = io.wait(s.get("queue")?.m("put", vec![none()])?).await?;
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

// Конвейер: фразы (из LLM) -> TTS -> один непрерывный Ogg/Opus поток к станции.
//
// Vins.VinsResponse уходит, когда готов звук первой фразы; если LLM к этому моменту
// ещё пишет, ждём её не дольше hold_response_ms, чтобы в ответе был полный текст
// и правильный should_listen. В беседе решение слушать уже принято.
async fn handle_uniproxysession_speak_sentences(s: Scope, io: Events) -> Body {
    s.set("queue", s.get("asyncio")?.m("Queue", vec![])?)?;

    s.set("collected", list(vec![])?)?;

    s.set("voice", {
        if s.get("getattr")?
            .call(vec![s.get("self")?, v("_answer_users"), dict(vec![])?])?
            .has(tuple(vec![s.get("ref")?, s.get("request_id")?])?)?
        {
            s.get("getattr")?.call(vec![
                s.get("getattr")?
                    .call(vec![s.get("self")?, v("_speech_thread"), none()])?,
                v("pending"),
                none(),
            ])?
        } else {
            none()
        }
    })?;

    if s.get("voice")?.truth()? {
        {
            let value = v(true);
            s.get("voice")?.field("audio", value)?;
        }
    }
    s.set("llm_done", s.get("asyncio")?.m("Event", vec![])?)?;

    s.set("t_resp", s.get("time")?.m("monotonic", vec![])?)?;

    s.set("first_audio", v(false))?;

    let _ = s.get("self")?.m(
        "_speaker_busy",
        vec![
            op("add", vec![s.get("time")?.m("time", vec![])?, v(10i64)])?,
            v("tts"),
        ],
    )?;
    s.set(
        "producer",
        s.get("_make_UniproxySession__speak_sentences_producer")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "prod",
        s.get("self")?
            .m("_spawn", vec![s.get("producer")?.call(vec![])?])?,
    )?;

    s.set("enc", none())?;

    s.set("sid", v(0i64))?;

    match ({
        let pending: Body = async {
            while v(true).truth()? {
                // Только в свободном диалоге. Подсказка звучит в том же потоке,
                // но не входит в историю ответа и не отменяет генерацию.
                s.set("notice", v(false))?;

                if !s.get("notice_after")?.is(none()) {
                    match (match async {
                        s.set(
                            "s",
                            io.wait(s.get("asyncio")?.m(
                                "wait_for",
                                vec![s.get("queue")?.m("get", vec![])?, s.get("notice_after")?],
                            )?)
                            .await?,
                        )?;

                        Ok::<Flow, PyErr>(Flow::Next)
                    }
                    .await
                    {
                        Err(failure) if matches(&failure, s.get("TimeoutError")?) => {
                            (|| -> Body {
                                s.set("notice", v(true))?;

                                s.set("s", v("Секунду."))?;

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
                    s.set("notice_after", none())?;
                } else {
                    s.set("s", io.wait(s.get("queue")?.m("get", vec![])?).await?)?;
                }
                if s.get("s")?.is(none()) {
                    break;
                }
                if !(s.get("s")?.m("strip", vec![v(" .,!?—")])?.truth()?) {
                    continue;
                }
                match (match async {
                    {
                        let [part0, part1] = io
                            .wait(
                                s.get("self")?
                                    .attr("svc")?
                                    .attr("tts")?
                                    .m("synth_pcm", vec![s.get("s")?])?,
                            )
                            .await?
                            .unpack()?;
                        s.set("pcm", part0)?;
                        s.set("rate", part1)?;
                    }
                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await
                {
                    Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                        let _ = s.get("log")?.attr("exception")?.kw(
                            vec![v("Ошибка TTS")],
                            vec![("exc_info", exception(&failure))],
                        )?;
                        return Ok(Flow::Continue);
                        Ok(Flow::Next)
                    })(
                    ),
                    value => value,
                })? {
                    Flow::Next => {}
                    Flow::Continue => continue,
                    Flow::Break => {
                        break;
                    }
                    other => return Ok(other),
                }
                if (!(s.get("pcm")?.attr("size")?.truth()?)
                    || (s.get("notice")?.truth()?
                        && !(s.get("queue")?.m("empty", vec![])?.truth()?)))
                {
                    continue;
                }
                if s.get("enc")?.is(none()) {
                    if s.get("wait_for_complete")?.truth()? {
                        let _ = io.wait(s.get("llm_done")?.m("wait", vec![])?).await?;
                    } else {
                        if (!(s.get("notice")?.truth()?) && !(s.get("force_listen")?.truth()?)) {
                            match (match async {
                                let _ = io
                                    .wait(s.get("asyncio")?.m(
                                        "wait_for",
                                        vec![
                                            s.get("llm_done")?.m("wait", vec![])?,
                                            op(
                                                "truediv",
                                                vec![
                                                        s.get("self")?
                                                            .attr("cfg")?
                                                            .attr("llm")?
                                                            .attr("hold_response_ms")?,
                                                        v(1000i64),
                                                    ],
                                            )?,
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
                                        s.get("asyncio")?.attr("TimeoutError")?,
                                    ) =>
                                {
                                    (|| -> Body { Ok(Flow::Next) })()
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
                    s.set("text", {
                        if s.get("notice")?.truth()? {
                            s.get("s")?
                        } else {
                            v(" ").m("join", vec![s.get("collected")?])?
                        }
                    })?;

                    s.set(
                        "assistant",
                        s.get("getattr")?.call(vec![
                            s.get("self")?.attr("svc")?,
                            v("assistant"),
                            none(),
                        ])?,
                    )?;

                    s.set(
                        "is_dialog_answer",
                        s.get("bool")?.call(vec![
                            s.get("getattr")?
                                .call(vec![s.get("self")?, v("_answer_users"), dict(vec![])?])?
                                .m(
                                    "get",
                                    vec![tuple(vec![s.get("ref")?, s.get("request_id")?])?],
                                )?,
                        ])?,
                    )?;

                    s.set(
                        "in_conversation",
                        s.get("bool")?.call(vec![{
                            let value = s.get("assistant")?;
                            if !value.truth()? {
                                value
                            } else {
                                {
                                    let value = s.get("is_dialog_answer")?;
                                    if !value.truth()? {
                                        value
                                    } else {
                                        s.get("assistant")?.m(
                                            "conversational",
                                            vec![s.get("self")?.attr("device_id")?],
                                        )?
                                    }
                                }
                            }
                        }])?,
                    )?;

                    s.set("listen", {
                        let value = s.get("force_listen")?;
                        if value.truth()? {
                            value
                        } else {
                            {
                                let value = s.get("in_conversation")?;
                                if value.truth()? {
                                    value
                                } else {
                                    {
                                        let value = s.get("listen_on_question")?;
                                        if !value.truth()? {
                                            value
                                        } else {
                                            {
                                                let value =
                                                    s.get("llm_done")?.m("is_set", vec![])?;
                                                if !value.truth()? {
                                                    value
                                                } else {
                                                    s.get("text")?
                                                        .m("rstrip", vec![])?
                                                        .m("endswith", vec![v("?")])?
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    })?;

                    let _ = io
                        .wait(s.get("self")?.m(
                            "send_json",
                            vec![s.get("P")?.attr("vins_response")?.kw(
                                vec![
                                    s.get("ref")?,
                                    s.get("request_id")?,
                                    s.get("self")?.attr("session_id")?,
                                    s.get("seq")?,
                                    s.get("text")?,
                                ],
                                vec![
                                    ("speech", s.get("text")?),
                                    ("directives", s.get("directives")?),
                                    ("should_listen", s.get("listen")?),
                                ],
                            )?],
                        )?)
                        .await?;
                    s.set("sid", s.get("self")?.attr("_next_out_stream")?)?;

                    {
                        let value = op(
                            "iadd",
                            vec![s.get("self")?.attr("_next_out_stream")?, v(2i64)],
                        )?;
                        s.get("self")?.field("_next_out_stream", value)?;
                    }
                    let _ = io
                        .wait(s.get("self")?.m(
                            "send_json",
                            vec![s.get("P")?.m("tts_speak",vec![s.get("ref")?,s.get("sid")?])?],
                        )?)
                        .await?;
                    s.set("enc", s.get("OggOpusStreamEncoder")?.call(vec![])?)?;

                    {
                        let value = dict(vec![
                            (v("sid"), s.get("sid")?),
                            (v("ref"), s.get("ref")?),
                            (v("request_id"), s.get("request_id")?),
                        ])?;
                        s.get("self")?.field("_active_out", value)?;
                    }
                } else {
                    let _ = io
                        .wait(s.get("self")?.m(
                            "_send_audio",
                            vec![s.get("sid")?, s.get("enc")?.m("silence", vec![v(0.08f64)])?],
                        )?)
                        .await?;
                }
                // Deliver the first Opus pages without encoding a whole sentence first.
                // Keep one encoder and the original PCM for echo detection.
                s.set("lead", {
                    if (!(s.get("first_audio")?.truth()?)
                        && op("ge", vec![s.get("rate")?, v(4i64)])?.truth()?)
                    {
                        op("floordiv", vec![s.get("rate")?, v(4i64)])?
                    } else {
                        s.get("len")?.call(vec![s.get("pcm")?])?
                    }
                })?;

                s.set(
                    "data",
                    s.get("enc")?.m(
                        "add",
                        vec![
                            {
                                if op(
                                    "lt",
                                    vec![s.get("lead")?, s.get("len")?.call(vec![s.get("pcm")?])?],
                                )?
                                .truth()?
                                {
                                    s.get("pcm")?.at(slice(none(), s.get("lead")?, none())?)?
                                } else {
                                    s.get("pcm")?
                                }
                            },
                            s.get("rate")?,
                        ],
                    )?,
                )?;

                let _ = io
                    .wait(
                        s.get("self")?
                            .m("_send_audio", vec![s.get("sid")?, s.get("data")?])?,
                    )
                    .await?;
                s.set(
                    "timing",
                    s.get("getattr")?
                        .call(vec![s.get("self")?, v("_voice_timing"), none()])?,
                )?;

                if (!(s.get("notice")?.truth()?)
                    && s.get("data")?.truth()?
                    && s.get("timing")?.truth()?
                    && op(
                        "eq",
                        vec![
                            tuple(vec![
                                s.get("timing")?.attr("ref")?,
                                s.get("timing")?.attr("request_id")?,
                            ])?,
                            tuple(vec![s.get("ref")?, s.get("request_id")?])?,
                        ],
                    )?
                    .truth()?
                    && (!s
                        .get("data")?
                        .has(bytes(&[79, 112, 117, 115, 72, 101, 97, 100]))?
                        || op(
                            "gt",
                            vec![
                                s.get("data")?
                                    .m("count", vec![bytes(&[79, 103, 103, 83])])?,
                                v(2i64),
                            ],
                        )?
                        .truth()?))
                {
                    {
                        let value = s.get("round")?.call(vec![op(
                            "mul",
                            vec![
                                op(
                                    "sub",
                                    vec![
                                        s.get("time")?.m("monotonic", vec![])?,
                                        s.get("timing")?.attr("started")?,
                                    ],
                                )?,
                                v(1000i64),
                            ],
                        )?])?;
                        s.get("timing")?.attr("stats")?.put(v("reply_ms"), value)?;
                    }
                    {
                        let value = none();
                        s.get("self")?.field("_voice_timing", value)?;
                    }
                    let _ = s.get("self")?.attr("svc")?.attr("recognizer")?.m(
                        "note_reply",
                        vec![
                            s.get("timing")?.attr("stats")?.at(v("reply_ms"))?,
                            s.get("timing")?
                                .attr("stats")?
                                .m("get", vec![v("quiet_ms")])?,
                        ],
                    )?;
                }
                if op(
                    "lt",
                    vec![s.get("lead")?, s.get("len")?.call(vec![s.get("pcm")?])?],
                )?
                .truth()?
                {
                    let _ = io
                        .wait(s.get("self")?.m(
                            "_send_audio",
                            vec![
                                s.get("sid")?,
                                s.get("enc")?.m(
                                    "add",
                                    vec![
                                        s.get("pcm")?.at(slice(s.get("lead")?, none(), none())?)?,
                                        s.get("rate")?,
                                    ],
                                )?,
                            ],
                        )?)
                        .await?;
                }
                s.set("previous", {
                    if s.get("first_audio")?.truth()? {
                        s.get("getattr")?.call(vec![
                            s.get("self")?,
                            v("_speech_reference"),
                            none(),
                        ])?
                    } else {
                        none()
                    }
                })?;

                let _ = s.get("self")?.m("_forget_reference", vec![])?;
                {
                    let value = s.get("overlap")?.m(
                        "append_speech",
                        vec![s.get("previous")?, s.get("pcm")?, s.get("rate")?],
                    )?;
                    s.get("self")?.field("_speech_reference", value)?;
                }
                if !(s.get("first_audio")?.truth()?) {
                    s.set("first_audio", v(true))?;

                    let _ = s.get("log")?.m(
                        "info",
                        vec![
                            v("Первый звук через %.2fс после начала ответа"),
                            op(
                                "sub",
                                vec![s.get("time")?.m("monotonic", vec![])?, s.get("t_resp")?],
                            )?,
                        ],
                    )?;
                }
                {
                    let value = op(
                        "add",
                        vec![
                            s.get("max")?.call(vec![
                                s.get("time")?.m("monotonic", vec![])?,
                                s.get("getattr")?.call(vec![
                                    s.get("self")?,
                                    v("_speech_until"),
                                    v(0i64),
                                ])?,
                            ])?,
                            op(
                                "truediv",
                                vec![
                                    s.get("len")?.call(vec![s.get("pcm")?])?,
                                    s.get("max")?.call(vec![s.get("rate")?, v(1i64)])?,
                                ],
                            )?,
                        ],
                    )?;
                    s.get("self")?.field("_speech_until", value)?;
                }
                if (s.get("voice")?.truth()? && !(s.get("notice")?.truth()?)) {
                    let _ = s.get("voice")?.attr("delivered")?.m(
                        "append",
                        vec![tuple(vec![
                            s.get("self")?.attr("_speech_until")?,
                            s.get("s")?,
                        ])?],
                    )?;
                }
                {
                    let value = s.get("asyncio")?.m("get_running_loop", vec![])?.m(
                        "call_later",
                        vec![
                            s.get("max")?.call(vec![
                                v(0i64),
                                op(
                                    "sub",
                                    vec![
                                        s.get("self")?.attr("_speech_until")?,
                                        s.get("time")?.m("monotonic", vec![])?,
                                    ],
                                )?,
                            ])?,
                            s.get("self")?.attr("_forget_reference")?,
                        ],
                    )?;
                    s.get("self")?.field("_speech_expiry", value)?;
                }
                let _ = s.get("self")?.m(
                    "_speaker_busy",
                    vec![
                        op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        s.get("time")?.m("time", vec![])?,
                                        op(
                                            "truediv",
                                            vec![
                                                s.get("len")?.call(vec![s.get("pcm")?])?,
                                                s.get("max")?
                                                    .call(vec![s.get("rate")?, v(1i64)])?,
                                            ],
                                        )?,
                                    ],
                                )?,
                                v(0.5f64),
                            ],
                        )?,
                        v("tts"),
                    ],
                )?;
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match (|| -> Body {
            let _ = s.get("prod")?.m("cancel", vec![])?;
            let _ = s.get("self")?.m(
                "_speaker_busy",
                vec![s.get("time")?.m("time", vec![])?, v("tts")],
            )?;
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
    if s.get("enc")?.is(none()) {
        let _ = io
            .wait(s.get("self")?.m(
                "send_json",
                vec![s.get("P")?.attr("vins_response")?.kw(
                    vec![
                        s.get("ref")?,
                        s.get("request_id")?,
                        s.get("self")?.attr("session_id")?,
                        s.get("seq")?,
                        v(" ").m("join", vec![s.get("collected")?])?,
                    ],
                    vec![("speech", v("")), ("directives", s.get("directives")?)],
                )?],
            )?)
            .await?;
        let _ = s
            .get("getattr")?
            .call(vec![s.get("self")?, v("_answer_users"), dict(vec![])?])?
            .m(
                "pop",
                vec![tuple(vec![s.get("ref")?, s.get("request_id")?])?, none()],
            )?;
        return Ok(Flow::Return(none()));
    }
    let _ = io
        .wait(s.get("self")?.m(
            "_send_audio",
            vec![s.get("sid")?, s.get("enc")?.m("close", vec![])?],
        )?)
        .await?;
    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.m("stream_control", vec![s.get("sid")?])?],
        )?)
        .await?;
    {
        let value = none();
        s.get("self")?.field("_active_out", value)?;
    }
    s.set(
        "original",
        s.get("getattr")?
            .call(vec![s.get("self")?, v("_answer_users"), dict(vec![])?])?
            .m(
                "pop",
                vec![tuple(vec![s.get("ref")?, s.get("request_id")?])?, none()],
            )?,
    )?;

    s.set(
        "assistant",
        s.get("getattr")?
            .call(vec![s.get("self")?.attr("svc")?, v("assistant"), none()])?,
    )?;

    if (s.get("original")?.truth()?
        && s.get("assistant")?.truth()?
        && s.get("collected")?.truth()?)
    {
        if (s.get("voice")?.truth()?
            && s.get("voice")?.attr("automatic")?.truth()?
            && (s
                .get("voice")?
                .attr("automatic")?
                .attr("entries")?
                .truth()?
                || s.get("voice")?
                    .attr("automatic")?
                    .attr("supplied")?
                    .truth()?))
        {
            {
                let value = v(true);
                s.get("self")?
                    .attr("_speech_thread")?
                    .field("transient", value)?;
            }
        }
        if (s.get("voice")?.truth()?
            && s.get("self")?
                .attr("_speech_thread")?
                .attr("transient")?
                .truth()?)
        {
            let _ = s.get("assistant")?.attr("record")?.kw(
                vec![
                    s.get("self")?.attr("device_id")?,
                    s.get("original")?,
                    v(" ").m("join", vec![s.get("collected")?])?,
                ],
                vec![("transient", v(true))],
            )?;
        } else {
            let _ = s.get("assistant")?.m(
                "record",
                vec![
                    s.get("self")?.attr("device_id")?,
                    s.get("original")?,
                    v(" ").m("join", vec![s.get("collected")?])?,
                ],
            )?;
        }
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_send_audio(s: Scope, io: Events) -> Body {
    for item in s
        .get("split_ogg_pages")?
        .call(vec![s.get("data")?])?
        .items()?
    {
        s.set("chunk", item?)?;
        let _ = io
            .wait(s.get("self")?.m(
                "send_bytes",
                vec![s.get("frame_stream")?.call(vec![s.get("sid")?,s.get("chunk")?])?],
            )?)
            .await?;
    }
    Ok(Flow::Next)
}

async fn handle_uniproxysession_on_tts_generate(s: Scope, io: Events) -> Body {
    s.set(
        "ogg",
        io.wait(s.get("self")?.attr("svc")?.attr("tts")?.m(
            "synth",
            vec![{
                let value = s.get("payload")?.m("get", vec![v("text")])?;
                if value.truth()? { value } else { v("") }
            }],
        )?)
        .await?,
    )?;

    let _ = io
        .wait(s.get("self")?.m(
            "stream_tts",
            vec![
                s.get("header")?.m("get", vec![v("messageId"), v("")])?,
                s.get("ogg")?,
            ],
        )?)
        .await?;
    Ok(Flow::Next)
}

// Отправить станции директивы штатным путём (VinsResponse + TTS при наличии текста).
async fn handle_uniproxysession_speak_directives(s: Scope, io: Events) -> Body {
    if !(s.get("text")?.truth()?) {
        // Команда вне голосового запроса не имеет refMessageId. Прошивка
        // игнорирует такую AliceResponse; независимые команды идут Push.
        let _ = io
            .wait(s.get("self")?.m(
                "send_json",
                vec![s.get("P")?.attr("directive")?.kw(
                    vec![
                        v("System"),
                        v("Push"),
                        dict(vec![(v("directives"), s.get("directives")?)])?,
                    ],
                    vec![(
                        "ack",
                        s.get("int")?.call(vec![op(
                            "mul",
                            vec![s.get("time")?.m("time", vec![])?, v(1000i64)],
                        )?])?,
                    )],
                )?],
            )?)
            .await?;
        return Ok(Flow::Return(none()));
    }
    let _ = io
        .wait(s.get("self")?.m(
            "_speak_sentences",
            vec![
                    v(""),
                    s.get("str")?
                        .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?,
                    v(0i64),
                    s.get("_aiter")?.call(vec![{
                        if s.get("text")?.truth()? {
                            list(vec![s.get("text")?])?
                        } else {
                            list(vec![])?
                        }
                    }])?,
                    s.get("directives")?,
                    v(false),
                ],
        )?)
        .await?;
    Ok(Flow::Next)
}

// Озвучить текст без запроса станции: VinsResponse + TTS (для /_say и своего wake-word).
async fn handle_uniproxysession_say_unsolicited(s: Scope, io: Events) -> Body {
    s.set(
        "request_id",
        s.get("str")?
            .call(vec![s.get("uuid")?.m("uuid4", vec![])?])?,
    )?;

    let _ = io
        .wait(s.get("self")?.attr("_speak_sentences")?.kw(
            vec![
                v(""),
                s.get("request_id")?,
                v(0i64),
                s.get("_aiter")?.call(vec![list(vec![s.get("text")?])?])?,
                list(vec![])?,
            ],
            vec![("listen_on_question", v(false))],
        )?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_uniproxysession_stream_tts(s: Scope, io: Events) -> Body {
    s.set("sid", s.get("self")?.attr("_next_out_stream")?)?;

    {
        let value = op(
            "iadd",
            vec![s.get("self")?.attr("_next_out_stream")?, v(2i64)],
        )?;
        s.get("self")?.field("_next_out_stream", value)?;
    }
    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.m("tts_speak",vec![s.get("ref")?,s.get("sid")?])?],
        )?)
        .await?;
    let _ = io
        .wait(
            s.get("self")?
                .m("_send_audio", vec![s.get("sid")?, s.get("ogg")?])?,
        )
        .await?;
    let _ = io
        .wait(s.get("self")?.m(
            "send_json",
            vec![s.get("P")?.m("stream_control", vec![s.get("sid")?])?],
        )?)
        .await?;
    Ok(Flow::Next)
}

async fn handle_aiter(s: Scope, io: Events) -> Body {
    for item in s.get("items")?.items()? {
        s.set("x", item?)?;
        let _ = io.emit(s.get("x")?).await?;
    }
    Ok(Flow::Next)
}

// Яндекс не включает фразу активации в результат ASR — убираем, если ASR её услышал.
fn handle_strip_wake_word(s: Scope) -> Body {
    s.set(
        "rest",
        s.get("strip_wake_word")?.call(vec![s.get("text")?])?,
    )?;

    return Ok(Flow::Return({
        if s.get("rest")?.truth()? {
            op(
                "add",
                vec![
                    s.get("rest")?
                        .at(slice(none(), v(1i64), none())?)?
                        .m("upper", vec![])?,
                    s.get("rest")?.at(slice(v(1i64), none(), none())?)?,
                ],
            )?
        } else {
            v("")
        }
    }));
    Ok(Flow::Next)
}

fn handle_strip_leading_mat(s: Scope) -> Body {
    s.set("prev", none())?;

    while op("ne", vec![s.get("prev")?, s.get("text")?])?.truth()? {
        s.set("prev", s.get("text")?)?;

        s.set(
            "text",
            s.get("_LEADING_MAT")?
                .attr("sub")?
                .kw(vec![v(""), s.get("text")?], vec![("count", v(1i64))])?,
        )?;
    }
    if (s.get("text")?.truth()? && s.get("text")?.at(v(0i64))?.m("islower", vec![])?.truth()?) {
        s.set(
            "text",
            op(
                "add",
                vec![
                    s.get("text")?.at(v(0i64))?.m("upper", vec![])?,
                    s.get("text")?.at(slice(v(1i64), none(), none())?)?,
                ],
            )?,
        )?;
    }
    Ok(Flow::Return(s.get("text")?))
}

fn handle_log_task_error(s: Scope) -> Body {
    if (!(s.get("t")?.m("cancelled", vec![])?.truth()?)
        && !s.get("t")?.m("exception", vec![])?.is(none()))
    {
        let _ = s.get("log")?.attr("error")?.kw(
            vec![v("Ошибка в задаче")],
            vec![("exc_info", s.get("t")?.m("exception", vec![])?)],
        )?;
    }
    Ok(Flow::Next)
}
