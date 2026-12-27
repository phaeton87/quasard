use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    match name {
        "voice_repairs.local_transcript" => finish(handle_local_transcript(s)),
        "voice_repairs.media_reply" => finish(handle_media_reply(s)),
        "voice_repairs.corrected_interval" => finish(handle_corrected_interval(s)),
        "voice_repairs._only_interval" => finish(handle_only_interval(s)),
        "voice_repairs._reminder_reply" => finish(handle_reminder_reply(s)),
        "voice_repairs.timer_reply" => finish(handle_timer_reply(s)),
        _ => Err(unknown(name)),
    }
}

// Narrow GigaAM confusions, before command parsing. Never edit a title or a longer sentence.
fn handle_local_transcript(s: Scope) -> Body {
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("роботы на зарядку[.!]?"),
                s.get("text")?,
                s.get("re")?.attr("I")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(v("Робота на зарядку")));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("фильм «продолжай» с того же места[.!]?"),
                s.get("text")?,
                s.get("re")?.attr("I")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(v("Фильм продолжай с того же места")));
    }
    if s.get("re")?
        .m(
            "match",
            vec![v("засей "), s.get("text")?, s.get("re")?.attr("I")?],
        )?
        .truth()?
    {
        s.set(
            "timer_request",
            s.import("spoken_time", 1, "timer_request")?,
        )?;
        s.set(
            "candidate",
            op(
                "add",
                vec![
                    v("Засеки"),
                    s.get("text")?.at(slice(v(5i64), none(), none())?)?,
                ],
            )?,
        )?;

        if s.get("timer_request")?
            .call(vec![s.get("candidate")?])?
            .truth()?
        {
            return Ok(Flow::Return(s.get("candidate")?));
        }
    }
    Ok(Flow::Return(s.get("text")?))
}

// Resolve one explicit choice. Player controls list music first, title choices video first.
fn handle_media_reply(s: Scope) -> Body {
    if s.get("re")?
        .m("search", vec![v("[«»\\\"]"), s.get("text")?])?
        .truth()?
    {
        return Ok(Flow::Return(v("")));
    }
    s.set(
        "t",
        s.get("normal")?
            .call(vec![s.get("text")?])?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    if set(vec![
        v("нет"),
        v("не надо"),
        v("отбой"),
        v("ничего"),
        v("передумал"),
        v("передумала"),
        v("ни то ни другое"),
        v("отмена"),
        v("не включай"),
    ])?
    .has(s.get("t")?)?
    {
        return Ok(Flow::Return(v("cancel")));
    }
    s.set(
        "t",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:нет )?(?:я (?:имела? в виду|про)|давай(?: лучше)?|лучше|выбираю) "),
                v(""),
                s.get("t")?,
            ],
        )?,
    )?;

    if set(vec![v("первый вариант"), v("второй вариант")])?.has(s.get("t")?)?
    {
        return Ok(Flow::Return({
            if op(
                "eq",
                vec![
                    op("eq", vec![s.get("t")?, v("первый вариант")])?,
                    s.get("players")?,
                ],
            )?
            .truth()?
            {
                v("music")
            } else {
                v("video")
            }
        }));
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:не (?:музыку|песню|трек) а )?(?:фильм|видео|сериал|кино|эмби|телевизор|телик|тв|на телевизоре)"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(v("video")));

}
    if s.get("re")?.m("fullmatch",vec![v("(?:не (?:фильм|видео|кино|сериал|телевизор|тв) а )?(?:музыка|музыку|песню|трек|згпд|на колонке)"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(v("music")));

}
    Ok(Flow::Return(v("")))
}

