use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "assistant_plans._rewrite_after_hour" => finish(handle_rewrite_after_hour(s)),
        "assistant_plans._room_of" => finish(handle_room_of(s)),
        "assistant_plans.parse_clause" => finish(handle_parse_clause(s)),
        "assistant_plans._looks_like_clause" => finish(handle_looks_like_clause(s)),
        "assistant_plans._split_clauses" => finish(handle_split_clauses(s)),
        "assistant_plans.parse_plan" => finish(handle_parse_plan(s)),
        "assistant_plans.make_label" => finish(handle_make_label(s)),
        "assistant_plans.llm_parse" => task(io.clone(), handle_llm_parse(s, io)),
        "assistant_plans.PlanEngine___init__" => finish(handle_planengine_init(s)),
        "assistant_plans.PlanEngine_tick" => task(io.clone(), handle_planengine_tick(s, io)),
        "assistant_plans.PlanEngine__tick_plan" => {
            task(io.clone(), handle_planengine_tick_plan(s, io))
        }
        "assistant_plans.PlanEngine__route_cancelled" => {
            finish(handle_planengine_route_cancelled(s))
        }
        "assistant_plans.PlanEngine__execute_step" => {
            task(io.clone(), handle_planengine_execute_step(s, io))
        }
        "assistant_plans.PlanEngine__report_problem" => finish(handle_planengine_report_problem(s)),
        "assistant_plans.PlanEngine__vacuum_state" => {
            task(io.clone(), handle_planengine_vacuum_state(s, io))
        }
        "assistant_plans.PlanEngine__docked" => finish(handle_planengine_docked(s)),
        "assistant_plans.PlanEngine__poll_step" => {
            task(io.clone(), handle_planengine_poll_step(s, io))
        }
        "assistant_plans.PlanEngine__fail_wait" => finish(handle_planengine_fail_wait(s)),
        "assistant_plans.PlanEngine_room_queues" => finish(handle_planengine_room_queues(s)),
        "assistant_plans.PlanEngine_current_cleaning" => {
            finish(handle_planengine_current_cleaning(s))
        }
        "assistant_plans.PlanEngine_cancel_room_queues" => {
            finish(handle_planengine_cancel_room_queues(s))
        }
        "assistant_plans.PlanEngine_active_plans" => finish(handle_planengine_active_plans(s)),
        "assistant_plans.PlanEngine_status_text" => finish(handle_planengine_status_text(s)),
        "assistant_plans.PlanEngine_list_text" => finish(handle_planengine_list_text(s)),
        "assistant_plans.PlanEngine_step_progress" => finish(handle_planengine_step_progress(s)),
        "assistant_plans.PlanEngine_describe_step" => finish(handle_planengine_describe_step(s)),
        "assistant_plans.date_only_due" => finish(handle_date_only_due(s)),
        "assistant_plans._canonical_room" => finish(handle_canonical_room(s)),
        "assistant_plans._ordinal" => finish(handle_ordinal(s)),
        "assistant_plans.spoken_numbers_safe" => finish(handle_spoken_numbers_safe(s)),
        "assistant_plans._find_plan" => finish(handle_find_plan(s)),
        "assistant_plans.create_plan" => finish(handle_create_plan(s)),
        "assistant_plans.handle_voice" => task(io.clone(), handle_handle_voice(s, io)),
        "assistant_plans._apply_action" => task(io.clone(), handle_apply_action(s, io)),
        "assistant_plans.engine_status" => finish(handle_engine_status(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_rewrite_after_hour(s: Scope) -> Body {
    for item in s.get("_AFTER_HOUR")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("phrase", part0)?;
            s.set("hour", part1)?;
        }
        s.set(
            "text",
            s.get("re")?.m(
                "sub",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![v("\\b"), s.get("re")?.m("escape", vec![s.get("phrase")?])?],
                            )?,
                            v("\\b"),
                        ],
                    )?,
                    combine(vec![v("в "), format_field(s.get("hour")?, "", v(""))?])?,
                    s.get("text")?,
                ],
            )?,
        )?;
    }
    Ok(Flow::Return(s.get("text")?))
}

fn handle_room_of(s: Scope) -> Body {
    s.set("t", s.get("clause")?.m("strip", vec![v(" ,;-")])?)?;

    s.set(
        "t",
        s.get("re")?
            .m("sub", vec![v("^(?:в|на)\\s+"), v(""), s.get("t")?])?,
    )?;

    s.set(
        "t",
        s.get("re")?.m(
            "sub",
            vec![v("\\s+(?:комнату|пол|уборку|уборка)$"), v(""), s.get("t")?],
        )?,
    )?;

    if tuple(vec![
        v("везде"),
        v("все комнаты"),
        v("всю квартиру"),
        v("во всей квартире"),
        v("вся квартира"),
        v("все"),
    ])?
    .has(s.get("t")?)?
    {
        return Ok(Flow::Return(v("все")));
    }
    return Ok(Flow::Return(
        s.get("ROOM_ALIASES")?.m("get", vec![s.get("t")?])?,
    ));
    Ok(Flow::Next)
}

