use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "taskboard.schema" => finish(handle_schema(s)),
        "taskboard.due_at" => finish(handle_due_at(s)),
        "taskboard._preview_reminder" => finish(handle_preview_reminder(s)),
        "taskboard._preview_cinema" => finish(handle_preview_cinema(s)),
        "taskboard._preview_parts" => task(io.clone(), handle_preview_parts(s, io)),
        "taskboard._preview_actions" => finish(handle_preview_actions(s)),
        "taskboard.preview" => finish(handle_preview(s)),
        "taskboard.spoken_room" => finish(handle_spoken_room(s)),
        "taskboard.spoken_step" => finish(handle_spoken_step(s)),
        "taskboard.spoken_due" => finish(handle_spoken_due(s)),
        "taskboard.description" => finish(handle_description(s)),
        "taskboard.version" => finish(handle_version(s)),
        "taskboard.action" => finish(handle_action(s)),
        "taskboard.changed" => finish(handle_changed(s)),
        "taskboard.stamp" => finish(handle_stamp(s)),
        "taskboard.Board___init__" => finish(handle_board_init(s)),
        "taskboard.Board_draft" => finish(handle_board_draft(s)),
        "taskboard.Board_current_draft" => finish(handle_board_current_draft(s)),
        "taskboard.Board_view_draft" => finish(handle_board_view_draft(s)),
        "taskboard.Board_commit" => finish(handle_board_commit(s)),
        "taskboard.Board_card" => finish(handle_board_card(s)),
        "taskboard.Board_api" => task(io.clone(), handle_board_api(s, io)),
        "taskboard.Board_resolve" => finish(handle_board_resolve(s)),
        "taskboard.deliver" => finish(handle_deliver(s)),
        "taskboard.mark" => finish(handle_mark(s)),
        "taskboard.cancel" => finish(handle_cancel(s)),
        "taskboard.skip" => finish(handle_skip(s)),
        "taskboard.session_key" => finish(handle_session_key(s)),
        "taskboard.cinema" => task(io.clone(), handle_cinema(s, io)),
        "taskboard.voice_offer" => finish(handle_voice_offer(s)),
        "taskboard.voice" => task(io.clone(), handle_voice(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_schema(s: Scope) -> Body {
    let _ = s.get("db")?.m("executescript",vec![v("\n    CREATE TABLE IF NOT EXISTS task_drafts(\n        id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, home TEXT NOT NULL,\n        nonce TEXT UNIQUE, rev INTEGER DEFAULT 1, payload TEXT NOT NULL, expires REAL NOT NULL, plan INTEGER);\n    CREATE TABLE IF NOT EXISTS task_templates(\n        id INTEGER PRIMARY KEY AUTOINCREMENT, home TEXT NOT NULL, name TEXT NOT NULL, payload TEXT NOT NULL);\n    CREATE TABLE IF NOT EXISTS task_marks(\n        step INTEGER PRIMARY KEY, plan INTEGER NOT NULL, detail TEXT, changed REAL, binding TEXT);\n    ")])?;
    Ok(Flow::Next)
}

fn handle_due_at(s: Scope) -> Body {
    s.set(
        "_rewrite_after_hour",
        s.import("assistant_plans", 1, "_rewrite_after_hour")?,
    )?;
    s.set("WEEKDAYS", s.import("assistant_time", 1, "WEEKDAYS")?)?;
    if (!(s.get("text")?.truth()?) || op("eq", vec![s.get("text")?, v("сейчас")])?.truth()?) {
        return Ok(Flow::Return(v(0i64)));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![v("\\d{4}-\\d\\d-\\d\\d[T ]\\d\\d:\\d\\d"), s.get("text")?],
        )?
        .truth()?
    {
        match (match (|| -> Body {
            s.set(
                "ts",
                s.get("datetime")?
                    .m("fromisoformat", vec![s.get("text")?])?
                    .attr("replace")?
                    .kw(
                        vec![],
                        vec![("tzinfo", s.get("ZoneInfo")?.call(vec![s.get("tz")?])?)],
                    )?
                    .m("timestamp", vec![])?,
            )?;

            if op("gt", vec![s.get("ts")?, s.get("time")?.m("time", vec![])?])?.truth()? {
                return Ok(Flow::Return(s.get("ts")?));
            }
            Ok(Flow::Next)
        })() {
            Err(failure) if matches(&failure, s.get("ValueError")?) => {
                (|| -> Body { Ok(Flow::Next) })()
            }
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Укажи дату в будущем")])?,
        ));
    }
    s.set("text", s.get("normal")?.call(vec![s.get("text")?])?)?;

    // Explicit clock times and «утра» override the colloquial evening default
    // in _rewrite_after_hour. Keep its established «после восьми» = 20:00.
    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\bпосле (?=\\d|[а-я]+ (?:часов? )?(?:утра|ночи)\\b)"),
                v("в "),
                s.get("text")?,
            ],
        )?,
    )?;

    s.set(
        "text",
        s.get("_rewrite_after_hour")?.call(vec![
            s.get("re")?
                .m("sub", vec![v("\\bк "), v("в "), s.get("text")?])?,
        ])?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![v("\\b(?:в|после) двенадцати\\b"), v("в 12"), s.get("text")?],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![v("\\bв одиннадцати\\b"), v("в 11"), s.get("text")?],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![v("\\b(?:в|после) часа?\\b"), v("в 1"), s.get("text")?],
        )?,
    )?;

    s.set(
        "dates",
        s.get("re")?.m(
            "findall",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("\\b(?:сегодня|завтра|послезавтра|"),
                                v("|").m("join", vec![s.get("WEEKDAYS")?])?,
                            ],
                        )?,
                        v(")\\b"),
                    ],
                )?,
                s.get("text")?,
            ],
        )?,
    )?;

    {
        let [part0, part1, part2] = s
            .get("when")?
            .kw(vec![s.get("text")?], vec![("tz", s.get("tz")?)])?
            .unpack()?;
        s.set("due", part0)?;
        s.set("recurrence", part1)?;
        s.set("rest", part2)?;
    }
    if (!(s.get("due")?.truth()?)
        || s.get("recurrence")?.truth()?
        || op("le", vec![s.get("due")?, s.get("time")?.m("time", vec![])?])?.truth()?
        || !tuple(vec![v(""), v("час"), v("часа"), v("часов")])?.has(s.get("rest")?)?
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("dates")?])?, v(1i64)],
        )?
        .truth()?
        || s.get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:1[3-9]|2[0-3])(?::\\d\\d)? (?:часов )?утра\\b"),
                    s.get("text")?,
                ],
            )?
            .truth()?)
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(422i64),
            v("Уточни начало, например «завтра в 17:30»"),
        ])?));
    }
    Ok(Flow::Return(s.get("due")?))
}

fn handle_preview_reminder(s: Scope) -> Body {
    s.set(
        "interval_from",
        s.import("assistant_time", 1, "interval_from")?,
    )?;
    // The generic device parser looks for commands anywhere in a phrase.
    // Reminder text is data, even when it contains «убрать лоток».
    if (!(s.get("body")?.truth()?)
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("body")?])?, v(500i64)],
        )?
        .truth()?
        || s.get("re")?
            .m(
                "search",
                vec![
                    combine(vec![
                        v("\\b"),
                        format_field(s.get("_DRAFT_VERB")?, "", v(""))?,
                    ])?,
                    s.get("body")?,
                ],
            )?
            .truth()?)
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(422i64),
            v("Укажи один текст напоминания до 500 символов без других команд"),
        ])?));
    }
    {
        let [part0, part1] = s
            .get("interval_from")?
            .call(vec![s.get("body")?])?
            .unpack()?;
        s.set("delay", part0)?;
        s.set("rest", part1)?;
    }
    if s.get("delay")?.truth()? {
        s.set("body", s.get("normal")?.call(vec![s.get("rest")?])?)?;
    }
    if (!(s.get("body")?.truth()?) || s.get("body")?.m("startswith", vec![v("через ")])?.truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Уточни текст и задержку напоминания")])?,
        ));
    }
    return Ok(Flow::Return(dict(vec![
        (v("kind"), v("remind")),
        (
            v("params"),
            dict(vec![
                (v("text"), s.get("body")?),
                (v("delay"), {
                    let value = s.get("delay")?;
                    if value.truth()? { value } else { v(0i64) }
                }),
            ])?,
        ),
    ])?));
    Ok(Flow::Next)
}

fn handle_preview_cinema(s: Scope) -> Body {
    {
        let [part0, part1, part2] = s
            .get("re")?
            .attr("split")?
            .kw(
                vec![
                    combine(vec![
                        v("("),
                        format_field(s.get("_MOVIE_END")?, "", v(""))?,
                        v(")"),
                    ])?,
                    s.get("content")?,
                ],
                vec![("maxsplit", v(1i64))],
            )?
            .unpack()?;
        s.set("before", part0)?;
        s.set("_", part1)?;
        s.set("after", part2)?;
    }
    s.set(
        "before",
        s.get("re")?
            .m(
                "sub",
                vec![
                    v("\\b(?:а|и)$"),
                    v(""),
                    s.get("before")?.m("strip", vec![v(" ,.—-")])?,
                ],
            )?
            .m("strip", vec![v(" ,.—-")])?,
    )?;

    s.set("after", s.get("after")?.m("strip", vec![v(" ,.—-")])?)?;

    if (!tuple(vec![v("выключи телевизор"), v("выключи тв"), v("")])?.has(s.get("after")?)?
        || !(s.get("after")?.truth()? || s.get("reminder")?.truth()?))
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Уточни, что сделать после просмотра")])?,
        ));
    }
    s.set("title", v(""))?;

    if s.get("before")?.truth()? {
        s.set("m", s.get("re")?.m("fullmatch",vec![v("включи (?:(?:следующую )?(?:непросмотренную )?серию(?: сериала)?|сериал)(?: (.+))?"),s.get("before")?])?)?;

        if (!(s.get("m")?.truth()?)
            || (s.get("m")?.at(v(1i64))?.truth()?
                && (s.get("m")?.at(v(1i64))?.has(v(","))?
                    || s.get("re")?
                        .m(
                            "search",
                            vec![
                                combine(vec![
                                    v("\\b"),
                                    format_field(s.get("_DRAFT_ACTION")?, "", v(""))?,
                                ])?,
                                s.get("m")?.at(v(1i64))?,
                            ],
                        )?
                        .truth()?)))
        {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("Уточни сериал или текущий просмотр")])?,
            ));
        }
        s.set("title", {
            let value = s.get("m")?.at(v(1i64))?;
            if value.truth()? { value } else { v("") }
        })?;
    }
    return Ok(Flow::Return(dict(vec![
        (v("kind"), v("cinema")),
        (
            v("params"),
            dict(vec![
                (v("title"), s.get("title")?),
                (v("start"), s.get("bool")?.call(vec![s.get("before")?])?),
                (v("off"), s.get("bool")?.call(vec![s.get("after")?])?),
            ])?,
        ),
    ])?));
    Ok(Flow::Next)
}

async fn handle_preview_parts(s: Scope, io: Events) -> Body {
    // A comma or «и» may join rooms, items or whole commands. Keep a dictated
    // task such as «добавь в дела купить корм и убрать лоток» in the list.
    for item in s
        .get("re")?
        .m(
            "split",
            vec![
                v("\\b(?:и |а )?(?:затем|потом|далее|после этого)\\b"),
                s.get("content")?,
            ],
        )?
        .items()?
    {
        s.set("segment", item?)?;
        s.set("segment", s.get("segment")?.m("strip", vec![v(" ,.—-")])?)?;

        while v(true).truth()? {
            s.set(
                "boundary",
                s.get("re")?.m(
                    "search",
                    vec![
                        combine(vec![
                            v("(?:[,.] *(?:и |а )?| (?:и|а) )(?="),
                            format_field(s.get("_DRAFT_ACTION")?, "", v(""))?,
                            v(")"),
                        ])?,
                        s.get("segment")?,
                    ],
                )?,
            )?;

            if (!(s.get("boundary")?.truth()?)
                || s.get("re")?
                    .m(
                        "match",
                        vec![
                            v("(?:добавь|добавить|запиши|купи(?:ть)?|скажи|сообщи|объяви)\\b"),
                            s.get("segment")?,
                        ],
                    )?
                    .truth()?)
            {
                let _ = io.emit(s.get("segment")?).await?;
                break;
            }
            let _ = io
                .emit(s.get("segment")?.at(slice(
                    none(),
                    s.get("boundary")?.m("start", vec![])?,
                    none(),
                )?)?)
                .await?;
            s.set(
                "segment",
                s.get("segment")?.at(slice(
                    s.get("boundary")?.m("end", vec![])?,
                    none(),
                    none(),
                )?)?,
            )?;
        }
    }
    Ok(Flow::Next)
}

