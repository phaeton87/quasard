use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "command_plan.Plan_confirm" => finish(handle_plan_confirm(s)),
        "command_plan.domains" => finish(handle_domains(s)),
        "command_plan._clear_request" => finish(handle_clear_request(s)),
        "command_plan.validate" => finish(handle_validate(s)),
        "command_plan.available" => finish(handle_available(s)),
        "command_plan.bind" => finish(handle_bind(s)),
        "command_plan.propose" => task(io.clone(), handle_propose(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_plan_confirm(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = s.get("self")?.attr("action")?;
        if !value.truth()? {
            value
        } else {
            v(!(s.get("self")?.attr("direct")?.truth()?))
        }
    }));
    Ok(Flow::Next)
}

fn handle_domains(s: Scope) -> Body {
    if (!({
        let left = v(3i64);
        let right = s.get("len")?.call(vec![s.get("text")?])?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(220i64);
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
        || s.get("re")?
            .m("search", vec![v("[«»\"“”{}<>\\n;]"), s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("set")?.call(vec![])?));
    }
    s.set("phrase", s.get("normal")?.call(vec![s.get("text")?])?)?;

    // «день», «время», «звук», «волна» встречаются и в общих вопросах.
    if (s.get("_SMALL_TALK")?.m("fullmatch",vec![s.get("phrase")?])?.truth()? || s.get("re")?.m("match",vec![v("(?:(?:а |скажи |расскажи )?(?:чем отлича\\w+|в чем разница|какого цвета|из чего (?:состо\\w+|сделан\\w*)|как (?:работа\\w+|устроен\\w*|образу\\w+)|кто (?:изобрел|открыл|написал|придумал)))\\b"),s.get("phrase")?])?.truth()?){
return Ok(Flow::Return(s.get("set")?.call(vec![])?));

}
    if (s
        .get("_BLOCK")?
        .m("search", vec![s.get("phrase")?])?
        .truth()?
        || s.get("re")?
            .m(
                "match",
                vec![
                    v("(?:как (?:можно |мне )?\\w+ть|расскажи про|что такое)\\b"),
                    s.get("phrase")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("set")?.call(vec![])?));
    }
    s.set(
        "verdict",
        s.get("interpret_voice")?.call(vec![s.get("text")?])?,
    )?;

    if (s.get("verdict")?.attr("declined")?.truth()?
        || s.get("verdict")?.attr("multiple_actions")?.truth()?)
    {
        return Ok(Flow::Return(s.get("set")?.call(vec![])?));
    }
    return Ok(Flow::Return({
        let source = s.get("_DOMAIN")?.m("items", vec![])?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("key", part0)?;
                s.set("cue", part1)?;
            }
            if !(s.get("cue")?.m("search", vec![s.get("phrase")?])?.truth()?) {
                continue;
            }
            out.m("add", vec![s.get("key")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_clear_request(s: Scope) -> Body {
    if (s
        .get("_UNCERTAIN")?
        .m("search", vec![s.get("phrase")?])?
        .truth()?
        || !(s
            .get("re")?
            .m(
                "search",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![v("\\b(?:"), s.get("_EVIDENCE")?.at(s.get("key")?)?],
                            )?,
                            v(")\\b"),
                        ],
                    )?,
                    s.get("phrase")?,
                ],
            )?
            .truth()?))
    {
        return Ok(Flow::Return(v(false)));
    }
    if (!(s.get("_REQUEST")?.m("match",vec![s.get("phrase")?])?.truth()?) && !((tuple(vec![v("sound_down"),v("sound_up")])?.has(s.get("key")?)? && s.get("re")?.m("fullmatch",vec![v("(?:от этой музыки |музыка |мне )?(?:уши закладывает|слишком громко|чересчур громко|слишком тихо|плохо слышно|потише|погромче)"),s.get("phrase")?])?.truth()?))){
return Ok(Flow::Return(v(false)));

}
    s.set(
        "domain",
        s.get("key")?
            .m("split", vec![v("_"), v(1i64)])?
            .at(v(0i64))?,
    )?;

    // Do not silently drop a second target or turn a request about a part
    // (subtitles, volume) into a power command for the entire TV.
    s.set(
        "targets",
        op(
            "and_",
            vec![
                s.get("matched")?,
                set(vec![
                    v("robot"),
                    v("tray"),
                    v("video"),
                    v("music"),
                    v("scene"),
                    v("sound"),
                    v("todo"),
                    v("shop"),
                    v("note"),
                    v("alarm"),
                    v("reminder"),
                    v("focus"),
                ])?,
            ],
        )?,
    )?;

    if op(
        "sub",
        vec![s.get("targets")?, {
            if op("eq", vec![s.get("domain")?, v("sound")])?.truth()? {
                set(vec![s.get("domain")?, v("music")])?
            } else {
                set(vec![s.get("domain")?])?
            }
        }],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v(false)));
    }
    if (s.get("key")?.m("startswith", vec![v("video_")])?.truth()?
        && s.get("re")?
            .m(
                "search",
                vec![
                    op(
                        "add",
                        vec![op("add", vec![v("\\b(?:"), s.get("_ON")?])?, v(")\\b")],
                    )?,
                    s.get("phrase")?,
                ],
            )?
            .truth()?
        && s.get("re")?
            .m(
                "search",
                vec![
                    op(
                        "add",
                        vec![op("add", vec![v("\\b(?:"), s.get("_OFF")?])?, v(")\\b")],
                    )?,
                    s.get("phrase")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    if (tuple(vec![v("sound_down"),v("sound_up")])?.has(s.get("key")?)? && s.get("re")?.m("search",vec![v("\\b(?:на|до|в)\\s+(?:\\d+|од\\w+|дв\\w+|три|четыре|пять|шесть|семь|восемь|девять|десять)\\b"),s.get("phrase")?])?.truth()?){
return Ok(Flow::Return(v(false)));

}
    if (op("eq", vec![s.get("key")?, v("music_wave")])?.truth()?
        && !(s
            .get("re")?
            .m(
                "search",
                vec![v("\\bмо[юяей] волн\\w*\\b"), s.get("phrase")?],
            )?
            .truth()?))
    {
        return Ok(Flow::Return(v(false)));
    }
    if (s.get("key")?.m("startswith",vec![v("robot_")])?.truth()? && !tuple(vec![v("robot_pause"),v("robot_resume")])?.has(s.get("key")?)? && s.get("re")?.m("search",vec![op("add",vec![op("add",vec![op("add",vec![op("add",vec![v("\\b(?:перестан\\w*|перестал\\w*|прекрат\\w*|"),s.get("_PAUSE")?])?,v("|")])?,s.get("_RESUME")?])?,v(")\\b")])?,s.get("phrase")?])?.truth()?){
return Ok(Flow::Return(v(false)));

}
    if (tuple(vec![v("video_on"),v("video_off")])?.has(s.get("key")?)? && (!(s.get("re")?.m("search",vec![v("\\b(?:телик\\w*|телек\\w*|телевизор\\w*|тв|экран\\w*)\\b"),s.get("phrase")?])?.truth()?) || s.get("re")?.m("search",vec![v("\\b(?:субтитр\\w*|фильм\\w*|сери\\w*|озвучк\\w*|видео|эмби|emby|кино)\\b"),s.get("phrase")?])?.truth()?)){
return Ok(Flow::Return(v(false)));

}
    if (s
        .get("key")?
        .m("startswith", vec![v("video_sub_")])?
        .truth()?
        && (!s.get("phrase")?.has(v("субтитр"))?
            || s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:английск\\w*|русск\\w*|язык\\w*|втор\\w*|перв\\w*|друг\\w*)\\b"),
                        s.get("phrase")?,
                    ],
                )?
                .truth()?))
    {
        return Ok(Flow::Return(v(false)));
    }
    if (op("eq", vec![s.get("key")?, v("sound_level")])?.truth()?
        && s.get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:прибав\\w*|убав\\w*|повысь|понизь|увелич\\w*|уменьш\\w*)\\b"),
                    s.get("phrase")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    if (tuple(vec![v("video_next"), v("video_prev")])?.has(s.get("key")?)?
        && !s.get("phrase")?.has(v("сери"))?)
    {
        return Ok(Flow::Return(v(false)));
    }
    if tuple(vec![
        v("alarm_start"),
        v("timer_start"),
        v("video_seek_back"),
        v("video_seek_forward"),
        v("reminder_add"),
    ])?
    .has(s.get("key")?)?
    {
        s.set(
            "outside",
            s.get("phrase")?.m(
                "replace",
                vec![s.get("normal")?.call(vec![s.get("arg")?])?, v(""), v(1i64)],
            )?,
        )?;

        if s.get("re")?.m("search",vec![v("\\b(?:полчаса|четверть|полтора|пол|половин\\w*|час\\w*|минут\\w*|секунд\\w*|понедельник\\w*|вторник\\w*|сред[ау]|четверг\\w*|пятниц\\w*|суббот\\w*|воскресень\\w*)\\b"),s.get("outside")?])?.truth()?{
return Ok(Flow::Return(v(false)));

}
    }
    if (tuple(vec![
        v("timer_start"),
        v("video_seek_back"),
        v("video_seek_forward"),
    ])?
    .has(s.get("key")?)?
        && op(
            "ne",
            vec![
                s.get("duration")?.call(vec![s.get("phrase")?])?,
                s.get("duration")?.call(vec![s.get("arg")?])?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    if tuple(vec![
        v("todo_add"),
        v("shop_add"),
        v("note_add"),
        v("reminder_add"),
        v("alarm_start"),
        v("scene_run"),
        v("video_movie"),
        v("video_series"),
        v("music_song"),
    ])?
    .has(s.get("key")?)?
    {
        // A partial name, title or time deserves a read-back.
        {
            let [part0, part1, part2] = s
                .get("phrase")?
                .m("removesuffix", vec![v(" пожалуйста")])?
                .m(
                    "rpartition",
                    vec![op(
                        "add",
                        vec![v(" "), s.get("normal")?.call(vec![s.get("arg")?])?],
                    )?],
                )?
                .unpack()?;
            s.set("before", part0)?;
            s.set("sep", part1)?;
            s.set("after", part2)?;
        }
        if (!(s.get("sep")?.truth()?) || s.get("after")?.truth()?) {
            return Ok(Flow::Return(v(false)));
        }
        if (tuple(vec![v("scene_run"),v("video_movie"),v("video_series"),v("music_song")])?.has(s.get("key")?)? && !(s.get("re")?.m("search",vec![v("\\b(?:сценарий|режим|фильм|кино|сериал|песню|трек|композицию|послушать|посмотреть)$"),s.get("before")?])?.truth()?)){
return Ok(Flow::Return(v(false)));

}
        if (tuple(vec![v("todo_add"),v("shop_add"),v("note_add")])?.has(s.get("key")?)? && !(s.get("re")?.m("search",vec![v("\\b(?:дел[оа]?|задач[уи]?|покуп(?:ки|ок)|магазин|список|блокнот[е]?|заметк[уие]|запис[ьи]|следующее|что|идею|нужно|надо|купить)$"),s.get("before")?])?.truth()?)){
return Ok(Flow::Return(v(false)));

}
    }
    if (tuple(vec![v("robot_clean"), v("robot_mop")])?.has(s.get("key")?)?
        && s.get("re")?
            .m(
                "search",
                vec![v("\\b(?:и|еще|заодно|везде|всю)\\b"), s.get("phrase")?],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    Ok(Flow::Return(v(true)))
}

fn handle_validate(s: Scope) -> Body {
    if (!(s
        .get("isinstance")?
        .call(vec![s.get("data")?, s.get("dict")?])?
        .truth()?)
        || op(
            "ne",
            vec![
                s.get("set")?.call(vec![s.get("data")?])?,
                set(vec![v("action"), v("arg")])?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("data")?.at(v("action"))?,
            s.get("data")?.at(v("arg"))?,
        ])?
        .unpack()?;
        s.set("key", part0)?;
        s.set("arg", part1)?;
    }
    if (!(s
        .get("isinstance")?
        .call(vec![s.get("key")?, s.get("str")?])?
        .truth()?)
        || !s.get("_COMMANDS")?.has(s.get("key")?)?
        || !(s
            .get("isinstance")?
            .call(vec![s.get("arg")?, s.get("str")?])?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "domain",
        s.get("key")?
            .m("split", vec![v("_"), v(1i64)])?
            .at(v(0i64))?,
    )?;

    s.set("matched", s.get("domains")?.call(vec![s.get("text")?])?)?;

    if !s.get("matched")?.has(s.get("domain")?)? {
        return Ok(Flow::Return(none()));
    }
    s.set("phrase", s.get("normal")?.call(vec![s.get("text")?])?)?;

    s.set("template", s.get("_COMMANDS")?.at(s.get("key")?)?)?;

    if op(
        "ne",
        vec![
            v(s.get("template")?.has(v("{}"))?),
            s.get("bool")?.call(vec![s.get("arg")?])?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("arg")?.truth()? {
        if (op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("arg")?])?, v(100i64)],
        )?
        .truth()?
            || !(s
                .get("re")?
                .m(
                    "fullmatch",
                    vec![v("[\\w]+(?:[ :.,-]+[\\w]+)*"), s.get("arg")?],
                )?
                .truth()?))
        {
            return Ok(Flow::Return(none()));
        }
        if !(s
            .get("re")?
            .m(
                "search",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![
                                    v("(?<!\\w)"),
                                    s.get("re")?.m("escape", vec![s.get("arg")?])?,
                                ],
                            )?,
                            v("(?!\\w)"),
                        ],
                    )?,
                    s.get("text")?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        if (op("eq", vec![s.get("domain")?, v("robot")])?.truth()?
            && !s
                .get("ROOM_ALIASES")?
                .has(s.get("normal")?.call(vec![s.get("arg")?])?)?)
        {
            return Ok(Flow::Return(none()));
        }
        if (tuple(vec![
            v("timer_start"),
            v("video_seek_back"),
            v("video_seek_forward"),
        ])?
        .has(s.get("key")?)?
            && !(s.get("duration")?.call(vec![s.get("arg")?])?.truth()?))
        {
            return Ok(Flow::Return(none()));
        }
        if (op("eq",vec![s.get("key")?,v("sound_level")])?.truth()? && !(s.get("re")?.m("fullmatch",vec![v("(?:[0-9]|10|ноль|один|два|три|четыре|пять|шесть|семь|восемь|девять|десять)"),s.get("normal")?.call(vec![s.get("arg")?])?])?.truth()?)){
return Ok(Flow::Return(none()));

}
    }
    if tuple(vec![v("timer_pause_all"), v("timer_resume_all")])?.has(s.get("key")?)? {
        if (!(s
            .get("re")?
            .m(
                "search",
                vec![v("\\b(?:все|всех|всем|каждый)\\b"), s.get("phrase")?],
            )?
            .truth()?)
            || s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:только|работающ\\w*|остановлен\\w*|котор\\w*)\\b"),
                        s.get("phrase")?,
                    ],
                )?
                .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
    }
    if tuple(vec![v("day_today"), v("day_tomorrow"), v("day_week")])?.has(s.get("key")?)? {
        if !(s
            .get("re")?
            .m(
                "search",
                vec![
                    dict(vec![
                        (v("day_today"), v("сегодня|день")),
                        (v("day_tomorrow"), v("завтра")),
                        (v("day_week"), v("недел")),
                    ])?
                    .at(s.get("key")?)?,
                    s.get("phrase")?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
    }
    s.set("action", v(s.get("_ACTIONS")?.has(s.get("key")?)?))?;

    if s.get("action")?.truth()? {
        s.set(
            "polite",
            s.get("re")?.m(
                "match",
                vec![v("^(?:ты )?(?:можешь|сможешь) "), s.get("phrase")?],
            )?,
        )?;

        if ((s.get("text")?.has(v("?"))? && !(s.get("polite")?.truth()?))
            || s.get("re")?
                .m("search", vec![v("…|\\.\\."), s.get("text")?])?
                .truth()?
            || s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:ли|наверное|может|возможно|вдруг|оба)\\b"),
                        s.get("phrase")?,
                    ],
                )?
                .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        if (s
            .get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:кажд\\w*|ежедневно|завтра|через|после|позже|сначала|когда)\\b"),
                    s.get("phrase")?,
                ],
            )?
            .truth()?
            && !tuple(vec![v("alarm"), v("reminder"), v("timer")])?.has(s.get("domain")?)?)
        {
            return Ok(Flow::Return(none()));
        }
        if (s
            .get("re")?
            .m(
                "search",
                vec![v("\\b(?:все|всех|всем|каждый)\\b"), s.get("phrase")?],
            )?
            .truth()?
            && !(s.get("key")?.m("endswith", vec![v("_all")])?.truth()?))
        {
            return Ok(Flow::Return(none()));
        }
        if tuple(vec![v("timer_start"), v("alarm_start"), v("reminder_add")])?.has(s.get("key")?)? {
            if op("ne",vec![s.get("re")?.m("findall",vec![v("\\b(?:сегодня|завтра|послезавтра|утром|вечером|ночью|ежедневно|кажд\\w*)\\b"),s.get("phrase")?])?,s.get("re")?.m("findall",vec![v("\\b(?:сегодня|завтра|послезавтра|утром|вечером|ночью|ежедневно|кажд\\w*)\\b"),s.get("normal")?.call(vec![s.get("arg")?])?])?])?.truth()?{
return Ok(Flow::Return(none()));

}
        }
        if op(
            "ne",
            vec![
                s.get("re")?.m("findall", vec![v("\\d+"), s.get("text")?])?,
                s.get("re")?.m("findall", vec![v("\\d+"), s.get("arg")?])?,
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(none()));
        }
        if (op("eq", vec![s.get("domain")?, v("robot")])?.truth()?
            && s.get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("phrase")?.m("split", vec![])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("w", item?)?;
                            io.emit({
                                let value = v(s.get("ROOM_ALIASES")?.has(s.get("w")?)?);
                                if !value.truth()? {
                                    value
                                } else {
                                    op(
                                        "ne",
                                        vec![
                                            s.get("w")?,
                                            s.get("normal")?.call(vec![s.get("arg")?])?,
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
            return Ok(Flow::Return(none()));
        }
        if (op("eq", vec![s.get("domain")?, v("sound")])?.truth()?
            && s.get("matched")?.has(v("video"))?)
        {
            return Ok(Flow::Return(none()));
        }
    }
    if (s.get("arg")?.truth()? && s.get("re")?.m("search",vec![v("\\b(?:панел\\w*|отключи|включи|запусти|выключи|очисти|удали|отмени|напомни|останови|поставь|сотри|разбуди)\\b"),s.get("normal")?.call(vec![s.get("arg")?])?])?.truth()?){
return Ok(Flow::Return(none()));

}
    s.set("direct", {
        let value = s.get("action")?;
        if !value.truth()? {
            value
        } else {
            s.get("_clear_request")?.call(vec![
                s.get("key")?,
                s.get("phrase")?,
                s.get("arg")?,
                s.get("matched")?,
            ])?
        }
    })?;

    if tuple(vec![v("robot_clean"), v("robot_mop")])?.has(s.get("key")?)? {
        s.set(
            "arg",
            s.get("ROOM_LABELS")?
                .at(s
                    .get("ROOM_ALIASES")?
                    .at(s.get("normal")?.call(vec![s.get("arg")?])?)?)?
                .m("split", vec![v(" "), v(1i64)])?
                .at(v(1i64))?,
        )?;
    }
    // Qualify playback targets even when TV activity changes between turns.
    if s.get("key")?
        .m("startswith", vec![v("video_seek_")])?
        .truth()?
    {
        s.set(
            "template",
            s.get("template")?
                .m("replace", vec![v("перемотай"), v("перемотай фильм")])?,
        )?;
    }
    if (tuple(vec![v("sound_down"), v("sound_up")])?.has(s.get("key")?)?
        && s.get("matched")?.has(v("music"))?)
    {
        s.set(
            "template",
            s.get("template")?
                .m("replace", vec![v("сделай"), v("сделай музыку")])?,
        )?;
    }
    s.set(
        "command",
        s.get("template")?.m("format", vec![s.get("arg")?])?,
    )?;

    if op(
        "eq",
        vec![
            s.get("normal")?.call(vec![s.get("command")?])?,
            s.get("phrase")?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(s.get("Plan")?.kw(
        vec![
                s.get("command")?,
                s.get("action")?,
                v(
                    set(vec![v("music_current"), v("clock_time"), v("clock_date")])?
                        .has(s.get("key")?)?,
                ),
            ],
        vec![("direct", s.get("direct")?)],
    )?));
    Ok(Flow::Next)
}

fn handle_available(s: Scope) -> Body {
    s.set(
        "cfg",
        s.get("getattr")?.call(vec![
            s.get("getattr")?.call(vec![
                s.get("getattr")?
                    .call(vec![s.get("assistant")?, v("svc"), none()])?,
                v("cfg"),
                none(),
            ])?,
            v("llm"),
            none(),
        ])?,
    )?;

    if !s
        .get("getattr")?
        .call(vec![s.get("cfg")?, v("semantic_commands"), v(false)])?
        .is(v(true))
    {
        return Ok(Flow::Return(v(false)));
    }
    if (!({
        let value = s.get("cfg")?.attr("plan_model")?;
        if value.truth()? { value } else { v("") }
    }
    .m("strip", vec![])?
    .truth()?)
        || !({
            let value = s.get("cfg")?.attr("plan_base_url")?;
            if value.truth()? { value } else { v("") }
        }
        .m("strip", vec![])?
        .truth()?))
    {
        return Ok(Flow::Return(v(false)));
    }
    s.set(
        "ctx",
        s.get("assistant")?
            .attr("store")?
            .m("context", vec![s.get("device")?])?,
    )?;

    return Ok(Flow::Return(v(!(s
        .get("ctx")?
        .m("get", vec![v("pending")])?
        .truth()?
        || s.get("assistant")?
            .attr("ringing")?
            .m("get", vec![s.get("device")?])?
            .truth()?
        || s.get("assistant")?
            .attr("media_dialogue")?
            .attr("pending")?
            .m("get", vec![s.get("device")?])?
            .truth()?))));
    Ok(Flow::Next)
}

fn handle_bind(s: Scope) -> Body {
    if !(s
        .get("available")?
        .call(vec![s.get("assistant")?, s.get("device")?])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("scenes", {
        let value = s.get("assistant")?.attr("store")?.m(
            "setting",
            vec![s.get("device")?, v("custom_scenarios"), list(vec![])?],
        )?;
        if value.truth()? { value } else { list(vec![])? }
    })?;

    if s.get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("scenes")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("scene", item?)?;
                    io.emit(op(
                        "eq",
                        vec![
                            s.get("normal")?
                                .call(vec![s.get("scene")?.m("get", vec![v("label"), v("")])?])?,
                            s.get("normal")?
                                .call(vec![s.get("plan")?.attr("command")?])?,
                        ],
                    )?)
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
    // Without an exact match the regular parser might choose a similar
    // scenario or interpret the request as a music title.
    s.set("prefix", v("запусти сценарий "))?;

    if s.get("plan")?
        .attr("command")?
        .m("startswith", vec![s.get("prefix")?])?
        .truth()?
    {
        s.set(
            "name",
            s.get("plan")?
                .attr("command")?
                .at(slice(
                    s.get("len")?.call(vec![s.get("prefix")?])?,
                    none(),
                    none(),
                )?)?
                .m("lower", vec![])?,
        )?;

        s.set("exact", {
            let source = s.get("scenes")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("s", item?)?;
                if !(op(
                    "eq",
                    vec![
                        s.get("s")?
                            .m("get", vec![v("label"), v("")])?
                            .m("lower", vec![])?,
                        s.get("name")?,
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
            "ne",
            vec![s.get("len")?.call(vec![s.get("exact")?])?, v(1i64)],
        )?
        .truth()?
        {
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(s.get("replace")?.kw(
            vec![s.get("plan")?],
            vec![(
                "scenario",
                s.get("json")?.attr("dumps")?.kw(
                    vec![s.get("exact")?.at(v(0i64))?],
                    vec![("sort_keys", v(true))],
                )?,
            )],
        )?));
    }
    Ok(Flow::Return(s.get("plan")?))
}

async fn handle_propose(s: Scope, io: Events) -> Body {
    if (!s
        .get("getattr")?
        .call(vec![s.get("cfg")?, v("semantic_commands"), v(false)])?
        .is(v(true))
        || !(s.get("cfg")?.attr("plan_base_url")?.truth()?)
        || !(s.get("cfg")?.attr("plan_model")?.truth()?)
        || !(s.get("domains")?.call(vec![s.get("text")?])?.truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    match (match async {
        s.set(
            "base",
            s.get("cfg")?
                .attr("plan_base_url")?
                .m("rstrip", vec![v("/")])?,
        )?;

        s.set("url", s.get("urlsplit")?.call(vec![s.get("base")?])?)?;

        if (op("ne", vec![s.get("url")?.attr("scheme")?, v("http")])?.truth()?
            || !tuple(vec![v("127.0.0.1"), v("::1")])?.has(s.get("url")?.attr("hostname")?)?
            || !s.get("url")?.attr("username")?.is(none()))
        {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "body",
            dict(vec![
                (v("model"), s.get("cfg")?.attr("plan_model")?),
                (v("temperature"), v(0i64)),
                (v("stream"), v(false)),
                (v("max_tokens"), v(112i64)),
                (
                    v("messages"),
                    list(vec![
                        dict(vec![
                            (v("role"), v("system")),
                            (v("content"), s.get("_PROMPT")?),
                        ])?,
                        dict(vec![(v("role"), v("user")), (v("content"), s.get("text")?)])?,
                    ])?,
                ),
                (
                    v("response_format"),
                    dict(vec![(v("type"), v("json_object"))])?,
                ),
            ])?,
        )?;

        {
            let manager = s.get("asyncio")?.m(
                "timeout",
                vec![
                    s.get("min")?
                        .call(vec![s.get("cfg")?.attr("plan_timeout_s")?, v(20.0f64)])?,
                ],
            )?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                {
                    let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
                        vec![],
                        vec![
                            ("trust_env", v(false)),
                            (
                                "timeout",
                                s.get("httpx")?.attr("Timeout")?.kw(
                                    vec![s.get("cfg")?.attr("plan_timeout_s")?],
                                    vec![("connect", v(1i64))],
                                )?,
                            ),
                        ],
                    )?;
                    let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
                    let pending: Body = async {
                        s.set("client", entered)?;
                        s.set(
                            "response",
                            io.wait(s.get("client")?.attr("post")?.kw(
                                vec![op("add", vec![s.get("base")?, v("/chat/completions")])?],
                                vec![("json", s.get("body")?)],
                            )?)
                            .await?,
                        )?;

                        let _ = s.get("response")?.m("raise_for_status", vec![])?;
                        s.set(
                            "result",
                            s.get("response")?
                                .m("json", vec![])?
                                .at(v("choices"))?
                                .at(v(0i64))?
                                .at(v("message"))?
                                .at(v("content"))?,
                        )?;

                        return Ok(Flow::Return(s.get("validate")?.call(vec![
                            s.get("json")?.m("loads", vec![s.get("result")?])?,
                            s.get("text")?,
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
                    s.get("TimeoutError")?,
                    s.get("ValueError")?,
                    s.get("KeyError")?,
                    s.get("TypeError")?,
                    s.get("IndexError")?,
                    s.get("OverflowError")?,
                ])?,
            ) =>
        {
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "info",
                    vec![v("Не удалось получить локальный план команды")],
                )?;
                Ok(Flow::Return(none()))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}