fn handle_corrected_interval(s: Scope) -> Body {
    s.set("words", s.get("words")?.m("removeprefix", vec![v("на ")])?)?;

    if set(vec![
        v("полчаса"),
        v("полминуты"),
        v("полторы минуты"),
        v("полтора часа"),
        v("час с четвертью"),
        v("минуту"),
        v("секунду"),
        v("час"),
    ])?
    .has(s.get("words")?)?
    {
        return Ok(Flow::Return(s.get("words")?));
    }
    if ((s.get("words")?.has(v("с половиной"))? || s.get("words")?.has(v("четверть часа"))?)
        && s.get("_only_interval")?
            .call(vec![op("add", vec![v("на "), s.get("words")?])?])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("words")?));
    }
    s.set("unit", s.get("_UNIT")?.m("search", vec![s.get("words")?])?)?;

    s.set("number", {
        if s.get("unit")?.truth()? {
            s.get("words")?
                .at(slice(none(), s.get("unit")?.m("start", vec![])?, none())?)?
                .m("strip", vec![])?
        } else {
            s.get("words")?
        }
    })?;

    if !(s.get("unit")?.truth()?) {
        s.set(
            "unit",
            s.get("_UNIT")?.m("search", vec![s.get("previous")?])?,
        )?;
    }
    if (s.get("unit")?.truth()?
        && s.get("_NUMBER")?
            .m("fullmatch", vec![s.get("number")?])?
            .truth()?)
    {
        s.set(
            "value",
            op(
                "add",
                vec![
                    op(
                        "add",
                        vec![
                            s.get("spoken_numbers")?.call(vec![s.get("number")?])?,
                            v(" "),
                        ],
                    )?,
                    s.get("unit")?.at(v(1i64))?,
                ],
            )?,
        )?;

        if s.get("duration")?.call(vec![s.get("value")?])?.truth()? {
            return Ok(Flow::Return(s.get("value")?));
        }
    }
    Ok(Flow::Return(none()))
}

fn handle_only_interval(s: Scope) -> Body {
    {
        let [part0, part1] = s
            .get("interval_from")?
            .call(vec![s.get("phrase")?])?
            .unpack()?;
        s.set("seconds", part0)?;
        s.set("rest", part1)?;
    }
    return Ok(Flow::Return(s.get("bool")?.call(vec![{
        let value = s.get("seconds")?;
        if !value.truth()? {
            value
        } else {
            v(!(s.get("rest")?.m("strip", vec![])?.truth()?))
        }
    }])?));
    Ok(Flow::Next)
}

// Replace the time when the new value is explicit. Keep a single dictated subject.
fn handle_reminder_reply(s: Scope) -> Body {
    if s.bind(
        "first",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(через .+?) напомни(?: мне)?( .+)?"), s.get("text")?],
        )?,
    )?
    .truth()?
    {
        if !(s
            .get("_only_interval")?
            .call(vec![s.get("first")?.at(v(1i64))?])?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("intent")?));
        }
        s.set(
            "text",
            op(
                "add",
                vec![
                    op("add", vec![v("напомни "), s.get("first")?.at(v(1i64))?])?,
                    {
                        let value = s.get("first")?.at(v(2i64))?;
                        if value.truth()? { value } else { v("") }
                    },
                ],
            )?,
        )?;

        s.set("intent", s.get("VoiceIntent")?.call(vec![s.get("text")?])?)?;
    }
    if !(s
        .bind(
            "match",
            s.get("re")?.m(
                "fullmatch",
                vec![v("напомни(?: мне)? (через .+)"), s.get("text")?],
            )?,
        )?
        .truth()?)
    {
        return Ok(Flow::Return(s.get("intent")?));
    }
    s.set("body", s.get("match")?.at(v(1i64))?)?;

    if s.get("_CANCEL")?
        .m("search", vec![s.get("body")?])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("VoiceIntent")?.kw(
            vec![s.get("intent")?.attr("text")?],
            vec![("declined", v(true))],
        )?));
    }
    s.set(
        "repair",
        s.get("_REPAIR")?.m("search", vec![s.get("body")?])?,
    )?;

    if !(s.get("repair")?.truth()?) {
        return Ok(Flow::Return(s.get("intent")?));
    }
    {
        let [part0, part1] = s
            .get("interval_from")?
            .call(vec![
                s.get("body")?
                    .at(slice(none(), s.get("repair")?.m("start", vec![])?, none())?)?
                    .m("removesuffix", vec![v(" хотя")])?,
            ])?
            .unpack()?;
        s.set("seconds", part0)?;
        s.set("subject", part1)?;
    }
    s.set("subject", s.get("subject")?.m("strip", vec![])?)?;

    s.set(
        "new",
        s.get("body")?
            .at(slice(s.get("repair")?.m("end", vec![])?, none(), none())?)?,
    )?;

    if (!(s.get("seconds")?.truth()?)
        || (s.get("subject")?.truth()?
            && !(s.get("new")?.m("startswith", vec![v("через ")])?.truth()?)))
    {
        return Ok(Flow::Return(s.get("intent")?));
    }
    if (!tuple(vec![v("либо"), v("или")])?.has(
        s.get("repair")?
            .at(v(0i64))?
            .m("strip", vec![])?
            .m("split", vec![])?
            .at(v(0i64))?,
    )? && s.get("new")?.m("startswith", vec![v("через ")])?.truth()?
        && s.get("interval_from")?
            .call(vec![s.get("new")?])?
            .at(v(0i64))?
            .truth()?
        && !(s
            .get("_REPAIR")?
            .m("search", vec![s.get("new")?])?
            .truth()?))
    {
        if (!(s.get("subject")?.truth()?)
            || s.get("_only_interval")?
                .call(vec![s.get("new")?])?
                .truth()?)
        {
            return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![op("add", vec![v("напомни "), s.get("new")?])?, v(" ")],
                            )?,
                            s.get("subject")?,
                        ],
                    )?
                    .m("strip", vec![])?,
                ])?));
        }
    }
    // A missing replacement must not leave the original deadline active.
    return Ok(Flow::Return(s.get("VoiceIntent")?.kw(
        vec![s.get("intent")?.attr("text")?],
        vec![("declined", v(true))],
    )?));
    Ok(Flow::Next)
}