fn handle_preview_actions(s: Scope) -> Body {
    s.set(
        "parse_clause",
        s.import("assistant_plans", 1, "parse_clause")?,
    )?;
    s.set("_add_items", s.import("draft_edits", 1, "_add_items")?)?;
    s.set("steps", list(vec![])?)?;

    s.set("mode", none())?;

    for item in s
        .get("_preview_parts")?
        .call(vec![s.get("content")?])?
        .items()?
    {
        s.set("part", item?)?;
        s.set(
            "part",
            s.get("re")?.m(
                "sub",
                vec![
                    v("^(?:(?:и|а|сначала|сперва|пожалуйста) )+"),
                    v(""),
                    s.get("part")?.m("strip", vec![v(" ,.—-")])?,
                ],
            )?,
        )?;

        if !(s.get("part")?.truth()?) {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("Назови следующий шаг")])?,
            ));
        }
        if s.bind("m", s.get("re")?.m("fullmatch",vec![v("(?:(?:добавь|добавить|запиши) в (покупки|дела|список покупок|список дел)|купи(?:ть)?):? (.+)"),s.get("part")?])?)?.truth()?{
if tuple(vec![v("дела"),v("список дел")])?.has(s.get("m")?.at(v(1i64))?)?{
if s.get("re")?.m("search",vec![combine(vec![v("\\b(?:"),format_field(s.get("_DRAFT_VERB")?,"",v(""))?,v("|разблокируй|открой|уничтожь|удали|закрой)\\b")])?,s.get("m")?.at(v(2i64))?])?.truth()?{
return Err(error(s.get("HTTPException")?.call(vec![v(422i64),v("Уточни список дел без дополнительных команд")])?));

}
for item in s.get("re")?.m("split",vec![v(", *(?:и )?| и "),s.get("m")?.at(v(2i64))?])?.items()?{
s.set("title", item?)?;
let _ = s.get("steps")?.m("append",vec![dict(vec![(v("kind"),v("todo")),(v("params"),dict(vec![(v("text"),s.get("bounded")?.call(vec![s.get("title")?])?)])?)])?])?;

}

}else{
let _ = s.get("_add_items")?.call(vec![s.get("steps")?,v("покупки"),s.get("m")?.at(v(2i64))?])?;

}
s.set("mode", none())?;

continue;

}
        // parse_clause also handles free-form speech and can match a substring.
        // Only allow whole device commands in a reviewable, executable draft.
        if s.get("re")?.m("fullmatch",vec![v("(?:(?:убери|убрать|почисти|очисти) лоток|запусти (?:чистку|очистку) лотка|лоток|пылесос на базу|(?:отправь|верни|поставь) (?:робота? )?пылесос (?:на )?(?:базу|зарядку|домой)|(?:включи|выключи|останови) телевизор|(?:останови|выключи) музыку|поставь (?:музыку )?на паузу)"),s.get("part")?])?.truth()?{
s.set("step", s.get("parse_clause")?.call(vec![s.get("part")?.m("replace",vec![v("убрать лоток"),v("убери лоток")])?])?)?;

if (s.get("step")?.truth()? && tuple(vec![v("lotok"),v("tv"),v("music_pause"),v("vacuum_dock")])?.has(s.get("step")?.at(v("kind"))?)?){
let _ = s.get("steps")?.m("append",vec![s.get("step")?])?;
s.set("mode", none())?;

continue;

}

}
        if s.bind(
            "m",
            s.get("re")?.m(
                "fullmatch",
                vec![v("(?:скажи|сообщи|объяви) (.+)"), s.get("part")?],
            )?,
        )?
        .truth()?
        {
            if s.get("re")?
                .m(
                    "search",
                    vec![
                        combine(vec![
                            v("\\b"),
                            format_field(s.get("_DRAFT_VERB")?, "", v(""))?,
                        ])?,
                        s.get("m")?.at(v(1i64))?,
                    ],
                )?
                .truth()?
            {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(422i64), v("Уточни текст объявления")])?,
                ));
            }
            let _ = s.get("steps")?.m(
                "append",
                vec![dict(vec![
                    (v("kind"), v("notify")),
                    (
                        v("params"),
                        dict(vec![(v("text"), s.get("m")?.at(v(1i64))?)])?,
                    ),
                ])?],
            )?;
            s.set("mode", none())?;

            continue;
        }
        if s.bind(
            "m",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("отправь (?:робота )?пылесос (?:(мыть|пылесосить) )?(.+)"),
                    s.get("part")?,
                ],
            )?,
        )?
        .truth()?
        {
            s.set("mode", {
                if op("eq", vec![s.get("m")?.at(v(1i64))?, v("мыть")])?.truth()? {
                    v("mop")
                } else {
                    v("vacuum")
                }
            })?;

            s.set("part", s.get("m")?.at(v(2i64))?)?;
        } else {
            if s.bind(
                "m",
                s.get("re")?.m(
                    "fullmatch",
                    vec![
                        combine(vec![
                            v("("),
                            format_field(s.get("_CLEAN_VERB")?, "", v(""))?,
                            v("|"),
                            format_field(s.get("_CLEAN_INFINITIVE")?, "", v(""))?,
                            v(") (?:(?:сначала|сперва) )?(.+)"),
                        ])?,
                        s.get("part")?,
                    ],
                )?,
            )?
            .truth()?
            {
                s.set("mode", {
                    if tuple(vec![v("помой"), v("вымой"), v("помыть"), v("вымыть")])?
                        .has(s.get("m")?.at(v(1i64))?)?
                    {
                        v("mop")
                    } else {
                        v("vacuum")
                    }
                })?;

                s.set("part", s.get("m")?.at(v(2i64))?)?;
            }
        }
        for item in s
            .get("re")?
            .m("split", vec![v(", *(?:и )?| и "), s.get("part")?])?
            .items()?
        {
            s.set("room", item?)?;
            s.set(
                "room",
                s.get("re")?.m(
                    "sub",
                    vec![v("^(?:в|на) "), v(""), s.get("room")?.m("strip", vec![])?],
                )?,
            )?;

            if (!(s.get("mode")?.truth()?) || !s.get("ROOM_ALIASES")?.has(s.get("room")?)?) {
                return Err(error(s.get("HTTPException")?.call(vec![
                    v(422i64),
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![
                                    v("Уточни шаг «"),
                                    s.get("part")?.at(slice(none(), v(90i64), none())?)?,
                                ],
                            )?,
                            v("»"),
                        ],
                    )?,
                ])?));
            }
            let _ = s.get("steps")?.m(
                "append",
                vec![dict(vec![
                    (v("kind"), v("vacuum")),
                    (
                        v("params"),
                        dict(vec![
                            (v("room"), s.get("ROOM_ALIASES")?.at(s.get("room")?)?),
                            (v("mode"), s.get("mode")?),
                        ])?,
                    ),
                ])?],
            )?;
        }
    }
    Ok(Flow::Return(s.get("steps")?))
}

fn handle_preview(s: Scope) -> Body {
    s.set(
        "t",
        s.get("normal")?
            .call(vec![s.get("text")?.m("replace", vec![v(";"), v(",")])?])?,
    )?;

    if s.get("re")?.m("search",vec![v("\\b(?:не|нет|отмена|отмени|отбой|кроме|либо|или|если|никогда|каждый|каждую|ежедневно|вместо|передумал[аи]?|нельзя|точнее|лучше|возможно|параллельно|одновременно)\\b"),s.get("t")?])?.truth()?{
return Err(error(s.get("HTTPException")?.call(vec![v(422i64),v("Выпиши только нужные действия, без отрицаний и условий")])?));

}
    s.set(
        "action",
        s.get("re")?.m(
            "search",
            vec![
                combine(vec![
                    v("\\b"),
                    format_field(s.get("_DRAFT_ACTION")?, "", v(""))?,
                ])?,
                s.get("t")?,
            ],
        )?,
    )?;

    if !(s.get("action")?.truth()?) {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(422i64),
            v("Назови действие, например «Убери кухню, потом спальню»"),
        ])?));
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("t")?
                .at(slice(none(), s.get("action")?.m("start", vec![])?, none())?)?,
            s.get("t")?
                .at(slice(s.get("action")?.m("start", vec![])?, none(), none())?)?,
        ])?
        .unpack()?;
        s.set("head", part0)?;
        s.set("content", part1)?;
    }
    s.set(
        "guests",
        s.get("bool")?.call(vec![
            s.get("re")?
                .m("search", vec![v("\\bгост(?:и|ей|ям)\\b"), s.get("head")?])?,
        ])?,
    )?;

    s.set(
        "head",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(?:нужно|надо|сначала|сперва|пожалуйста|придут гости|гости придут)\\b"),
                v(" "),
                s.get("head")?,
            ],
        )?,
    )?;

    s.set(
        "head",
        s.get("re")?.m(
            "sub",
            vec![
                v("^на (?=завтра\\b|послезавтра\\b|сегодня\\b)"),
                v(""),
                s.get("normal")?.call(vec![s.get("head")?])?,
            ],
        )?,
    )?;

    {
        let value = v(0i64);
        s.set("due", value.clone())?;
        s.set("deadline", value.clone())?;
    }
    s.set("timing", v("start"))?;

    if s.get("re")?
        .m("search", vec![v("\\bк "), s.get("head")?])?
        .truth()?
    {
        s.set(
            "deadline",
            s.get("due_at")?.call(vec![s.get("head")?, s.get("tz")?])?,
        )?;

        s.set("timing", v("deadline"))?;
    } else {
        if s.get("head")?.truth()? {
            s.set("timing", {
                if s.get("head")?.has(v("после "))? {
                    v("after")
                } else {
                    v("start")
                }
            })?;

            s.set(
                "due",
                s.get("due_at")?.call(vec![s.get("head")?, s.get("tz")?])?,
            )?;
        }
    }
    s.set(
        "reminder",
        s.get("re")?.m(
            "search",
            vec![v("\\bнапомни(?:ть)?(?: мне)?\\b"), s.get("content")?],
        )?,
    )?;

    s.set("final", none())?;

    if s.get("reminder")?.truth()? {
        s.set(
            "final",
            s.get("_preview_reminder")?.call(vec![
                s.get("content")?
                    .at(slice(s.get("reminder")?.m("end", vec![])?, none(), none())?)?
                    .m("strip", vec![v(" ,.—-")])?,
            ])?,
        )?;

        s.set(
            "content",
            s.get("content")?
                .at(slice(
                    none(),
                    s.get("reminder")?.m("start", vec![])?,
                    none(),
                )?)?
                .m("strip", vec![v(" ,.—-")])?,
        )?;

        s.set(
            "content",
            s.get("re")?
                .m(
                    "sub",
                    vec![
                        v("\\b(?:и |а )?(?:затем|потом|далее|после этого|и|а)$"),
                        v(""),
                        s.get("content")?,
                    ],
                )?
                .m("strip", vec![v(" ,.—-")])?,
        )?;
    }
    s.set(
        "movie",
        s.get("bool")?.call(vec![
            s.get("re")?
                .m("search", vec![s.get("_MOVIE_END")?, s.get("content")?])?,
        ])?,
    )?;

    if s.get("movie")?.truth()? {
        s.set(
            "steps",
            list(vec![
                s.get("_preview_cinema")?
                    .call(vec![s.get("content")?, s.get("final")?])?,
            ])?,
        )?;
    } else {
        s.set(
            "finished",
            s.get("re")?
                .m("search", vec![s.get("_CLEAN_END")?, s.get("content")?])?,
        )?;

        if s.get("finished")?.truth()? {
            s.set(
                "before",
                s.get("re")?
                    .m(
                        "sub",
                        vec![
                            v("\\b(?:и|а)$"),
                            v(""),
                            s.get("content")?
                                .at(slice(
                                    none(),
                                    s.get("finished")?.m("start", vec![])?,
                                    none(),
                                )?)?
                                .m("strip", vec![v(" ,.—-")])?,
                        ],
                    )?
                    .m("strip", vec![v(" ,.—-")])?,
            )?;

            s.set(
                "after",
                s.get("content")?
                    .at(slice(s.get("finished")?.m("end", vec![])?, none(), none())?)?
                    .m("strip", vec![v(" ,.—-")])?,
            )?;

            s.set(
                "steps",
                s.get("_preview_actions")?.call(vec![s.get("before")?])?,
            )?;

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
                            io.emit(op("eq", vec![s.get("s")?.at(v("kind"))?, v("vacuum")])?)
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?)
            {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(422i64), v("Сначала укажи комнаты для уборки")])?,
                ));
            }
            if s.get("after")?.truth()? {
                s.set(
                    "following",
                    s.get("_preview_actions")?.call(vec![s.get("after")?])?,
                )?;

                if s.get("any")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("following")?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("s", item?)?;
                                io.emit(v(tuple(vec![v("shopping"), v("todo")])?
                                    .has(s.get("s")?.at(v("kind"))?)?))
                                    .await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }])?
                    .truth()?
                {
                    return Err(error(s.get("HTTPException")?.call(vec![
                        v(422i64),
                        v("Покупки и дела добавляются сразу при подтверждении"),
                    ])?));
                }
                let _ = s.get("steps")?.m("extend", vec![s.get("following")?])?;
            } else {
                if !(s.get("final")?.truth()?) {
                    return Err(error(
                        s.get("HTTPException")?
                            .call(vec![v(422i64), v("Уточни действие после уборки")])?,
                    ));
                }
            }
        } else {
            s.set("steps", {
                if s.get("content")?.truth()? {
                    s.get("_preview_actions")?.call(vec![s.get("content")?])?
                } else {
                    list(vec![])?
                }
            })?;
        }
    }
    if s.get("final")?.truth()? {
        let _ = s.get("steps")?.m("append", vec![s.get("final")?])?;
    }
    if (!(s.get("steps")?.truth()?)
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("steps")?])?, v(12i64)],
        )?
        .truth()?)
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(422i64),
            v("В поручении должно быть от 1 до 12 шагов"),
        ])?));
    }
    s.set("label", {
        if s.get("guests")?.truth()? {
            v("К приходу гостей")
        } else {
            {
                if s.get("movie")?.truth()? {
                    v("Вечер кино")
                } else {
                    v("Поручение")
                }
            }
        }
    })?;

    return Ok(Flow::Return(dict(vec![
        (v("label"), s.get("label")?),
        (v("due"), s.get("due")?),
        (v("deadline"), s.get("deadline")?),
        (v("timing"), s.get("timing")?),
        (v("steps"), s.get("steps")?),
    ])?));
    Ok(Flow::Next)
}

fn handle_spoken_room(s: Scope) -> Body {
    s.set(
        "room",
        s.get("ROOM_LABELS")?
            .m(
                "get",
                vec![
                    {
                        let value = s.get("params")?.m("get", vec![v("room")])?;
                        if value.truth()? { value } else { v("все") }
                    },
                    v(""),
                ],
            )?
            .m("partition", vec![v(" ")])?
            .at(v(2i64))?,
    )?;

    if !(s.get("room")?.truth()?) {
        return Ok(Flow::Return(v("Уборка")));
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            {
                if op(
                    "eq",
                    vec![s.get("params")?.m("get", vec![v("mode")])?, v("mop")],
                )?
                .truth()?
                {
                    v("Помыть ")
                } else {
                    v("Пропылесосить ")
                }
            },
            s.get("room")?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_spoken_step(s: Scope) -> Body {
    s.set(
        "say_duration",
        s.import("assistant_time", 1, "say_duration")?,
    )?;
    s.set("params", s.get("step")?.at(v("params"))?)?;

    if op("eq", vec![s.get("step")?.at(v("kind"))?, v("vacuum")])?.truth()? {
        return Ok(Flow::Return(
            s.get("spoken_room")?.call(vec![s.get("params")?])?,
        ));
    }
    if (op("eq", vec![s.get("step")?.at(v("kind"))?, v("remind")])?.truth()?
        && s.get("params")?.m("get", vec![v("delay")])?.truth()?)
    {
        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("Напомнить через "),
                                s.get("say_duration")?.kw(
                                    vec![s.get("params")?.at(v("delay"))?],
                                    vec![("accusative", v(true))],
                                )?,
                            ],
                        )?,
                        v(" "),
                    ],
                )?,
                s.get("params")?.at(v("text"))?,
            ],
        )?));
    }
    return Ok(Flow::Return(
        s.get("description")?
            .call(vec![s.get("step")?])?
            .m("replace", vec![v(" · "), v(" ")])?,
    ));
    Ok(Flow::Next)
}

fn handle_spoken_due(s: Scope) -> Body {
    s.set("say_due", s.import("assistant_time", 1, "say_due")?)?;
    s.set("zone", s.get("ZoneInfo")?.call(vec![s.get("tz")?])?)?;

    s.set(
        "days",
        op(
            "sub",
            vec![
                s.get("datetime")?
                    .m("fromtimestamp", vec![s.get("ts")?, s.get("zone")?])?
                    .m("date", vec![])?,
                s.get("datetime")?
                    .m(
                        "fromtimestamp",
                        vec![s.get("time")?.m("time", vec![])?, s.get("zone")?],
                    )?
                    .m("date", vec![])?,
            ],
        )?
        .attr("days")?,
    )?;

    {
        let [part0, part1, part2] = s
            .get("say_due")?
            .call(vec![s.get("ts")?, s.get("tz")?])?
            .m("partition", vec![v(", ")])?
            .unpack()?;
        s.set("day", part0)?;
        s.set("_", part1)?;
        s.set("clock", part2)?;
    }
    if {
        let left = v(0i64);
        let right = s.get("days")?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(2i64);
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
        s.set(
            "day",
            tuple(vec![v("сегодня"), v("завтра"), v("послезавтра")])?.at(s.get("days")?)?,
        )?;
    }
    s.set(
        "clock",
        s.get("clock")?
            .m(
                "replace",
                vec![v("в ноль часов ноль минут"), v("в полночь")],
            )?
            .m("removesuffix", vec![v(" ноль минут")])?,
    )?;

    return Ok(Flow::Return(op(
        "add",
        vec![op("add", vec![s.get("day")?, v(" ")])?, s.get("clock")?],
    )?));
    Ok(Flow::Next)
}

