use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "assistant_time.normal" => finish(handle_normal(s)),
        "assistant_time._clock_words_past" => finish(handle_clock_words_past(s)),
        "assistant_time._clock_words_before" => finish(handle_clock_words_before(s)),
        "assistant_time._clock_words_callback" => finish(handle_clock_words_callback(s)),
        "assistant_time._clock_words_callback_2" => finish(handle_clock_words_callback_2(s)),
        "assistant_time._clock_words" => finish(handle_clock_words(s)),
        "assistant_time.ambiguous_duration" => finish(handle_ambiguous_duration(s)),
        "assistant_time.interval_words_invert" => finish(handle_interval_words_invert(s)),
        "assistant_time.interval_words" => finish(handle_interval_words(s)),
        "assistant_time.time_answer" => finish(handle_time_answer(s)),
        "assistant_time._duration_words" => finish(handle_duration_words(s)),
        "assistant_time.duration_callback_3" => finish(handle_duration_callback_3(s)),
        "assistant_time.duration" => finish(handle_duration(s)),
        "assistant_time.interval_from" => finish(handle_interval_from(s)),
        "assistant_time.when_callback_4" => finish(handle_when_callback_4(s)),
        "assistant_time.when" => finish(handle_when(s)),
        "assistant_time.say_duration" => finish(handle_say_duration(s)),
        "assistant_time.say_due" => finish(handle_say_due(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_normal(s: Scope) -> Body {
    s.set(
        "text",
        s.get("text")?
            .m("lower", vec![])?
            .m("replace", vec![v("ё"), v("е")])?,
    )?;

    s.set(
        "text",
        s.get("re")?
            .m("sub", vec![v("[!?«»\\\";]"), v(""), s.get("text")?])?,
    )?;

    return Ok(Flow::Return(v(" ").m(
        "join",
        vec![s.get("text")?.m("strip",vec![v(" .,")])?.m("split",vec![])?],
    )?));
    Ok(Flow::Next)
}

fn handle_clock_words_past(s: Scope) -> Body {
    s.set("minute", {
        if s.get("m")?.at(v(1i64))?.truth()? {
            {
                if s.get("m")?.at(v(1i64))?.m("isdigit", vec![])?.truth()? {
                    s.get("int")?.call(vec![s.get("m")?.at(v(1i64))?])?
                } else {
                    s.get("_PAST")?.at(s.get("m")?.at(v(1i64))?)?
                }
            }
        } else {
            {
                if s.get("m")?.at(v(0i64))?.has(v("четверть"))? {
                    v(15i64)
                } else {
                    v(30i64)
                }
            }
        }
    })?;

    return Ok(Flow::Return(combine(vec![
        v("в "),
        format_field(
            s.get("_HALF_PAST")?.at(s.get("m")?.at(v(2i64))?)?,
            "",
            v(""),
        )?,
        v(":"),
        format_field(s.get("minute")?, "", combine(vec![v("02d")])?)?,
    ])?));
    Ok(Flow::Next)
}

fn handle_clock_words_before(s: Scope) -> Body {
    s.set("minutes", {
        if s.get("m")?.at(v(1i64))?.m("isdigit", vec![])?.truth()? {
            s.get("int")?.call(vec![s.get("m")?.at(v(1i64))?])?
        } else {
            s.get("_TO_HOUR")?.at(s.get("m")?.at(v(1i64))?)?
        }
    })?;

    s.set("hour", {
        if s.get("m")?.at(v(2i64))?.m("isdigit", vec![])?.truth()? {
            s.get("int")?.call(vec![s.get("m")?.at(v(2i64))?])?
        } else {
            s.get("_HOURS")?.at(s.get("m")?.at(v(2i64))?)?
        }
    })?;

    return Ok(Flow::Return(combine(vec![
        v("в "),
        format_field(
            {
                let value = op("sub", vec![s.get("hour")?, v(1i64)])?;
                if value.truth()? { value } else { v(12i64) }
            },
            "",
            v(""),
        )?,
        v(":"),
        format_field(
            op("sub", vec![v(60i64), s.get("minutes")?])?,
            "",
            combine(vec![v("02d")])?,
        )?,
    ])?));
    Ok(Flow::Next)
}

fn handle_clock_words_callback(s: Scope) -> Body {
    return Ok(Flow::Return(combine(vec![
        format_field(s.get("m")?.at(v(1i64))?, "", v(""))?,
        v(" "),
        format_field(
            s.get("_HOUR_WORDS")?.at(s.get("m")?.at(v(2i64))?)?,
            "",
            v(""),
        )?,
        v(":"),
        format_field(
            s.get("_ZERO_MINUTES")?.at(s.get("m")?.at(v(3i64))?)?,
            "",
            combine(vec![v("02d")])?,
        )?,
    ])?));
    Ok(Flow::Next)
}

fn handle_clock_words_callback_2(s: Scope) -> Body {
    return Ok(Flow::Return(combine(vec![
        format_field(s.get("m")?.at(v(1i64))?, "", v(""))?,
        v(" "),
        format_field(
            s.get("_HOUR_WORDS")?.at(s.get("m")?.at(v(2i64))?)?,
            "",
            v(""),
        )?,
        v(":"),
        format_field(
            s.get("_MINUTE_WORDS")?.at(s.get("m")?.at(v(3i64))?)?,
            "",
            combine(vec![v("02d")])?,
        )?,
    ])?));
    Ok(Flow::Next)
}

// Recognize the reference hour before looking for a duration or adding number words.
fn handle_clock_words(s: Scope) -> Body {
    s.set(
        "past",
        s.get("_make__clock_words_past")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "before",
        s.get("_make__clock_words_before")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\bна (завтра|сегодня|послезавтра)\\b"),
                v("\\1"),
                s.get("n")?,
            ],
        )?,
    )?;

    s.set(
        "n",
        s.get("_BEFORE_CLOCK")?
            .m("sub", vec![s.get("before")?, s.get("n")?])?,
    )?;

    s.set(
        "n",
        s.get("_PAST_CLOCK")?
            .m("sub", vec![s.get("past")?, s.get("n")?])?,
    )?;

    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("\\bк (?=(?:\\d|"),
                                v("|").m("join", vec![s.get("_HOUR_WORDS")?])?,
                            ],
                        )?,
                        v(")\\b)"),
                    ],
                )?,
                v("в "),
                s.get("n")?,
            ],
        )?,
    )?;

    s.set(
        "n",
        s.get("_CLOCK_ZERO")?.m(
            "sub",
            vec![
                s.get("_make__clock_words_callback")?
                    .call(vec![s.captures()?])?,
                s.get("n")?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(s.get("_CLOCK_SPOKEN")?.m(
        "sub",
        vec![s.get("_make__clock_words_callback_2")?.call(vec![s.captures()?])?,s.get("n")?],
    )?));
    Ok(Flow::Next)
}

fn handle_ambiguous_duration(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("bool")?.call(
        vec![s.get("_RANGE")?.m("search",vec![s.get("normal")?.call(vec![s.get("text")?])?])?],
    )?));
    Ok(Flow::Next)
}