// Один кусочек фразы -> шаг {"kind","params"} или None, если не разобран.
fn handle_parse_clause(s: Scope) -> Body {
    s.set("t", s.get("normal")?.call(vec![s.get("clause")?])?)?;

    s.set(
        "t",
        s.get("re")?
            .m(
                "sub",
                vec![
                    v("^(?:а|и|но|затем|потом|после|уже|пожалуйста)\\s+"),
                    v(""),
                    s.get("t")?,
                ],
            )?
            .m("strip", vec![])?,
    )?;

    if !(s.get("t")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    if (s
        .get("re")?
        .m("search", vec![v("\\bлоток\\b"), s.get("t")?])?
        .truth()?
        && s.get("re")?
            .m(
                "search",
                vec![
                    v("(?:убери|почисти|очисти|очист|запусти|начни|чистк)"),
                    s.get("t")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(dict(vec![
            (v("kind"), v("lotok")),
            (v("params"), dict(vec![])?),
        ])?));
    }
    if op("eq", vec![s.get("t")?, v("лоток")])?.truth()? {
        return Ok(Flow::Return(dict(vec![
            (v("kind"), v("lotok")),
            (v("params"), dict(vec![])?),
        ])?));
    }
    if s.get("re")?.m("search",vec![v("(?:отправь|верни|вернись|езжай|поставь)\\s+(?:робота|робот)?\\s*пылесос\\s+(?:на\\s+)?(?:базу|зарядку|домой)|пылесос\\s+на\\s+базу"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(dict(vec![(v("kind"),v("vacuum_dock")),(v("params"),dict(vec![])?)])?));

}
    s.set(
        "mop",
        s.get("bool")?.call(vec![s.get("re")?.m(
            "search",
            vec![
                v("(?:помой|помыть|вымой|вымыть|мокрой|влажн|мыть)"),
                s.get("t")?,
            ],
        )?])?,
    )?;

    s.set("m", s.get("re")?.m("search",vec![v("(?:убери|уберись|убирай|прибери|пропылесось|пропылесоси|помой|помыть|вымой|начни\\s+уборку|запусти\\s+уборку|сделай\\s+уборку)\\s+(.+)"),s.get("t")?])?)?;

    if s.get("m")?.truth()? {
        s.set(
            "room",
            s.get("_room_of")?
                .call(vec![s.get("m")?.m("group", vec![v(1i64)])?])?,
        )?;

        if s.get("room")?.is(none()) {
            for item in s
                .get("re")?
                .m(
                    "findall",
                    vec![v("[а-яё]+"), s.get("m")?.m("group", vec![v(1i64)])?],
                )?
                .items()?
            {
                s.set("word", item?)?;
                if s.get("ROOM_ALIASES")?.has(s.get("word")?)? {
                    s.set("room", s.get("ROOM_ALIASES")?.at(s.get("word")?)?)?;

                    break;
                }
            }
        }
        if s.get("room")?.truth()? {
            return Ok(Flow::Return(dict(vec![
                (v("kind"), v("vacuum")),
                (
                    v("params"),
                    dict(vec![
                        (v("room"), s.get("room")?),
                        (v("mode"), {
                            if s.get("mop")?.truth()? {
                                v("mop")
                            } else {
                                v("vacuum")
                            }
                        }),
                    ])?,
                ),
            ])?));
        }
        return Ok(Flow::Return(none()));
    }
    s.set("room", s.get("_room_of")?.call(vec![s.get("t")?])?)?;

    if (!s.get("room")?.is(none()) && !s.get("prev_mode")?.is(none())) {
        return Ok(Flow::Return(dict(vec![
            (v("kind"), v("vacuum")),
            (
                v("params"),
                dict(vec![
                    (v("room"), s.get("room")?),
                    (v("mode"), {
                        if s.get("mop")?.truth()? {
                            v("mop")
                        } else {
                            s.get("prev_mode")?
                        }
                    }),
                ])?,
            ),
        ])?));
    }
    if s.get("re")?
        .m(
            "search",
            vec![
                v("(?:выключи|останови|погаси)\\s+телевизор|телевизор\\s+(?:выключи|стоп)"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(dict(vec![
            (v("kind"), v("tv")),
            (v("params"), dict(vec![(v("on"), v(false))])?),
        ])?));
    }
    if s.get("re")?
        .m(
            "search",
            vec![v("включи\\s+телевизор|телевизор\\s+включи"), s.get("t")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(dict(vec![
            (v("kind"), v("tv")),
            (v("params"), dict(vec![(v("on"), v(true))])?),
        ])?));
    }
    if s.get("re")?.m("search",vec![v("(?:поставь|останови|выключи|сделай|приостанови)\\s+(?:музыку\\s+)?(?:на\\s+)?паузу|(?:останови|выключи|приостанови)\\s+музыку|музыку\\s+(?:на\\s+паузу|останови|выключи)"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(dict(vec![(v("kind"),v("music_pause")),(v("params"),dict(vec![])?)])?));

}
    s.set(
        "m",
        s.get("re")?.m(
            "search",
            vec![v("напомни(?:\\s+мне)?\\s+(.+)"), s.get("t")?],
        )?,
    )?;

    if s.get("m")?.truth()? {
        s.set(
            "text",
            s.get("m")?
                .m("group", vec![v(1i64)])?
                .m("strip", vec![v(" ,.")])?,
        )?;

        {
            let [part0, part1] = s
                .get("interval_from")?
                .call(vec![op("add", vec![v("напомни "), s.get("text")?])?])?
                .unpack()?;
            s.set("delay", part0)?;
            s.set("rest", part1)?;
        }
        if s.get("delay")?.truth()? {
            s.set(
                "text",
                s.get("re")?
                    .m("sub", vec![v("^напомни\\s+"), v(""), s.get("rest")?])?
                    .m("strip", vec![v(" ,.")])?,
            )?;
        }
        return Ok(Flow::Return(dict(vec![
            (v("kind"), v("remind")),
            (
                v("params"),
                dict(vec![
                    (v("text"), s.get("text")?),
                    (v("delay"), {
                        let value = s.get("delay")?;
                        if value.truth()? { value } else { v(0i64) }
                    }),
                ])?,
            ),
        ])?));
    }
    s.set(
        "m",
        s.get("re")?.m(
            "search",
            vec![v("(?:скажи|сообщи|объяви|произнеси)\\s+(.+)"), s.get("t")?],
        )?,
    )?;

    if s.get("m")?.truth()? {
        return Ok(Flow::Return(dict(vec![
            (v("kind"), v("notify")),
            (
                v("params"),
                dict(vec![(
                    v("text"),
                    s.get("m")?
                        .m("group", vec![v(1i64)])?
                        .m("strip", vec![v(" ,.")])?,
                )])?,
            ),
        ])?));
    }
    if s.get("re")?.m("search",vec![v("(?:когда|пока|после)\\s+пылесос\\s+(?:закончит|верн[её]тся|верн[её]ться)|жд[уе]\\s+пылесос|пылесос\\s+(?:закончит|верн[её]тся)"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(dict(vec![(v("kind"),v("wait_vacuum")),(v("params"),dict(vec![])?)])?));

}
    Ok(Flow::Return(none()))
}

fn handle_looks_like_clause(s: Scope) -> Body {
    s.set("rest", s.get("rest")?.m("strip", vec![v(" ,;-")])?)?;

    if !(s.get("rest")?.truth()?) {
        return Ok(Flow::Return(v(false)));
    }
    if s.get("_ACTION_START")?
        .m("match", vec![s.get("rest")?])?
        .truth()?
    {
        return Ok(Flow::Return(v(true)));
    }
    if !s
        .get("parse_clause")?
        .call(vec![s.get("rest")?])?
        .is(none())
    {
        return Ok(Flow::Return(v(true)));
    }
    return Ok(Flow::Return(v(!s
        .get("_room_of")?
        .call(vec![s.get("normal")?.call(vec![s.get("rest")?])?])?
        .is(none()))));
    Ok(Flow::Next)
}

// Фраза -> [(кусочек, «ждём завершения», «sequencing connector»)]. «и» делит только перед действием.
fn handle_split_clauses(s: Scope) -> Body {
    s.set("marks", list(vec![])?)?;

    for item in tuple(vec![
        tuple(vec![s.get("_COMPLETION")?, v(true), v(false)])?,
        tuple(vec![s.get("_SEQ")?, v(false), v(true)])?,
    ])?
    .items()?
    {
        {
            let [part0, part1, part2] = item?.unpack()?;
            s.set("regex", part0)?;
            s.set("gated", part1)?;
            s.set("seq", part2)?;
        }
        for item in s
            .get("regex")?
            .m("finditer", vec![s.get("text")?])?
            .items()?
        {
            s.set("m", item?)?;
            let _ = s.get("marks")?.m(
                "append",
                vec![tuple(vec![
                    s.get("m")?.m("start", vec![])?,
                    s.get("m")?.m("end", vec![])?,
                    s.get("gated")?,
                    s.get("seq")?,
                ])?],
            )?;
        }
    }
    for item in s
        .get("re")?
        .m("finditer", vec![v(",?\\s+\\bи\\b\\s+"), s.get("text")?])?
        .items()?
    {
        s.set("m", item?)?;
        if (s
            .get("_looks_like_clause")?
            .call(vec![s.get("text")?.at(slice(
                s.get("m")?.m("end", vec![])?,
                none(),
                none(),
            )?)?])?
            .truth()?
            && !(s
                .get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("marks")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            {
                                let [part0, part1, part2, part3] = item?.unpack()?;
                                s.set("s", part0)?;
                                s.set("e", part1)?;
                                s.set("_", part2)?;
                                s.set("_", part3)?;
                            }
                            io.emit({
                                let left = s.get("s")?;
                                let right = s.get("m")?.m("start", vec![])?;
                                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                                    let left = right;
                                    let right = s.get("e")?;
                                    if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                                        let left = right;
                                        v(true)
                                    } else {
                                        v(false)
                                    }
                                } else {
                                    v(false)
                                }
                            })
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?))
        {
            let _ = s.get("marks")?.m(
                "append",
                vec![tuple(vec![
                    s.get("m")?.m("start", vec![])?,
                    s.get("m")?.m("end", vec![])?,
                    v(false),
                    v(false),
                ])?],
            )?;
        }
    }
    let _ = s.get("marks")?.m("sort", vec![])?;
    {
        let [part0, part1] = tuple(vec![list(vec![])?, v(0i64)])?.unpack()?;
        s.set("clauses", part0)?;
        s.set("pos", part1)?;
    }
    {
        let [part0, part1] = tuple(vec![v(false), v(false)])?.unpack()?;
        s.set("pending_gated", part0)?;
        s.set("pending_seq", part1)?;
    }
    for item in s.get("marks")?.items()? {
        {
            let [part0, part1, part2, part3] = item?.unpack()?;
            s.set("start", part0)?;
            s.set("end", part1)?;
            s.set("gated", part2)?;
            s.set("seq", part3)?;
        }
        s.set(
            "piece",
            s.get("text")?
                .at(slice(s.get("pos")?, s.get("start")?, none())?)?,
        )?;

        if s.get("piece")?.m("strip", vec![v(" ,;-")])?.truth()? {
            let _ = s.get("clauses")?.m(
                "append",
                vec![tuple(vec![
                    s.get("piece")?,
                    s.get("pending_gated")?,
                    s.get("pending_seq")?,
                ])?],
            )?;
        }
        s.set("pos", s.get("end")?)?;

        {
            let [part0, part1] = tuple(vec![s.get("gated")?, s.get("seq")?])?.unpack()?;
            s.set("pending_gated", part0)?;
            s.set("pending_seq", part1)?;
        }
    }
    s.set(
        "tail",
        s.get("text")?.at(slice(s.get("pos")?, none(), none())?)?,
    )?;

    if s.get("tail")?.m("strip", vec![v(" ,;-")])?.truth()? {
        let _ = s.get("clauses")?.m(
            "append",
            vec![tuple(vec![
                s.get("tail")?,
                s.get("pending_gated")?,
                s.get("pending_seq")?,
            ])?],
        )?;
    }
    return Ok(Flow::Return({
        let source = s.get("clauses")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1, part2] = item?.unpack()?;
                s.set("c", part0)?;
                s.set("g", part1)?;
                s.set("s", part2)?;
            }
            if !(s.get("c")?.m("strip", vec![v(" ,;-")])?.truth()?) {
                continue;
            }
            out.m(
                "append",
                vec![tuple(vec![
                    s.get("c")?.m("strip", vec![v(" ,;-")])?,
                    s.get("g")?,
                    s.get("s")?,
                ])?],
            )?;
        }
        out
    }));
    Ok(Flow::Next)
}

// Естественная фраза -> план шагов или None (не составное / не разобрано детерминированно).
fn handle_parse_plan(s: Scope) -> Body {
    s.set("now", {
        if s.get("now")?.is(none()) {
            s.get("time")?.m("time", vec![])?
        } else {
            s.get("now")?
        }
    })?;

    s.set("t", s.get("normal")?.call(vec![s.get("text")?])?)?;

    s.set(
        "t",
        s.get("re")?.m(
            "sub",
            vec![v("^(?:алиса|слушай алиса)\\b[\\s,]*"), v(""), s.get("t")?],
        )?,
    )?;

    s.set("t", s.get("_rewrite_after_hour")?.call(vec![s.get("t")?])?)?;

    s.set(
        "action",
        s.get("_ACTION_START")?.m("search", vec![s.get("t")?])?,
    )?;

    if !(s.get("action")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "head",
        s.get("t")?
            .at(slice(none(), s.get("action")?.m("start", vec![])?, none())?)?,
    )?;

    // маркер параллельности стоит перед глаголом и принадлежит первому кусочку, а не «времени»
    s.set("marker", v(""))?;

    s.set(
        "m",
        s.get("re")?.m(
            "search",
            vec![v("(?:одновременно|параллельно|пока)\\s+$"), s.get("head")?],
        )?,
    )?;

    if s.get("m")?.truth()? {
        s.set("marker", s.get("m")?.m("group", vec![v(0i64)])?)?;

        s.set(
            "head",
            s.get("head")?
                .at(slice(none(), s.get("m")?.m("start", vec![])?, none())?)?,
        )?;
    }
    {
        let [part0, part1, part2] = s
            .get("when")?
            .kw(
                vec![s.get("head")?],
                vec![("now", s.get("now")?), ("tz", s.get("tz")?)],
            )?
            .unpack()?;
        s.set("due", part0)?;
        s.set("recurrence", part1)?;
        s.set("_", part2)?;
    }
    if s.get("recurrence")?.truth()? {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "clauses",
        s.get("_split_clauses")?.call(vec![op(
            "add",
            vec![
                s.get("marker")?,
                s.get("t")?
                    .at(slice(s.get("action")?.m("start", vec![])?, none(), none())?)?,
            ],
        )?])?,
    )?;

    if op(
        "lt",
        vec![s.get("len")?.call(vec![s.get("clauses")?])?, v(2i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1, part2] = tuple(vec![list(vec![])?, none(), v(false)])?.unpack()?;
        s.set("steps", part0)?;
        s.set("prev_mode", part1)?;
        s.set("parallel_seen", part2)?;
    }
    for item in s.get("clauses")?.items()? {
        {
            let [part0, part1, part2] = item?.unpack()?;
            s.set("clause", part0)?;
            s.set("gated", part1)?;
            s.set("seq", part2)?;
        }
        s.set(
            "parallel",
            s.get("bool")?.call(vec![
                s.get("_PARALLEL")?.m("match", vec![s.get("clause")?])?,
            ])?,
        )?;

        if s.get("parallel")?.truth()? {
            s.set(
                "clause",
                s.get("_PARALLEL")?
                    .m("sub", vec![v(""), s.get("clause")?])?,
            )?;

            s.set("parallel_seen", v(true))?;
        } else {
            if s.get("seq")?.truth()? {
                s.set("parallel_seen", v(false))?;
            }
        }
        s.set(
            "step",
            s.get("parse_clause")?
                .call(vec![s.get("clause")?, s.get("prev_mode")?])?,
        )?;

        if s.get("step")?.is(none()) {
            return Ok(Flow::Return(none()));
        }
        {
            let value = s.get("gated")?;
            s.get("step")?.put(v("gated"), value)?;
        }
        {
            let value = {
                let value = s.get("parallel")?;
                if value.truth()? {
                    value
                } else {
                    s.get("parallel_seen")?
                }
            };
            s.get("step")?.put(v("parallel"), value)?;
        }
        let _ = s.get("step")?.m("setdefault", vec![v("wait"), v(false)])?;
        if op("eq", vec![s.get("step")?.at(v("kind"))?, v("vacuum")])?.truth()? {
            s.set("prev_mode", s.get("step")?.at(v("params"))?.at(v("mode"))?)?;
        }
        let _ = s.get("steps")?.m("append", vec![s.get("step")?])?;
    }
    if !(s
        .get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("steps")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("s", item?)?;
                    io.emit(v(s.get("PHYSICAL")?.has(s.get("s")?.at(v("kind"))?)?))
                        .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    // «когда закончишь» — предыдущие уборки должны завершиться фактически
    for item in s.get("enumerate")?.call(vec![s.get("steps")?])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("step", part1)?;
        }
        if s.get("step")?.at(v("gated"))?.truth()? {
            for item in s
                .get("steps")?
                .at(slice(none(), s.get("i")?, none())?)?
                .items()?
            {
                s.set("prev", item?)?;
                if op("eq", vec![s.get("prev")?.at(v("kind"))?, v("vacuum")])?.truth()? {
                    {
                        let value = v(true);
                        s.get("prev")?.put(v("wait"), value)?;
                    }
                }
            }
        }
    }
    return Ok(Flow::Return(dict(vec![
        (v("due"), {
            let value = s.get("due")?;
            if value.truth()? { value } else { s.get("now")? }
        }),
        (v("steps"), s.get("steps")?),
        (
            v("label"),
            s.get("make_label")?.call(vec![s.get("steps")?])?,
        ),
        (v("gated"), v(false)),
    ])?));
    Ok(Flow::Next)
}

fn handle_make_label(s: Scope) -> Body {
    s.set("parts", list(vec![])?)?;

    for item in s.get("steps")?.items()? {
        s.set("s", item?)?;
        s.set("kind", s.get("s")?.at(v("kind"))?)?;

        if op("eq", vec![s.get("kind")?, v("vacuum")])?.truth()? {
            s.set("mode", {
                if op(
                    "eq",
                    vec![
                        s.get("s")?.at(v("params"))?.m("get", vec![v("mode")])?,
                        v("mop"),
                    ],
                )?
                .truth()?
                {
                    v("влажная")
                } else {
                    v("сухая")
                }
            })?;

            let _ = s.get("parts")?.m(
                "append",
                vec![combine(vec![
                    format_field(s.get("mode")?, "", v(""))?,
                    v(" уборка: "),
                    format_field(
                        {
                            let value = s.get("s")?.at(v("params"))?.m("get", vec![v("room")])?;
                            if value.truth()? {
                                value
                            } else {
                                v("все комнаты")
                            }
                        },
                        "",
                        v(""),
                    )?,
                ])?],
            )?;
        } else {
            if op("eq", vec![s.get("kind")?, v("vacuum_dock")])?.truth()? {
                let _ = s.get("parts")?.m("append", vec![v("пылесос на базу")])?;
            } else {
                if op("eq", vec![s.get("kind")?, v("lotok")])?.truth()? {
                    let _ = s.get("parts")?.m("append", vec![v("очистка лотка")])?;
                } else {
                    if op("eq", vec![s.get("kind")?, v("tv")])?.truth()? {
                        let _ = s.get("parts")?.m(
                            "append",
                            vec![op(
                                "add",
                                vec![v("телевизор "), {
                                    if s.get("s")?
                                        .at(v("params"))?
                                        .m("get", vec![v("on")])?
                                        .truth()?
                                    {
                                        v("включить")
                                    } else {
                                        v("выключить")
                                    }
                                }],
                            )?],
                        )?;
                    } else {
                        if op("eq", vec![s.get("kind")?, v("music_pause")])?.truth()? {
                            let _ = s.get("parts")?.m("append", vec![v("музыка на паузу")])?;
                        } else {
                            if op("eq", vec![s.get("kind")?, v("remind")])?.truth()? {
                                let _ = s.get("parts")?.m(
                                    "append",
                                    vec![combine(vec![
                                        v("напоминание: "),
                                        format_field(
                                            s.get("s")?
                                                .at(v("params"))?
                                                .m("get", vec![v("text"), v("")])?,
                                            "",
                                            v(""),
                                        )?,
                                    ])?],
                                )?;
                            } else {
                                if op("eq", vec![s.get("kind")?, v("notify")])?.truth()? {
                                    let _ = s.get("parts")?.m(
                                        "append",
                                        vec![combine(vec![
                                            v("сообщение: "),
                                            format_field(
                                                s.get("s")?
                                                    .at(v("params"))?
                                                    .m("get", vec![v("text"), v("")])?,
                                                "",
                                                v(""),
                                            )?,
                                        ])?],
                                    )?;
                                } else {
                                    if op("eq", vec![s.get("kind")?, v("wait_vacuum")])?.truth()? {
                                        let _ = s
                                            .get("parts")?
                                            .m("append", vec![v("ожидание пылесоса")])?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return Ok(Flow::Return(
        v(", ")
            .m("join", vec![s.get("parts")?])?
            .at(slice(none(), v(300i64), none())?)?,
    ));
    Ok(Flow::Next)
}

// Модель как парсер намерения: строгий JSON, whitelist действий, без выполнения.
async fn handle_llm_parse(s: Scope, io: Events) -> Body {
    s.set("dialog", s.get("assistant")?.attr("svc")?.attr("dialog")?)?;

    match (match async {
        s.set("chunks", list(vec![])?)?;

        s.set(
            "tokens",
            s.get("dialog")?.attr("_tokens")?.kw(
                vec![list(vec![
                    dict(vec![
                        (v("role"), v("system")),
                        (v("content"), s.get("_PLAN_SYSTEM")?),
                    ])?,
                    dict(vec![
                        (v("role"), v("user")),
                        (
                            v("content"),
                            s.get("text")?.at(slice(none(), v(600i64), none())?)?,
                        ),
                    ])?,
                ])?],
                vec![
                    (
                        "fallback",
                        s.get("bool")?.call(vec![{
                            let value = s
                                .get("assistant")?
                                .attr("svc")?
                                .attr("cfg")?
                                .attr("llm")?
                                .attr("fallback_base_url")?;
                            if !value.truth()? {
                                value
                            } else {
                                op(
                                    "lt",
                                    vec![
                                        s.get("time")?.m("monotonic", vec![])?,
                                        s.get("dialog")?.attr("_primary_retry_at")?,
                                    ],
                                )?
                            }
                        }])?,
                    ),
                    ("max_tokens", v(500i64)),
                    ("json_mode", v(true)),
                ],
            )?,
        )?;

        match ({
            let pending: Body = async {
                {
                    let manager = s.get("asyncio")?.m("timeout", vec![v(25i64)])?;
                    let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
                    let pending: Body = async {
                        let stream = builtin("aiter")?.call(vec![s.get("tokens")?])?;
                        while let Some(item) = stream.next_async(&io).await? {
                            s.set("chunk", item)?;
                            let _ = s.get("chunks")?.m("append", vec![s.get("chunk")?])?;
                            if op(
                                "gt",
                                vec![
                                    s.get("sum")?.call(vec![
                                        s.get("map")?
                                            .call(vec![s.get("len")?, s.get("chunks")?])?,
                                    ])?,
                                    v(4000i64),
                                ],
                            )?
                            .truth()?
                            {
                                return Err(error(
                                    s.get("ValueError")?.call(vec![v("plan parse too long")])?,
                                ));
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
            match async {
                let _ = io.wait(s.get("tokens")?.m("aclose", vec![])?).await?;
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
        s.set(
            "raw",
            s.get("re")?.attr("sub")?.kw(
                vec![
                    v("<think>.*?</think>"),
                    v(""),
                    v("").m("join", vec![s.get("chunks")?])?,
                ],
                vec![("flags", s.get("re")?.attr("S")?)],
            )?,
        )?;

        s.set(
            "data",
            s.get("json")?.m(
                "loads",
                vec![s.get("raw")?.at(slice(
                    s.get("raw")?.m("index", vec![v("{")])?,
                    op(
                        "add",
                        vec![s.get("raw")?.m("rindex", vec![v("}")])?, v(1i64)],
                    )?,
                    none(),
                )?)?],
            )?,
        )?;

        s.set("steps_raw", s.get("data")?.m("get", vec![v("steps")])?)?;

        if (!(s
            .get("isinstance")?
            .call(vec![s.get("steps_raw")?, s.get("list")?])?
            .truth()?)
            || !({
                let left = v(1i64);
                let right = s.get("len")?.call(vec![s.get("steps_raw")?])?;
                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = v(10i64);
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
            return Ok(Flow::Return(none()));
        }
        s.set("steps", list(vec![])?)?;

        for item in s.get("steps_raw")?.items()? {
            s.set("s", item?)?;
            if (!(s
                .get("isinstance")?
                .call(vec![s.get("s")?, s.get("dict")?])?
                .truth()?)
                || !s
                    .get("STEP_KINDS")?
                    .has(s.get("s")?.m("get", vec![v("kind")])?)?)
            {
                return Ok(Flow::Return(none()));
            }
            s.set("kind", s.get("s")?.at(v("kind"))?)?;

            s.set(
                "base",
                dict(vec![
                    (v("kind"), s.get("kind")?),
                    (v("gated"), v(false)),
                    (
                        v("parallel"),
                        s.get("bool")?
                            .call(vec![s.get("s")?.m("get", vec![v("parallel")])?])?,
                    ),
                    (v("wait"), v(false)),
                ])?,
            )?;

            if op("eq", vec![s.get("kind")?, v("vacuum")])?.truth()? {
                s.set("room", s.get("s")?.m("get", vec![v("room")])?)?;

                if (!s.get("room")?.is(none()) && !s.get("ROOMS")?.has(s.get("room")?)?) {
                    return Ok(Flow::Return(none()));
                }
                s.set("mode", s.get("s")?.m("get", vec![v("mode"), v("vacuum")])?)?;

                if !tuple(vec![v("vacuum"), v("mop")])?.has(s.get("mode")?)? {
                    return Ok(Flow::Return(none()));
                }
                {
                    let value = dict(vec![
                        (v("room"), s.get("room")?),
                        (v("mode"), s.get("mode")?),
                    ])?;
                    s.get("base")?.put(v("params"), value)?;
                }
                {
                    let value = s
                        .get("bool")?
                        .call(vec![s.get("s")?.m("get", vec![v("wait")])?])?;
                    s.get("base")?.put(v("wait"), value)?;
                }
            } else {
                if op("eq", vec![s.get("kind")?, v("tv")])?.truth()? {
                    {
                        let value = dict(vec![(
                            v("on"),
                            s.get("bool")?
                                .call(vec![s.get("s")?.m("get", vec![v("on")])?])?,
                        )])?;
                        s.get("base")?.put(v("params"), value)?;
                    }
                } else {
                    if tuple(vec![v("remind"), v("notify")])?.has(s.get("kind")?)? {
                        s.set(
                            "text_step",
                            s.get("str")?
                                .call(vec![{
                                    let value = s.get("s")?.m("get", vec![v("text")])?;
                                    if value.truth()? { value } else { v("") }
                                }])?
                                .m("strip", vec![])?
                                .at(slice(none(), v(300i64), none())?)?,
                        )?;

                        if !(s.get("text_step")?.truth()?) {
                            return Ok(Flow::Return(none()));
                        }
                        if op("eq", vec![s.get("kind")?, v("remind")])?.truth()? {
                            s.set("delay", s.get("s")?.m("get", vec![v("delay_sec")])?)?;

                            s.set("delay", {
                                if (s
                                    .get("isinstance")?
                                    .call(vec![
                                        s.get("delay")?,
                                        tuple(vec![s.get("int")?, s.get("float")?])?,
                                    ])?
                                    .truth()?
                                    && {
                                        let left = v(0i64);
                                        let right = s.get("delay")?;
                                        if op("le", vec![left.clone(), right.clone()])?.truth()? {
                                            let left = right;
                                            let right = op("mul", vec![v(7i64), v(86400i64)])?;
                                            if op("le", vec![left.clone(), right.clone()])?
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
                                    .truth()?)
                                {
                                    s.get("float")?.call(vec![s.get("delay")?])?
                                } else {
                                    v(0i64)
                                }
                            })?;

                            {
                                let value = dict(vec![
                                    (v("text"), s.get("text_step")?),
                                    (v("delay"), s.get("delay")?),
                                ])?;
                                s.get("base")?.put(v("params"), value)?;
                            }
                        } else {
                            {
                                let value = dict(vec![(v("text"), s.get("text_step")?)])?;
                                s.get("base")?.put(v("params"), value)?;
                            }
                        }
                    } else {
                        {
                            let value = dict(vec![])?;
                            s.get("base")?.put(v("params"), value)?;
                        }
                    }
                }
            }
            let _ = s.get("steps")?.m("append", vec![s.get("base")?])?;
        }
        if !(s
            .get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("steps")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("s", item?)?;
                        io.emit(v(s.get("PHYSICAL")?.has(s.get("s")?.at(v("kind"))?)?))
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        s.set("start", s.get("data")?.m("get", vec![v("start")])?)?;

        s.set("due", none())?;

        if (s
            .get("isinstance")?
            .call(vec![s.get("start")?, s.get("str")?])?
            .truth()?
            && s.get("start")?.m("strip", vec![])?.truth()?)
        {
            {
                let [part0, part1, part2] = s
                    .get("when")?
                    .kw(
                        vec![
                            s.get("_rewrite_after_hour")?
                                .call(vec![s.get("start")?.m("strip", vec![])?])?,
                        ],
                        vec![("tz", s.get("assistant")?.attr("tz")?)],
                    )?
                    .unpack()?;
                s.set("due", part0)?;
                s.set("recurrence", part1)?;
                s.set("_", part2)?;
            }
            if (s.get("recurrence")?.truth()?
                || (s.get("due")?.truth()?
                    && op(
                        "lt",
                        vec![
                            s.get("due")?,
                            op("sub", vec![s.get("time")?.m("time", vec![])?, v(60i64)])?,
                        ],
                    )?
                    .truth()?))
            {
                return Ok(Flow::Return(none()));
            }
        }
        return Ok(Flow::Return(dict(vec![
            (v("due"), s.get("due")?),
            (v("steps"), s.get("steps")?),
            (
                v("label"),
                s.get("make_label")?.call(vec![s.get("steps")?])?,
            ),
            (v("gated"), v(false)),
            (v("via_llm"), v(true)),
        ])?));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s.get("log")?.attr("exception")?.kw(
                vec![v("Модель не смогла разобрать составное поручение")],
                vec![("exc_info", exception(&failure))],
            )?;
            Ok(Flow::Return(none()))
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_planengine_init(s: Scope) -> Body {
    {
        let value = s.get("assistant")?;
        s.get("self")?.field("a", value)?;
    }
    {
        let value = s.get("assistant")?.attr("store")?;
        s.get("self")?.field("store", value)?;
    }
    {
        let value = s.get("assistant")?.attr("svc")?;
        s.get("self")?.field("svc", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("_poll", value)?;
    }
    {
        let value = s.get("asyncio")?.m("Lock", vec![])?;
        s.get("self")?.field("_lock", value)?;
    }
    Ok(Flow::Next)
}

async fn handle_planengine_tick(s: Scope, io: Events) -> Body {
    if !(s
        .get("self")?
        .attr("store")?
        .m("plans_active", vec![])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    {
        let manager = s.get("self")?.attr("_lock")?;
        let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
        let pending: Body = async {
            for item in s
                .get("self")?
                .attr("store")?
                .m("plans_active", vec![])?
                .items()?
            {
                s.set("plan", item?)?;
                match (match async {
                    let _ = io
                        .wait(
                            s.get("self")?
                                .m("_tick_plan", vec![s.get("plan")?, s.get("now")?])?,
                        )
                        .await?;
                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await
                {
                    Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                        let _ = s.get("log")?.attr("exception")?.kw(
                            vec![
                                v("Ошибка планировщика составного задания %s"),
                                s.get("plan")?.at(v("id"))?,
                            ],
                            vec![("exc_info", exception(&failure))],
                        )?;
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

async fn handle_planengine_tick_plan(s: Scope, io: Events) -> Body {
    s.set("device", s.get("plan")?.at(v("device"))?)?;

    if op("eq", vec![s.get("plan")?.at(v("status"))?, v("paused")])?.truth()? {
        for item in s
            .get("self")?
            .attr("store")?
            .m("steps", vec![s.get("plan")?.at(v("id"))?])?
            .items()?
        {
            s.set("step", item?)?;
            if op("eq", vec![s.get("step")?.at(v("status"))?, v("waiting")])?.truth()? {
                let _ = s.get("self")?.attr("a")?.m(
                    "background_task",
                    vec![
                        tuple(vec![v("plan-poll"), s.get("step")?.at(v("id"))?])?,
                        s.get("self")?.m(
                            "_poll_step",
                            vec![s.get("plan")?, s.get("step")?, s.get("now")?],
                        )?,
                    ],
                )?;
            }
        }
        return Ok(Flow::Return(none()));
    }
    if op("eq", vec![s.get("plan")?.at(v("status"))?, v("planned")])?.truth()? {
        if op("gt", vec![s.get("plan")?.at(v("due"))?, s.get("now")?])?.truth()? {
            return Ok(Flow::Return(none()));
        }
        let _ = s.get("self")?.attr("store")?.attr("update_plan")?.kw(
            vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
            vec![("status", v("running"))],
        )?;
        if op(
            "gt",
            vec![
                op("sub", vec![s.get("now")?, s.get("plan")?.at(v("created"))?])?,
                v(60i64),
            ],
        )?
        .truth()?
        {
            let _ = s.get("self")?.attr("store")?.m(
                "enqueue",
                vec![
                    s.get("device")?,
                    combine(vec![
                        v("Приступаю к заданию: "),
                        format_field(s.get("plan")?.at(v("label"))?, "", v(""))?,
                        v("."),
                    ])?,
                    none(),
                    s.get("now")?,
                ],
            )?;
        }
        {
            let value = v("running");
            s.get("plan")?.put(v("status"), value)?;
        }
    }
    s.set(
        "steps",
        s.get("self")?
            .attr("store")?
            .m("steps", vec![s.get("plan")?.at(v("id"))?])?,
    )?;

    if !(s.get("steps")?.truth()?) {
        let _ = s.get("self")?.attr("store")?.attr("update_plan")?.kw(
            vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
            vec![("status", v("done"))],
        )?;
        return Ok(Flow::Return(none()));
    }
    s.set("statuses", {
        let source = s.get("steps")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            out.m("add", vec![s.get("s")?.at(v("status"))?])?;
        }
        out
    })?;

    if op(
        "and_",
        vec![s.get("statuses")?, set(vec![v("failed"), v("unknown")])?],
    )?
    .truth()?
    {
        if op("ne", vec![s.get("plan")?.at(v("status"))?, v("failed")])?.truth()? {
            let _ = s.get("self")?.attr("store")?.attr("update_plan")?.kw(
                vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
                vec![("status", v("failed"))],
            )?;
        }
        return Ok(Flow::Return(none()));
    }
    s.set("done_ids", {
        let source = s.get("steps")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            if !(tuple(vec![v("done"), v("cancelled")])?.has(s.get("s")?.at(v("status"))?)?) {
                continue;
            }
            out.m("add", vec![s.get("s")?.at(v("id"))?])?;
        }
        out
    })?;

    if op(
        "eq",
        vec![s.get("done_ids")?, {
            let source = s.get("steps")?;
            let s = s.child()?;
            let out = set(vec![])?;
            for item in source.items()? {
                s.set("s", item?)?;
                out.m("add", vec![s.get("s")?.at(v("id"))?])?;
            }
            out
        }],
    )?
    .truth()?
    {
        let _ = s.get("self")?.attr("store")?.attr("update_plan")?.kw(
            vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
            vec![("status", v("done"))],
        )?;
        let _ = s.get("self")?.attr("store")?.m(
            "enqueue",
            vec![
                s.get("device")?,
                combine(vec![
                    v("Задание выполнено: "),
                    format_field(s.get("plan")?.at(v("label"))?, "", v(""))?,
                    v("."),
                ])?,
                none(),
                s.get("now")?,
            ],
        )?;
        return Ok(Flow::Return(none()));
    }
    for item in s.get("steps")?.items()? {
        s.set("step", item?)?;
        if op("eq", vec![s.get("step")?.at(v("status"))?, v("waiting")])?.truth()? {
            let _ = s.get("self")?.attr("a")?.m(
                "background_task",
                vec![
                    tuple(vec![v("plan-poll"), s.get("step")?.at(v("id"))?])?,
                    s.get("self")?.m(
                        "_poll_step",
                        vec![s.get("plan")?, s.get("step")?, s.get("now")?],
                    )?,
                ],
            )?;
        }
    }
    for item in s.get("steps")?.items()? {
        s.set("step", item?)?;
        if (op("ne", vec![s.get("step")?.at(v("status"))?, v("pending")])?.truth()?
            || op("gt", vec![s.get("step")?.at(v("due"))?, s.get("now")?])?.truth()?)
        {
            continue;
        }
        s.set(
            "deps",
            s.get("json")?
                .m("loads", vec![s.get("step")?.at(v("deps"))?])?,
        )?;

        if !(s
            .get("all")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("deps")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("d", item?)?;
                        io.emit(v(s.get("done_ids")?.has(s.get("d")?)?)).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
        {
            continue;
        }
        if (op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()?
            && tuple(vec![v("vacuum"), v("cinema")])?.has(s.get("step")?.at(v("kind"))?)?)
        {
            s.set("occupied", s.get("self")?.attr("store")?.attr("db")?.m("execute",vec![v("SELECT 1 FROM plan_steps s JOIN plans p ON s.plan_id=p.id\n                    WHERE p.device=? AND s.kind=? AND s.status IN ('running','waiting','unknown')\n                    AND p.status!='cancelled' LIMIT 1"),tuple(vec![s.get("device")?,s.get("step")?.at(v("kind"))?])?])?.m("fetchone",vec![])?)?;

            if s.get("occupied")?.truth()? {
                continue;
            }
        }
        if (op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()?
            && tuple(vec![v("remind"), v("notify")])?.has(s.get("step")?.at(v("kind"))?)?)
        {
            // Both the claim and the job are local. Never leave a running step
            // waiting for a background callback across a process restart.
            let _ = s.get("taskboard")?.m(
                "deliver",
                vec![
                    s.get("self")?.attr("store")?,
                    s.get("step")?,
                    s.get("device")?,
                    s.get("now")?,
                ],
            )?;
            continue;
        }
        // Статус фиксируется синхронно, чтобы следующий тик не отправил шаг дважды.
        s.set(
            "attempts",
            op(
                "add",
                vec![
                    {
                        let value = s.get("step")?.at(v("attempts"))?;
                        if value.truth()? { value } else { v(0i64) }
                    },
                    v(1i64),
                ],
            )?,
        )?;

        let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
            vec![s.get("step")?.at(v("id"))?],
            vec![
                ("status", v("running")),
                ("started", s.get("now")?),
                ("attempts", s.get("attempts")?),
            ],
        )?;
        s.set(
            "running",
            s.get("dict")?.kw(
                vec![s.get("step")?],
                vec![
                    ("status", v("running")),
                    ("started", s.get("now")?),
                    ("attempts", s.get("attempts")?),
                ],
            )?,
        )?;

        let _ = s.get("self")?.attr("a")?.m(
            "background_task",
            vec![
                tuple(vec![v("plan-step"), s.get("step")?.at(v("id"))?])?,
                s.get("self")?.m(
                    "_execute_step",
                    vec![s.get("plan")?, s.get("running")?, s.get("now")?],
                )?,
            ],
        )?;
    }
    Ok(Flow::Next)
}

fn handle_planengine_route_cancelled(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = v(tuple(vec![v("voice_rooms"), v("workspace")])?
            .has(s.get("plan")?.m("get", vec![v("source")])?)?);
        if !value.truth()? {
            value
        } else {
            op(
                "eq",
                vec![
                    {
                        let value = s.get("self")?.attr("store")?.m(
                            "plan",
                            vec![s.get("plan")?.at(v("id"))?, s.get("plan")?.at(v("device"))?],
                        )?;
                        if value.truth()? { value } else { dict(vec![])? }
                    }
                    .m("get", vec![v("status")])?,
                    v("cancelled"),
                ],
            )?
        }
    }));
    Ok(Flow::Next)
}

async fn handle_planengine_execute_step(s: Scope, io: Events) -> Body {
    // Статус running уже зафиксирован планировщиком ДО отправки команды:
    // после аварии шаг не повторяется вслепую.
    s.set("device", s.get("plan")?.at(v("device"))?)?;

    {
        let [part0, part1] = tuple(vec![
            s.get("step")?.at(v("kind"))?,
            s.get("json")?
                .m("loads", vec![s.get("step")?.at(v("params"))?])?,
        ])?
        .unpack()?;
        s.set("kind", part0)?;
        s.set("params", part1)?;
    }
    match (match async {
        if (op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()?
            && s.get("self")?
                .m("_route_cancelled", vec![s.get("plan")?])?
                .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        if op("eq", vec![s.get("kind")?, v("cinema")])?.truth()? {
            return Ok(Flow::Return(
                io.wait(s.get("taskboard")?.m(
                    "cinema",
                    vec![
                        s.get("self")?,
                        s.get("plan")?,
                        s.get("step")?,
                        s.get("now")?,
                    ],
                )?)
                .await?,
            ));
        }
        if op("eq", vec![s.get("kind")?, v("vacuum")])?.truth()? {
            if s.get("self")?
                .m("_route_cancelled", vec![s.get("plan")?])?
                .truth()?
            {
                return Ok(Flow::Return(none()));
            }
            if op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()? {
                s.set(
                    "state",
                    io.wait(s.get("self")?.m("_vacuum_state", vec![])?).await?,
                )?;

                if s.get("self")?
                    .m("_route_cancelled", vec![s.get("plan")?])?
                    .truth()?
                {
                    return Ok(Flow::Return(none()));
                }
                if !(s
                    .get("self")?
                    .m("_docked", vec![s.get("state")?])?
                    .truth()?
                    || op("eq", vec![s.get("state")?, v("idle")])?.truth()?)
                {
                    let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                        vec![s.get("step")?.at(v("id"))?],
                        vec![
                            ("status", v("failed")),
                            ("finished", s.get("now")?),
                            ("result", v("Робот занят или недоступен")),
                        ],
                    )?;
                    let _ = s.get("taskboard")?.m(
                        "mark",
                        vec![
                            s.get("self")?.attr("store")?,
                            s.get("step")?,
                            v("Робот занят или недоступен. Запуск отложен"),
                        ],
                    )?;
                    return Ok(Flow::Return(none()));
                }
            }
            s.set(
                "speech",
                io.wait(s.get("self")?.attr("svc")?.attr("vacuum")?.m(
                    "execute",
                    vec![s.get("VacuumCommand")?.call(vec![
                        s.get("params")?.m("get", vec![v("room")])?,
                        s.get("params")?.m("get", vec![v("mode"), v("vacuum")])?,
                        v("clean"),
                    ])?],
                )?)
                .await?,
            )?;

            if s.get("self")?
                .m("_route_cancelled", vec![s.get("plan")?])?
                .truth()?
            {
                return Ok(Flow::Return(none()));
            }
            if !(s
                .get("getattr")?
                .call(vec![
                    s.get("self")?.attr("svc")?.attr("vacuum")?,
                    v("last_ok"),
                    op("ne", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?,
                ])?
                .truth()?)
            {
                // The adapter also returns last_ok=False on a lost response.
                // The robot may already be cleaning. Block other work until checked.
                s.set("status", {
                    if op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()? {
                        v("unknown")
                    } else {
                        v("failed")
                    }
                })?;

                let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                    vec![s.get("step")?.at(v("id"))?],
                    vec![
                        ("status", s.get("status")?),
                        ("finished", s.get("now")?),
                        ("result", s.get("speech")?),
                    ],
                )?;
                if op("eq", vec![s.get("status")?, v("unknown")])?.truth()? {
                    s.set(
                        "speech",
                        v("Нет подтверждения отправки. Проверь состояние робота перед повтором."),
                    )?;

                    let _ = s.get("taskboard")?.m(
                        "mark",
                        vec![
                            s.get("self")?.attr("store")?,
                            s.get("step")?,
                            s.get("speech")?,
                        ],
                    )?;
                }
                let _ = s.get("self")?.m(
                    "_report_problem",
                    vec![
                        s.get("device")?,
                        s.get("plan")?,
                        s.get("step")?,
                        s.get("speech")?,
                    ],
                )?;
            } else {
                if (s.get("params")?.m("get", vec![v("wait")])?.truth()?
                    || s.get("step")?.at(v("wait_after"))?.truth()?)
                {
                    let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                        vec![s.get("step")?.at(v("id"))?],
                        vec![("status", v("waiting")), ("result", s.get("speech")?)],
                    )?;
                    if op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()? {
                        let _ = s.get("taskboard")?.m(
                            "mark",
                            vec![
                                s.get("self")?.attr("store")?,
                                s.get("step")?,
                                v("Отправлено. Жду начала уборки"),
                            ],
                        )?;
                    }
                    {
                        let value = dict(vec![
                            (v("seen"), v(false)),
                            (v("since"), s.get("now")?),
                            (v("last"), v(0.0f64)),
                        ])?;
                        s.get("self")?
                            .attr("_poll")?
                            .put(s.get("step")?.at(v("id"))?, value)?;
                    }
                } else {
                    let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                        vec![s.get("step")?.at(v("id"))?],
                        vec![
                            ("status", v("done")),
                            ("finished", s.get("now")?),
                            ("result", s.get("speech")?),
                        ],
                    )?;
                }
            }
        } else {
            if op("eq", vec![s.get("kind")?, v("vacuum_dock")])?.truth()? {
                s.set(
                    "speech",
                    io.wait(s.get("self")?.attr("svc")?.attr("vacuum")?.m(
                        "execute",
                        vec![s.get("VacuumCommand")?.call(vec![none(),v("vacuum"),v("dock")])?],
                    )?)
                    .await?,
                )?;

                s.set("status", {
                    if (op("ne", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()?
                        || s.get("getattr")?
                            .call(vec![
                                s.get("self")?.attr("svc")?.attr("vacuum")?,
                                v("last_ok"),
                                v(false),
                            ])?
                            .truth()?)
                    {
                        v("done")
                    } else {
                        v("unknown")
                    }
                })?;

                let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                    vec![s.get("step")?.at(v("id"))?],
                    vec![
                        ("status", s.get("status")?),
                        ("finished", s.get("now")?),
                        ("result", s.get("speech")?),
                    ],
                )?;
            } else {
                if op("eq", vec![s.get("kind")?, v("lotok")])?.truth()? {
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

                    s.set(
                        "ok",
                        s.get("speech")?.m(
                            "startswith",
                            vec![tuple(vec![v("Начинаю"), v("Лоток уже")])?],
                        )?,
                    )?;

                    let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                        vec![s.get("step")?.at(v("id"))?],
                        vec![
                            ("status", {
                                if s.get("ok")?.truth()? {
                                    v("done")
                                } else {
                                    v("failed")
                                }
                            }),
                            ("finished", s.get("now")?),
                            ("result", s.get("speech")?),
                        ],
                    )?;
                    if !(s.get("ok")?.truth()?) {
                        let _ = s.get("self")?.m(
                            "_report_problem",
                            vec![
                                s.get("device")?,
                                s.get("plan")?,
                                s.get("step")?,
                                s.get("speech")?,
                            ],
                        )?;
                    }
                } else {
                    if op("eq", vec![s.get("kind")?, v("tv")])?.truth()? {
                        s.set(
                            "speech",
                            io.wait(s.get("self")?.attr("svc")?.attr("emby")?.m(
                                "execute",
                                vec![
                                    s.get("Command")?.call(vec![{
                                        if s.get("params")?.m("get", vec![v("on")])?.truth()? {
                                            v("on")
                                        } else {
                                            v("off")
                                        }
                                    }])?,
                                    s.get("device")?,
                                ],
                            )?)
                            .await?,
                        )?;

                        s.set(
                            "ok",
                            s.get("speech")?.m(
                                "startswith",
                                vec![tuple(vec![
                                    v("Телевизор включён"),
                                    v("Выключаю телевизор"),
                                ])?],
                            )?,
                        )?;

                        let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                            vec![s.get("step")?.at(v("id"))?],
                            vec![
                                ("status", {
                                    if (s.get("ok")?.truth()?
                                        || op(
                                            "ne",
                                            vec![s.get("plan")?.at(v("source"))?, v("workspace")],
                                        )?
                                        .truth()?)
                                    {
                                        v("done")
                                    } else {
                                        v("unknown")
                                    }
                                }),
                                ("finished", s.get("now")?),
                                ("result", s.get("speech")?),
                            ],
                        )?;
                    } else {
                        if op("eq", vec![s.get("kind")?, v("music_pause")])?.truth()? {
                            s.set(
                                "speech",
                                io.wait(
                                    s.get("self")?
                                        .attr("a")?
                                        .m("action", vec![s.get("device")?, v("music_off")])?,
                                )
                                .await?,
                            )?;

                            s.set("ok", v(s.get("speech")?.has(v("пауз"))?))?;

                            let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                                vec![s.get("step")?.at(v("id"))?],
                                vec![
                                    ("status", {
                                        if s.get("ok")?.truth()? {
                                            v("done")
                                        } else {
                                            v("failed")
                                        }
                                    }),
                                    ("finished", s.get("now")?),
                                    ("result", s.get("speech")?),
                                ],
                            )?;
                            if !(s.get("ok")?.truth()?) {
                                let _ = s.get("self")?.m(
                                    "_report_problem",
                                    vec![
                                        s.get("device")?,
                                        s.get("plan")?,
                                        s.get("step")?,
                                        s.get("speech")?,
                                    ],
                                )?;
                            }
                        } else {
                            if op("eq", vec![s.get("kind")?, v("remind")])?.truth()? {
                                s.set(
                                    "delay",
                                    s.get("float")?.call(vec![{
                                        let value = s.get("params")?.m("get", vec![v("delay")])?;
                                        if value.truth()? { value } else { v(0i64) }
                                    }])?,
                                )?;

                                s.set(
                                    "jid",
                                    s.get("self")?.attr("store")?.m(
                                        "add_job",
                                        vec![
                                            s.get("device")?,
                                            v("reminder"),
                                            {
                                                let value =
                                                    s.get("params")?.m("get", vec![v("text")])?;
                                                if value.truth()? { value } else { v("Пора") }
                                            },
                                            op("add", vec![s.get("now")?, s.get("delay")?])?,
                                        ],
                                    )?,
                                )?;

                                let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                                    vec![s.get("step")?.at(v("id"))?],
                                    vec![
                                        ("status", v("done")),
                                        ("finished", s.get("now")?),
                                        (
                                            "result",
                                            combine(vec![
                                                v("job "),
                                                format_field(s.get("jid")?, "", v(""))?,
                                            ])?,
                                        ),
                                    ],
                                )?;
                            } else {
                                if op("eq", vec![s.get("kind")?, v("notify")])?.truth()? {
                                    let _ = s.get("self")?.attr("store")?.m(
                                        "enqueue",
                                        vec![
                                            s.get("device")?,
                                            {
                                                let value =
                                                    s.get("params")?.m("get", vec![v("text")])?;
                                                if value.truth()? { value } else { v("") }
                                            },
                                            none(),
                                            s.get("now")?,
                                        ],
                                    )?;
                                    let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                                        vec![s.get("step")?.at(v("id"))?],
                                        vec![("status", v("done")), ("finished", s.get("now")?)],
                                    )?;
                                } else {
                                    if op("eq", vec![s.get("kind")?, v("wait_vacuum")])?.truth()? {
                                        s.set(
                                            "state",
                                            io.wait(s.get("self")?.m("_vacuum_state", vec![])?)
                                                .await?,
                                        )?;

                                        if (s
                                            .get("self")?
                                            .m("_docked", vec![s.get("state")?])?
                                            .truth()?
                                            || op("eq", vec![s.get("state")?, v("idle")])?
                                                .truth()?)
                                        {
                                            let _ = s
                                                .get("self")?
                                                .attr("store")?
                                                .attr("update_step")?
                                                .kw(
                                                    vec![s.get("step")?.at(v("id"))?],
                                                    vec![
                                                        ("status", v("done")),
                                                        ("finished", s.get("now")?),
                                                        (
                                                            "result",
                                                            combine(vec![
                                                                v("state "),
                                                                format_field(
                                                                    s.get("state")?,
                                                                    "",
                                                                    v(""),
                                                                )?,
                                                            ])?,
                                                        ),
                                                    ],
                                                )?;
                                        } else {
                                            let _ = s
                                                .get("self")?
                                                .attr("store")?
                                                .attr("update_step")?
                                                .kw(
                                                    vec![s.get("step")?.at(v("id"))?],
                                                    vec![
                                                        ("status", v("waiting")),
                                                        (
                                                            "result",
                                                            combine(vec![
                                                                v("state "),
                                                                format_field(
                                                                    s.get("state")?,
                                                                    "",
                                                                    v(""),
                                                                )?,
                                                            ])?,
                                                        ),
                                                    ],
                                                )?;
                                            {
                                                let value = dict(vec![
                                                    (
                                                        v("seen"),
                                                        v(s.get("WORKING_STATES")?
                                                            .has(s.get("state")?)?),
                                                    ),
                                                    (v("since"), s.get("now")?),
                                                    (v("last"), v(0.0f64)),
                                                    (v("wait_only"), v(true)),
                                                ])?;
                                                s.get("self")?
                                                    .attr("_poll")?
                                                    .put(s.get("step")?.at(v("id"))?, value)?;
                                            }
                                        }
                                    } else {
                                        let _ =
                                            s.get("self")?.attr("store")?.attr("update_step")?.kw(
                                                vec![s.get("step")?.at(v("id"))?],
                                                vec![
                                                    ("status", v("failed")),
                                                    ("finished", s.get("now")?),
                                                    ("result", v("неизвестный шаг")),
                                                ],
                                            )?;
                                    }
                                }
                            }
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
            if s.get("self")?
                .m("_route_cancelled", vec![s.get("plan")?])?
                .truth()?
            {
                return Ok(Flow::Return(none()));
            }
            let _ = s.get("log")?.attr("exception")?.kw(
                vec![
                    v("Шаг %s задания %s не выполнен"),
                    s.get("step")?.at(v("id"))?,
                    s.get("plan")?.at(v("id"))?,
                ],
                vec![("exc_info", exception(&failure))],
            )?;
            let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                vec![s.get("step")?.at(v("id"))?],
                vec![
                    ("status", {
                        if op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?
                            .truth()?
                        {
                            v("unknown")
                        } else {
                            v("failed")
                        }
                    }),
                    ("finished", s.get("now")?),
                    ("result", v("ошибка выполнения")),
                ],
            )?;
            let _ = s.get("self")?.m(
                "_report_problem",
                vec![
                    s.get("device")?,
                    s.get("plan")?,
                    s.get("step")?,
                    v("Не получилось выполнить шаг. Проверь устройство."),
                ],
            )?;
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_planengine_report_problem(s: Scope) -> Body {
    let _ = s.get("self")?.attr("store")?.m(
        "enqueue",
        vec![
            s.get("device")?,
            combine(vec![
                v("Проблема в задании «"),
                format_field(s.get("plan")?.at(v("label"))?, "", v(""))?,
                v("»: "),
                format_field(s.get("speech")?, "", v(""))?,
            ])?,
            none(),
            s.get("time")?.m("time", vec![])?,
        ],
    )?;
    Ok(Flow::Next)
}

async fn handle_planengine_vacuum_state(s: Scope, io: Events) -> Body {
    match (match async {
        {
            let manager = s
                .get("httpx")?
                .attr("AsyncClient")?
                .kw(vec![], vec![("timeout", v(4i64))])?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("c", entered)?;
                s.set(
                    "r",
                    io.wait(s.get("c")?.m(
                        "get",
                        vec![op(
                            "add",
                            vec![
                                    s.get("self")?
                                        .attr("svc")?
                                        .attr("vacuum")?
                                        .attr("base_url")?,
                                    v("/status"),
                                ],
                        )?],
                    )?)
                    .await?,
                )?;

                let _ = s.get("r")?.m("raise_for_status", vec![])?;
                return Ok(Flow::Return(
                    s.get("str")?
                        .call(vec![
                            s.get("r")?
                                .m("json", vec![])?
                                .m("get", vec![v("state"), v("")])?,
                        ])?
                        .m("lower", vec![])?,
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
                    s.get("OSError")?,
                    s.get("ValueError")?,
                ])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(v("unavailable"))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_planengine_docked(s: Scope) -> Body {
    return Ok(Flow::Return(v(tuple(vec![
        v("charging"),
        v("charging_complete"),
        v("docked"),
        v("заряжается"),
    ])?
    .has(s.get("state")?)?)));
    Ok(Flow::Next)
}

async fn handle_planengine_poll_step(s: Scope, io: Events) -> Body {
    if op("eq", vec![s.get("step")?.at(v("kind"))?, v("cinema")])?.truth()? {
        return Ok(Flow::Return(
            io.wait(s.get("taskboard")?.attr("cinema")?.kw(
                vec![
                    s.get("self")?,
                    s.get("plan")?,
                    s.get("step")?,
                    s.get("now")?,
                ],
                vec![("polling", v(true))],
            )?)
            .await?,
        ));
    }
    s.set(
        "meta",
        s.get("self")?.attr("_poll")?.m(
            "get",
            vec![
                s.get("step")?.at(v("id"))?,
                dict(vec![
                    (v("seen"), v(false)),
                    (v("since"), s.get("now")?),
                    (v("last"), v(0.0f64)),
                ])?,
            ],
        )?,
    )?;

    if op(
        "lt",
        vec![
            op(
                "sub",
                vec![
                    s.get("now")?,
                    s.get("meta")?.m("get", vec![v("last"), v(0i64)])?,
                ],
            )?,
            s.get("self")?.attr("POLL_INTERVAL")?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    {
        let value = s.get("now")?;
        s.get("meta")?.put(v("last"), value)?;
    }
    {
        let value = s.get("meta")?;
        s.get("self")?
            .attr("_poll")?
            .put(s.get("step")?.at(v("id"))?, value)?;
    }
    s.set(
        "state",
        io.wait(s.get("self")?.m("_vacuum_state", vec![])?).await?,
    )?;

    if s.get("self")?
        .m("_route_cancelled", vec![s.get("plan")?])?
        .truth()?
    {
        let _ = s
            .get("self")?
            .attr("_poll")?
            .m("pop", vec![s.get("step")?.at(v("id"))?, none()])?;
        return Ok(Flow::Return(none()));
    }
    s.set(
        "waited",
        op(
            "sub",
            vec![
                s.get("now")?,
                s.get("meta")?.m("get", vec![v("since"), s.get("now")?])?,
            ],
        )?,
    )?;

    if s.get("WORKING_STATES")?.has(s.get("state")?)? {
        if (!(s.get("meta")?.at(v("seen"))?.truth()?)
            && op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()?)
        {
            let _ = s.get("taskboard")?.m(
                "mark",
                vec![
                    s.get("self")?.attr("store")?,
                    s.get("step")?,
                    v("Робот начал уборку"),
                ],
            )?;
        }
        {
            let value = v(true);
            s.get("meta")?.put(v("seen"), value)?;
        }
        return Ok(Flow::Return(none()));
    }
    if tuple(vec![
        v("unavailable"),
        v("offline"),
        v("device_offline"),
        v("unknown"),
        v(""),
    ])?
    .has(s.get("state")?)?
    {
        if op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()? {
            let _ = s.get("taskboard")?.m(
                "mark",
                vec![
                    s.get("self")?.attr("store")?,
                    s.get("step")?,
                    v("Нет связи. Проверь, чем закончилась уборка"),
                ],
            )?;
            let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                vec![s.get("step")?.at(v("id"))?],
                vec![
                    ("status", v("unknown")),
                    ("finished", s.get("now")?),
                    ("result", v("Нет связи")),
                ],
            )?;
            let _ = s
                .get("self")?
                .attr("_poll")?
                .m("pop", vec![s.get("step")?.at(v("id"))?, none()])?;
            return Ok(Flow::Return(none()));
        }
        if op("gt", vec![s.get("waited")?, v(600i64)])?.truth()? {
            let _ = s.get("self")?.m(
                "_fail_wait",
                vec![
                    s.get("plan")?,
                    s.get("step")?,
                    s.get("now")?,
                    v("Пылесос не отвечает уже десять минут. Проверь устройство."),
                ],
            )?;
        }
        return Ok(Flow::Return(none()));
    }
    if tuple(vec![
        v("error"),
        v("charging_problem"),
        v("charger_disconnected"),
    ])?
    .has(s.get("state")?)?
    {
        let _ = s.get("self")?.m(
            "_fail_wait",
            vec![
                s.get("plan")?,
                s.get("step")?,
                s.get("now")?,
                v("Пылесос сообщил об ошибке. Проверь приложение Roborock."),
            ],
        )?;
        return Ok(Flow::Return(none()));
    }
    if s.get("meta")?.m("get", vec![v("wait_only")])?.truth()? {
        if (s
            .get("self")?
            .m("_docked", vec![s.get("state")?])?
            .truth()?
            || op("eq", vec![s.get("state")?, v("idle")])?.truth()?)
        {
            let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                vec![s.get("step")?.at(v("id"))?],
                vec![
                    ("status", v("done")),
                    ("finished", s.get("now")?),
                    (
                        "result",
                        combine(vec![v("state "), format_field(s.get("state")?, "", v(""))?])?,
                    ),
                ],
            )?;
            let _ = s
                .get("self")?
                .attr("_poll")?
                .m("pop", vec![s.get("step")?.at(v("id"))?, none()])?;
        }
        return Ok(Flow::Return(none()));
    }
    if (s
        .get("self")?
        .m("_docked", vec![s.get("state")?])?
        .truth()?
        || op("eq", vec![s.get("state")?, v("idle")])?.truth()?)
    {
        if s.get("meta")?.m("get", vec![v("seen")])?.truth()? {
            if op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()? {
                let _ = s.get("taskboard")?.m(
                    "mark",
                    vec![
                        s.get("self")?.attr("store")?,
                        s.get("step")?,
                        v("Уборка завершена"),
                    ],
                )?;
            }
            let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                vec![s.get("step")?.at(v("id"))?],
                vec![
                    ("status", v("done")),
                    ("finished", s.get("now")?),
                    (
                        "result",
                        combine(vec![v("state "), format_field(s.get("state")?, "", v(""))?])?,
                    ),
                ],
            )?;
            let _ = s
                .get("self")?
                .attr("_poll")?
                .m("pop", vec![s.get("step")?.at(v("id"))?, none()])?;
        } else {
            if op("gt", vec![s.get("waited")?, v(300i64)])?.truth()? {
                let _ = s.get("self")?.m(
                    "_fail_wait",
                    vec![
                        s.get("plan")?,
                        s.get("step")?,
                        s.get("now")?,
                        v("Пылесос так и не начал уборку."),
                    ],
                )?;
            }
        }
        return Ok(Flow::Return(none()));
    }
    if (op("eq", vec![s.get("state")?, v("paused")])?.truth()?
        && op("gt", vec![s.get("waited")?, v(3600i64)])?.truth()?)
    {
        let _ = s.get("self")?.m(
            "_fail_wait",
            vec![
                s.get("plan")?,
                s.get("step")?,
                s.get("now")?,
                v("Уборка слишком долго стоит на паузе."),
            ],
        )?;
    }
    Ok(Flow::Next)
}

fn handle_planengine_fail_wait(s: Scope) -> Body {
    let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
        vec![s.get("step")?.at(v("id"))?],
        vec![
            ("status", v("failed")),
            ("finished", s.get("now")?),
            ("result", s.get("message")?),
        ],
    )?;
    let _ = s
        .get("self")?
        .attr("_poll")?
        .m("pop", vec![s.get("step")?.at(v("id"))?, none()])?;
    let _ = s.get("self")?.m(
        "_report_problem",
        vec![
            s.get("plan")?.at(v("device"))?,
            s.get("plan")?,
            s.get("step")?,
            s.get("message")?,
        ],
    )?;
    Ok(Flow::Next)
}

fn handle_planengine_room_queues(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source = s.get("self")?.attr("store")?.attr("plans")?.kw(
            vec![s.get("device")?],
            vec![("statuses", tuple(vec![v("planned"), v("running")])?)],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("p", item?)?;
            if !(op("eq", vec![s.get("p")?.at(v("source"))?, v("voice_rooms")])?.truth()?
                && op("eq", vec![s.get("p")?.at(v("device"))?, s.get("device")?])?.truth()?
                && op(
                    "le",
                    vec![s.get("p")?.at(v("due"))?, s.get("time")?.m("time", vec![])?],
                )?
                .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("p")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_planengine_current_cleaning(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source = s.get("self")?.attr("store")?.m(
            "plans",
            vec![s.get("device")?, tuple(vec![v("running"), v("paused")])?],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("p", item?)?;
            if !(op("eq", vec![s.get("p")?.at(v("source"))?, v("workspace")])?.truth()?
                && op("eq", vec![s.get("p")?.at(v("device"))?, s.get("device")?])?.truth()?
                && s.get("any")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s
                            .get("self")?
                            .attr("store")?
                            .m("steps", vec![s.get("p")?.at(v("id"))?])?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("step", item?)?;
                                io.emit({
                                    let value =
                                        op("eq", vec![s.get("step")?.at(v("kind"))?, v("vacuum")])?;
                                    if !value.truth()? {
                                        value
                                    } else {
                                        v(tuple(vec![v("running"), v("waiting")])?
                                            .has(s.get("step")?.at(v("status"))?)?)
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
            out.m("append", vec![s.get("p")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

// Stop the remaining route before awaiting the robot. Keep unrelated plans intact.
fn handle_planengine_cancel_room_queues(s: Scope) -> Body {
    s.set(
        "queues",
        op(
            "add",
            vec![
                s.get("self")?.m("room_queues", vec![s.get("device")?])?,
                s.get("self")?
                    .m("current_cleaning", vec![s.get("device")?])?,
            ],
        )?,
    )?;

    for item in s.get("queues")?.items()? {
        s.set("plan", item?)?;
        let _ = s.get("self")?.attr("store")?.attr("update_plan")?.kw(
            vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
            vec![("status", v("cancelled"))],
        )?;
        for item in s
            .get("self")?
            .attr("store")?
            .m("steps", vec![s.get("plan")?.at(v("id"))?])?
            .items()?
        {
            s.set("step", item?)?;
            if tuple(vec![v("pending"), v("running"), v("waiting")])?
                .has(s.get("step")?.at(v("status"))?)?
            {
                let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                    vec![s.get("step")?.at(v("id"))?],
                    vec![("status", v("cancelled"))],
                )?;
                let _ = s
                    .get("self")?
                    .attr("_poll")?
                    .m("pop", vec![s.get("step")?.at(v("id"))?, none()])?;
            }
        }
    }
    Ok(Flow::Return(s.get("bool")?.call(vec![s.get("queues")?])?))
}

fn handle_planengine_active_plans(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("self")?.attr("store")?.attr("plans")?.kw(
            vec![s.get("device")?],
            vec![(
                "statuses",
                tuple(vec![v("planned"), v("running"), v("failed")])?,
            )],
        )?,
    ));
    Ok(Flow::Next)
}

fn handle_planengine_status_text(s: Scope) -> Body {
    s.set(
        "plans",
        s.get("self")?.m("active_plans", vec![s.get("device")?])?,
    )?;

    if !(s.get("plans")?.truth()?) {
        return Ok(Flow::Return(v("Сейчас ничего не выполняется.")));
    }
    s.set("parts", list(vec![])?)?;

    for item in s.get("plans")?.items()? {
        s.set("p", item?)?;
        s.set(
            "steps",
            s.get("self")?
                .attr("store")?
                .m("steps", vec![s.get("p")?.at(v("id"))?])?,
        )?;

        s.set(
            "state",
            dict(vec![
                (v("planned"), v("запланировано")),
                (v("running"), v("выполняется")),
                (v("failed"), v("требует внимания")),
            ])?
            .m(
                "get",
                vec![s.get("p")?.at(v("status"))?, s.get("p")?.at(v("status"))?],
            )?,
        )?;

        s.set(
            "cur",
            s.get("next")?.call(vec![
                {
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("steps")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("s", item?)?;
                            if !(tuple(vec![v("running"), v("waiting")])?
                                .has(s.get("s")?.at(v("status"))?)?)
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

        s.set("detail", {
            if s.get("cur")?.truth()? {
                combine(vec![
                    v(", сейчас: "),
                    format_field(
                        s.get("self")?.m("describe_step", vec![s.get("cur")?])?,
                        "",
                        v(""),
                    )?,
                ])?
            } else {
                v("")
            }
        })?;

        let _ = s.get("parts")?.m(
            "append",
            vec![combine(vec![
                format_field(s.get("p")?.at(v("label"))?, "", v(""))?,
                v(" — "),
                format_field(s.get("state")?, "", v(""))?,
                format_field(s.get("detail")?, "", v(""))?,
            ])?],
        )?;
    }
    return Ok(Flow::Return(op(
        "add",
        vec![v("; ").m("join", vec![s.get("parts")?])?, v(".")],
    )?));
    Ok(Flow::Next)
}

fn handle_planengine_list_text(s: Scope) -> Body {
    s.set(
        "plans",
        s.get("self")?.m("active_plans", vec![s.get("device")?])?,
    )?;

    if !(s.get("plans")?.truth()?) {
        return Ok(Flow::Return(v("")));
    }
    s.set("parts", {
        let source = s.get("plans")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("p", item?)?;
            out.m(
                "append",
                vec![combine(vec![
                    format_field(s.get("p")?.at(v("label"))?, "", v(""))?,
                    v(" — "),
                    format_field(
                        s.get("self")?.m("step_progress", vec![s.get("p")?])?,
                        "",
                        v(""),
                    )?,
                ])?],
            )?;
        }
        out
    })?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    v("Составные задания: "),
                    v("; ").m("join", vec![s.get("parts")?])?,
                ],
            )?,
            v("."),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_planengine_step_progress(s: Scope) -> Body {
    s.set(
        "steps",
        s.get("self")?
            .attr("store")?
            .m("steps", vec![s.get("plan")?.at(v("id"))?])?,
    )?;

    s.set(
        "done",
        s.get("sum")?.call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("steps")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("s", item?)?;
                    if !(tuple(vec![v("done"), v("cancelled")])?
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
    )?;

    s.set(
        "state",
        dict(vec![
            (v("planned"), v("запланировано")),
            (
                v("running"),
                combine(vec![
                    v("выполняется, шагов завершено "),
                    format_field(s.get("done")?, "", v(""))?,
                    v(" из "),
                    format_field(s.get("len")?.call(vec![s.get("steps")?])?, "", v(""))?,
                ])?,
            ),
            (v("failed"), v("остановлено с ошибкой")),
        ])?
        .m(
            "get",
            vec![
                s.get("plan")?.at(v("status"))?,
                s.get("plan")?.at(v("status"))?,
            ],
        )?,
    )?;

    Ok(Flow::Return(s.get("state")?))
}

fn handle_planengine_describe_step(s: Scope) -> Body {
    s.set("params", {
        if s.get("isinstance")?
            .call(vec![s.get("step")?.at(v("params"))?, s.get("dict")?])?
            .truth()?
        {
            s.get("step")?.at(v("params"))?
        } else {
            s.get("json")?
                .m("loads", vec![s.get("step")?.at(v("params"))?])?
        }
    })?;

    if tuple(vec![v("cinema"), v("shopping"), v("todo")])?.has(s.get("step")?.at(v("kind"))?)? {
        return Ok(Flow::Return(
            s.get("taskboard")?.m("description", vec![s.get("step")?])?,
        ));
    }
    s.set(
        "names",
        dict(vec![
            (
                v("vacuum"),
                op(
                    "add",
                    vec![
                        v("уборка "),
                        s.get("str")?.call(vec![{
                            let value = s.get("params")?.m("get", vec![v("room")])?;
                            if value.truth()? {
                                value
                            } else {
                                v("всех комнат")
                            }
                        }])?,
                    ],
                )?,
            ),
            (v("vacuum_dock"), v("пылесос на базу")),
            (v("lotok"), v("очистка лотка")),
            (
                v("tv"),
                op(
                    "add",
                    vec![v("телевизор "), {
                        if s.get("params")?.m("get", vec![v("on")])?.truth()? {
                            v("включим")
                        } else {
                            v("выключим")
                        }
                    }],
                )?,
            ),
            (v("music_pause"), v("музыка на паузу")),
            (
                v("remind"),
                op(
                    "add",
                    vec![
                        v("напоминание: "),
                        s.get("str")?.call(vec![{
                            let value = s.get("params")?.m("get", vec![v("text")])?;
                            if value.truth()? { value } else { v("") }
                        }])?,
                    ],
                )?,
            ),
            (v("notify"), v("сообщение")),
            (v("wait_vacuum"), v("ожидание пылесоса")),
        ])?,
    )?;

    s.set(
        "base",
        s.get("names")?.m(
            "get",
            vec![s.get("step")?.at(v("kind"))?, s.get("step")?.at(v("kind"))?],
        )?,
    )?;

    if op("eq", vec![s.get("step")?.at(v("status"))?, v("waiting")])?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![s.get("base")?, v(" (ждём завершения устройства)")],
        )?));
    }
    Ok(Flow::Return(s.get("base")?))
}

// «перенеси на завтра» без времени: дата из фразы, час — как у плана.
fn handle_date_only_due(s: Scope) -> Body {
    s.set(
        "now",
        s.get("datetime")?
            .m("now", vec![s.get("ZoneInfo")?.call(vec![s.get("tz")?])?])?,
    )?;

    s.set("target", none())?;

    for item in tuple(vec![
        tuple(vec![v("послезавтра"), v(2i64)])?,
        tuple(vec![v("завтра"), v(1i64)])?,
        tuple(vec![v("сегодня"), v(0i64)])?,
    ])?
    .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("word", part0)?;
            s.set("offset", part1)?;
        }
        if s.get("phrase")?
            .m("startswith", vec![s.get("word")?])?
            .truth()?
        {
            s.set(
                "target",
                op(
                    "add",
                    vec![
                        s.get("now")?.m("date", vec![])?,
                        s.get("timedelta")?
                            .kw(vec![], vec![("days", s.get("offset")?)])?,
                    ],
                )?,
            )?;

            break;
        }
    }
    if s.get("target")?.is(none()) {
        s.set(
            "weekdays",
            dict(vec![
                (v("понедельник"), v(0i64)),
                (v("вторник"), v(1i64)),
                (v("среда"), v(2i64)),
                (v("среду"), v(2i64)),
                (v("четверг"), v(3i64)),
                (v("пятницу"), v(4i64)),
                (v("субботу"), v(5i64)),
                (v("воскресенье"), v(6i64)),
                (v("воскресенью"), v(6i64)),
            ])?,
        )?;

        for item in s.get("weekdays")?.m("items", vec![])?.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("word", part0)?;
                s.set("wd", part1)?;
            }
            if s.get("phrase")?.has(s.get("word")?)? {
                s.set("offset", {
                    let value = op(
                        "mod",
                        vec![
                            op(
                                "sub",
                                vec![s.get("wd")?, s.get("now")?.m("weekday", vec![])?],
                            )?,
                            v(7i64),
                        ],
                    )?;
                    if value.truth()? { value } else { v(7i64) }
                })?;

                s.set(
                    "target",
                    op(
                        "add",
                        vec![
                            s.get("now")?.m("date", vec![])?,
                            s.get("timedelta")?
                                .kw(vec![], vec![("days", s.get("offset")?)])?,
                        ],
                    )?,
                )?;

                break;
            }
        }
    }
    if s.get("target")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "current",
        s.get("datetime")?.m(
            "fromtimestamp",
            vec![
                s.get("current_due")?,
                s.get("ZoneInfo")?.call(vec![s.get("tz")?])?,
            ],
        )?,
    )?;

    s.set(
        "due",
        s.get("datetime")?.kw(
            vec![
                s.get("target")?.attr("year")?,
                s.get("target")?.attr("month")?,
                s.get("target")?.attr("day")?,
                s.get("current")?.attr("hour")?,
                s.get("current")?.attr("minute")?,
            ],
            vec![("tzinfo", s.get("ZoneInfo")?.call(vec![s.get("tz")?])?)],
        )?,
    )?;

    return Ok(Flow::Return({
        if op(
            "gt",
            vec![
                s.get("due")?.m("timestamp", vec![])?,
                s.get("time")?.m("time", vec![])?,
            ],
        )?
        .truth()?
        {
            s.get("due")?.m("timestamp", vec![])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_canonical_room(s: Scope) -> Body {
    s.set(
        "word",
        s.get("word")?.m("strip", vec![])?.m("lower", vec![])?,
    )?;

    if (s
        .get("_ROOM_WORD")?
        .m("fullmatch", vec![s.get("word")?])?
        .truth()?
        || s.get("re")?
            .m(
                "fullmatch",
                vec![
                    op(
                        "add",
                        vec![v("(?:в|на)\\s+"), s.get("_ROOM_WORD")?.attr("pattern")?],
                    )?,
                    s.get("word")?,
                ],
            )?
            .truth()?)
    {
        s.set(
            "word",
            s.get("re")?
                .m("sub", vec![v("^(?:в|на)\\s+"), v(""), s.get("word")?])?,
        )?;

        if s.get("word")?
            .m(
                "startswith",
                vec![tuple(vec![v("всю"), v("все"), v("везде")])?],
            )?
            .truth()?
        {
            return Ok(Flow::Return(v("все")));
        }
        return Ok(Flow::Return(
            s.get("ROOM_ALIASES")?.m("get", vec![s.get("word")?])?,
        ));
    }
    Ok(Flow::Return(none()))
}

fn handle_ordinal(s: Scope) -> Body {
    s.set("n", s.get("spoken_numbers_safe")?.call(vec![s.get("t")?])?)?;

    if s.get("n")?.m("isdigit", vec![])?.truth()? {
        return Ok(Flow::Return(s.get("int")?.call(vec![s.get("n")?])?));
    }
    return Ok(Flow::Return(
        s.get("_ORDINALS")?.m("get", vec![s.get("t")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_spoken_numbers_safe(s: Scope) -> Body {
    s.set(
        "spoken_numbers",
        s.import("emby_commands", 1, "spoken_numbers")?,
    )?;
    return Ok(Flow::Return(
        s.get("spoken_numbers")?.call(vec![s.get("text")?])?,
    ));
    Ok(Flow::Next)
}

// Целевой план: контекст -> единственный активный -> уточнение.
fn handle_find_plan(s: Scope) -> Body {
    s.set("store", s.get("assistant")?.attr("store")?)?;

    if s.get("ctx")?.m("get", vec![v("plan_id")])?.truth()? {
        s.set(
            "plan",
            s.get("store")?.m(
                "plan",
                vec![s.get("ctx")?.at(v("plan_id"))?, s.get("device")?],
            )?,
        )?;

        if (s.get("plan")?.truth()?
            && tuple(vec![v("planned"), v("running"), v("failed")])?
                .has(s.get("plan")?.at(v("status"))?)?)
        {
            return Ok(Flow::Return(tuple(vec![s.get("plan")?, none()])?));
        }
    }
    s.set(
        "active",
        s.get("assistant")?
            .attr("plans")?
            .m("active_plans", vec![s.get("device")?])?,
    )?;

    if op(
        "eq",
        vec![s.get("len")?.call(vec![s.get("active")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(tuple(vec![
            s.get("active")?.at(v(0i64))?,
            none(),
        ])?));
    }
    if op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("active")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(tuple(vec![none(), v("plan_choice")])?));
    }
    Ok(Flow::Return(tuple(vec![none(), none()])?))
}

fn handle_create_plan(s: Scope) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set("say_due", s.import("assistant_time", 1, "say_due")?)?;
    s.set("store", s.get("assistant")?.attr("store")?)?;

    s.set("now", s.get("time")?.m("time", vec![])?)?;

    s.set("due", {
        let value = s.get("parsed")?.m("get", vec![v("due")])?;
        if value.truth()? { value } else { s.get("now")? }
    })?;

    s.set("label", s.get("parsed")?.at(v("label"))?)?;

    s.set(
        "plan_id",
        s.get("store")?.attr("add_plan")?.kw(
            vec![s.get("device")?, s.get("label")?, s.get("due")?],
            vec![("source", s.get("source")?)],
        )?,
    )?;

    s.set("prev", none())?;

    // Moving to the next room must not replace the previous cleaning job.
    s.set(
        "queue_rooms",
        op(
            "gt",
            vec![
                s.get("sum")?.call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("parsed")?.at(v("steps"))?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("s", item?)?;
                            io.emit(op("eq", vec![s.get("s")?.at(v("kind"))?, v("vacuum")])?)
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?,
                v(1i64),
            ],
        )?,
    )?;

    for item in s
        .get("enumerate")?
        .call(vec![s.get("parsed")?.at(v("steps"))?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("step", part1)?;
        }
        s.set("deps", {
            if (s.get("step")?.m("get", vec![v("parallel")])?.truth()? || s.get("prev")?.is(none()))
            {
                list(vec![])?
            } else {
                list(vec![s.get("prev")?])?
            }
        })?;

        s.set("wait", {
            let value = s
                .get("bool")?
                .call(vec![s.get("step")?.m("get", vec![v("wait")])?])?;
            if value.truth()? {
                value
            } else {
                {
                    let value = s.get("queue_rooms")?;
                    if !value.truth()? {
                        value
                    } else {
                        op("eq", vec![s.get("step")?.at(v("kind"))?, v("vacuum")])?
                    }
                }
            }
        })?;

        s.set(
            "prev",
            s.get("store")?.attr("add_step")?.kw(
                vec![
                    s.get("plan_id")?,
                    s.get("i")?,
                    s.get("step")?.at(v("kind"))?,
                    s.get("step")?.m("get", vec![v("params")])?,
                ],
                vec![("wait_after", s.get("wait")?), ("deps", s.get("deps")?)],
            )?,
        )?;
    }
    let _ = s
        .get("store")?
        .attr("set_context")?
        .kw(vec![s.get("device")?], vec![("plan_id", s.get("plan_id")?)])?;
    s.set("start", {
        if op(
            "le",
            vec![s.get("due")?, op("add", vec![s.get("now")?, v(5i64)])?],
        )?
        .truth()?
        {
            v("начинаю сейчас")
        } else {
            op(
                "add",
                vec![
                    v("начнём "),
                    s.get("say_due")?
                        .call(vec![s.get("due")?, s.get("assistant")?.attr("tz")?])?,
                ],
            )?
        }
    })?;

    s.set(
        "steps_desc",
        v("; ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("parsed")?.at(v("steps"))?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("s", item?)?;
                        io.emit(s.get("assistant")?.attr("plans")?.m(
                            "describe_step",
                            vec![dict(vec![
                                (v("kind"), s.get("s")?.at(v("kind"))?),
                                (v("params"), s.get("s")?.m("get", vec![v("params")])?),
                                (v("status"), v("pending")),
                            ])?],
                        )?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?,
    )?;

    s.set("note", {
        if s.get("parsed")?.m("get", vec![v("via_llm")])?.truth()? {
            v(" (разобрала моделью)")
        } else {
            v("")
        }
    })?;

    return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
        v("Записала план"),
        format_field(s.get("note")?, "", v(""))?,
        v(": "),
        format_field(s.get("label")?, "", v(""))?,
        v(". "),
        format_field(s.get("start")?.m("capitalize", vec![])?, "", v(""))?,
        v(". Шаги: "),
        format_field(s.get("steps_desc")?, "", v(""))?,
        v("."),
    ])?])?));
    Ok(Flow::Next)
}

// Голосовое управление составными заданиями. None — фраза не про планы.
async fn handle_handle_voice(s: Scope, io: Events) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set("store", s.get("assistant")?.attr("store")?)?;

    s.set("engine", s.get("assistant")?.attr("plans")?)?;

    // продолжение уточнения «какой план?»
    if op(
        "eq",
        vec![
            s.get("ctx")?.m("get", vec![v("pending")])?,
            v("plan_choice"),
        ],
    )?
    .truth()?
    {
        s.set(
            "number",
            s.get("spoken_numbers_safe")?.call(vec![s.get("t")?])?,
        )?;

        if !(s.get("number")?.m("isdigit", vec![])?.truth()?) {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "idx",
            op(
                "sub",
                vec![s.get("int")?.call(vec![s.get("number")?])?, v(1i64)],
            )?,
        )?;

        s.set("ids", {
            let value = s.get("ctx")?.m("get", vec![v("ids")])?;
            if value.truth()? { value } else { list(vec![])? }
        })?;

        if !({
            let left = v(0i64);
            let right = s.get("idx")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("len")?.call(vec![s.get("ids")?])?;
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
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                v("Номера нет в списке. Скажи номер или «отмена»."),
                v(true),
            ])?));
        }
        s.set(
            "plan",
            s.get("store")?.m(
                "plan",
                vec![s.get("ids")?.at(s.get("idx")?)?, s.get("device")?],
            )?,
        )?;

        if !(s.get("plan")?.truth()?) {
            let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![v("Такого плана уже нет."), v(true)])?,
            ));
        }
        return Ok(Flow::Return(
            io.wait(s.get("_apply_action")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("plan")?,
                {
                    let value = s.get("ctx")?.m("get", vec![v("action")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                },
                {
                    let value = s.get("ctx")?.m("get", vec![v("args")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                },
            ])?)
            .await?,
        ));
    }
    // что выполняется
    if (s.get("re")?.m("fullmatch",vec![v("(?:что|какое|какая|что там)\\s+(?:сейчас\\s+)?(?:выполняется|в\\s+работе|делается|идет|идёт)"),s.get("t")?])?.truth()? || s.get("re")?.m("fullmatch",vec![v("какой\\s+шаг\\s+сейчас"),s.get("t")?])?.truth()? || op("eq",vec![s.get("t")?,v("что по заданиям")])?.truth()? || s.get("re")?.m("fullmatch",vec![v("что\\s+(?:там\\s+)?с\\s+(?:моим|этим|твой)?\\s*(?:заданием|планом|уборкой)"),s.get("t")?])?.truth()? || s.get("re")?.m("fullmatch",vec![v("(?:статус|состояние)\\s+(?:задания|плана|уборки)"),s.get("t")?])?.truth()?){
return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("engine")?.m("status_text",vec![s.get("device")?])?])?));

}
    // список планов
    if (s
        .get("re")?
        .m(
            "search",
            vec![v("\\b(?:план|планы|плана|составн\\w+)\\b"), s.get("t")?],
        )?
        .truth()?
        && s.get("re")?
            .m(
                "match",
                vec![v("(?:покажи|какие|что|есть)\\b"), s.get("t")?],
            )?
            .truth()?)
    {
        s.set(
            "text",
            s.get("engine")?.m("list_text", vec![s.get("device")?])?,
        )?;

        return Ok(Flow::Return(s.get("Reply")?.call(vec![{
            let value = s.get("text")?;
            if value.truth()? {
                value
            } else {
                v("Составных заданий нет.")
            }
        }])?));
    }
    // отмена плана
    s.set("m", s.get("re")?.m("fullmatch",vec![v("(?:отмени|удали|выключи|stop|приостанови)\\s+(?:план|составное задание|задание)(?:\\s+(.+))?"),s.get("t")?])?)?;

    if s.get("m")?.truth()? {
        {
            let [part0, part1] = s
                .get("_find_plan")?
                .call(vec![
                    s.get("assistant")?,
                    s.get("device")?,
                    s.get("t")?,
                    s.get("ctx")?,
                ])?
                .unpack()?;
            s.set("plan", part0)?;
            s.set("problem", part1)?;
        }
        if op("eq", vec![s.get("problem")?, v("plan_choice")])?.truth()? {
            s.set(
                "active",
                s.get("assistant")?
                    .attr("plans")?
                    .m("active_plans", vec![s.get("device")?])?,
            )?;

            let _ = s.get("store")?.attr("set_context")?.kw(
                vec![s.get("device")?],
                vec![
                    ("pending", v("plan_choice")),
                    ("ids", {
                        let source = s.get("active")?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("p", item?)?;
                            out.m("append", vec![s.get("p")?.at(v("id"))?])?;
                        }
                        out
                    }),
                    ("action", dict(vec![(v("type"), v("cancel_plan"))])?),
                ],
            )?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                op(
                    "add",
                    vec![
                        v("Какой план отменить? "),
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("enumerate")?.call(vec![s.get("active")?])?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        {
                                            let [part0, part1] = item?.unpack()?;
                                            s.set("i", part0)?;
                                            s.set("p", part1)?;
                                        }
                                        io.emit(combine(vec![
                                            format_field(
                                                op("add", vec![s.get("i")?, v(1i64)])?,
                                                "",
                                                v(""),
                                            )?,
                                            v(": "),
                                            format_field(s.get("p")?.at(v("label"))?, "", v(""))?,
                                        ])?)
                                        .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                    ],
                )?,
                v(true),
            ])?));
        }
        if s.get("plan")?.is(none()) {
            return Ok(Flow::Return({
                if s.get("m")?.m("group", vec![v(1i64)])?.truth()? {
                    s.get("Reply")?
                        .call(vec![v("Активных составных заданий нет.")])?
                } else {
                    none()
                }
            }));
        }
        return Ok(Flow::Return(
            io.wait(s.get("_apply_action")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("plan")?,
                dict(vec![(v("type"), v("cancel_plan"))])?,
                dict(vec![])?,
            ])?)
            .await?,
        ));
    }
    // отмена шага
    s.set("m", s.get("re")?.m("fullmatch",vec![v("(?:отмени|удали|выкинь|убери)\\s+(?:(\\d+)|(первый|второй|третий|четвертый|пятый|шестой|седьмой|восьмой|девятый|десятый))?\\s*-?(?:й|ой|ю)?\\s*шаг(?:а)?(?:\\s+(?:плана|задания|уборки)(?:\\s+(.+))?)?"),s.get("t")?])?)?;

    if s.get("m")?.truth()? {
        s.set("ordinal", {
            if s.get("m")?.m("group", vec![v(1i64)])?.truth()? {
                s.get("int")?
                    .call(vec![s.get("m")?.m("group", vec![v(1i64)])?])?
            } else {
                s.get("_ORDINALS")?
                    .m("get", vec![s.get("m")?.m("group", vec![v(2i64)])?])?
            }
        })?;

        if !(s.get("ordinal")?.truth()?) {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                v("Какой шаг отменить? Скажи, например: «отмени второй шаг»."),
                v(true),
            ])?));
        }
        {
            let [part0, part1] = s
                .get("_find_plan")?
                .call(vec![
                    s.get("assistant")?,
                    s.get("device")?,
                    s.get("t")?,
                    s.get("ctx")?,
                ])?
                .unpack()?;
            s.set("plan", part0)?;
            s.set("problem", part1)?;
        }
        if op("eq", vec![s.get("problem")?, v("plan_choice")])?.truth()? {
            s.set(
                "active",
                s.get("assistant")?
                    .attr("plans")?
                    .m("active_plans", vec![s.get("device")?])?,
            )?;

            let _ = s.get("store")?.attr("set_context")?.kw(
                vec![s.get("device")?],
                vec![
                    ("pending", v("plan_choice")),
                    ("ids", {
                        let source = s.get("active")?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("p", item?)?;
                            out.m("append", vec![s.get("p")?.at(v("id"))?])?;
                        }
                        out
                    }),
                    (
                        "action",
                        dict(vec![
                            (v("type"), v("cancel_step")),
                            (v("ord"), s.get("ordinal")?),
                        ])?,
                    ),
                ],
            )?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                op(
                    "add",
                    vec![
                        v("В каком плане отменить шаг? "),
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("enumerate")?.call(vec![s.get("active")?])?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        {
                                            let [part0, part1] = item?.unpack()?;
                                            s.set("i", part0)?;
                                            s.set("p", part1)?;
                                        }
                                        io.emit(combine(vec![
                                            format_field(
                                                op("add", vec![s.get("i")?, v(1i64)])?,
                                                "",
                                                v(""),
                                            )?,
                                            v(": "),
                                            format_field(s.get("p")?.at(v("label"))?, "", v(""))?,
                                        ])?)
                                        .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                    ],
                )?,
                v(true),
            ])?));
        }
        if s.get("plan")?.is(none()) {
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(
            io.wait(s.get("_apply_action")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("plan")?,
                dict(vec![
                    (v("type"), v("cancel_step")),
                    (v("ord"), s.get("ordinal")?),
                ])?,
                dict(vec![])?,
            ])?)
            .await?,
        ));
    }
    // перенос
    s.set("m", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![
                v("перенеси\\s+(?:план|задание|уборку)?\\s*(?:на|в|через)\\s+(.+)"),
                s.get("t")?,
            ],
        )?;
        if value.truth()? {
            value
        } else {
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("перенеси\\s+(?:план|задание)?\\s*(.+?)\\s+(?:на|в|через)\\s+(.+)"),
                    s.get("t")?,
                ],
            )?
        }
    })?;

    if s.get("m")?.truth()? {
        s.set(
            "when_text",
            s.get("m")?
                .m("groups", vec![])?
                .at(op("neg", vec![v(1i64)])?)?,
        )?;

        {
            let [part0, part1] = s
                .get("_find_plan")?
                .call(vec![
                    s.get("assistant")?,
                    s.get("device")?,
                    s.get("t")?,
                    s.get("ctx")?,
                ])?
                .unpack()?;
            s.set("plan", part0)?;
            s.set("problem", part1)?;
        }
        if op("eq", vec![s.get("problem")?, v("plan_choice")])?.truth()? {
            s.set(
                "active",
                s.get("assistant")?
                    .attr("plans")?
                    .m("active_plans", vec![s.get("device")?])?,
            )?;

            let _ = s.get("store")?.attr("set_context")?.kw(
                vec![s.get("device")?],
                vec![
                    ("pending", v("plan_choice")),
                    ("ids", {
                        let source = s.get("active")?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("p", item?)?;
                            out.m("append", vec![s.get("p")?.at(v("id"))?])?;
                        }
                        out
                    }),
                    (
                        "action",
                        dict(vec![
                            (v("type"), v("reschedule")),
                            (v("when"), s.get("when_text")?),
                        ])?,
                    ),
                ],
            )?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                op(
                    "add",
                    vec![
                        v("Какой план перенести? "),
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("enumerate")?.call(vec![s.get("active")?])?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        {
                                            let [part0, part1] = item?.unpack()?;
                                            s.set("i", part0)?;
                                            s.set("p", part1)?;
                                        }
                                        io.emit(combine(vec![
                                            format_field(
                                                op("add", vec![s.get("i")?, v(1i64)])?,
                                                "",
                                                v(""),
                                            )?,
                                            v(": "),
                                            format_field(s.get("p")?.at(v("label"))?, "", v(""))?,
                                        ])?)
                                        .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                    ],
                )?,
                v(true),
            ])?));
        }
        if s.get("plan")?.is(none()) {
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(
            io.wait(s.get("_apply_action")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("plan")?,
                dict(vec![
                    (v("type"), v("reschedule")),
                    (v("when"), s.get("when_text")?),
                ])?,
                dict(vec![])?,
            ])?)
            .await?,
        ));
    }
    // замена/удаление комнаты в плане
    s.set("m", s.get("re")?.m("fullmatch",vec![op("add",vec![op("add",vec![op("add",vec![op("add",vec![v("(?:убери|исключи|выкинь|удали)\\s+("),s.get("_ROOM_WORD")?.attr("pattern")?])?,v(")\\s+из\\s+(?:задания|плана|уборки)(?:\\s*,\\s*(?:а|и)?\\s*вместо\\s+(?:него|нее|этого|них)?\\s*(")])?,s.get("_ROOM_WORD")?.attr("pattern")?])?,v("))?")])?,s.get("t")?])?)?;

    if s.get("m")?.truth()? {
        s.set(
            "room",
            s.get("_canonical_room")?
                .call(vec![s.get("m")?.m("group", vec![v(1i64)])?])?,
        )?;

        s.set("replacement", {
            if s.get("m")?.m("group", vec![v(3i64)])?.truth()? {
                s.get("_canonical_room")?
                    .call(vec![s.get("m")?.m("group", vec![v(3i64)])?])?
            } else {
                none()
            }
        })?;

        {
            let [part0, part1] = s
                .get("_find_plan")?
                .call(vec![
                    s.get("assistant")?,
                    s.get("device")?,
                    s.get("t")?,
                    s.get("ctx")?,
                ])?
                .unpack()?;
            s.set("plan", part0)?;
            s.set("problem", part1)?;
        }
        if op("eq", vec![s.get("problem")?, v("plan_choice")])?.truth()? {
            s.set(
                "active",
                s.get("assistant")?
                    .attr("plans")?
                    .m("active_plans", vec![s.get("device")?])?,
            )?;

            let _ = s.get("store")?.attr("set_context")?.kw(
                vec![s.get("device")?],
                vec![
                    ("pending", v("plan_choice")),
                    ("ids", {
                        let source = s.get("active")?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("p", item?)?;
                            out.m("append", vec![s.get("p")?.at(v("id"))?])?;
                        }
                        out
                    }),
                    (
                        "action",
                        dict(vec![
                            (v("type"), v("replace_room")),
                            (v("room"), s.get("room")?),
                            (v("replacement"), s.get("replacement")?),
                        ])?,
                    ),
                ],
            )?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                op(
                    "add",
                    vec![
                        v("В каком плане? "),
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("enumerate")?.call(vec![s.get("active")?])?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        {
                                            let [part0, part1] = item?.unpack()?;
                                            s.set("i", part0)?;
                                            s.set("p", part1)?;
                                        }
                                        io.emit(combine(vec![
                                            format_field(
                                                op("add", vec![s.get("i")?, v(1i64)])?,
                                                "",
                                                v(""),
                                            )?,
                                            v(": "),
                                            format_field(s.get("p")?.at(v("label"))?, "", v(""))?,
                                        ])?)
                                        .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                    ],
                )?,
                v(true),
            ])?));
        }
        if s.get("plan")?.is(none()) {
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(
            io.wait(s.get("_apply_action")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("plan")?,
                dict(vec![
                    (v("type"), v("replace_room")),
                    (v("room"), s.get("room")?),
                    (v("replacement"), s.get("replacement")?),
                ])?,
                dict(vec![])?,
            ])?)
            .await?,
        ));
    }
    s.set(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        op(
                                            "add",
                                            vec![
                                                v("(?:замени|поменяй)\\s+("),
                                                s.get("_ROOM_WORD")?.attr("pattern")?,
                                            ],
                                        )?,
                                        v(")\\s+на\\s+("),
                                    ],
                                )?,
                                s.get("_ROOM_WORD")?.attr("pattern")?,
                            ],
                        )?,
                        v(")\\s+в\\s+(?:задании|плане|уборке)(?:\\s+(.+))?"),
                    ],
                )?,
                s.get("t")?,
            ],
        )?,
    )?;

    if s.get("m")?.truth()? {
        {
            let [part0, part1] = s
                .get("_find_plan")?
                .call(vec![
                    s.get("assistant")?,
                    s.get("device")?,
                    s.get("t")?,
                    s.get("ctx")?,
                ])?
                .unpack()?;
            s.set("plan", part0)?;
            s.set("problem", part1)?;
        }
        if op("eq", vec![s.get("problem")?, v("plan_choice")])?.truth()? {
            s.set(
                "active",
                s.get("assistant")?
                    .attr("plans")?
                    .m("active_plans", vec![s.get("device")?])?,
            )?;

            let _ = s.get("store")?.attr("set_context")?.kw(
                vec![s.get("device")?],
                vec![
                    ("pending", v("plan_choice")),
                    ("ids", {
                        let source = s.get("active")?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("p", item?)?;
                            out.m("append", vec![s.get("p")?.at(v("id"))?])?;
                        }
                        out
                    }),
                    (
                        "action",
                        dict(vec![
                            (v("type"), v("replace_room")),
                            (
                                v("room"),
                                s.get("_canonical_room")?
                                    .call(vec![s.get("m")?.m("group", vec![v(1i64)])?])?,
                            ),
                            (
                                v("replacement"),
                                s.get("_canonical_room")?
                                    .call(vec![s.get("m")?.m("group", vec![v(2i64)])?])?,
                            ),
                        ])?,
                    ),
                ],
            )?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                op(
                    "add",
                    vec![
                        v("В каком плане? "),
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("enumerate")?.call(vec![s.get("active")?])?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        {
                                            let [part0, part1] = item?.unpack()?;
                                            s.set("i", part0)?;
                                            s.set("p", part1)?;
                                        }
                                        io.emit(combine(vec![
                                            format_field(
                                                op("add", vec![s.get("i")?, v(1i64)])?,
                                                "",
                                                v(""),
                                            )?,
                                            v(": "),
                                            format_field(s.get("p")?.at(v("label"))?, "", v(""))?,
                                        ])?)
                                        .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                    ],
                )?,
                v(true),
            ])?));
        }
        if s.get("plan")?.is(none()) {
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(
            io.wait(s.get("_apply_action")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("plan")?,
                dict(vec![
                        (v("type"), v("replace_room")),
                        (
                            v("room"),
                            s.get("_canonical_room")?
                                .call(vec![s.get("m")?.m("group", vec![v(1i64)])?])?,
                        ),
                        (
                            v("replacement"),
                            s.get("_canonical_room")?
                                .call(vec![s.get("m")?.m("group", vec![v(2i64)])?])?,
                        ),
                    ])?,
                dict(vec![])?,
            ])?)
            .await?,
        ));
    }
    // продолжение после ошибки
    if (s
        .get("re")?
        .m(
            "fullmatch",
            vec![
                v("продолжи\\s+(?:план|задание|уборку)(?:\\s+(.+))?"),
                s.get("t")?,
            ],
        )?
        .truth()?
        || (tuple(vec![v("продолжи"), v("возобнови")])?.has(s.get("t")?)?
            && s.get("ctx")?.m("get", vec![v("plan_id")])?.truth()?
            && op(
                "eq",
                vec![
                    {
                        let value = s.get("store")?.m(
                            "plan",
                            vec![s.get("ctx")?.at(v("plan_id"))?, s.get("device")?],
                        )?;
                        if value.truth()? { value } else { dict(vec![])? }
                    }
                    .m("get", vec![v("status")])?,
                    v("failed"),
                ],
            )?
            .truth()?))
    {
        s.set("plan", {
            if s.get("ctx")?.m("get", vec![v("plan_id")])?.truth()? {
                s.get("store")?.m(
                    "plan",
                    vec![
                        s.get("ctx")?.m("get", vec![v("plan_id"), v(0i64)])?,
                        s.get("device")?,
                    ],
                )?
            } else {
                none()
            }
        })?;

        if s.get("plan")?.is(none()) {
            s.set("failed", {
                let source = s.get("store")?.attr("plans")?.kw(
                    vec![s.get("device")?],
                    vec![("statuses", tuple(vec![v("failed")])?)],
                )?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("p", item?)?;
                    out.m("append", vec![s.get("p")?])?;
                }
                out
            })?;

            s.set("plan", {
                if op(
                    "eq",
                    vec![s.get("len")?.call(vec![s.get("failed")?])?, v(1i64)],
                )?
                .truth()?
                {
                    s.get("failed")?.at(op("neg", vec![v(1i64)])?)?
                } else {
                    none()
                }
            })?;
        }
        if s.get("plan")?.is(none()) {
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(
            io.wait(s.get("_apply_action")?.call(vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("plan")?,
                dict(vec![(v("type"), v("resume"))])?,
                dict(vec![])?,
            ])?)
            .await?,
        ));
    }
    // создание составного задания
    s.set(
        "gate_words",
        s.get("_COMPOUND_GATE")?.m("search", vec![s.get("t")?])?,
    )?;

    s.set("gate", {
        let value = s.get("bool")?.call(vec![s.get("gate_words")?])?;
        if value.truth()? {
            value
        } else {
            {
                let value = op(
                    "ge",
                    vec![
                        s.get("len")?.call(vec![
                            s.get("_ACTION_WORD")?.m("findall", vec![s.get("t")?])?,
                        ])?,
                        v(2i64),
                    ],
                )?;
                if value.truth()? {
                    value
                } else {
                    s.get("re")?.m(
                        "search",
                        vec![v("\\bи\\s+(?:лоток|пылесос\\w*)"), s.get("t")?],
                    )?
                }
            }
        }
    })?;

    if !(s.get("gate")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    // The legacy extractor searches for verbs anywhere in a sentence. Never
    // pass a quoted, hypothetical or cancelled request to it or to the model.
    if (s.get("re")?.m("search",vec![v("[?«»\"“”„…]|\\.{2,}"),s.get("original")?])?.truth()? || s.get("re")?.m("search",vec![v("\\b(?:не|нет|отбой|отмена|передумала?|если|либо|или|ли|почему|объясни|представь|допустим|отмени|нельзя)\\b"),s.get("t")?])?.truth()?){
return Ok(Flow::Return(none()));

}
    s.set(
        "parsed",
        s.get("parse_plan")?.kw(
            vec![s.get("original")?],
            vec![
                ("now", s.get("time")?.m("time", vec![])?),
                ("tz", s.get("assistant")?.attr("tz")?),
            ],
        )?,
    )?;

    if (s.get("parsed")?.is(none()) && s.get("gate_words")?.truth()?) {
        // сложная формулировка — модель как парсер намерения, строгий JSON и whitelist
        s.set(
            "parsed",
            io.wait(
                s.get("llm_parse")?
                    .call(vec![s.get("assistant")?, s.get("original")?])?,
            )
            .await?,
        )?;
    }
    if !s.get("parsed")?.is(none()) {
        return Ok(Flow::Return(s.get("create_plan")?.call(vec![
            s.get("assistant")?,
            s.get("device")?,
            s.get("parsed")?,
        ])?));
    }
    if s.get("gate_words")?.truth()? {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v("Не поняла порядок действий. Скажи проще, например: «завтра в восемь убери кухню, потом коридор и напомни вынести мусор»."),v(true)])?));
    }
    Ok(Flow::Return(none()))
}