fn handle_description(s: Scope) -> Body {
    s.set("PlanEngine", s.import("assistant_plans", 1, "PlanEngine")?)?;
    s.set("p", {
        if s.get("isinstance")?
            .call(vec![s.get("s")?.at(v("params"))?, s.get("dict")?])?
            .truth()?
        {
            s.get("s")?.at(v("params"))?
        } else {
            s.get("json")?
                .m("loads", vec![s.get("s")?.at(v("params"))?])?
        }
    })?;

    s.set("kind", s.get("s")?.at(v("kind"))?)?;

    if op("eq", vec![s.get("kind")?, v("cinema")])?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        {
                            if s.get("p")?.at(v("start"))?.truth()? {
                                v("Запустить следующую серию ")
                            } else {
                                v("Дождаться конца просмотра ")
                            }
                        },
                        {
                            let value = s.get("p")?.at(v("title"))?;
                            if value.truth()? {
                                value
                            } else {
                                v("на текущем ТВ")
                            }
                        },
                    ],
                )?,
                {
                    if s.get("p")?.at(v("off"))?.truth()? {
                        v(" · выключить ТВ после подтверждения")
                    } else {
                        v("")
                    }
                },
            ],
        )?));
    }
    if op("eq", vec![s.get("kind")?, v("vacuum")])?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        {
                            if op("eq", vec![s.get("p")?.at(v("mode"))?, v("mop")])?.truth()? {
                                v("Помыть")
                            } else {
                                v("Пропылесосить")
                            }
                        },
                        v(" · "),
                    ],
                )?,
                {
                    let value = s.get("p")?.m("get", vec![v("room")])?;
                    if value.truth()? {
                        value
                    } else {
                        v("весь дом")
                    }
                },
            ],
        )?));
    }
    if op("eq", vec![s.get("kind")?, v("remind")])?.truth()? {
        s.set("delay", {
            let value = s.get("p")?.m("get", vec![v("delay")])?;
            if value.truth()? { value } else { v(0i64) }
        })?;

        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![v("Напомнить"), {
                                if s.get("delay")?.truth()? {
                                    combine(vec![
                                        v(" через "),
                                        format_field(s.get("delay")?, "", combine(vec![v("g")])?)?,
                                        v(" с"),
                                    ])?
                                } else {
                                    v("")
                                }
                            }],
                        )?,
                        v(" · "),
                    ],
                )?,
                s.get("p")?.m("get", vec![v("text"), v("")])?,
            ],
        )?));
    }
    if tuple(vec![v("shopping"), v("todo"), v("notify")])?.has(s.get("kind")?)? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        dict(vec![
                            (v("shopping"), v("В покупки")),
                            (v("todo"), v("В дела")),
                            (v("notify"), v("Сказать")),
                        ])?
                        .at(s.get("kind")?)?,
                        v(" · "),
                    ],
                )?,
                s.get("p")?.at(v("text"))?,
            ],
        )?));
    }
    return Ok(Flow::Return(s.get("PlanEngine")?.m(
        "describe_step",
        vec![s.get("dict")?.kw(vec![s.get("s")?],vec![("status",v("pending"))])?],
    )?));
    Ok(Flow::Next)
}

fn handle_version(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("json")?
                        .attr("dumps")?
                        .kw(
                            vec![list(vec![s.get("plan")?, s.get("steps")?])?],
                            vec![("sort_keys", v(true))],
                        )?
                        .m("encode", vec![])?,
                ],
            )?
            .m("hexdigest", vec![])?
            .at(slice(none(), v(24i64), none())?)?,
    ));
    Ok(Flow::Next)
}

fn handle_action(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("dict")?.kw(
        vec![],
        vec![
            ("label", s.get("label")?),
            ("action", s.get("op")?),
            ("step", s.get("step")?),
            ("field", s.get("field")?),
            ("confirm", s.get("confirm")?),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_changed(s: Scope) -> Body {
    s.set(
        "pos",
        s.get("number")?
            .call(vec![s.get("data")?.m("get", vec![v("step")])?])?,
    )?;

    if op(
        "ge",
        vec![s.get("pos")?, s.get("len")?.call(vec![s.get("steps")?])?],
    )?
    .truth()?
    {
        let _ = s.get("conflict")?.call(vec![])?;
    }
    if op("eq", vec![s.get("data")?.at(v("action"))?, v("only")])?.truth()? {
        if tuple(vec![v("remind"), v("notify")])?
            .has(s.get("steps")?.at(s.get("pos")?)?.at(v("kind"))?)?
        {
            let _ = s.get("conflict")?.call(vec![])?;
        }
        {
            let value = list(vec![s.get("steps")?.at(s.get("pos")?)?])?;
            s.get("steps")?.put(slice(none(), none(), none())?, value)?;
        }
    } else {
        if op("eq", vec![s.get("data")?.at(v("action"))?, v("drop")])?.truth()? {
            let _ = s.get("steps")?.m("pop", vec![s.get("pos")?])?;
            if !(s.get("steps")?.truth()?) {
                return Err(error(s.get("HTTPException")?.call(vec![
                    v(422i64),
                    v("В плане должен остаться хотя бы один шаг"),
                ])?));
            }
        } else {
            s.set(
                "room",
                s.get("ROOM_ALIASES")?.m(
                    "get",
                    vec![s.get("normal")?.call(vec![
                            s.get("bounded")?
                                .call(vec![s.get("data")?.m("get", vec![v("value")])?])?,
                        ])?],
                )?,
            )?;

            if (!(s.get("room")?.truth()?)
                || op(
                    "ne",
                    vec![
                        s.get("steps")?.at(s.get("pos")?)?.at(v("kind"))?,
                        v("vacuum"),
                    ],
                )?
                .truth()?)
            {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(422i64), v("Назови комнату")])?,
                ));
            }
            {
                let value = s.get("room")?;
                s.get("steps")?
                    .at(s.get("pos")?)?
                    .at(v("params"))?
                    .put(v("room"), value)?;
            }
        }
    }
    Ok(Flow::Next)
}

fn handle_stamp(s: Scope) -> Body {
    return Ok(Flow::Return({
        if s.get("ts")?.truth()? {
            s.get("datetime")?
                .m(
                    "fromtimestamp",
                    vec![s.get("ts")?, s.get("ZoneInfo")?.call(vec![s.get("tz")?])?],
                )?
                .m("strftime", vec![v("%d.%m.%Y %H:%M")])?
        } else {
            v("сейчас")
        }
    }));
    Ok(Flow::Next)
}

fn handle_board_init(s: Scope) -> Body {
    {
        let value = s.get("assistant")?;
        s.get("self")?.field("a", value)?;
    }
    {
        let value = s.get("assistant")?.attr("store")?;
        s.get("self")?.field("store", value)?;
    }
    {
        let value = s.get("self")?.attr("store")?.attr("db")?;
        s.get("self")?.field("db", value)?;
    }
    {
        let value = s.get("assistant")?.attr("tz")?;
        s.get("self")?.field("tz", value)?;
    }
    Ok(Flow::Next)
}

fn handle_board_draft(s: Scope) -> Body {
    if (!s.get("previous")?.is(none()) && !(s.get("undo")?.truth()?)) {
        s.set(
            "prior",
            s.get("json")?
                .m("loads", vec![s.get("previous")?.at(v("payload"))?])?,
        )?;

        s.set(
            "history",
            s.get("prior")?
                .m("pop", vec![v("_history"), list(vec![])?])?,
        )?;

        let _ = s.get("prior")?.m("pop", vec![v("difference"), none()])?;
        s.set(
            "payload",
            s.get("dict")?.kw(
                vec![s.get("payload")?],
                vec![(
                    "_history",
                    op(
                        "add",
                        vec![
                            s.get("history")?.at(slice(
                                op("neg", vec![v(4i64)])?,
                                none(),
                                none(),
                            )?)?,
                            list(vec![s.get("prior")?])?,
                        ],
                    )?,
                )],
            )?,
        )?;
    }
    if (s.get("payload")?.at(v("deadline"))?.truth()?
        && s.get("payload")?.at(v("due"))?.truth()?
        && op(
            "ge",
            vec![
                s.get("payload")?.at(v("due"))?,
                s.get("payload")?.at(v("deadline"))?,
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Начало должно быть раньше срока")])?,
        ));
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "nonce",
                s.get("secrets")?.m("token_urlsafe", vec![v(20i64)])?,
            )?;

            s.set(
                "values",
                tuple(vec![
                    s.get("nonce")?,
                    s.get("json")?
                        .attr("dumps")?
                        .kw(vec![s.get("payload")?], vec![("ensure_ascii", v(false))])?,
                    op("add", vec![s.get("time")?.m("time", vec![])?, v(1800i64)])?,
                ])?,
            )?;

            if !s.get("previous")?.is(none()) {
                s.set("tid", s.get("previous")?.at(v("id"))?)?;

                s.set("saved", s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE task_drafts SET nonce=?,payload=?,expires=?,rev=rev+1\n                       WHERE id=? AND owner=? AND home=? AND nonce=? AND expires>? AND plan IS NULL"),tuple({
let mut args=Vec::new();for item in s.get("values")?.items()?{args.push(item?);}args.push(s.get("tid")?);args.push(s.get("owner")?);args.push(s.get("home")?);args.push(s.get("previous")?.at(v("nonce"))?);args.push(s.get("time")?.m("time",vec![])?);args
})?])?)?;

                if !(s.get("saved")?.attr("rowcount")?.truth()?) {
                    let _ = s.get("conflict")?.call(vec![])?;
                }
            } else {
                s.set("tid", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO task_drafts(owner,home,nonce,payload,expires) VALUES (?,?,?,?,?)"),tuple({
let mut args=Vec::new();args.push(s.get("owner")?);args.push(s.get("home")?);for item in s.get("values")?.items()?{args.push(item?);}args
})?])?.attr("lastrowid")?)?;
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
    return Ok(Flow::Return(s.get("self")?.m(
        "view_draft",
        vec![
                s.get("self")?
                    .attr("db")?
                    .m(
                        "execute",
                        vec![
                            v("SELECT * FROM task_drafts WHERE id=?"),
                            tuple(vec![s.get("tid")?])?,
                        ],
                    )?
                    .m("fetchone", vec![])?,
            ],
    )?));
    Ok(Flow::Next)
}