fn handle_interval_words_invert(s: Scope) -> Body {
    {
        let [part0, part1, part2, part3] = s.get("m")?.m("groups", vec![])?.unpack()?;
        s.set("units", part0)?;
        s.set("prep", part1)?;
        s.set("tens", part2)?;
        s.set("ones", part3)?;
    }
    if (s.get("ones")?.truth()?
        && !tuple(vec![
            v("двадцать"),
            v("тридцать"),
            v("сорок"),
            v("пятьдесят"),
            v("шестьдесят"),
        ])?
        .has(s.get("tens")?)?)
    {
        return Ok(Flow::Return(s.get("m")?.at(v(0i64))?));
    }
    return Ok(Flow::Return(combine(vec![
        format_field(s.get("prep")?, "", v(""))?,
        v(" "),
        format_field(s.get("tens")?, "", v(""))?,
        format_field(
            {
                if s.get("ones")?.truth()? {
                    op("add", vec![v(" "), s.get("ones")?])?
                } else {
                    v("")
                }
            },
            "",
            v(""),
        )?,
        v(" "),
        format_field(s.get("units")?, "", v(""))?,
    ])?));
    Ok(Flow::Next)
}

// Keep the original subject and punctuation around a spoken interval.
fn handle_interval_words(s: Scope) -> Body {
    s.set(
        "invert",
        s.get("_make_interval_words_invert")?
            .call(vec![s.captures()?])?,
    )?;
    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(минут|секунд)(?:оч)?к[уа]\\b"),
                v("\\1у"),
                s.get("text")?,
            ],
        )?,
    )?;

    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(минут|секунд)(?:(?:оч)?к[ие]|очек|ок)\\b"),
                v("\\1"),
                s.get("n")?,
            ],
        )?,
    )?;

    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![v("\\bпол ?часика\\b"), v("полчаса"), s.get("n")?],
        )?,
    )?;

    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![v("\\bчасик(?:а|ов)?\\b"), v("час"), s.get("n")?],
        )?,
    )?;

    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(?:пару|пара) (минут|секунд|часов|минуту|секунду|час)\\b"),
                v("2 \\1"),
                s.get("n")?,
            ],
        )?,
    )?;

    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![v("\\bтри четверти часа\\b"), v("45 минут"), s.get("n")?],
        )?,
    )?;

    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![v("\\bтреть часа\\b"), v("20 минут"), s.get("n")?],
        )?,
    )?;

    return Ok(Flow::Return(
        s.get("_INVERTED")?
            .m("sub", vec![s.get("invert")?, s.get("n")?])?,
    ));
    Ok(Flow::Next)
}