// A missing interval requests clarification. Never keep a retracted first value.
fn handle_timer_reply(s: Scope) -> Body {
    if (s.get("intent")?.attr("declined")?.truth()?
        || s.get("intent")?.attr("multiple_actions")?.truth()?)
    {
        return Ok(Flow::Return(s.get("intent")?));
    }
    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("[,!?…]+|(?<!\\d)\\.|\\.(?!\\d)"),
                v(" "),
                s.get("intent")?
                    .attr("text")?
                    .m("lower", vec![])?
                    .m("replace", vec![v("ё"), v("е")])?,
            ],
        )?,
    )?;

    s.set(
        "text",
        v(" ")
            .m("join", vec![s.get("text")?.m("split", vec![])?])?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    if s.get("re")?
        .m(
            "match",
            vec![v("^(?:минут|часов|часа|секунд) через "), s.get("text")?],
        )?
        .truth()?
    {
        s.set("text", s.get("interval_words")?.call(vec![s.get("text")?])?)?;
    }
    if (s
        .get("text")?
        .m("startswith", vec![tuple(vec![v("через "), v("напомни ")])?])?
        .truth()?
        && !(s
            .get("re")?
            .m("search", vec![v("[«»\"]"), s.get("text")?])?
            .truth()?))
    {
        return Ok(Flow::Return(
            s.get("_reminder_reply")?
                .call(vec![s.get("intent")?, s.get("text")?])?,
        ));
    }
    if s.bind("day_first", s.get("re")?.m("fullmatch",vec![v("(сегодня|завтра|послезавтра) (?:разбуди(?:шь)?(?: меня)?|(?:поставь|заведи|установи) будильник) (.+)"),s.get("text")?])?)?.truth()?{
s.set("text", combine(vec![format_field(s.get("day_first")?.at(v(1i64))?,"",v(""))?,v(" "),format_field(s.get("day_first")?.at(v(2i64))?,"",v(""))?,v(" разбуди")])?)?;


}
    s.set(
        "alarm",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(.+?) (?:разбуди(?:шь)?(?: меня)?|(?:поставь|заведи|установи) будильник)"),
                s.get("text")?,
            ],
        )?,
    )?;

    if s.get("alarm")?.truth()? {
        {
            let [part0, part1, part2] = s
                .get("when")?
                .call(vec![s.get("alarm")?.at(v(1i64))?])?
                .unpack()?;
            s.set("due", part0)?;
            s.set("_", part1)?;
            s.set("rest", part2)?;
        }
        if (s.get("due")?.truth()? && !(s.get("rest")?.truth()?)) {
            return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op(
                "add",
                vec![v("разбуди "), s.get("alarm")?.at(v(1i64))?],
            )?])?));
        }
    }
    s.set("inverted", s.get("re")?.m("fullmatch",vec![v("((?:(?:минут|часов|секунд) )?на .+?) (?:таймер(?: (?:поставь|установи))?|(?:поставь|установи) таймер)"),s.get("text")?])?)?;

    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(?:(?:включи|запусти|поставь) )?обратный отсчет"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("VoiceIntent")?.call(vec![v("поставь таймер")])?,
        ));
    }
    s.set("elapsed", s.get("re")?.m("fullmatch",vec![v("(?:слушай )?(?:(?:засеки|отсчитай)(?:-ка)?|(?:включи|запусти|поставь) обратный отсчет)(?: мне)? (?:на )?(.+)"),s.get("text")?])?)?;

    if (s.get("inverted")?.truth()? || s.get("elapsed")?.truth()?) {
        s.set("interval", {
            if s.get("inverted")?.truth()? {
                s.get("inverted")?.at(v(1i64))?
            } else {
                op("add", vec![v("на "), s.get("elapsed")?.at(v(1i64))?])?
            }
        })?;

        if s.bind(
            "backwards",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("(?:на )?(минут|часов|секунд) (?:на )?(.+)"),
                    s.get("interval")?,
                ],
            )?,
        )?
        .truth()?
        {
            s.set(
                "interval",
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                op("add", vec![v("на "), s.get("backwards")?.at(v(2i64))?])?,
                                v(" "),
                            ],
                        )?,
                        s.get("backwards")?.at(v(1i64))?,
                    ],
                )?,
            )?;
        }
        if s.get("_only_interval")?
            .call(vec![s.get("interval")?])?
            .truth()?
        {
            return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op(
                "add",
                vec![v("поставь таймер "), s.get("interval")?],
            )?])?));
        }
        if (s.get("elapsed")?.truth()? && s.get("text")?.has(v("обратный отсчет"))?) {
            return Ok(Flow::Return(none()));
        }
    }
    // A complete replacement is a new task. A bare duration needs a current offer.
    s.set("answer", s.get("time_answer")?.call(vec![s.get("text")?])?)?;

    if (op("ne", vec![s.get("answer")?, s.get("text")?])?.truth()?
        && !(s
            .get("intent")?
            .attr("text")?
            .m("rstrip", vec![])?
            .m("endswith", vec![v("?")])?
            .truth()?))
    {
        s.set(
            "replacement",
            s.get("_TIMER")?.m("fullmatch", vec![s.get("answer")?])?,
        )?;

        if (s.get("replacement")?.truth()?
            && s.get("_only_interval")?
                .call(vec![s.get("replacement")?.at(v(1i64))?])?
                .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?.call(vec![s.get("answer")?])?,
            ));
        }
    }
    s.set(
        "match",
        s.get("_TIMER")?.m("fullmatch", vec![s.get("text")?])?,
    )?;

    if !(s.get("match")?.truth()?) {
        if (s.get("awaiting")?.truth()?
            && !(s
                .get("intent")?
                .attr("text")?
                .m("rstrip", vec![])?
                .m("endswith", vec![v("?")])?
                .truth()?))
        {
            s.set("text", s.get("answer")?)?;

            if set(vec![
                v("отмена"),
                v("нет"),
                v("не надо"),
                v("отбой"),
                v("не ставь"),
            ])?
            .has(s.get("text")?)?
            {
                return Ok(Flow::Return(s.get("VoiceIntent")?.kw(
                    vec![s.get("intent")?.attr("text")?],
                    vec![("declined", v(true))],
                )?));
            }
            s.set(
                "reply",
                s.get("interval_words")?.call(vec![s.get("text")?])?,
            )?;

            s.set("interval", {
                if s.get("reply")?
                    .m("startswith", vec![tuple(vec![v("на "), v("через ")])?])?
                    .truth()?
                {
                    s.get("reply")?
                } else {
                    op("add", vec![v("на "), s.get("reply")?])?
                }
            })?;

            if s.get("_only_interval")?
                .call(vec![s.get("interval")?])?
                .truth()?
            {
                return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op(
                    "add",
                    vec![v("поставь таймер "), s.get("interval")?],
                )?])?));
            }
        }
        return Ok(Flow::Return(s.get("intent")?));
    }
    s.set("body", s.get("match")?.at(v(1i64))?)?;

    if s.get("re")?
        .m(
            "search",
            vec![v("\\b(?:названием|называется)\\b|[«»\\\"]"), s.get("body")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("intent")?));
    }
    if s.get("_CANCEL")?
        .m("search", vec![s.get("body")?])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("VoiceIntent")?.kw(
            vec![s.get("intent")?.attr("text")?],
            vec![("declined", v(true))],
        )?));
    }
    if (s
        .get("ambiguous_duration")?
        .call(vec![s.get("body")?])?
        .truth()?
        || s.get("re")?
            .m("search", vec![v("\\bна .+ через\\b"), s.get("body")?])?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if s.bind(
        "backwards",
        s.get("_BACKWARDS")?.m("fullmatch", vec![s.get("body")?])?,
    )?
    .truth()?
    {
        s.set(
            "value",
            s.get("corrected_interval")?.call(vec![op(
                "add",
                vec![
                    op("add", vec![s.get("backwards")?.at(v(2i64))?, v(" ")])?,
                    s.get("backwards")?.at(v(1i64))?,
                ],
            )?])?,
        )?;
    } else {
        if s.get("body")?.m("startswith", vec![v("не на ")])?.truth()? {
            {
                let [part0, part1, part2] = s
                    .get("body")?
                    .at(slice(v(3i64), none(), none())?)?
                    .m("partition", vec![v(" а ")])?
                    .unpack()?;
                s.set("old", part0)?;
                s.set("_", part1)?;
                s.set("new", part2)?;
            }
            s.set(
                "value",
                s.get("corrected_interval")?
                    .call(vec![s.get("new")?, s.get("old")?])?,
            )?;
        } else {
            if s.bind(
                "repair",
                s.get("_REPAIR")?.m("search", vec![s.get("body")?])?,
            )?
            .truth()?
            {
                s.set(
                    "old",
                    s.get("body")?.at(slice(
                        none(),
                        s.get("repair")?.m("start", vec![])?,
                        none(),
                    )?)?,
                )?;

                if !(s.get("old")?.m("startswith", vec![v("на ")])?.truth()?
                    || s.get("corrected_interval")?
                        .call(vec![s.get("old")?])?
                        .truth()?)
                {
                    return Ok(Flow::Return(s.get("intent")?));
                }
                if set(vec![v("или"), v("либо")])?.has(
                    s.get("repair")?
                        .at(v(0i64))?
                        .m("strip", vec![])?
                        .m("split", vec![])?
                        .at(v(0i64))?,
                )? {
                    return Ok(Flow::Return(none()));
                }
                s.set(
                    "value",
                    s.get("corrected_interval")?.call(vec![
                        s.get("body")?.at(slice(
                            s.get("repair")?.m("end", vec![])?,
                            none(),
                            none(),
                        )?)?,
                        s.get("old")?.m("removesuffix", vec![v(" хотя")])?,
                    ])?,
                )?;
            } else {
                return Ok(Flow::Return(s.get("intent")?));
            }
        }
    }
    return Ok(Flow::Return({
        if s.get("value")?.truth()? {
            s.get("VoiceIntent")?.call(vec![op(
                "add",
                vec![v("поставь таймер на "), s.get("value")?],
            )?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}