fn handle_board_current_draft(s: Scope) -> Body {
    {
        let [part0, part1] = s
            .get("self")?
            .attr("store")?
            .m("household", vec![s.get("owner")?])?
            .unpack()?;
        s.set("home", part0)?;
        s.set("_", part1)?;
    }
    s.set("row", s.get("self")?.attr("db")?.m("execute",vec![v("SELECT * FROM task_drafts WHERE id=? AND owner=? AND home=? AND expires>? AND plan IS NULL"),tuple(vec![s.get("draft_id")?,s.get("owner")?,s.get("home")?,s.get("time")?.m("time",vec![])?])?])?.m("fetchone",vec![])?)?;

    if !(s.get("row")?.truth()?) {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(409i64),
            v("Черновик больше недоступен. Проверь список поручений."),
        ])?));
    }
    return Ok(Flow::Return(
        s.get("self")?.m("view_draft", vec![s.get("row")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_board_view_draft(s: Scope) -> Body {
    s.set(
        "p",
        s.get("json")?
            .m("loads", vec![s.get("row")?.at(v("payload"))?])?,
    )?;

    s.set("actions", list(vec![])?)?;

    s.set("lines", list(vec![])?)?;

    for item in s
        .get("enumerate")?
        .call(vec![s.get("p")?.at(v("steps"))?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("s", part1)?;
        }
        s.set("name", s.get("description")?.call(vec![s.get("s")?])?)?;

        let _ = s.get("lines")?.m(
            "append",
            vec![combine(vec![
                format_field(op("add", vec![s.get("i")?, v(1i64)])?, "", v(""))?,
                v(". "),
                format_field(s.get("name")?, "", v(""))?,
            ])?],
        )?;
        if op("eq", vec![s.get("s")?.at(v("kind"))?, v("vacuum")])?.truth()? {
            let _ = s.get("actions")?.m(
                "append",
                vec![s.get("action")?.call(vec![
                    combine(vec![
                        v("Заменить · "),
                        format_field(s.get("s")?.at(v("params"))?.at(v("room"))?, "", v(""))?,
                    ])?,
                    v("replace"),
                    s.get("i")?,
                    v("Новая комната"),
                ])?],
            )?;
        }
        if op(
            "gt",
            vec![
                s.get("len")?.call(vec![s.get("p")?.at(v("steps"))?])?,
                v(1i64),
            ],
        )?
        .truth()?
        {
            let _ = s.get("actions")?.m(
                "append",
                vec![s.get("action")?.call(vec![
                    combine(vec![
                        v("Убрать шаг "),
                        format_field(op("add", vec![s.get("i")?, v(1i64)])?, "", v(""))?,
                    ])?,
                    v("drop"),
                    s.get("i")?,
                ])?],
            )?;
        }
    }
    s.set(
        "caption",
        op(
            "add",
            vec![
                {
                    if op("eq", vec![s.get("p")?.at(v("timing"))?, v("after")])?.truth()? {
                        v("Не раньше ")
                    } else {
                        v("Начало · ")
                    }
                },
                s.get("stamp")?
                    .call(vec![s.get("p")?.at(v("due"))?, s.get("self")?.attr("tz")?])?,
            ],
        )?,
    )?;

    if s.get("p")?.at(v("deadline"))?.truth()? {
        s.set(
            "caption",
            op(
                "add",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![
                                    v("К "),
                                    s.get("stamp")?.call(vec![
                                        s.get("p")?.at(v("deadline"))?,
                                        s.get("self")?.attr("tz")?,
                                    ])?,
                                ],
                            )?,
                            v(" · длительность неизвестна. "),
                        ],
                    )?,
                    {
                        if !(s.get("p")?.at(v("due"))?.truth()?) {
                            v("Когда начать?")
                        } else {
                            s.get("caption")?
                        }
                    },
                ],
            )?,
        )?;
    }
    if s.get("p")?.m("get", vec![v("difference")])?.truth()? {
        s.set(
            "caption",
            op(
                "iadd",
                vec![
                    s.get("caption")?,
                    op("add", vec![v(" · "), s.get("p")?.at(v("difference"))?])?,
                ],
            )?,
        )?;
    }
    if s.get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("p")?.at(v("steps"))?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("s", item?)?;
                    io.emit(op("eq", vec![s.get("s")?.at(v("kind"))?, v("cinema")])?)
                        .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?
        .truth()?
    {
        s.set("caption", op("iadd",vec![s.get("caption")?,v(" · Emby может не отличить остановку от конца. Тогда потребуется подтверждение.")])?)?;
    }
    let _ = s.get("actions")?.m(
        "insert",
        vec![
            v(0i64),
            s.get("action")?.kw(
                vec![v("Изменить фразой"), v("revise")],
                vec![("field", v("Например, замени коридор на спальню"))],
            )?,
        ],
    )?;
    if s.get("p")?.m("get", vec![v("_history")])?.truth()? {
        let _ = s.get("actions")?.m(
            "insert",
            vec![
                v(1i64),
                s.get("action")?
                    .call(vec![v("Отменить последнюю правку"), v("undo")])?,
            ],
        )?;
    }
    let _ = s.get("actions")?.m(
        "append",
        vec![s.get("action")?.kw(
            vec![v("Назначить начало"), v("schedule")],
            vec![("field", v("Когда начать, например завтра в 18:30"))],
        )?],
    )?;
    if (s.get("p")?.at(v("due"))?.truth()? || !(s.get("p")?.at(v("deadline"))?.truth()?)) {
        let _ = s.get("actions")?.m(
            "insert",
            vec![
                v(0i64),
                s.get("action")?.kw(
                    vec![v("Подтвердить и передать дому"), v("confirm")],
                    vec![("confirm", v(true))],
                )?,
            ],
        )?;
    }
    let _ = s.get("actions")?.m(
        "append",
        vec![s.get("action")?.kw(
            vec![v("Удалить черновик"), v("discard")],
            vec![("confirm", v(true))],
        )?],
    )?;
    return Ok(Flow::Return(s.get("dict")?.kw(
        vec![],
        vec![
            ("kind", v("draft")),
            ("id", s.get("row")?.at(v("id"))?),
            ("rev", s.get("row")?.at(v("nonce"))?),
            ("label", s.get("p")?.at(v("label"))?),
            ("status", v("Черновик · 30 минут")),
            (
                "summary",
                op(
                    "add",
                    vec![
                        op("add", vec![s.get("caption")?, v(" · ")])?,
                        s.get("self")?.attr("tz")?,
                    ],
                )?,
            ),
            ("lines", s.get("lines")?),
            ("actions", s.get("actions")?),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_board_commit(s: Scope) -> Body {
    s.set(
        "p",
        s.get("json")?
            .m("loads", vec![s.get("row")?.at(v("payload"))?])?,
    )?;

    s.set("now", s.get("time")?.m("time", vec![])?)?;

    if (s.get("p")?.at(v("deadline"))?.truth()?
        && (!(s.get("p")?.at(v("due"))?.truth()?)
            || op("ge", vec![s.get("now")?, s.get("p")?.at(v("deadline"))?])?.truth()?))
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Назначь начало до срока")])?,
        ));
    }
    if (s.get("p")?.at(v("due"))?.truth()?
        && op(
            "lt",
            vec![
                s.get("p")?.at(v("due"))?,
                op("sub", vec![s.get("now")?, v(60i64)])?,
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Время начала уже прошло")])?,
        ));
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("pid", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO plans(device,label,due,created,updated,source)\n                    VALUES(?,?,?,?,?,'workspace')"),tuple(vec![s.get("home")?,s.get("p")?.at(v("label"))?,{
let value=s.get("p")?.at(v("due"))?;if value.truth()? {value} else { s.get("now")? }
},s.get("now")?,s.get("now")?])?])?.attr("lastrowid")?)?;

            s.set("previous", none())?;

            for item in s
                .get("enumerate")?
                .call(vec![s.get("p")?.at(v("steps"))?])?
                .items()?
            {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("idx", part0)?;
                    s.set("s", part1)?;
                }
                s.set("deps", {
                    if s.get("previous")?.truth()? {
                        list(vec![s.get("previous")?])?
                    } else {
                        list(vec![])?
                    }
                })?;

                if tuple(vec![v("shopping"), v("todo")])?.has(s.get("s")?.at(v("kind"))?)? {
                    s.set("deps", list(vec![])?)?;
                }
                s.set("sid", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO plan_steps(plan_id,ord,kind,params,wait_after,deps)\n                        VALUES(?,?,?,?,?,?)"),tuple(vec![s.get("pid")?,s.get("idx")?,s.get("s")?.at(v("kind"))?,s.get("json")?.m("dumps",vec![s.get("s")?.at(v("params"))?])?,s.get("int")?.call(vec![op("eq",vec![s.get("s")?.at(v("kind"))?,v("vacuum")])?])?,s.get("json")?.m("dumps",vec![s.get("deps")?])?])?])?.attr("lastrowid")?)?;

                if tuple(vec![v("shopping"), v("todo")])?.has(s.get("s")?.at(v("kind"))?)? {
                    let _ = s.get("self")?.attr("db")?.m(
                        "execute",
                        vec![
                            v("INSERT INTO items(device,kind,title,created) VALUES(?,?,?,?)"),
                            tuple(vec![
                                s.get("home")?,
                                s.get("s")?.at(v("kind"))?,
                                s.get("s")?.at(v("params"))?.at(v("text"))?,
                                s.get("now")?,
                            ])?,
                        ],
                    )?;
                    let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE plan_steps SET status='done',finished=?,result='Добавлено' WHERE id=?"),tuple(vec![s.get("now")?,s.get("sid")?])?])?;
                } else {
                    s.set("previous", s.get("sid")?)?;
                }
            }
            s.set("committed", s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE task_drafts SET plan=?,payload='{}'\n                   WHERE id=? AND owner=? AND home=? AND nonce=? AND plan IS NULL AND expires>?"),tuple(vec![s.get("pid")?,s.get("row")?.at(v("id"))?,s.get("row")?.at(v("owner"))?,s.get("home")?,s.get("row")?.at(v("nonce"))?,s.get("time")?.m("time",vec![])?])?])?)?;

            if !(s.get("committed")?.attr("rowcount")?.truth()?) {
                // Another writer consumed or replaced the revision after our read.
                // Roll back the new plan, its steps and immediate list changes together.
                let _ = s.get("conflict")?.call(vec![])?;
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
    Ok(Flow::Return(s.get("pid")?))
}

fn handle_board_card(s: Scope) -> Body {
    s.set(
        "steps",
        s.get("self")?
            .attr("store")?
            .m("steps", vec![s.get("p")?.at(v("id"))?])?,
    )?;

    s.set(
        "status",
        dict(vec![
            (v("planned"), v("В очереди")),
            (v("running"), v("В работе")),
            (v("paused"), v("На паузе")),
            (v("failed"), v("Требует внимания")),
            (v("done"), v("Готово")),
            (v("cancelled"), v("Отменено")),
        ])?,
    )?;

    s.set(
        "state",
        dict(vec![
            (v("pending"), v("ожидает")),
            (v("waiting"), v("проверяю")),
            (v("running"), v("отправляю")),
            (v("done"), v("готово")),
            (v("cancelled"), v("пропущено")),
            (v("unknown"), v("нужно проверить")),
            (v("failed"), v("ошибка")),
        ])?,
    )?;

    {
        let [part0, part1] = tuple(vec![list(vec![])?, list(vec![])?])?.unpack()?;
        s.set("actions", part0)?;
        s.set("lines", part1)?;
    }
    s.set(
        "active",
        v(!tuple(vec![v("done"), v("cancelled")])?.has(s.get("p")?.at(v("status"))?)?),
    )?;

    s.set("marks", {
        let source = s.get("rows")?.call(vec![
            s.get("self")?.attr("db")?,
            v("SELECT * FROM task_marks WHERE plan=?"),
            s.get("p")?.at(v("id"))?,
        ])?;
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            out.put(s.get("r")?.at(v("step"))?, s.get("r")?)?;
        }
        out
    })?;

    for item in s
        .get("enumerate")?
        .call(vec![s.get("steps")?, v(1i64)])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("index", part0)?;
            s.set("s", part1)?;
        }
        s.set("sid", s.get("s")?.at(v("id"))?)?;

        s.set("mark", {
            let value = s.get("marks")?.m("get", vec![s.get("sid")?])?;
            if value.truth()? { value } else { dict(vec![])? }
        })?;

        s.set(
            "message",
            s.get("state")?.m(
                "get",
                vec![s.get("s")?.at(v("status"))?, s.get("s")?.at(v("status"))?],
            )?,
        )?;

        if (op("eq", vec![s.get("s")?.at(v("status"))?, v("done")])?.truth()?
            && tuple(vec![v("lotok"), v("tv"), v("vacuum_dock")])?
                .has(s.get("s")?.at(v("kind"))?)?)
        {
            s.set("message", v("команда принята"))?;
        }
        if (tuple(vec![v("failed"), v("unknown"), v("waiting")])?
            .has(s.get("s")?.at(v("status"))?)?
            && s.get("mark")?.m("get", vec![v("detail")])?.truth()?)
        {
            s.set(
                "message",
                op(
                    "iadd",
                    vec![
                        s.get("message")?,
                        op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        op("add", vec![v(" · "), s.get("mark")?.at(v("detail"))?])?,
                                        v(" · "),
                                    ],
                                )?,
                                s.get("stamp")?.call(vec![
                                    s.get("mark")?.at(v("changed"))?,
                                    s.get("self")?.attr("tz")?,
                                ])?,
                            ],
                        )?,
                    ],
                )?,
            )?;
        } else {
            if tuple(vec![v("failed"), v("unknown")])?.has(s.get("s")?.at(v("status"))?)? {
                s.set(
                    "message",
                    op(
                        "iadd",
                        vec![s.get("message")?, v(" · проверь устройство перед повтором")],
                    )?,
                )?;
            }
        }
        let _ = s.get("lines")?.m(
            "append",
            vec![combine(vec![
                format_field(s.get("index")?, "", v(""))?,
                v(". "),
                format_field(s.get("description")?.call(vec![s.get("s")?])?, "", v(""))?,
                v(" — "),
                format_field(s.get("message")?, "", v(""))?,
            ])?],
        )?;
        if (s.get("active")?.truth()?
            && op("eq", vec![s.get("s")?.at(v("status"))?, v("pending")])?.truth()?)
        {
            if op("eq", vec![s.get("s")?.at(v("kind"))?, v("vacuum")])?.truth()? {
                let _ = s.get("actions")?.m(
                    "append",
                    vec![s.get("action")?.call(vec![
                        combine(vec![
                            v("Заменить комнату · шаг "),
                            format_field(s.get("index")?, "", v(""))?,
                        ])?,
                        v("room"),
                        s.get("sid")?,
                        v("Новая комната"),
                        v(true),
                    ])?],
                )?;
            }
            let _ = s.get("actions")?.m(
                "append",
                vec![s.get("action")?.kw(
                    vec![
                        combine(vec![
                            v("Пропустить шаг "),
                            format_field(s.get("index")?, "", v(""))?,
                        ])?,
                        v("skip"),
                        s.get("sid")?,
                    ],
                    vec![("confirm", v(true))],
                )?],
            )?;
        }
        if (s.get("active")?.truth()?
            && tuple(vec![v("failed"), v("unknown")])?.has(s.get("s")?.at(v("status"))?)?)
        {
            if tuple(vec![v("vacuum"), v("cinema")])?.has(s.get("s")?.at(v("kind"))?)? {
                let _ = s.get("actions")?.m(
                    "append",
                    vec![s.get("action")?.call(vec![
                        combine(vec![
                            v("Проверить шаг "),
                            format_field(s.get("index")?, "", v(""))?,
                        ])?,
                        v("inspect"),
                        s.get("sid")?,
                    ])?],
                )?;
            }
            let _ = s.get("actions")?.m(
                "append",
                vec![s.get("action")?.kw(
                    vec![
                        combine(vec![
                            v("Подтвердить завершение шага "),
                            format_field(s.get("index")?, "", v(""))?,
                        ])?,
                        v("resolve"),
                        s.get("sid")?,
                    ],
                    vec![("confirm", v(true))],
                )?],
            )?;
            if (op("eq", vec![s.get("s")?.at(v("kind"))?, v("cinema")])?.truth()?
                && s.get("json")?
                    .m("loads", vec![s.get("s")?.at(v("params"))?])?
                    .m("get", vec![v("off")])?
                    .truth()?)
            {
                if s.get("mark")?.m("get", vec![v("binding")])?.truth()? {
                    let _ = s.get("actions")?.m(
                        "append",
                        vec![s.get("action")?.kw(
                            vec![
                                v("Серия закончилась, выключить ТВ сейчас"),
                                v("power"),
                                s.get("sid")?,
                            ],
                            vec![("confirm", v(true))],
                        )?],
                    )?;
                }
            } else {
                let _ = s.get("actions")?.m(
                    "append",
                    vec![s.get("action")?.kw(
                        vec![
                            combine(vec![
                                v("Повторить шаг "),
                                format_field(s.get("index")?, "", v(""))?,
                            ])?,
                            v("retry"),
                            s.get("sid")?,
                        ],
                        vec![("confirm", v(true))],
                    )?],
                )?;
            }
        }
    }
    if op("ne", vec![s.get("p")?.at(v("source"))?, v("workspace")])?.truth()? {
        s.set("actions", list(vec![])?)?;

        s.set("active", v(false))?;
    }
    if s.get("active")?.truth()? {
        if op("eq", vec![s.get("p")?.at(v("status"))?, v("planned")])?.truth()? {
            let _ = s.get("actions")?.m(
                "append",
                vec![s.get("action")?.kw(
                    vec![v("Перенести начало"), v("move")],
                    vec![("field", v("Новые дата и время")), ("confirm", v(true))],
                )?],
            )?;
        }
        if tuple(vec![v("planned"), v("running"), v("paused")])?
            .has(s.get("p")?.at(v("status"))?)?
        {
            let _ = s.get("actions")?.m(
                "append",
                vec![s.get("action")?.call(vec![
                    {
                        if op("eq", vec![s.get("p")?.at(v("status"))?, v("paused")])?.truth()? {
                            v("Возобновить")
                        } else {
                            v("Пауза следующих шагов")
                        }
                    },
                    {
                        if op("eq", vec![s.get("p")?.at(v("status"))?, v("paused")])?.truth()? {
                            v("unpause")
                        } else {
                            v("pause")
                        }
                    },
                ])?],
            )?;
        }
        let _ = s.get("actions")?.m(
            "append",
            vec![s.get("action")?.kw(
                vec![v("Отменить оставшиеся шаги"), v("cancel")],
                vec![("confirm", v(true))],
            )?],
        )?;
    }
    if op("eq", vec![s.get("p")?.at(v("source"))?, v("workspace")])?.truth()? {
        let _ = s.get("actions")?.m(
            "append",
            vec![s.get("action")?.kw(
                vec![v("Сохранить как шаблон"), v("template")],
                vec![
                    ("field", v("Название общего шаблона")),
                    ("confirm", v(true)),
                ],
            )?],
        )?;
    }
    return Ok(Flow::Return(s.get("dict")?.kw(
        vec![],
        vec![
            ("kind", v("plan")),
            ("id", s.get("p")?.at(v("id"))?),
            (
                "rev",
                s.get("version")?.call(vec![s.get("p")?, s.get("steps")?])?,
            ),
            ("label", s.get("p")?.at(v("label"))?),
            ("status", s.get("status")?.at(s.get("p")?.at(v("status"))?)?),
            (
                "summary",
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                s.get("stamp")?.call(vec![
                                    s.get("p")?.at(v("due"))?,
                                    s.get("self")?.attr("tz")?,
                                ])?,
                                v(" · "),
                            ],
                        )?,
                        s.get("self")?.attr("tz")?,
                    ],
                )?,
            ),
            ("lines", s.get("lines")?),
            ("actions", s.get("actions")?),
        ],
    )?));
    Ok(Flow::Next)
}