// Conversational lead-ins only on an expected time or a complete new timer.
fn handle_time_answer(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("re")?.m(
        "sub",
        vec![
            v("^(?:(?:ну|тогда|давай|лучше|пожалуй|пожалуйста)[, ]+)+"),
            v(""),
            s.get("text")?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_duration_words(s: Scope) -> Body {
    s.set(
        "text",
        s.get("interval_words")?
            .call(vec![s.get("normal")?.call(vec![s.get("text")?])?])?,
    )?;

    s.set(
        "text",
        s.get("re")?
            .m(
                "sub",
                vec![
                    v("\\bполторы минут(?:ы)?\\b"),
                    v("90 секунд"),
                    s.get("text")?,
                ],
            )?
            .m("replace", vec![v("полтора часа"), v("90 минут")])?,
    )?;

    s.set(
        "text",
        s.get("text")?
            .m("replace", vec![v("полчаса"), v("30 минут")])?
            .m("replace", vec![v("полминуты"), v("30 секунд")])?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(час(?:а|ов)?) с четвертью\\b"),
                v("\\1 15 минут"),
                s.get("text")?,
            ],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![v("\\bчетверть часа\\b"), v("15 минут"), s.get("text")?],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                op(
                    "add",
                    vec![
                        op("add", vec![v("\\b(\\d+|"), s.get("_SMALL")?])?,
                        v(") (минут[ыуа]?|секунд[ыуа]?|час(?:а|ов)?) с половиной\\b"),
                    ],
                )?,
                v("\\1 с половиной \\2"),
                s.get("text")?,
            ],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(минуту|секунду|час) с половиной\\b"),
                v("1.5 \\1"),
                s.get("text")?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(s.get("re")?.m(
        "sub",
        vec![
            v("\\b(\\d+) с половиной (?=(?:час(?:а|ов)?|минут[ыау]?|секунд[ыау]?)\\b)"),
            v("\\1.5 "),
            s.get("spoken_numbers")?.call(vec![s.get("text")?])?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_duration_callback_3(s: Scope) -> Body {
    return Ok(Flow::Return({
        if s.get("re")?
            .m(
                "search",
                vec![
                    v("\\d\\s*$"),
                    s.get("n")?
                        .at(slice(none(), s.get("m")?.m("start", vec![])?, none())?)?,
                ],
            )?
            .truth()?
        {
            s.get("m")?.at(v(0i64))?
        } else {
            op("add", vec![v("1 "), s.get("m")?.at(v(0i64))?])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_duration(s: Scope) -> Body {
    if s.get("ambiguous_duration")?
        .call(vec![s.get("text")?])?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set("n", s.get("_duration_words")?.call(vec![s.get("text")?])?)?;

    if s.get("core")?.truth()? {
        return Ok(Flow::Return(
            s.get("core")?.m("duration", vec![s.get("n")?])?,
        ));
    }
    if s.get("re")?
        .m("search", vec![v("\\bминус \\d|[-−]\\s*\\d"), s.get("n")?])?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![
                v("(?<!\\w)(?:минуту|час|секунду|день)(?!\\w)"),
                s.get("_make_duration_callback_3")?
                    .call(vec![s.captures()?])?,
                s.get("n")?,
            ],
        )?,
    )?;

    s.set(
        "matches",
        s.get("list")?
            .call(vec![s.get("DURATION")?.m("finditer", vec![s.get("n")?])?])?,
    )?;

    if !(s.get("matches")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "seconds",
        s.get("sum")?.call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("matches")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("m", item?)?;
                    io.emit(op(
                        "mul",
                        vec![
                            s.get("float")?.call(vec![
                                s.get("m")?.at(v("n"))?.m("replace", vec![v(","), v(".")])?,
                            ])?,
                            {
                                if s.get("m")?
                                    .at(v("u"))?
                                    .m("startswith", vec![tuple(vec![v("дн"), v("ден")])?])?
                                    .truth()?
                                {
                                    v(86400i64)
                                } else {
                                    {
                                        if s.get("m")?
                                            .at(v("u"))?
                                            .m("startswith", vec![v("час")])?
                                            .truth()?
                                        {
                                            v(3600i64)
                                        } else {
                                            {
                                                if s.get("m")?
                                                    .at(v("u"))?
                                                    .m("startswith", vec![v("мин")])?
                                                    .truth()?
                                                {
                                                    v(60i64)
                                                } else {
                                                    v(1i64)
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                        ],
                    )?)
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?,
    )?;

    return Ok(Flow::Return({
        if {
            let left = v(0i64);
            let right = s.get("seconds")?;
            if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = op("mul", vec![v(366i64), v(86400i64)])?;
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
            s.get("seconds")?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

// Только непрерывный интервал после «через/на», не числа из названия задания.
fn handle_interval_from(s: Scope) -> Body {
    if s.get("ambiguous_duration")?
        .call(vec![s.get("text")?])?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![
            none(),
            s.get("normal")?.call(vec![s.get("text")?])?,
        ])?));
    }
    s.set("n", s.get("_duration_words")?.call(vec![s.get("text")?])?)?;

    if s.get("core")?.truth()? {
        return Ok(Flow::Return(
            s.get("core")?.m("interval", vec![s.get("n")?])?,
        ));
    }
    s.set(
        "pattern",
        op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        v("\\b(?:через|на)\\s+((?:(?:\\d+(?:[.,]\\d+)?\\s*)?"),
                        s.get("UNITS")?,
                    ],
                )?,
                v("\\b(?:\\s+и\\s+|\\s+)?)+)"),
            ],
        )?,
    )?;

    s.set(
        "m",
        s.get("re")?
            .m("search", vec![s.get("pattern")?, s.get("n")?])?,
    )?;

    return Ok(Flow::Return({
        if s.get("m")?.truth()? {
            tuple(vec![
                s.get("duration")?.call(vec![s.get("m")?.at(v(1i64))?])?,
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                s.get("n")?.at(slice(
                                    none(),
                                    s.get("m")?.m("start", vec![])?,
                                    none(),
                                )?)?,
                                v(" "),
                            ],
                        )?,
                        s.get("n")?
                            .at(slice(s.get("m")?.m("end", vec![])?, none(), none())?)?,
                    ],
                )?,
            ])?
        } else {
            tuple(vec![none(), s.get("n")?])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_when_callback_4(s: Scope) -> Body {
    return Ok(Flow::Return(combine(vec![
        v("в "),
        format_field(s.get("m")?.at(v(2i64))?, "", v(""))?,
        v(" "),
        format_field(s.get("_DAY_PART")?.at(s.get("m")?.at(v(1i64))?)?, "", v(""))?,
    ])?));
    Ok(Flow::Next)
}

// Возвращает due, recurrence, текст без времени. None требует уточнения.
fn handle_when(s: Scope) -> Body {
    s.set("now", {
        if s.get("now")?.is(none()) {
            s.get("datetime")?
                .m("now", vec![s.get("ZoneInfo")?.call(vec![s.get("tz")?])?])?
        } else {
            s.get("datetime")?.m(
                "fromtimestamp",
                vec![s.get("now")?, s.get("ZoneInfo")?.call(vec![s.get("tz")?])?],
            )?
        }
    })?;

    s.set(
        "text",
        s.get("_clock_words")?
            .call(vec![s.get("normal")?.call(vec![s.get("text")?])?])?,
    )?;

    if (s
        .get("_RANGE")?
        .m("search", vec![s.get("text")?])?
        .truth()?
        || s.get("re")?
            .m(
                "search",
                vec![
                    v("\\bминус \\d|[-−]\\s*\\d"),
                    s.get("_duration_words")?.call(vec![s.get("text")?])?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(tuple(vec![
            none(),
            dict(vec![])?,
            s.get("normal")?.call(vec![s.get("text")?])?,
        ])?));
    }
    {
        let [part0, part1] = s
            .get("interval_from")?
            .call(vec![s.get("text")?])?
            .unpack()?;
        s.set("sec", part0)?;
        s.set("rest", part1)?;
    }
    if s.get("sec")?.truth()? {
        return Ok(Flow::Return(tuple(vec![
            op(
                "add",
                vec![s.get("now")?.m("timestamp", vec![])?, s.get("sec")?],
            )?,
            dict(vec![])?,
            s.get("normal")?.call(vec![s.get("rest")?])?,
        ])?));
    }
    s.set(
        "n",
        s.get("_LEADING_PART")?.m(
            "sub",
            vec![
                s.get("_make_when_callback_4")?.call(vec![s.captures()?])?,
                s.get("spoken_numbers")?.call(vec![s.get("text")?])?,
            ],
        )?,
    )?;

    s.set(
        "n",
        s.get("n")?
            .m("replace", vec![v("в полдень"), v("в 12:00")])?
            .m("replace", vec![v("в полночь"), v("в 0:00")])?,
    )?;

    if (s.get("n")?.has(v("таймер"))? && !s.get("n")?.has(v("через"))?) {
        s.set("n", s.get("_duration_words")?.call(vec![s.get("n")?])?)?;

        // A partial duration ("на три", "на три с ...") is not a request for 03:00.
        // Keep clock expressions such as "на 08:15" and "на семь вечера".
        s.set(
            "partial",
            s.get("re")?.m(
                "search",
                vec![
                    v("\\bна \\d+\\b(?!:\\d{2}\\b| (?:утра|вечера|дня|ночи)\\b)"),
                    s.get("n")?,
                ],
            )?,
        )?;

        if (s.get("partial")?.truth()? && s.get("re")?.m("match",vec![v("^(?:(?:поставь|запусти|включи|установи|заведи|создай) (?:мне )?)?таймер\\b"),s.get("n")?])?.truth()?){
return Ok(Flow::Return(tuple(vec![none(),dict(vec![])?,s.get("normal")?.call(vec![s.get("n")?.at(slice(none(),s.get("partial")?.m("start",vec![])?,none())?)?])?])?));

}
        s.set(
            "parts",
            s.get("list")?
                .call(vec![s.get("DURATION")?.m("finditer", vec![s.get("n")?])?])?,
        )?;

        if s.get("parts")?.truth()? {
            s.set(
                "seconds",
                s.get("duration")?.call(vec![v(" ").m(
                    "join",
                    vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("parts")?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("p", item?)?;
                                io.emit(s.get("p")?.at(v(0i64))?).await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }],
                )?])?,
            )?;

            if s.get("seconds")?.truth()? {
                s.set(
                    "rest",
                    s.get("DURATION")?.m("sub", vec![v(""), s.get("n")?])?,
                )?;

                return Ok(Flow::Return(tuple(vec![
                    op(
                        "add",
                        vec![s.get("now")?.m("timestamp", vec![])?, s.get("seconds")?],
                    )?,
                    dict(vec![])?,
                    s.get("normal")?.call(vec![s.get("rest")?])?,
                ])?));
            }
        }
    }
    if s.get("_calendar")?.truth()? {
        {
            let [part0, part1, part2] = s
                .get("_calendar")?
                .m(
                    "parse",
                    vec![
                        s.get("n")?,
                        tuple(vec![
                            s.get("now")?.attr("year")?,
                            s.get("now")?.attr("month")?,
                            s.get("now")?.attr("day")?,
                        ])?,
                        tuple(vec![
                            s.get("now")?.attr("hour")?,
                            s.get("now")?.attr("minute")?,
                        ])?,
                    ],
                )?
                .unpack()?;
            s.set("target", part0)?;
            s.set("days", part1)?;
            s.set("rest", part2)?;
        }
        s.set("recurrence", {
            if s.get("days")?.truth()? {
                dict(vec![(v("days"), s.get("days")?)])?
            } else {
                dict(vec![])?
            }
        })?;

        if !(s.get("target")?.truth()?) {
            return Ok(Flow::Return(tuple(vec![
                none(),
                s.get("recurrence")?,
                s.get("normal")?.call(vec![s.get("rest")?])?,
            ])?));
        }
        {
            let [part0, part1, part2, part3, part4] = s.get("target")?.unpack()?;
            s.set("y", part0)?;
            s.set("month", part1)?;
            s.set("day", part2)?;
            s.set("hour", part3)?;
            s.set("minute", part4)?;
        }
        return Ok(Flow::Return(tuple(vec![
            s.get("datetime")?
                .kw(
                    vec![
                        s.get("y")?,
                        s.get("month")?,
                        s.get("day")?,
                        s.get("hour")?,
                        s.get("minute")?,
                    ],
                    vec![("tzinfo", s.get("now")?.attr("tzinfo")?)],
                )?
                .m("timestamp", vec![])?,
            s.get("recurrence")?,
            s.get("normal")?.call(vec![s.get("rest")?])?,
        ])?));
    }
    s.set("recurrence", dict(vec![])?)?;

    if s.get("re")?
        .m(
            "search",
            vec![v("\\b(?:по будням|каждый будний день)\\b"), s.get("n")?],
        )?
        .truth()?
    {
        s.set(
            "recurrence",
            dict(vec![(
                v("days"),
                list(vec![v(0i64), v(1i64), v(2i64), v(3i64), v(4i64)])?,
            )])?,
        )?;
    } else {
        if s.get("re")?
            .m(
                "search",
                vec![v("\\b(?:по выходным|каждые выходные)\\b"), s.get("n")?],
            )?
            .truth()?
        {
            s.set(
                "recurrence",
                dict(vec![(v("days"), list(vec![v(5i64), v(6i64)])?)])?,
            )?;
        } else {
            if s.get("re")?
                .m(
                    "search",
                    vec![v("\\b(?:каждый день|ежедневно)\\b"), s.get("n")?],
                )?
                .truth()?
            {
                s.set(
                    "recurrence",
                    dict(vec![(
                        v("days"),
                        s.get("list")?
                            .call(vec![s.get("range")?.call(vec![v(7i64)])?])?,
                    )])?,
                )?;
            }
        }
    }
    for item in s
        .get("enumerate")?
        .call(vec![s.get("WEEKDAYS")?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("day", part0)?;
            s.set("words", part1)?;
        }
        if s.get("re")?
            .m(
                "search",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![v("\\b(?:каждый|каждую|каждое|по) (?:"), s.get("words")?],
                            )?,
                            v(")\\b"),
                        ],
                    )?,
                    s.get("n")?,
                ],
            )?
            .truth()?
        {
            s.set(
                "recurrence",
                dict(vec![(v("days"), list(vec![s.get("day")?])?)])?,
            )?;

            s.set(
                "n",
                s.get("re")?.m(
                    "sub",
                    vec![
                        op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![v("\\b(?:каждый|каждую|каждое|по) (?:"), s.get("words")?],
                                )?,
                                v(")\\b"),
                            ],
                        )?,
                        v(""),
                        s.get("n")?,
                    ],
                )?,
            )?;
        }
    }
    s.set("n", s.get("re")?.m("sub",vec![v("\\b(?:по будням|каждый будний день|по выходным|каждые выходные|каждый день|ежедневно)\\b"),v(""),s.get("n")?])?)?;

    s.set("date_target", none())?;

    s.set("explicit_date", v(false))?;

    s.set(
        "date_match",
        s.get("re")?.m(
            "search",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("\\b(\\d{1,2}) ("),
                                v("|").m("join", vec![s.get("MONTHS")?])?,
                            ],
                        )?,
                        v(")(?: (20\\d{2})(?: года)?)?\\b"),
                    ],
                )?,
                s.get("n")?,
            ],
        )?,
    )?;

    s.set(
        "numeric_date",
        s.get("re")?.m(
            "search",
            vec![
                v("\\b(\\d{1,2})[./](\\d{1,2})(?:[./](20\\d{2}))?\\b"),
                s.get("n")?,
            ],
        )?,
    )?;

    s.set("selected_date", {
        let value = s.get("date_match")?;
        if value.truth()? {
            value
        } else {
            s.get("numeric_date")?
        }
    })?;

    if s.get("selected_date")?.truth()? {
        s.set("explicit_date", v(true))?;

        s.set("month", {
            if s.get("date_match")?.truth()? {
                op(
                    "add",
                    vec![
                        s.get("MONTHS")?
                            .m("index", vec![s.get("date_match")?.at(v(2i64))?])?,
                        v(1i64),
                    ],
                )?
            } else {
                s.get("int")?
                    .call(vec![s.get("numeric_date")?.at(v(2i64))?])?
            }
        })?;

        match (match (|| -> Body {
            s.set(
                "date_target",
                s.get("now")?.attr("replace")?.kw(
                    vec![],
                    vec![
                        (
                            "year",
                            s.get("int")?.call(vec![{
                                let value = s.get("selected_date")?.at(v(3i64))?;
                                if value.truth()? {
                                    value
                                } else {
                                    s.get("now")?.attr("year")?
                                }
                            }])?,
                        ),
                        ("month", s.get("month")?),
                        (
                            "day",
                            s.get("int")?
                                .call(vec![s.get("selected_date")?.at(v(1i64))?])?,
                        ),
                    ],
                )?,
            )?;

            if (op(
                "lt",
                vec![
                    s.get("date_target")?.m("date", vec![])?,
                    s.get("now")?.m("date", vec![])?,
                ],
            )?
            .truth()?
                && !(s.get("selected_date")?.at(v(3i64))?.truth()?))
            {
                s.set(
                    "date_target",
                    s.get("date_target")?.attr("replace")?.kw(
                        vec![],
                        vec![(
                            "year",
                            op("add", vec![s.get("now")?.attr("year")?, v(1i64)])?,
                        )],
                    )?,
                )?;
            }
            Ok(Flow::Next)
        })() {
            Err(failure) if matches(&failure, s.get("ValueError")?) => (|| -> Body {
                return Ok(Flow::Return(tuple(vec![
                    none(),
                    s.get("recurrence")?,
                    s.get("normal")?.call(vec![s.get("n")?])?,
                ])?));
                Ok(Flow::Next)
            })(),
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
        s.set(
            "n",
            op(
                "add",
                vec![
                    s.get("n")?.at(slice(
                        none(),
                        s.get("selected_date")?.m("start", vec![])?,
                        none(),
                    )?)?,
                    s.get("n")?.at(slice(
                        s.get("selected_date")?.m("end", vec![])?,
                        none(),
                        none(),
                    )?)?,
                ],
            )?,
        )?;
    }
    s.set("weekday", none())?;

    for item in s
        .get("enumerate")?
        .call(vec![s.get("WEEKDAYS")?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("day", part0)?;
            s.set("words", part1)?;
        }
        s.set(
            "weekday_match",
            s.get("re")?.m(
                "search",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![
                                    v("\\b(?:в|на) (?:следующий |следующую |следующее )?(?:"),
                                    s.get("words")?,
                                ],
                            )?,
                            v(")\\b"),
                        ],
                    )?,
                    s.get("n")?,
                ],
            )?,
        )?;

        if s.get("weekday_match")?.truth()? {
            s.set("weekday", s.get("day")?)?;

            s.set(
                "offset",
                op(
                    "mod",
                    vec![
                        op(
                            "sub",
                            vec![s.get("day")?, s.get("now")?.m("weekday", vec![])?],
                        )?,
                        v(7i64),
                    ],
                )?,
            )?;

            if (op("eq", vec![s.get("offset")?, v(0i64)])?.truth()?
                && s.get("weekday_match")?.at(v(0i64))?.has(v("следующ"))?)
            {
                s.set("offset", v(7i64))?;
            }
            s.set(
                "date_target",
                op(
                    "add",
                    vec![
                        s.get("now")?,
                        s.get("timedelta")?
                            .kw(vec![], vec![("days", s.get("offset")?)])?,
                    ],
                )?,
            )?;

            s.set("explicit_date", v(true))?;

            s.set(
                "n",
                op(
                    "add",
                    vec![
                        s.get("n")?.at(slice(
                            none(),
                            s.get("weekday_match")?.m("start", vec![])?,
                            none(),
                        )?)?,
                        s.get("n")?.at(slice(
                            s.get("weekday_match")?.m("end", vec![])?,
                            none(),
                            none(),
                        )?)?,
                    ],
                )?,
            )?;
        }
    }
    s.set("m", s.get("re")?.m("search",vec![v("\\b(?:в|на)\\s+(\\d{1,2})(?::|\\s+(?:час\\w*\\s+)?)?(\\d{2})?\\s*(утра|вечера|дня|ночи)?\\b"),s.get("n")?])?)?;

    if !(s.get("m")?.truth()?) {
        return Ok(Flow::Return(tuple(vec![
            none(),
            s.get("recurrence")?,
            s.get("normal")?.call(vec![s.get("n")?])?,
        ])?));
    }
    {
        let [part0, part1] = tuple(vec![
            s.get("int")?.call(vec![s.get("m")?.at(v(1i64))?])?,
            s.get("int")?.call(vec![{
                let value = s.get("m")?.at(v(2i64))?;
                if value.truth()? { value } else { v(0i64) }
            }])?,
        ])?
        .unpack()?;
        s.set("hour", part0)?;
        s.set("minute", part1)?;
    }
    if (tuple(vec![v("вечера"), v("дня")])?.has(s.get("m")?.at(v(3i64))?)?
        && op("lt", vec![s.get("hour")?, v(12i64)])?.truth()?)
    {
        s.set("hour", op("iadd", vec![s.get("hour")?, v(12i64)])?)?;
    }
    if (op("eq", vec![s.get("m")?.at(v(3i64))?, v("ночи")])?.truth()? && {
        let left = v(10i64);
        let right = s.get("hour")?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(12i64);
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
        s.set("hour", op("iadd", vec![s.get("hour")?, v(12i64)])?)?;
    }
    if (tuple(vec![v("ночи"), v("утра")])?.has(s.get("m")?.at(v(3i64))?)?
        && op("eq", vec![s.get("hour")?, v(12i64)])?.truth()?)
    {
        s.set("hour", v(0i64))?;
    }
    if (op("gt", vec![s.get("hour")?, v(23i64)])?.truth()?
        || op("gt", vec![s.get("minute")?, v(59i64)])?.truth()?)
    {
        return Ok(Flow::Return(tuple(vec![
            none(),
            s.get("recurrence")?,
            s.get("normal")?.call(vec![s.get("n")?])?,
        ])?));
    }
    s.set("offset", {
        if s.get("n")?.has(v("послезавтра"))? {
            v(2i64)
        } else {
            {
                if s.get("n")?.has(v("завтра"))? {
                    v(1i64)
                } else {
                    v(0i64)
                }
            }
        }
    })?;

    s.set(
        "due",
        {
            let value = s.get("date_target")?;
            if value.truth()? {
                value
            } else {
                op(
                    "add",
                    vec![
                        s.get("now")?,
                        s.get("timedelta")?
                            .kw(vec![], vec![("days", s.get("offset")?)])?,
                    ],
                )?
            }
        }
        .attr("replace")?
        .kw(
            vec![],
            vec![
                ("hour", s.get("hour")?),
                ("minute", s.get("minute")?),
                ("second", v(0i64)),
                ("microsecond", v(0i64)),
            ],
        )?,
    )?;

    if (s.get("n")?.has(v("сегодня"))?
        && op("le", vec![s.get("due")?, s.get("now")?])?.truth()?
        && !(s.get("recurrence")?.truth()?))
    {
        return Ok(Flow::Return(tuple(vec![
            none(),
            s.get("recurrence")?,
            s.get("normal")?.call(vec![s.get("n")?])?,
        ])?));
    }
    if (s.get("explicit_date")?.truth()?
        && op("le", vec![s.get("due")?, s.get("now")?])?.truth()?)
    {
        if !s.get("weekday")?.is(none()) {
            s.set(
                "due",
                op(
                    "iadd",
                    vec![
                        s.get("due")?,
                        s.get("timedelta")?.kw(vec![], vec![("days", v(7i64))])?,
                    ],
                )?,
            )?;
        } else {
            return Ok(Flow::Return(tuple(vec![
                none(),
                s.get("recurrence")?,
                s.get("normal")?.call(vec![s.get("n")?])?,
            ])?));
        }
    }
    if (op("le", vec![s.get("due")?, s.get("now")?])?.truth()? && !(s.get("offset")?.truth()?)) {
        s.set(
            "due",
            op(
                "iadd",
                vec![
                    s.get("due")?,
                    s.get("timedelta")?.kw(vec![], vec![("days", v(1i64))])?,
                ],
            )?,
        )?;
    }
    if s.get("recurrence")?.truth()? {
        while !s
            .get("recurrence")?
            .at(v("days"))?
            .has(s.get("due")?.m("weekday", vec![])?)?
        {
            s.set(
                "due",
                op(
                    "iadd",
                    vec![
                        s.get("due")?,
                        s.get("timedelta")?.kw(vec![], vec![("days", v(1i64))])?,
                    ],
                )?,
            )?;
        }
    }
    s.set(
        "rest",
        op(
            "add",
            vec![
                s.get("n")?
                    .at(slice(none(), s.get("m")?.m("start", vec![])?, none())?)?,
                s.get("n")?
                    .at(slice(s.get("m")?.m("end", vec![])?, none(), none())?)?,
            ],
        )?,
    )?;

    s.set(
        "rest",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(?:сегодня|завтра|послезавтра)\\b"),
                v(""),
                s.get("rest")?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(tuple(vec![
        s.get("due")?.m("timestamp", vec![])?,
        s.get("recurrence")?,
        s.get("normal")?.call(vec![s.get("rest")?])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_say_duration(s: Scope) -> Body {
    s.set(
        "seconds",
        s.get("max")?.call(vec![
            v(0i64),
            s.get("int")?
                .call(vec![s.get("round")?.call(vec![s.get("seconds")?])?])?,
        ])?,
    )?;

    if !(s.get("seconds")?.truth()?) {
        return Ok(Flow::Return(v("меньше секунды")));
    }
    s.set("parts", list(vec![])?)?;

    for item in tuple(vec![
        tuple(vec![
            v(86400i64),
            tuple(vec![v("день"), v("дня"), v("дней")])?,
            v(false),
        ])?,
        tuple(vec![
            v(3600i64),
            tuple(vec![v("час"), v("часа"), v("часов")])?,
            v(false),
        ])?,
        tuple(vec![
            v(60i64),
            tuple(vec![v("минута"), v("минуты"), v("минут")])?,
            v(true),
        ])?,
        tuple(vec![
            v(1i64),
            tuple(vec![v("секунда"), v("секунды"), v("секунд")])?,
            v(true),
        ])?,
    ])?
    .items()?
    {
        {
            let [part0, part1, part2] = item?.unpack()?;
            s.set("divisor", part0)?;
            s.set("forms", part1)?;
            s.set("feminine", part2)?;
        }
        {
            let [part0, part1] = s
                .get("divmod")?
                .call(vec![s.get("seconds")?, s.get("divisor")?])?
                .unpack()?;
            s.set("value", part0)?;
            s.set("seconds", part1)?;
        }
        if s.get("value")?.truth()? {
            s.set("number", {
                if op("lt", vec![s.get("value")?, v(100i64)])?.truth()? {
                    s.get("_number")?
                        .call(vec![s.get("value")?, s.get("feminine")?])?
                } else {
                    s.get("str")?.call(vec![s.get("value")?])?
                }
            })?;

            s.set(
                "unit",
                s.get("_plural")?.call({
                    let mut args = Vec::new();
                    args.push(s.get("value")?);
                    for item in s.get("forms")?.items()? {
                        args.push(item?);
                    }
                    args
                })?,
            )?;

            if (s.get("accusative")?.truth()?
                && s.get("feminine")?.truth()?
                && op("eq", vec![s.get("unit")?, s.get("forms")?.at(v(0i64))?])?.truth()?)
            {
                s.set(
                    "number",
                    op(
                        "add",
                        vec![
                            s.get("number")?.m("removesuffix", vec![v("одна")])?,
                            v("одну"),
                        ],
                    )?,
                )?;

                s.set(
                    "unit",
                    op(
                        "add",
                        vec![s.get("unit")?.m("removesuffix", vec![v("а")])?, v("у")],
                    )?,
                )?;
            }
            let _ = s.get("parts")?.m(
                "append",
                vec![combine(vec![
                    format_field(s.get("number")?, "", v(""))?,
                    v(" "),
                    format_field(s.get("unit")?, "", v(""))?,
                ])?],
            )?;
        }
    }
    Ok(Flow::Return(v(" ").m("join", vec![s.get("parts")?])?))
}

fn handle_say_due(s: Scope) -> Body {
    s.set(
        "d",
        s.get("datetime")?.m(
            "fromtimestamp",
            vec![s.get("due")?, s.get("ZoneInfo")?.call(vec![s.get("tz")?])?],
        )?,
    )?;

    return Ok(Flow::Return(combine(vec![
        format_field(
            s.get("_day_words")?.call(vec![s.get("d")?.attr("day")?])?,
            "",
            v(""),
        )?,
        v(" "),
        format_field(
            s.get("MONTHS")?
                .at(op("sub", vec![s.get("d")?.attr("month")?, v(1i64)])?)?,
            "",
            v(""),
        )?,
        v(", в "),
        format_field(
            s.get("_number")?.call(vec![s.get("d")?.attr("hour")?])?,
            "",
            v(""),
        )?,
        v(" "),
        format_field(
            s.get("_plural")?.call(vec![
                s.get("d")?.attr("hour")?,
                v("час"),
                v("часа"),
                v("часов"),
            ])?,
            "",
            v(""),
        )?,
        v(" "),
        format_field(
            s.get("_number")?
                .call(vec![s.get("d")?.attr("minute")?, v(true)])?,
            "",
            v(""),
        )?,
        v(" "),
        format_field(
            s.get("_plural")?.call(vec![
                s.get("d")?.attr("minute")?,
                v("минута"),
                v("минуты"),
                v("минут"),
            ])?,
            "",
            v(""),
        )?,
    ])?));
    Ok(Flow::Next)
}