async fn handle_apply_action(s: Scope, io: Events) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set("when", s.import("assistant_time", 1, "when")?)?;
    s.set("store", s.get("assistant")?.attr("store")?)?;

    s.set("kind", s.get("action")?.m("get", vec![v("type")])?)?;

    s.set(
        "steps",
        s.get("store")?
            .m("steps", vec![s.get("plan")?.at(v("id"))?])?,
    )?;

    if (op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()?
        && op("eq", vec![s.get("kind")?, v("resume")])?.truth()?)
    {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Проверь результат в карточке поручения. Повтор нужно подтвердить отдельно.",
        )])?));
    }
    if (op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()?
        && op("eq", vec![s.get("kind")?, v("cancel_plan")])?.truth()?)
    {
        let _ = s
            .get("taskboard")?
            .m("cancel", vec![s.get("store")?, s.get("plan")?])?;
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Отменила оставшиеся шаги. Начатое действие останови отдельно.",
        )])?));
    }
    if op("eq", vec![s.get("kind")?, v("cancel_plan")])?.truth()? {
        for item in s.get("steps")?.items()? {
            s.set("s", item?)?;
            if tuple(vec![v("pending")])?.has(s.get("s")?.at(v("status"))?)? {
                let _ = s.get("store")?.attr("update_step")?.kw(
                    vec![s.get("s")?.at(v("id"))?],
                    vec![("status", v("cancelled"))],
                )?;
            }
        }
        let _ = s.get("store")?.attr("update_plan")?.kw(
            vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
            vec![("status", v("cancelled"))],
        )?;
        let _ = s.get("store")?.m("set_context", vec![s.get("device")?])?;
        return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
            v("Отменила задание: "),
            format_field(s.get("plan")?.at(v("label"))?, "", v(""))?,
            v("."),
        ])?])?));
    }
    if op("eq", vec![s.get("kind")?, v("cancel_step")])?.truth()? {
        s.set("ordinal", s.get("action")?.m("get", vec![v("ord")])?)?;

        s.set("target", {
            if (s.get("ordinal")?.truth()? && {
                let left = v(0i64);
                let right = s.get("ordinal")?;
                if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = s.get("len")?.call(vec![s.get("steps")?])?;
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
                s.get("steps")?
                    .at(op("sub", vec![s.get("ordinal")?, v(1i64)])?)?
            } else {
                none()
            }
        })?;

        if s.get("target")?.is(none()) {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
                v("В этом плане "),
                format_field(s.get("len")?.call(vec![s.get("steps")?])?, "", v(""))?,
                v(" шагов, шага "),
                format_field(s.get("ordinal")?, "", v(""))?,
                v(" нет."),
            ])?])?));
        }
        if tuple(vec![v("running"), v("waiting")])?.has(s.get("target")?.at(v("status"))?)? {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![v("Шаг «"),format_field(s.get("assistant")?.attr("plans")?.m("describe_step",vec![s.get("target")?])?,"",v(""))?,v("» уже выполняется — отменить его нельзя. Дождись завершения или останови устройство вручную.")])?])?));
        }
        if tuple(vec![v("done"), v("cancelled")])?.has(s.get("target")?.at(v("status"))?)? {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
                    v("Шаг «"),
                    format_field(
                        s.get("assistant")?
                            .attr("plans")?
                            .m("describe_step", vec![s.get("target")?])?,
                        "",
                        v(""),
                    )?,
                    v("» уже "),
                    format_field(
                        {
                            if op("eq", vec![s.get("target")?.at(v("status"))?, v("done")])?
                                .truth()?
                            {
                                v("выполнен")
                            } else {
                                v("отменен")
                            }
                        },
                        "",
                        v(""),
                    )?,
                    v("."),
                ])?])?));
        }
        if op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()? {
            if op("ne", vec![s.get("target")?.at(v("status"))?, v("pending")])?.truth()? {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                    "Сначала проверь результат этого шага в панели.",
                )])?));
            }
            let _ = s.get("taskboard")?.m(
                "skip",
                vec![s.get("store")?, s.get("plan")?, s.get("target")?],
            )?;
        } else {
            let _ = s.get("store")?.attr("update_step")?.kw(
                vec![s.get("target")?.at(v("id"))?],
                vec![("status", v("cancelled"))],
            )?;
        }
        return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
                v("Отменила шаг: "),
                format_field(
                    s.get("assistant")?
                        .attr("plans")?
                        .m("describe_step", vec![s.get("target")?])?,
                    "",
                    v(""),
                )?,
                v(". Остальные шаги выполняются."),
            ])?])?));
    }
    if op("eq", vec![s.get("kind")?, v("reschedule")])?.truth()? {
        if op("eq", vec![s.get("plan")?.at(v("status"))?, v("running")])?.truth()? {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                "Задание уже выполняется — перенести его нельзя. Отмени и создай новое.",
            )])?));
        }
        s.set(
            "when_text",
            s.get("action")?.m("get", vec![v("when"), v("")])?,
        )?;

        {
            let [part0, part1, part2] = s
                .get("when")?
                .kw(
                    vec![s.get("when_text")?],
                    vec![("tz", s.get("assistant")?.attr("tz")?)],
                )?
                .unpack()?;
            s.set("due", part0)?;
            s.set("recurrence", part1)?;
            s.set("_", part2)?;
        }
        if (!(s.get("due")?.truth()?) && !(s.get("recurrence")?.truth()?)) {
            s.set(
                "due",
                s.get("date_only_due")?.call(vec![
                    s.get("normal")?.call(vec![s.get("when_text")?])?,
                    s.get("plan")?.at(v("due"))?,
                    s.get("assistant")?.attr("tz")?,
                ])?,
            )?;
        }
        if (!(s.get("due")?.truth()?) || s.get("recurrence")?.truth()?) {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                v("Когда перенести? Например: «на завтра» или «на вечер»."),
                v(true),
            ])?));
        }
        let _ = s.get("store")?.attr("update_plan")?.kw(
            vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
            vec![("due", s.get("due")?)],
        )?;
        s.set("say_due", s.import("assistant_time", 1, "say_due")?)?;
        return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
                v("Перенесла на "),
                format_field(
                    s.get("say_due")?
                        .call(vec![s.get("due")?, s.get("assistant")?.attr("tz")?])?,
                    "",
                    v(""),
                )?,
                v("."),
            ])?])?));
    }
    if op("eq", vec![s.get("kind")?, v("replace_room")])?.truth()? {
        {
            let [part0, part1] = tuple(vec![
                s.get("action")?.m("get", vec![v("room")])?,
                s.get("action")?.m("get", vec![v("replacement")])?,
            ])?
            .unpack()?;
            s.set("room", part0)?;
            s.set("replacement", part1)?;
        }
        s.set("target", none())?;

        for item in s.get("steps")?.items()? {
            s.set("s", item?)?;
            if (op("eq", vec![s.get("s")?.at(v("kind"))?, v("vacuum")])?.truth()?
                && op(
                    "eq",
                    vec![
                        s.get("json")?
                            .m("loads", vec![s.get("s")?.at(v("params"))?])?
                            .m("get", vec![v("room")])?,
                        s.get("room")?,
                    ],
                )?
                .truth()?
                && op("eq", vec![s.get("s")?.at(v("status"))?, v("pending")])?.truth()?)
            {
                s.set("target", s.get("s")?)?;

                break;
            }
        }
        if s.get("target")?.is(none()) {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
                v("В задании нет невыполненного шага с комнатой «"),
                format_field(s.get("room")?, "", v(""))?,
                v("»."),
            ])?])?));
        }
        if s.get("replacement")?.truth()? {
            s.set(
                "params",
                s.get("json")?
                    .m("loads", vec![s.get("target")?.at(v("params"))?])?,
            )?;

            {
                let value = s.get("replacement")?;
                s.get("params")?.put(v("room"), value)?;
            }
            let _ = s.get("store")?.attr("update_step")?.kw(
                vec![s.get("target")?.at(v("id"))?],
                vec![("params", s.get("params")?)],
            )?;
            let _ = s.get("store")?.attr("update_plan")?.kw(
                vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
                vec![(
                    "label",
                    s.get("re")?.attr("sub")?.kw(
                        vec![
                            combine(vec![format_field(s.get("room")?, "", v(""))?])?,
                            s.get("replacement")?,
                            s.get("plan")?.at(v("label"))?,
                        ],
                        vec![("count", v(1i64))],
                    )?,
                )],
            )?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
                v("Заменила: вместо «"),
                format_field(s.get("room")?, "", v(""))?,
                v("» буду убирать «"),
                format_field(s.get("replacement")?, "", v(""))?,
                v("»."),
            ])?])?));
        }
        if op("eq", vec![s.get("plan")?.at(v("source"))?, v("workspace")])?.truth()? {
            let _ = s.get("taskboard")?.m(
                "skip",
                vec![s.get("store")?, s.get("plan")?, s.get("target")?],
            )?;
        } else {
            let _ = s.get("store")?.attr("update_step")?.kw(
                vec![s.get("target")?.at(v("id"))?],
                vec![("status", v("cancelled"))],
            )?;
        }
        return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
            v("Убрала «"),
            format_field(s.get("room")?, "", v(""))?,
            v("» из задания. Остальные шаги выполняются."),
        ])?])?));
    }
    if op("eq", vec![s.get("kind")?, v("resume")])?.truth()? {
        s.set("retried", v(0i64))?;

        for item in s.get("steps")?.items()? {
            s.set("s", item?)?;
            if op("eq", vec![s.get("s")?.at(v("status"))?, v("failed")])?.truth()? {
                let _ = s.get("store")?.attr("update_step")?.kw(
                    vec![s.get("s")?.at(v("id"))?],
                    vec![("status", v("pending")), ("result", none())],
                )?;
                s.set("retried", op("iadd", vec![s.get("retried")?, v(1i64)])?)?;
            }
        }
        if !(s.get("retried")?.truth()?) {
            return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
                "Ошибок в этом задании нет — все шаги выполнены или отменены.",
            )])?));
        }
        let _ = s.get("store")?.attr("update_plan")?.kw(
            vec![s.get("plan")?.at(v("id"))?, s.get("device")?],
            vec![
                ("status", v("running")),
                ("due", s.get("time")?.m("time", vec![])?),
            ],
        )?;
        return Ok(Flow::Return(s.get("Reply")?.call(vec![combine(vec![
            v("Продолжаю задание: "),
            format_field(s.get("plan")?.at(v("label"))?, "", v(""))?,
            v(". Повторяю неудачные шаги."),
        ])?])?));
    }
    return Ok(Flow::Return(s.get("Reply")?.call(
        vec![s.get("engine_status")?.call(vec![s.get("assistant")?,s.get("device")?])?],
    )?));
    Ok(Flow::Next)
}

fn handle_engine_status(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("assistant")?
            .attr("plans")?
            .m("status_text", vec![s.get("device")?])?,
    ));
    Ok(Flow::Next)
}