async fn handle_board_api(s: Scope, io: Events) -> Body {
    {
        let [part0, part1] = s
            .get("self")?
            .attr("store")?
            .m("household", vec![s.get("owner")?])?
            .unpack()?;
        s.set("home", part0)?;
        s.set("shared", part1)?;
    }
    s.set("op", s.get("data")?.m("get", vec![v("action"), v("list")])?)?;

    s.set(
        "ident",
        s.get("number")?
            .call(vec![s.get("data")?.m("get", vec![v("id"), v(0i64)])?])?,
    )?;

    s.set("now", s.get("time")?.m("time", vec![])?)?;

    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM task_drafts WHERE expires<?"),
                    tuple(vec![s.get("now")?])?,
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
    if op("eq", vec![s.get("op")?, v("preview")])?.truth()? {
        return Ok(Flow::Return(dict(vec![
            (v("ok"), v(true)),
            (
                v("card"),
                s.get("self")?.m(
                    "draft",
                    vec![
                        s.get("owner")?,
                        s.get("home")?,
                        s.get("preview")?.call(vec![
                            s.get("bounded")?.call(vec![
                                s.get("data")?.m("get", vec![v("text")])?,
                                v(1000i64),
                            ])?,
                            s.get("self")?.attr("tz")?,
                        ])?,
                    ],
                )?,
            ),
        ])?));
    }
    if op("eq", vec![s.get("op")?, v("list")])?.truth()? {
        s.set("cards", {
let source=s.get("rows")?.call(vec![s.get("self")?.attr("db")?,v("SELECT * FROM task_drafts\n                     WHERE owner=? AND home=? AND plan IS NULL ORDER BY id DESC"),s.get("owner")?,s.get("home")?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("r", item?)?;
out.m("append",vec![s.get("self")?.m("view_draft",vec![s.get("r")?])?])?;
}out
})?;

        s.set(
            "plans",
            s.get("self")?.attr("store")?.m(
                "plans",
                vec![
                    s.get("owner")?,
                    tuple(vec![
                        v("planned"),
                        v("running"),
                        v("failed"),
                        v("paused"),
                        v("done"),
                        v("cancelled"),
                    ])?,
                ],
            )?,
        )?;

        s.set(
            "cards",
            op(
                "iadd",
                vec![s.get("cards")?, {
                    let source = s.get("reversed")?.call(vec![s.get("plans")?])?;
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        s.set("p", item?)?;
                        if !(!tuple(vec![v("done"), v("cancelled")])?
                            .has(s.get("p")?.at(v("status"))?)?)
                        {
                            continue;
                        }
                        out.m("append", vec![s.get("self")?.m("card", vec![s.get("p")?])?])?;
                    }
                    out
                }],
            )?,
        )?;

        s.set(
            "cards",
            op(
                "iadd",
                vec![
                    s.get("cards")?,
                    {
                        let source = s.get("reversed")?.call(vec![s.get("plans")?])?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("p", item?)?;
                            if !(op("eq", vec![s.get("p")?.at(v("source"))?, v("workspace")])?
                                .truth()?
                                && tuple(vec![v("done"), v("cancelled")])?
                                    .has(s.get("p")?.at(v("status"))?)?)
                            {
                                continue;
                            }
                            out.m("append", vec![s.get("self")?.m("card", vec![s.get("p")?])?])?;
                        }
                        out
                    }
                    .at(slice(none(), v(10i64), none())?)?,
                ],
            )?,
        )?;

        s.set(
            "templates",
            s.get("rows")?.call(vec![
                s.get("self")?.attr("db")?,
                v("SELECT id,name FROM task_templates WHERE home=? ORDER BY id DESC"),
                s.get("home")?,
            ])?,
        )?;

        return Ok(Flow::Return(dict(vec![
            (v("ok"), v(true)),
            (v("cards"), s.get("cards")?),
            (v("templates"), s.get("templates")?),
        ])?));
    }
    if tuple(vec![v("use"), v("delete_template")])?.has(s.get("op")?)? {
        s.set(
            "template",
            s.get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT * FROM task_templates WHERE id=? AND home=?"),
                        tuple(vec![s.get("ident")?, s.get("home")?])?,
                    ],
                )?
                .m("fetchone", vec![])?,
        )?;

        if !(s.get("template")?.truth()?) {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(404i64), v("Шаблон не найден")])?,
            ));
        }
        if op("eq", vec![s.get("op")?, v("delete_template")])?.truth()? {
            {
                let manager = s.get("self")?.attr("db")?;
                let entered = manager.m("__enter__", vec![])?;
                let pending: Body = (|| -> Body {
                    let _ = s.get("self")?.attr("db")?.m(
                        "execute",
                        vec![
                            v("DELETE FROM task_templates WHERE id=? AND home=?"),
                            tuple(vec![s.get("ident")?, s.get("home")?])?,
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
            return Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?));
        }
        s.set(
            "steps",
            s.get("json")?
                .m("loads", vec![s.get("template")?.at(v("payload"))?])?,
        )?;

        if s.get("data")?
            .m("get", vec![v("skip_shopping")])?
            .is(v(true))
        {
            s.set("steps", {
                let source = s.get("steps")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("s", item?)?;
                    if !(op("ne", vec![s.get("s")?.at(v("kind"))?, v("shopping")])?.truth()?) {
                        continue;
                    }
                    out.m("append", vec![s.get("s")?])?;
                }
                out
            })?;
        }
        if !(s.get("steps")?.truth()?) {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(422i64), v("В шаблоне не осталось действий")])?,
            ));
        }
        return Ok(Flow::Return(dict(vec![
            (v("ok"), v(true)),
            (
                v("card"),
                s.get("self")?.m(
                    "draft",
                    vec![
                        s.get("owner")?,
                        s.get("home")?,
                        s.get("dict")?.kw(
                            vec![],
                            vec![
                                ("label", s.get("template")?.at(v("name"))?),
                                ("steps", s.get("steps")?),
                                ("due", v(0i64)),
                                ("deadline", v(0i64)),
                                ("timing", v("start")),
                            ],
                        )?,
                    ],
                )?,
            ),
        ])?));
    }
    if op(
        "eq",
        vec![s.get("data")?.m("get", vec![v("kind")])?, v("draft")],
    )?
    .truth()?
    {
        s.set(
            "row",
            s.get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT * FROM task_drafts WHERE id=? AND owner=? AND home=?"),
                        tuple(vec![s.get("ident")?, s.get("owner")?, s.get("home")?])?,
                    ],
                )?
                .m("fetchone", vec![])?,
        )?;

        if (!(s.get("row")?.truth()?)
            || op(
                "ne",
                vec![
                    s.get("data")?.m("get", vec![v("rev")])?,
                    s.get("row")?.at(v("nonce"))?,
                ],
            )?
            .truth()?)
        {
            let _ = s.get("conflict")?.call(vec![])?;
        }
        if s.get("row")?.at(v("plan"))?.truth()? {
            if op("eq", vec![s.get("op")?, v("confirm")])?.truth()? {
                return Ok(Flow::Return(dict(vec![
                    (v("ok"), v(true)),
                    (v("plan"), s.get("row")?.at(v("plan"))?),
                ])?));
            }
            let _ = s.get("conflict")?.call(vec![])?;
        }
        s.set(
            "payload",
            s.get("json")?
                .m("loads", vec![s.get("row")?.at(v("payload"))?])?,
        )?;

        if op("eq", vec![s.get("op")?, v("confirm")])?.truth()? {
            if !(s.get("shared")?.truth()?) {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(409i64), v("Нет однозначной привязки к станции")])?,
                ));
            }
            return Ok(Flow::Return(dict(vec![
                (v("ok"), v(true)),
                (
                    v("plan"),
                    s.get("self")?
                        .m("commit", vec![s.get("row")?, s.get("home")?])?,
                ),
            ])?));
        }
        if op("eq", vec![s.get("op")?, v("discard")])?.truth()? {
            {
                let manager = s.get("self")?.attr("db")?;
                let entered = manager.m("__enter__", vec![])?;
                let pending: Body = (|| -> Body {
                    s.set("removed", s.get("self")?.attr("db")?.m("execute",vec![v("DELETE FROM task_drafts WHERE id=? AND owner=? AND home=? AND nonce=? AND plan IS NULL"),tuple(vec![s.get("ident")?,s.get("owner")?,s.get("home")?,s.get("row")?.at(v("nonce"))?])?])?)?;

                    if !(s.get("removed")?.attr("rowcount")?.truth()?) {
                        let _ = s.get("conflict")?.call(vec![])?;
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
            return Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?));
        }
        if op("eq", vec![s.get("op")?, v("undo")])?.truth()? {
            s.set("history", s.get("payload")?.m("get", vec![v("_history")])?)?;

            if !(s.get("history")?.truth()?) {
                return Err(error(
                    s.get("HTTPException")?
                        .call(vec![v(422i64), v("Нет предыдущей правки")])?,
                ));
            }
            s.set(
                "payload",
                s.get("dict")?.kw(
                    vec![s.get("history")?.at(op("neg", vec![v(1i64)])?)?],
                    vec![
                        (
                            "_history",
                            s.get("history")?.at(slice(
                                none(),
                                op("neg", vec![v(1i64)])?,
                                none(),
                            )?)?,
                        ),
                        ("difference", v("Последняя правка отменена")),
                    ],
                )?,
            )?;

            return Ok(Flow::Return(dict(vec![
                (v("ok"), v(true)),
                (
                    v("card"),
                    s.get("self")?.attr("draft")?.kw(
                        vec![
                            s.get("owner")?,
                            s.get("home")?,
                            s.get("payload")?,
                            s.get("row")?,
                        ],
                        vec![("undo", v(true))],
                    )?,
                ),
            ])?));
        }
        if op("eq", vec![s.get("op")?, v("revise")])?.truth()? {
            s.set("revise", s.import("draft_edits", 1, "revise")?)?;
            s.set(
                "payload",
                s.get("revise")?.call(vec![
                    s.get("payload")?,
                    s.get("bounded")?
                        .call(vec![s.get("data")?.m("get", vec![v("value")])?, v(500i64)])?,
                    s.get("self")?.attr("tz")?,
                ])?,
            )?;

            if !(s.get("payload")?.truth()?) {
                return Err(error(s.get("HTTPException")?.call(vec![
                    v(422i64),
                    v("Уточни правку, например «замени коридор на спальню»"),
                ])?));
            }
        } else {
            if op("eq", vec![s.get("op")?, v("schedule")])?.truth()? {
                s.set("start", {
                    let value = s.get("due_at")?.call(vec![
                        s.get("bounded")?
                            .call(vec![s.get("data")?.m("get", vec![v("value")])?])?,
                        s.get("self")?.attr("tz")?,
                    ])?;
                    if value.truth()? { value } else { s.get("now")? }
                })?;

                {
                    let value = {
                        if s.get("payload")?.at(v("due"))?.truth()? {
                            op(
                                "add",
                                vec![
                                    v("Начало изменено с "),
                                    s.get("stamp")?.call(vec![
                                        s.get("payload")?.at(v("due"))?,
                                        s.get("self")?.attr("tz")?,
                                    ])?,
                                ],
                            )?
                        } else {
                            v("Начало назначено")
                        }
                    };
                    s.get("payload")?.put(v("difference"), value)?;
                }
                {
                    let value = s.get("start")?;
                    s.get("payload")?.put(v("due"), value)?;
                }
                {
                    let value = v("start");
                    s.get("payload")?.put(v("timing"), value)?;
                }
            } else {
                if tuple(vec![v("drop"), v("replace"), v("only")])?.has(s.get("op")?)? {
                    s.set("old", {
                        let source = s.get("payload")?.at(v("steps"))?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("s", item?)?;
                            out.m(
                                "append",
                                vec![s.get("description")?.call(vec![s.get("s")?])?],
                            )?;
                        }
                        out
                    })?;

                    let _ = s
                        .get("changed")?
                        .call(vec![s.get("payload")?.at(v("steps"))?, s.get("data")?])?;
                    if (s
                        .get("any")?
                        .call(vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = s
                                .get("json")?
                                .m("loads", vec![s.get("row")?.at(v("payload"))?])?
                                .at(v("steps"))?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("s", item?)?;
                                    io.emit(v(tuple(vec![v("vacuum"), v("cinema")])?
                                        .has(s.get("s")?.at(v("kind"))?)?))
                                        .await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }])?
                        .truth()?
                        && !(s
                            .get("any")?
                            .call(vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("payload")?.at(v("steps"))?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        s.set("s", item?)?;
                                        io.emit(v(tuple(vec![v("vacuum"), v("cinema")])?
                                            .has(s.get("s")?.at(v("kind"))?)?))
                                            .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }])?
                            .truth()?)
                        && s.get("any")?
                            .call(vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source = s.get("payload")?.at(v("steps"))?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        s.set("s", item?)?;
                                        io.emit(v(tuple(vec![v("remind"), v("notify")])?
                                            .has(s.get("s")?.at(v("kind"))?)?))
                                            .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }])?
                            .truth()?)
                    {
                        return Err(error(
                            s.get("HTTPException")?
                                .call(vec![v(422i64), v("Сначала удали зависимое напоминание")])?,
                        ));
                    }
                    s.set("new", {
                        let source = s.get("payload")?.at(v("steps"))?;
                        let s = s.child()?;
                        let out = list(vec![])?;
                        for item in source.items()? {
                            s.set("s", item?)?;
                            out.m(
                                "append",
                                vec![s.get("description")?.call(vec![s.get("s")?])?],
                            )?;
                        }
                        out
                    })?;

                    {
                        let value = op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        op(
                                            "add",
                                            vec![
                                                v("Было · "),
                                                v(" / ").m("join", vec![s.get("old")?])?,
                                            ],
                                        )?,
                                        v(". Теперь · "),
                                    ],
                                )?,
                                v(" / ").m("join", vec![s.get("new")?])?,
                            ],
                        )?;
                        s.get("payload")?.put(v("difference"), value)?;
                    }
                } else {
                    return Err(error(
                        s.get("HTTPException")?
                            .call(vec![v(422i64), v("Неизвестное действие")])?,
                    ));
                }
            }
        }
        return Ok(Flow::Return(dict(vec![
            (v("ok"), v(true)),
            (
                v("card"),
                s.get("self")?.m(
                    "draft",
                    vec![
                        s.get("owner")?,
                        s.get("home")?,
                        s.get("payload")?,
                        s.get("row")?,
                    ],
                )?,
            ),
        ])?));
    }
    s.set(
        "p",
        s.get("self")?
            .attr("store")?
            .m("plan", vec![s.get("ident")?, s.get("owner")?])?,
    )?;

    if (!(s.get("p")?.truth()?) || !(s.get("shared")?.truth()?)) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(404i64), v("Поручение недоступно")])?,
        ));
    }
    s.set(
        "steps",
        s.get("self")?
            .attr("store")?
            .m("steps", vec![s.get("ident")?])?,
    )?;

    s.set("card", s.get("self")?.m("card", vec![s.get("p")?])?)?;

    s.set(
        "sid",
        s.get("number")?
            .call(vec![s.get("data")?.m("get", vec![v("step"), v(0i64)])?])?,
    )?;

    if (op(
        "ne",
        vec![
            s.get("data")?.m("get", vec![v("rev")])?,
            s.get("card")?.at(v("rev"))?,
        ],
    )?
    .truth()?
        || !(s
            .get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("card")?.at(v("actions"))?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("a", item?)?;
                        io.emit({
                            let value = op("eq", vec![s.get("a")?.at(v("step"))?, s.get("sid")?])?;
                            if !value.truth()? {
                                value
                            } else {
                                op("eq", vec![s.get("a")?.at(v("action"))?, s.get("op")?])?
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
        let _ = s.get("conflict")?.call(vec![])?;
    }
    s.set(
        "step",
        s.get("next")?.call(vec![
            {
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("steps")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("s", item?)?;
                        if !(op("eq", vec![s.get("s")?.at(v("id"))?, s.get("sid")?])?.truth()?) {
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

    if op("eq", vec![s.get("op")?, v("template")])?.truth()? {
        s.set("clean", {
            let source = s.get("steps")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("s", item?)?;
                if !(op("ne", vec![s.get("s")?.at(v("status"))?, v("cancelled")])?.truth()?) {
                    continue;
                }
                out.m(
                    "append",
                    vec![s.get("dict")?.kw(
                        vec![],
                        vec![
                                ("kind", s.get("s")?.at(v("kind"))?),
                                (
                                    "params",
                                    s.get("json")?
                                        .m("loads", vec![s.get("s")?.at(v("params"))?])?,
                                ),
                            ],
                    )?],
                )?;
            }
            out
        })?;

        if !(s.get("clean")?.truth()?) {
            let _ = s.get("conflict")?.call(vec![])?;
        }
        {
            let manager = s.get("self")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("INSERT INTO task_templates(home,name,payload) VALUES(?,?,?)"),
                        tuple(vec![
                            s.get("home")?,
                            s.get("bounded")?
                                .call(vec![s.get("data")?.m("get", vec![v("value")])?])?,
                            s.get("json")?.m("dumps", vec![s.get("clean")?])?,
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
    } else {
        if op("eq", vec![s.get("op")?, v("move")])?.truth()? {
            let _ = s.get("self")?.attr("store")?.attr("update_plan")?.kw(
                vec![s.get("ident")?, s.get("owner")?],
                vec![("due", {
                    let value = s.get("due_at")?.call(vec![
                        s.get("bounded")?
                            .call(vec![s.get("data")?.m("get", vec![v("value")])?])?,
                        s.get("self")?.attr("tz")?,
                    ])?;
                    if value.truth()? { value } else { s.get("now")? }
                })],
            )?;
        } else {
            if tuple(vec![v("pause"), v("unpause")])?.has(s.get("op")?)? {
                let _ = s.get("self")?.attr("store")?.attr("update_plan")?.kw(
                    vec![s.get("ident")?, s.get("owner")?],
                    vec![("status", {
                        if op("eq", vec![s.get("op")?, v("pause")])?.truth()? {
                            v("paused")
                        } else {
                            {
                                if op("gt", vec![s.get("p")?.at(v("due"))?, s.get("now")?])?
                                    .truth()?
                                {
                                    v("planned")
                                } else {
                                    v("running")
                                }
                            }
                        }
                    })],
                )?;
            } else {
                if op("eq", vec![s.get("op")?, v("room")])?.truth()? {
                    s.set(
                        "values",
                        list(vec![dict(vec![
                            (v("kind"), s.get("step")?.at(v("kind"))?),
                            (
                                v("params"),
                                s.get("json")?
                                    .m("loads", vec![s.get("step")?.at(v("params"))?])?,
                            ),
                        ])?])?,
                    )?;

                    let _ = s.get("changed")?.call(vec![
                        s.get("values")?,
                        s.get("dict")?
                            .kw(vec![s.get("data")?], vec![("step", v(0i64))])?,
                    ])?;
                    let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                        vec![s.get("sid")?],
                        vec![("params", s.get("values")?.at(v(0i64))?.at(v("params"))?)],
                    )?;
                } else {
                    if tuple(vec![v("cancel"), v("skip")])?.has(s.get("op")?)? {
                        if op("eq", vec![s.get("op")?, v("cancel")])?.truth()? {
                            let _ = s
                                .get("cancel")?
                                .call(vec![s.get("self")?.attr("store")?, s.get("p")?])?;
                        } else {
                            let _ = s.get("skip")?.call(vec![
                                s.get("self")?.attr("store")?,
                                s.get("p")?,
                                s.get("step")?,
                            ])?;
                        }
                    } else {
                        if op("eq", vec![s.get("op")?, v("inspect")])?.truth()? {
                            if op("eq", vec![s.get("step")?.at(v("kind"))?, v("vacuum")])?
                                .truth()?
                            {
                                s.set(
                                    "result",
                                    op(
                                        "add",
                                        vec![
                                            v("Сейчас · "),
                                            io.wait(
                                                s.get("self")?
                                                    .attr("a")?
                                                    .attr("plans")?
                                                    .m("_vacuum_state", vec![])?,
                                            )
                                            .await?,
                                        ],
                                    )?,
                                )?;
                            } else {
                                match (match async {
                                    s.set(
                                        "session",
                                        io.wait(
                                            s.get("self")?
                                                .attr("a")?
                                                .attr("svc")?
                                                .attr("emby")?
                                                .m("session", vec![])?,
                                        )
                                        .await?,
                                    )?;

                                    s.set("result", {
                                        if s.get("session")?
                                            .m("get", vec![v("NowPlayingItem")])?
                                            .truth()?
                                        {
                                            v("Идёт просмотр")
                                        } else {
                                            v("Нет воспроизведения")
                                        }
                                    })?;

                                    Ok::<Flow, PyErr>(Flow::Next)
                                }
                                .await
                                {
                                    Err(failure) if matches(&failure, s.get("Exception")?) => {
                                        (|| -> Body {
                                            s.set("result", v("Нет связи с телевизором"))?;

                                            Ok(Flow::Next)
                                        })()
                                    }
                                    value => value,
                                })? {
                                    Flow::Next => {}
                                    other => return Ok(other),
                                }
                            }
                            if op(
                                "eq",
                                vec![
                                    s.get("self")?
                                        .attr("store")?
                                        .m("step", vec![s.get("sid")?])?
                                        .at(v("status"))?,
                                    s.get("step")?.at(v("status"))?,
                                ],
                            )?
                            .truth()?
                            {
                                let _ = s.get("mark")?.call(vec![
                                    s.get("self")?.attr("store")?,
                                    s.get("step")?,
                                    op(
                                        "add",
                                        vec![s.get("result")?, v(". Подтверди результат вручную")],
                                    )?,
                                ])?;
                            }
                        } else {
                            if op("eq", vec![s.get("op")?, v("power")])?.truth()? {
                                // Only after explicit confirmation. Do not race a second press or switch off a new session.
                                s.set(
                                    "old",
                                    s.get("self")?
                                        .attr("db")?
                                        .m(
                                            "execute",
                                            vec![
                                                v("SELECT binding FROM task_marks WHERE step=?"),
                                                tuple(vec![s.get("sid")?])?,
                                            ],
                                        )?
                                        .m("fetchone", vec![])?,
                                )?;

                                if (!(s.get("old")?.truth()?)
                                    || !(s.get("old")?.at(v(0i64))?.truth()?))
                                {
                                    return Err(error(s.get("HTTPException")?.call(vec![v(409i64),v("Привязка к сеансу потеряна. Проверь телевизор отдельно.")])?));
                                }
                                s.set(
                                    "binding",
                                    s.get("json")?
                                        .m("loads", vec![s.get("old")?.at(v(0i64))?])?,
                                )?;

                                match (match async {
                                    s.set(
                                        "session",
                                        io.wait(
                                            s.get("self")?
                                                .attr("a")?
                                                .attr("svc")?
                                                .attr("emby")?
                                                .m("session", vec![])?,
                                        )
                                        .await?,
                                    )?;

                                    Ok::<Flow, PyErr>(Flow::Next)
                                }
                                .await
                                {
                                    Err(failure) if matches(&failure, s.get("Exception")?) => {
                                        (|| -> Body {
                                            return Err(error(s.get("HTTPException")?.call(
                                                vec![
                                                    v(409i64),
                                                    v("Не удалось проверить сеанс телевизора"),
                                                ],
                                            )?));
                                            Ok(Flow::Next)
                                        })()
                                    }
                                    value => value,
                                })? {
                                    Flow::Next => {}
                                    other => return Ok(other),
                                }
                                // Never queue an off command behind an in-flight play. The next
                                // owner of the Emby command lock could already be starting a film.
                                s.set(
                                    "lock",
                                    s.get("getattr")?.call(vec![
                                        s.get("self")?.attr("a")?.attr("svc")?.attr("emby")?,
                                        v("_command_lock"),
                                        none(),
                                    ])?,
                                )?;

                                if ((!s.get("lock")?.is(none())
                                    && s.get("lock")?.m("locked", vec![])?.truth()?)
                                    || op(
                                        "ne",
                                        vec![
                                            s.get("self")?
                                                .attr("store")?
                                                .m("household", vec![s.get("owner")?])?,
                                            tuple(vec![s.get("home")?, v(true)])?,
                                        ],
                                    )?
                                    .truth()?
                                    || s.get("session")?
                                        .m("get", vec![v("NowPlayingItem")])?
                                        .truth()?
                                    || op(
                                        "ne",
                                        vec![
                                            s.get("binding")?.at(slice(
                                                none(),
                                                v(3i64),
                                                none(),
                                            )?)?,
                                            s.get("session_key")?
                                                .call(vec![s.get("session")?])?
                                                .at(slice(none(), v(3i64), none())?)?,
                                        ],
                                    )?
                                    .truth()?
                                    || op(
                                        "ne",
                                        vec![
                                            s.get("version")?.call(vec![
                                                s.get("self")?.attr("store")?.m(
                                                    "plan",
                                                    vec![s.get("ident")?, s.get("owner")?],
                                                )?,
                                                s.get("self")?
                                                    .attr("store")?
                                                    .m("steps", vec![s.get("ident")?])?,
                                            ])?,
                                            s.get("card")?.at(v("rev"))?,
                                        ],
                                    )?
                                    .truth()?)
                                {
                                    let _ = s.get("conflict")?.call(vec![])?;
                                }
                                {
                                    let manager = s.get("self")?.attr("db")?;
                                    let entered = manager.m("__enter__", vec![])?;
                                    let pending: Body = (|| -> Body {
                                        let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE task_marks SET binding=NULL WHERE step=?"),tuple(vec![s.get("sid")?])?])?;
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
                                let _ = s.get("self")?.attr("store")?.attr("update_step")?.kw(
                                    vec![s.get("sid")?],
                                    vec![
                                        ("status", v("running")),
                                        ("started", s.get("now")?),
                                        (
                                            "attempts",
                                            op(
                                                "add",
                                                vec![s.get("step")?.at(v("attempts"))?, v(1i64)],
                                            )?,
                                        ),
                                    ],
                                )?;
                                s.set("Command", s.import("emby_commands", 1, "Command")?)?;
                                match (match async {
                                    s.set(
                                        "result",
                                        io.wait(
                                            s.get("self")?
                                                .attr("a")?
                                                .attr("svc")?
                                                .attr("emby")?
                                                .m(
                                                    "execute",
                                                    vec![
                                                        s.get("Command")?.call(vec![v("off")])?,
                                                        s.get("home")?,
                                                    ],
                                                )?,
                                        )
                                        .await?,
                                    )?;

                                    if !(s
                                        .get("result")?
                                        .m("startswith", vec![v("Выключаю")])?
                                        .truth()?)
                                    {
                                        return Err(error(s.get("ValueError")?.call(vec![])?));
                                    }
                                    Ok::<Flow, PyErr>(Flow::Next)
                                }
                                .await
                                {
                                    Err(failure) if matches(&failure, s.get("Exception")?) => {
                                        (|| -> Body {
                                            let _ = s
                                                .get("self")?
                                                .attr("store")?
                                                .attr("update_step")?
                                                .kw(
                                                    vec![s.get("sid")?],
                                                    vec![("status", v("unknown"))],
                                                )?;
                                            return Err(error(s.get("HTTPException")?.call(
                                                vec![v(409i64), v("Проверь питание телевизора")],
                                            )?));
                                            Ok(Flow::Next)
                                        })()
                                    }
                                    value => value,
                                })? {
                                    Flow::Next => {}
                                    other => return Ok(other),
                                }
                                let _ = s
                                    .get("self")?
                                    .m("resolve", vec![s.get("p")?, s.get("step")?, v(false)])?;
                            } else {
                                if tuple(vec![v("resolve"), v("retry")])?.has(s.get("op")?)? {
                                    let _ = s.get("self")?.m(
                                        "resolve",
                                        vec![
                                            s.get("p")?,
                                            s.get("step")?,
                                            op("eq", vec![s.get("op")?, v("retry")])?,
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
    Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?))
}

fn handle_board_resolve(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("UPDATE plan_steps SET status=?,finished=?,result=? WHERE id=?"),
                    tuple(vec![
                        {
                            if s.get("retry")?.truth()? {
                                v("pending")
                            } else {
                                v("done")
                            }
                        },
                        {
                            if s.get("retry")?.truth()? {
                                none()
                            } else {
                                s.get("time")?.m("time", vec![])?
                            }
                        },
                        {
                            if s.get("retry")?.truth()? {
                                none()
                            } else {
                                v("Подтверждено вручную")
                            }
                        },
                        s.get("step")?.at(v("id"))?,
                    ])?,
                ],
            )?;
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM task_marks WHERE step=?"),
                    tuple(vec![s.get("step")?.at(v("id"))?])?,
                ],
            )?;
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE plans SET status='running',updated=? WHERE id=? AND status='failed'\n                        AND NOT EXISTS (SELECT 1 FROM plan_steps WHERE plan_id=? AND status IN ('failed','unknown'))"),tuple(vec![s.get("time")?.m("time",vec![])?,s.get("plan")?.at(v("id"))?,s.get("plan")?.at(v("id"))?])?])?;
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

// Claim and enqueue the dependent reminder atomically, even across a reboot.
fn handle_deliver(s: Scope) -> Body {
    s.set(
        "params",
        s.get("json")?
            .m("loads", vec![s.get("step")?.at(v("params"))?])?,
    )?;

    s.set("text", s.get("params")?.at(v("text"))?)?;

    {
        let manager = s.get("store")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("claimed", s.get("store")?.attr("db")?.m("execute",vec![v("UPDATE plan_steps SET status='done',started=?,finished=?,attempts=attempts+1\n                 WHERE id=? AND status='pending' AND plan_id IN\n                 (SELECT id FROM plans WHERE status='running' AND device=?)"),tuple(vec![s.get("now")?,s.get("now")?,s.get("step")?.at(v("id"))?,s.get("device")?])?])?)?;

            if !(s.get("claimed")?.attr("rowcount")?.truth()?) {
                return Ok(Flow::Return(none()));
            }
            if op("eq", vec![s.get("step")?.at(v("kind"))?, v("remind")])?.truth()? {
                let _ = s.get("store")?.attr("db")?.m("execute",vec![v("INSERT INTO jobs(device,kind,label,due,created) VALUES(?,'reminder',?,?,?)"),tuple(vec![s.get("device")?,s.get("text")?.at(slice(none(),v(500i64),none())?)?,op("add",vec![s.get("now")?,s.get("float")?.call(vec![s.get("params")?.m("get",vec![v("delay"),v(0i64)])?])?])?,s.get("now")?])?])?;
            } else {
                let _ = s.get("store")?.attr("db")?.m("execute",vec![v("INSERT INTO outbox(token,device,text,created,next_try) VALUES(?,?,?,?,?)"),tuple(vec![s.get("secrets")?.m("token_urlsafe",vec![v(24i64)])?,s.get("device")?,s.get("text")?,s.get("now")?,s.get("now")?])?])?;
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

fn handle_mark(s: Scope) -> Body {
    {
        let manager = s.get("store")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("store")?.attr("db")?.m("execute",vec![v("INSERT INTO task_marks VALUES(?,?,?,?,?) ON CONFLICT(step) DO UPDATE SET\n                   detail=excluded.detail,changed=excluded.changed,binding=coalesce(excluded.binding,binding)"),tuple(vec![s.get("step")?.at(v("id"))?,s.get("step")?.at(v("plan_id"))?,s.get("detail")?,s.get("time")?.m("time",vec![])?,{
if s.get("binding")?.truth()? { s.get("json")?.m("dumps",vec![s.get("binding")?])? } else { none() }
}])?])?;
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

fn handle_cancel(s: Scope) -> Body {
    {
        let manager = s.get("store")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("store")?.attr("db")?.m("execute",vec![v("UPDATE plan_steps SET status='cancelled' WHERE plan_id=? AND status='pending'"),tuple(vec![s.get("plan")?.at(v("id"))?])?])?;
            let _ = s.get("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("UPDATE plans SET status='cancelled',updated=? WHERE id=?"),
                    tuple(vec![
                        s.get("time")?.m("time", vec![])?,
                        s.get("plan")?.at(v("id"))?,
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
    Ok(Flow::Next)
}

fn handle_skip(s: Scope) -> Body {
    if op("ne", vec![s.get("step")?.at(v("status"))?, v("pending")])?.truth()? {
        let _ = s.get("conflict")?.call(vec![])?;
    }
    {
        let manager = s.get("store")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("store")?.attr("db")?.m(
                "execute",
                vec![
                    v("UPDATE plan_steps SET status='cancelled' WHERE id=?"),
                    tuple(vec![s.get("step")?.at(v("id"))?])?,
                ],
            )?;
            // Reminders that require a successful predecessor can depend on the last remaining room.
            // Never promote a dependent action to an unconditional action.
            for item in s
                .get("store")?
                .m("steps", vec![s.get("plan")?.at(v("id"))?])?
                .items()?
            {
                s.set("child", item?)?;
                if (op("eq", vec![s.get("child")?.at(v("status"))?, v("pending")])?.truth()?
                    && s.get("json")?
                        .m("loads", vec![s.get("child")?.at(v("deps"))?])?
                        .has(s.get("step")?.at(v("id"))?)?)
                {
                    s.set(
                        "deps",
                        s.get("list")?.call(vec![s.get("dict")?.m(
                            "fromkeys",
                            vec![op(
                                "add",
                                vec![
                                        {
                                            let source = s
                                                .get("json")?
                                                .m("loads", vec![s.get("child")?.at(v("deps"))?])?;
                                            let s = s.child()?;
                                            let out = list(vec![])?;
                                            for item in source.items()? {
                                                s.set("d", item?)?;
                                                if !(op(
                                                    "ne",
                                                    vec![s.get("d")?, s.get("step")?.at(v("id"))?],
                                                )?
                                                .truth()?)
                                                {
                                                    continue;
                                                }
                                                out.m("append", vec![s.get("d")?])?;
                                            }
                                            out
                                        },
                                        s.get("json")?
                                            .m("loads", vec![s.get("step")?.at(v("deps"))?])?,
                                    ],
                            )?],
                        )?])?,
                    )?;

                    s.set("state", {
                        if (!(s.get("deps")?.truth()?)
                            && tuple(vec![v("remind"), v("notify")])?
                                .has(s.get("child")?.at(v("kind"))?)?)
                        {
                            v("cancelled")
                        } else {
                            v("pending")
                        }
                    })?;

                    let _ = s.get("store")?.attr("db")?.m(
                        "execute",
                        vec![
                            v("UPDATE plan_steps SET deps=?,status=? WHERE id=?"),
                            tuple(vec![
                                s.get("json")?.m("dumps", vec![s.get("deps")?])?,
                                s.get("state")?,
                                s.get("child")?.at(v("id"))?,
                            ])?,
                        ],
                    )?;
                }
            }
            if s.get("all")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s
                        .get("store")?
                        .m("steps", vec![s.get("plan")?.at(v("id"))?])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("s", item?)?;
                            io.emit(op(
                                "eq",
                                vec![s.get("s")?.at(v("status"))?, v("cancelled")],
                            )?)
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?
            {
                let _ = s.get("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE plans SET status='cancelled',updated=? WHERE id=?"),
                        tuple(vec![
                            s.get("time")?.m("time", vec![])?,
                            s.get("plan")?.at(v("id"))?,
                        ])?,
                    ],
                )?;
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

fn handle_session_key(s: Scope) -> Body {
    s.set("item", {
        let value = s.get("session")?.m("get", vec![v("NowPlayingItem")])?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    return Ok(Flow::Return(list(vec![
        s.get("session")?.m("get", vec![v("Id")])?,
        s.get("session")?.m("get", vec![v("UserId")])?,
        s.get("session")?.m("get", vec![v("InternalDeviceId")])?,
        s.get("item")?.m("get", vec![v("SeriesId")])?,
        s.get("item")?.m("get", vec![v("Id")])?,
        {
            let value = s.get("session")?.m("get", vec![v("PlayState")])?;
            if value.truth()? { value } else { dict(vec![])? }
        }
        .m("get", vec![v("PlaySessionId")])?,
    ])?));
    Ok(Flow::Next)
}

// Emby /Sessions alone cannot prove a natural end. Request manual confirmation on disappearance.
async fn handle_cinema(s: Scope, io: Events) -> Body {
    {
        let [part0, part1] = tuple(vec![
            s.get("engine")?.attr("store")?,
            s.get("engine")?.attr("svc")?.attr("emby")?,
        ])?
        .unpack()?;
        s.set("s", part0)?;
        s.set("emby", part1)?;
    }
    s.set(
        "params",
        s.get("json")?
            .m("loads", vec![s.get("step")?.at(v("params"))?])?,
    )?;

    s.set("sid", s.get("step")?.at(v("id"))?)?;

    if s.get("polling")?.truth()? {
        s.set(
            "meta",
            s.get("engine")?
                .attr("_poll")?
                .m("get", vec![s.get("sid")?])?,
        )?;

        if (!(s.get("meta")?.truth()?)
            || op(
                "lt",
                vec![
                    op("sub", vec![s.get("now")?, s.get("meta")?.at(v("last"))?])?,
                    s.get("engine")?.attr("POLL_INTERVAL")?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        {
            let value = s.get("now")?;
            s.get("meta")?.put(v("last"), value)?;
        }
    }
    s.set("ended", none())?;

    match (match async {
        if (s.get("params")?.at(v("start"))?.truth()? && !(s.get("polling")?.truth()?)) {
            s.set("Command", s.import("emby_commands", 1, "Command")?)?;
            {
                let [part0, part1] =
                    tuple(vec![s.get("params")?.at(v("title"))?, v("")])?.unpack()?;
                s.set("title", part0)?;
                s.set("series_id", part1)?;
            }
            if !(s.get("title")?.truth()?) {
                s.set("current", {
                    let value = io
                        .wait(s.get("emby")?.m("session", vec![])?)
                        .await?
                        .m("get", vec![v("NowPlayingItem")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                })?;

                {
                    let [part0, part1] = tuple(vec![
                        s.get("current")?.m("get", vec![v("SeriesName")])?,
                        s.get("current")?.m("get", vec![v("SeriesId")])?,
                    ])?
                    .unpack()?;
                    s.set("title", part0)?;
                    s.set("series_id", part1)?;
                }
                if (!(s.get("title")?.truth()?)
                    || !(s.get("series_id")?.truth()?)
                    || s.get("engine")?
                        .m("_route_cancelled", vec![s.get("plan")?])?
                        .truth()?)
                {
                    return Err(error(s.get("ValueError")?.call(vec![])?));
                }
            }
            s.set(
                "speech",
                io.wait(s.get("emby")?.m(
                    "execute",
                    vec![
                        s.get("Command")?.kw(
                            vec![v("play"), s.get("title")?, v("Series")],
                            vec![("item_id", s.get("series_id")?)],
                        )?,
                        s.get("plan")?.at(v("device"))?,
                    ],
                )?)
                .await?,
            )?;

            if !(s
                .get("speech")?
                .m(
                    "startswith",
                    vec![tuple(vec![
                        v("Включаю:"),
                        v("Продолжаю:"),
                        v("Включаю сначала:"),
                    ])?],
                )?
                .truth()?)
            {
                return Err(error(s.get("ValueError")?.call(vec![])?));
            }
        }
        s.set(
            "session",
            io.wait(s.get("emby")?.m("session", vec![])?).await?,
        )?;

        s.set("key", s.get("session_key")?.call(vec![s.get("session")?])?)?;

        if (s.get("polling")?.truth()?
            && op("ne", vec![s.get("key")?, s.get("meta")?.at(v("key"))?])?.truth()?)
        {
            // Only an observed transition to an empty player on this same TV and
            // profile may offer manual power-off. A reboot or timeout cannot.
            if (!(s
                .get("session")?
                .m("get", vec![v("NowPlayingItem")])?
                .truth()?)
                && op(
                    "eq",
                    vec![
                        s.get("key")?.at(slice(none(), v(3i64), none())?)?,
                        s.get("meta")?
                            .at(v("key"))?
                            .at(slice(none(), v(3i64), none())?)?,
                    ],
                )?
                .truth()?)
            {
                s.set("ended", s.get("meta")?.at(v("key"))?)?;
            }
            return Err(error(s.get("ValueError")?.call(vec![])?));
        }
        if (s.get("params")?.at(v("start"))?.truth()? && !(s.get("polling")?.truth()?)) {
            s.set("selected", {
                let value = s.get("series_id")?;
                if value.truth()? {
                    value
                } else {
                    {
                        let value = s.get("getattr")?.call(vec![
                            s.get("emby")?,
                            v("last_series"),
                            none(),
                        ])?;
                        if value.truth()? { value } else { dict(vec![])? }
                    }
                    .m("get", vec![v("Id")])?
                }
            })?;

            if (!(s.get("key")?.at(v(3i64))?.truth()?)
                || op("ne", vec![s.get("selected")?, s.get("key")?.at(v(3i64))?])?.truth()?)
            {
                return Err(error(s.get("ValueError")?.call(vec![])?));
            }
        }
        if (!(s
            .get("all")?
            .call(vec![s.get("key")?.at(slice(none(), v(3i64), none())?)?])?
            .truth()?)
            || !(s.get("key")?.at(v(4i64))?.truth()?))
        {
            return Err(error(s.get("ValueError")?.call(vec![])?));
        }
        if !(s.get("polling")?.truth()?) {
            {
                let value = dict(vec![(v("last"), s.get("now")?), (v("key"), s.get("key")?)])?;
                s.get("engine")?.attr("_poll")?.put(s.get("sid")?, value)?;
            }
            let _ = s.get("s")?.attr("update_step")?.kw(
                vec![s.get("sid")?],
                vec![
                    ("status", v("waiting")),
                    ("result", v("Ожидаю окончания просмотра")),
                ],
            )?;
            let _ =
                s.get("mark")?
                    .call(vec![s.get("s")?, s.get("step")?, v("Сеанс Emby привязан")])?;
        } else {
            if s.get("session")?
                .m("get", vec![v("PlayState"), dict(vec![])?])?
                .m("get", vec![v("IsPaused")])?
                .truth()?
            {
                let _ = s.get("mark")?.call(vec![
                    s.get("s")?,
                    s.get("step")?,
                    v("Воспроизведение на паузе"),
                ])?;
            }
        }
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
            let _ = s
                .get("engine")?
                .attr("_poll")?
                .m("pop", vec![s.get("sid")?, none()])?;
            let _ = s.get("s")?.attr("update_step")?.kw(
                vec![s.get("sid")?],
                vec![
                    ("status", v("unknown")),
                    ("finished", s.get("now")?),
                    ("result", v("Проверь завершение просмотра")),
                ],
            )?;
            let _ = s.get("mark")?.call(vec![
                s.get("s")?,
                s.get("step")?,
                v("Проверь на телевизоре, закончилась ли нужная серия"),
                s.get("ended")?,
            ])?;
            Ok(Flow::Next)
        })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_voice_offer(s: Scope) -> Body {
    let _ = s.get("store")?.attr("set_context")?.kw(
        vec![s.get("device")?],
        vec![
            ("dialog", s.get("dialog")?),
            ("work_draft", s.get("card")?.at(v("id"))?),
            ("nonce", s.get("card")?.at(v("rev"))?),
        ],
    )?;
    s.set(
        "row",
        s.get("store")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT payload FROM task_drafts WHERE owner=? AND id=?"),
                    tuple(vec![s.get("device")?, s.get("card")?.at(v("id"))?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    s.set(
        "payload",
        s.get("json")?
            .m("loads", vec![s.get("row")?.at(v(0i64))?])?,
    )?;

    s.set("lines", {
        let source = s.get("payload")?.at(v("steps"))?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("step", item?)?;
            out.m(
                "append",
                vec![s.get("spoken_step")?.call(vec![s.get("step")?])?],
            )?;
        }
        out
    })?;

    s.set(
        "answer",
        op(
            "add",
            vec![
                op(
                    "add",
                    vec![v("Черновик. "), v(". ").m("join", vec![s.get("lines")?])?],
                )?,
                v("."),
            ],
        )?,
    )?;

    if s.bind("deadline", s.get("payload")?.at(v("deadline"))?)?
        .truth()?
    {
        s.set(
            "answer",
            op(
                "iadd",
                vec![
                    s.get("answer")?,
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![
                                    v(" Крайний срок — "),
                                    s.get("spoken_due")?.call(vec![
                                        s.get("deadline")?,
                                        s.get("board")?.attr("tz")?,
                                    ])?,
                                ],
                            )?,
                            v(". Длительность неизвестна."),
                        ],
                    )?,
                ],
            )?,
        )?;

        if !(s.get("payload")?.at(v("due"))?.truth()?) {
            return Ok(Flow::Return(op(
                "add",
                vec![
                    s.get("answer")?,
                    v(" Когда начать? Например, скажи «начни завтра в шесть вечера»."),
                ],
            )?));
        }
    }
    if s.bind("start", s.get("payload")?.at(v("due"))?)?.truth()? {
        s.set(
            "answer",
            op(
                "iadd",
                vec![
                    s.get("answer")?,
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![
                                    v(" Начало "),
                                    s.get("spoken_due")?
                                        .call(vec![s.get("start")?, s.get("board")?.attr("tz")?])?,
                                ],
                            )?,
                            {
                                if op("eq", vec![s.get("payload")?.at(v("timing"))?, v("after")])?
                                    .truth()?
                                {
                                    v(" или позже.")
                                } else {
                                    v(".")
                                }
                            },
                        ],
                    )?,
                ],
            )?,
        )?;
    } else {
        s.set(
            "answer",
            op(
                "iadd",
                vec![s.get("answer")?, v(" Начало сразу после подтверждения.")],
            )?,
        )?;
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            s.get("answer")?,
            v(" Для запуска скажи «подтверди поручение»."),
        ],
    )?));
    Ok(Flow::Next)
}

// Resolve references to shared tasks only. A preview can never control a device.
async fn handle_voice(s: Scope, io: Events) -> Body {
    s.set(
        "date_only_due",
        s.import("assistant_plans", 1, "date_only_due")?,
    )?;
    s.set(
        "t",
        s.get("normal")?
            .call(vec![s.get("text")?])?
            .m("strip", vec![v(" ,.?!")])?
            .m("replace", vec![v("ё"), v("е")])?,
    )?;

    s.set("task_dialogue", s.import("", 1, "task_dialogue")?)?;
    s.set("task_status", s.import("", 1, "task_status")?)?;
    if s.bind(
        "report",
        s.get("task_status")?.attr("report")?.kw(
            vec![s.get("assistant")?, s.get("device")?, s.get("text")?],
            vec![("spoken", v(true))],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("report")?));
    }
    s.set(
        "source",
        s.get("task_dialogue")?
            .m("requested", vec![s.get("text")?])?,
    )?;

    s.set(
        "op",
        s.get("task_dialogue")?
            .m("operation", vec![s.get("text")?])?,
    )?;

    if (s.get("source")?.is(none()) && !(s.get("op")?.truth()?) && !(s.get("re")?.m("search",vec![v("гост|пропусти|как в прошлый раз|следующие шаги|задани|поручени|^продолжи$|^а что с ним$|вместо этого|оставь только|черновик|^(?:да|нет|подтверждаю|запускай|отмена)$"),s.get("t")?])?.truth()?)){
return Ok(Flow::Return(none()));

}
    s.set("store", s.get("assistant")?.attr("store")?)?;

    s.set("board", s.get("Board")?.call(vec![s.get("assistant")?])?)?;

    s.set(
        "ctx",
        s.get("store")?
            .attr("context")?
            .kw(vec![s.get("device")?], vec![("ttl", v(90i64))])?,
    )?;

    if (!(s.get("ctx")?.truth()?)
        && s.get("op")?.truth()?
        && s.get("source")?.is(none())
        && s.get("dialog")?.truth()?)
    {
        // The conversation outlives its approval window. Never reinterpret
        // an expired edit as a change to a live plan or the shopping list.
        s.set(
            "recent",
            s.get("store")?.m("context", vec![s.get("device")?])?,
        )?;

        if (op(
            "eq",
            vec![
                s.get("recent")?.m("get", vec![v("dialog")])?,
                s.get("dialog")?,
            ],
        )?
        .truth()?
            && s.get("recent")?.m("get", vec![v("work_draft")])?.truth()?)
        {
            return Ok(Flow::Return(v(
                "Время голосовой правки истекло. Создай новое поручение.",
            )));
        }
    }
    if s.get("ctx")?.m("get", vec![v("pending")])?.truth()? {
        return Ok(Flow::Return(none()));
    }
    s.set("focus", {
        if (s.get("dialog")?.truth()?
            && op(
                "eq",
                vec![s.get("ctx")?.m("get", vec![v("dialog")])?, s.get("dialog")?],
            )?
            .truth()?)
        {
            s.get("ctx")?.m("get", vec![v("work_id")])?
        } else {
            none()
        }
    })?;

    s.set("draft", {
        if (s.get("dialog")?.truth()?
            && op(
                "eq",
                vec![s.get("ctx")?.m("get", vec![v("dialog")])?, s.get("dialog")?],
            )?
            .truth()?)
        {
            s.get("ctx")?.m("get", vec![v("work_draft")])?
        } else {
            none()
        }
    })?;

    if op("eq", vec![s.get("op")?, v("unsafe")])?.truth()? {
        if s.get("draft")?.truth()? {
            let _ = s.get("store")?.attr("set_context")?.kw(
                vec![s.get("device")?],
                vec![
                    ("dialog", s.get("dialog")?),
                    ("work_draft", s.get("draft")?),
                ],
            )?;
            return Ok(Flow::Return(v(
                "Ничего не меняю. Сначала скажи «покажи черновик».",
            )));
        }
        return Ok(Flow::Return(v("Ничего не меняю. Проверь шаги в панели.")));
    }
    s.set(
        "offer",
        s.get("_make_voice_offer")?.call(vec![s.captures()?])?,
    )?;
    match (match async{if s.get("re")?.m("fullmatch",vec![v("(?:собери|сделай|подготовь) как в прошлый раз(?:,? (?:только )?без покупок)?"),s.get("t")?])?.truth()?{
s.set("template", s.get("store")?.attr("db")?.m("execute",vec![v("SELECT id FROM task_templates WHERE home=? ORDER BY id DESC LIMIT 1"),tuple(vec![s.get("device")?])?])?.m("fetchone",vec![])?)?;

if !(s.get("template")?.truth()?){
return Ok(Flow::Return(v("Пока нет сохранённых общих шаблонов.")));

}
s.set("out", io.wait(s.get("board")?.m("api",vec![s.get("device")?,s.get("dict")?.kw(vec![],vec![("action",v("use")),("id",s.get("template")?.at(v(0i64))?),("skip_shopping",v(s.get("t")?.has(v("без покупок"))?))])?])?).await?)?;

return Ok(Flow::Return(s.get("offer")?.call(vec![s.get("out")?.at(v("card"))?])?));

}
if !s.get("source")?.is(none()){
if s.get("draft")?.truth()?{
let _ = s.get("store")?.m("set_context",vec![s.get("device")?])?;

}
if !(s.get("source")?.truth()?){
return Ok(Flow::Return(v("Назови шаги, например «составь поручение, завтра в шесть вечера убери кухню».")));

}
return Ok(Flow::Return(s.get("offer")?.call(vec![io.wait(s.get("board")?.m("api",vec![s.get("device")?,s.get("dict")?.kw(vec![],vec![("action",v("preview")),("text",s.get("source")?)])?])?).await?.at(v("card"))?])?));

}
if s.get("draft")?.truth()?{
s.set("rev", s.get("ctx")?.m("get",vec![v("nonce")])?)?;

if tuple(vec![v("confirm"),v("discard")])?.has(s.get("op")?)?{
if !(s.get("rev")?.truth()?){
return Ok(Flow::Return(v("Сначала скажи «покажи черновик» и проверь шаги.")));

}
match (match async{s.set("result", io.wait(s.get("board")?.m("api",vec![s.get("device")?,s.get("dict")?.kw(vec![],vec![("kind",v("draft")),("id",s.get("draft")?),("rev",s.get("rev")?),("action",s.get("op")?)])?])?).await?)?;

Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,s.get("HTTPException")?)=>{s.set("error",exception(&failure))?;(||->Body{if op("eq",vec![s.get("error")?.attr("status_code")?,v(409i64)])?.truth()?{
let _ = s.get("store")?.attr("set_context")?.kw(vec![s.get("device")?],vec![("dialog",s.get("dialog")?),("work_draft",s.get("draft")?)])?;

}
return Err(failure);
Ok(Flow::Next)})()},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}
if op("eq",vec![s.get("op")?,v("discard")])?.truth()?{
let _ = s.get("store")?.m("set_context",vec![s.get("device")?])?;
return Ok(Flow::Return(v("Черновик удалён.")));

}
let _ = s.get("store")?.attr("set_context")?.kw(vec![s.get("device")?],vec![("dialog",s.get("dialog")?),("work_id",s.get("result")?.at(v("plan"))?)])?;
return Ok(Flow::Return(v("Поручение передано дому.")));

}
if s.get("op")?.truth()?{
if (op("ne",vec![s.get("op")?,v("review")])?.truth()? && !(s.get("rev")?.truth()?)){
return Ok(Flow::Return(v("Сначала скажи «покажи черновик».")));

}
match (match async{return Ok(Flow::Return(s.get("offer")?.call(vec![io.wait(s.get("task_dialogue")?.m("change",vec![s.get("board")?,s.get("device")?,s.get("draft")?,s.get("rev")?,s.get("op")?,s.get("text")?])?).await?])?));
Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,s.get("HTTPException")?)=>{s.set("exc",exception(&failure))?;(||->Body{// A rejected change must not leave the old instructions armed.
let _ = s.get("store")?.attr("set_context")?.kw(vec![s.get("device")?],vec![("dialog",s.get("dialog")?),("work_draft",s.get("draft")?)])?;
return Ok(Flow::Return(op("add",vec![s.get("str")?.call(vec![s.get("exc")?.attr("detail")?])?,v(" Скажи «покажи черновик», чтобы сверить шаги.")])?));
Ok(Flow::Next)})()},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}

}
if tuple(vec![v("да"),v("подтверждаю"),v("запускай")])?.has(s.get("t")?)?{
if !(s.get("rev")?.truth()?){
return Ok(Flow::Return(v("Сначала скажи «покажи черновик».")));

}
return Ok(Flow::Return(v("Для запуска скажи «подтверди поручение».")));

}
if tuple(vec![v("нет"),v("отмена")])?.has(s.get("t")?)?{
let _ = s.get("store")?.m("set_context",vec![s.get("device")?])?;
return Ok(Flow::Return(v("Ничего не запускаю.")));

}

}
if (tuple(vec![v("confirm"),v("discard"),v("review")])?.has(s.get("op")?)? || (op("eq",vec![s.get("op")?,v("undo")])?.truth()? && s.get("t")?.has(v("правк"))?)){
return Ok(Flow::Return(v("Актуального голосового черновика нет. Проверь шаги в панели.")));

}
if (op("eq",vec![s.get("t")?,v("а что с ним")])?.truth()? && !(s.get("focus")?.truth()?)){
return Ok(Flow::Return(none()));

}
s.set("relevant", {
let source=s.get("store")?.m("plans",vec![s.get("device")?,tuple(vec![v("running"),v("planned"),v("failed"),v("paused")])?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("p", item?)?;
if !((op("eq",vec![s.get("p")?.at(v("source"))?,v("workspace")])?.truth()? && op("eq",vec![s.get("p")?.at(v("device"))?,s.get("device")?])?.truth()?)){continue;}out.m("append",vec![s.get("p")?])?;
}out
})?;

s.set("resume", v(tuple(vec![v("продолжи"),v("продолжи поручение"),v("продолжи задание")])?.has(s.get("t")?)?))?;

if s.get("resume")?.truth()?{
s.set("relevant", {
let source=s.get("relevant")?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("p", item?)?;
if !(op("eq",vec![s.get("p")?.at(v("status"))?,v("paused")])?.truth()?){continue;}out.m("append",vec![s.get("p")?])?;
}out
})?;

if !(s.get("relevant")?.truth()?){
return Ok(Flow::Return(none()));

}
if (op("eq",vec![s.get("t")?,v("продолжи")])?.truth()? && (s.get("ctx")?.m("get",vec![v("job_id")])?.truth()? || tuple(vec![v("tv"),v("music"),v("conversation")])?.has(s.get("store")?.m("setting",vec![s.get("device")?,v("last_domain")])?)?)){
return Ok(Flow::Return(v("Продолжить поручение или вернуться к разговору или воспроизведению? Назови, что продолжить.")));

}

}
s.set("guests", v(tuple(vec![v("что осталось к приходу гостей"),v("что осталось до прихода гостей"),v("что осталось к гостям")])?.has(s.get("t")?)?))?;

if s.get("guests")?.truth()?{
s.set("relevant", {
let source=s.get("relevant")?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("p", item?)?;
if !(op("eq",vec![s.get("p")?.at(v("label"))?,v("К приходу гостей")])?.truth()?){continue;}out.m("append",vec![s.get("p")?])?;
}out
})?;


}else{
if (s.get("focus")?.truth()? && !(s.get("resume")?.truth()?)){
s.set("relevant", {
let source=s.get("relevant")?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("p", item?)?;
if !(op("eq",vec![s.get("p")?.at(v("id"))?,s.get("focus")?])?.truth()?){continue;}out.m("append",vec![s.get("p")?])?;
}out
})?;


}

}
s.set("action", dict(vec![(v("отмени следующие шаги"),v("cancel")),(v("поставь задание на паузу"),v("pause")),(v("поставь поручение на паузу"),v("pause")),(v("приостанови следующие шаги"),v("pause"))])?.m("get",vec![s.get("t")?])?)?;

s.set("omit", s.get("re")?.m("fullmatch",vec![v("(?:(.+) пропусти|пропусти (.+))"),s.get("t")?])?)?;

s.set("room", {
if s.get("omit")?.truth()? { s.get("ROOM_ALIASES")?.m("get",vec![{
let value=s.get("omit")?.at(v(1i64))?;if value.truth()? {value} else { s.get("omit")?.at(v(2i64))? }
}])? } else { none() }
})?;

s.set("move", {
if s.get("focus")?.truth()? { s.get("re")?.m("fullmatch",vec![v("вместо этого (?:в |на )?(.+)"),s.get("t")?])? } else { none() }
})?;

if !((s.get("guests")?.truth()? || (s.get("focus")?.truth()? && op("eq",vec![s.get("t")?,v("а что с ним")])?.truth()?) || s.get("action")?.truth()? || s.get("room")?.truth()? || s.get("move")?.truth()? || s.get("resume")?.truth()?)){
return Ok(Flow::Return(none()));

}
if !(s.get("relevant")?.truth()?){
return Ok(Flow::Return({
if (s.get("guests")?.truth()? || s.get("action")?.truth()?) { v("Подходящего поручения нет.") } else { none() }
}));

}
if op("ne",vec![s.get("len")?.call(vec![s.get("relevant")?])?,v(1i64)])?.truth()?{
return Ok(Flow::Return(v("Подходят несколько поручений. Выбери нужное в панели.")));

}
s.set("plan", s.get("relevant")?.at(v(0i64))?)?;

s.set("card", s.get("board")?.m("card",vec![s.get("plan")?])?)?;

s.set("req", s.get("dict")?.kw(vec![],vec![("id",s.get("plan")?.at(v("id"))?),("rev",s.get("card")?.at(v("rev"))?),("kind",v("plan"))])?)?;

let _ = s.get("store")?.attr("set_context")?.kw(vec![s.get("device")?],vec![("dialog",s.get("dialog")?),("work_id",s.get("plan")?.at(v("id"))?)])?;
if (s.get("guests")?.truth()? || op("eq",vec![s.get("t")?,v("а что с ним")])?.truth()?){
s.set("left", {
let source=s.get("zip")?.call(vec![s.get("card")?.at(v("lines"))?,s.get("store")?.m("steps",vec![s.get("plan")?.at(v("id"))?])?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
{
let [part0,part1]=item?.unpack()?;s.set("line", part0)?;
s.set("step", part1)?;

}if !(!tuple(vec![v("done"),v("cancelled")])?.has(s.get("step")?.at(v("status"))?)?){continue;}out.m("append",vec![s.get("line")?])?;
}out
})?;

return Ok(Flow::Return(op("add",vec![op("add",vec![s.get("card")?.at(v("status"))?,v(". ")])?,{
let value=v(". ").m("join",vec![s.get("left")?])?;if value.truth()? {value} else { v("Больше шагов нет.") }
}])?));

}
if s.get("move")?.truth()?{
s.set("due", s.get("date_only_due")?.call(vec![s.get("move")?.at(v(1i64))?,s.get("plan")?.at(v("due"))?,s.get("board")?.attr("tz")?])?)?;

if !(s.get("due")?.truth()?){
return Ok(Flow::Return(v("Уточни дату начала поручения.")));

}
{
let value=s.get("datetime")?.m("fromtimestamp",vec![s.get("due")?,s.get("ZoneInfo")?.call(vec![s.get("board")?.attr("tz")?])?])?.m("strftime",vec![v("%Y-%m-%d %H:%M")])?;s.get("req")?.put(v("value"),value)?;
}
s.set("action", v("move"))?;


}
if s.get("room")?.truth()?{
s.set("candidates", {
let source=s.get("store")?.m("steps",vec![s.get("plan")?.at(v("id"))?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("s", item?)?;
if !((op("eq",vec![s.get("s")?.at(v("status"))?,v("pending")])?.truth()? && op("eq",vec![s.get("s")?.at(v("kind"))?,v("vacuum")])?.truth()? && op("eq",vec![s.get("json")?.m("loads",vec![s.get("s")?.at(v("params"))?])?.at(v("room"))?,s.get("room")?])?.truth()?)){continue;}out.m("append",vec![s.get("s")?])?;
}out
})?;

if op("ne",vec![s.get("len")?.call(vec![s.get("candidates")?])?,v(1i64)])?.truth()?{
return Ok(Flow::Return(v("Однозначного будущего шага для этой комнаты нет.")));

}
{
let value=s.get("candidates")?.at(v(0i64))?.at(v("id"))?;s.get("req")?.put(v("step"),value)?;
}
s.set("action", v("skip"))?;


}
if s.get("resume")?.truth()?{
s.set("action", v("unpause"))?;


}
let _ = io.wait(s.get("board")?.m("api",vec![s.get("device")?,s.get("dict")?.kw(vec![s.get("req")?],vec![("action",s.get("action")?)])?])?).await?;
return Ok(Flow::Return(dict(vec![(v("move"),v("Перенесла начало поручения.")),(v("skip"),v("Пропущу эту комнату.")),(v("pause"),v("Следующие шаги на паузе.")),(v("cancel"),v("Оставшиеся шаги отменены. Начатое действие продолжается.")),(v("unpause"),v("Продолжаю поручение."))])?.at(s.get("action")?)?));
Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,s.get("HTTPException")?)=>{s.set("exc",exception(&failure))?;(||->Body{return Ok(Flow::Return(s.get("str")?.call(vec![s.get("exc")?.attr("detail")?])?));
Ok(Flow::Next)})()},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}
    Ok(Flow::Next)
}
