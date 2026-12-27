use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "intents._norm" => finish(handle_norm(s)),
        "intents.is_end_dialog" => finish(handle_is_end_dialog(s)),
        "intents._volume" => finish(handle_volume(s)),
        "intents._day_gen" => finish(handle_day_gen(s)),
        "intents._date_spelled" => finish(handle_date_spelled(s)),
        "intents._span_spoken" => finish(handle_span_spoken(s)),
        "intents._ordinal_nom" => finish(handle_ordinal_nom(s)),
        "intents._year_nom" => finish(handle_year_nom(s)),
        "intents._month_shift" => finish(handle_month_shift(s)),
        "intents._add_months" => finish(handle_add_months(s)),
        "intents._days_in_month" => finish(handle_days_in_month(s)),
        "intents.match" => finish(handle_match(s)),
        "intents.route" => finish(handle_route(s)),
        "intents._plural" => finish(handle_plural(s)),
        "intents._number" => finish(handle_number(s)),
        "intents._count_words" => finish(handle_count_words(s)),
        "intents._day_words" => finish(handle_day_words(s)),
        "intents._year_words" => finish(handle_year_words(s)),
        "intents.resume_after_return" => finish(handle_resume_after_return(s)),
        "intents.volume_request" => finish(handle_volume_request(s)),
        "intents.named_song" => finish(handle_named_song(s)),
        "intents.match_music" => finish(handle_match_music(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_norm(s: Scope) -> Body {
    return Ok(Flow::Return(v(" ").m(
        "join",
        vec![
                s.get("re")?
                    .m(
                        "sub",
                        vec![
                            v("[^\\w\\s]"),
                            v(" "),
                            s.get("text")?
                                .m("lower", vec![])?
                                .m("replace", vec![v("ё"), v("е")])?,
                        ],
                    )?
                    .m("split", vec![])?,
            ],
    )?));
    Ok(Flow::Next)
}

fn handle_is_end_dialog(s: Scope) -> Body {
    return Ok(Flow::Return(v(!s
        .get("_END_DIALOG")?
        .m(
            "fullmatch",
            vec![
                s.get("_norm")?
                    .call(vec![s.get("strip_wake_word")?.call(vec![s.get("text")?])?])?,
            ],
        )?
        .is(none()))));
    Ok(Flow::Next)
}

// Меняем уровень только по полной команде, без поиска первого числа в тексте.
fn handle_volume(s: Scope) -> Body {
    if !(s
        .get("re")?
        .m("search", vec![v("\\bгромкост[ьи]\\b"), s.get("t")?])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("re")?
        .m("search", vec![v("\\bне\\b"), s.get("t")?])?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("IntentResult")?
                .call(vec![v("Хорошо, громкость не меняю.")])?,
        ));
    }
    s.set("request", s.get("re")?.m("fullmatch",vec![v("(?P<verb>сделай |поставь |установи |выставь |задай |измени |поменяй |можно )?(?:уровень громкости|громкость)(?: на колонке)? (?:на |до )?(?P<value>\\w+)(?P<percent> процент(?:а|ов)?)?"),s.get("t")?])?)?;

    // Короткий вопрос о текущем уровне ничего не меняет.
    if (s.get("request")?.truth()?
        && !(s.get("request")?.at(v("verb"))?.truth()?)
        && s.get("text")?
            .m("rstrip", vec![])?
            .m("endswith", vec![v("?")])?
            .truth()?)
    {
        s.set("request", none())?;
    }
    if (s.get("request")?.truth()?
        && !(s
            .get("re")?
            .m("search", vec![v("[-−]\\s*\\d"), s.get("text")?])?
            .truth()?))
    {
        s.set("value", s.get("request")?.at(v("value"))?)?;

        s.set("digits", {
            if s.get("re")?
                .m("fullmatch", vec![v("[0-9]{1,3}"), s.get("value")?])?
                .truth()?
            {
                s.get("int")?.call(vec![s.get("value")?])?
            } else {
                none()
            }
        })?;

        if (s.get("request")?.at(v("percent"))?.truth()? || s.get("text")?.has(v("%"))?) {
            // Сохраняем точное соответствие уровня и процентов. Без округления.
            if s.get("digits")?.is(none()) {
                s.set(
                    "level",
                    s.get("next")?.call(vec![
                        {
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("range")?.call(vec![v(10i64)])?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    s.set("i", item?)?;
                                    if !(op(
                                        "eq",
                                        vec![
                                            s.get("_number")?.call(vec![op(
                                                "mul",
                                                vec![s.get("i")?, v(10i64)],
                                            )?])?,
                                            s.get("value")?,
                                        ],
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
                        none(),
                    ])?,
                )?;

                if op("eq", vec![s.get("value")?, v("сто")])?.truth()? {
                    s.set("level", v(10i64))?;
                }
            } else {
                s.set("level", {
                    if op(
                        "eq",
                        vec![op("mod", vec![s.get("digits")?, v(10i64)])?, v(0i64)],
                    )?
                    .truth()?
                    {
                        op("floordiv", vec![s.get("digits")?, v(10i64)])?
                    } else {
                        none()
                    }
                })?;
            }
        } else {
            s.set("level", {
                if !s.get("digits")?.is(none()) {
                    s.get("digits")?
                } else {
                    s.get("_NUMS")?.m("get", vec![s.get("value")?])?
                }
            })?;

            if op("eq", vec![s.get("value")?, v("полную")])?.truth()? {
                s.set("level", v(10i64))?;
            }
        }
        if (!s.get("level")?.is(none()) && {
            let left = v(0i64);
            let right = s.get("level")?;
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
        .truth()?)
        {
            return Ok(Flow::Return(s.get("IntentResult")?.kw(
                vec![],
                vec![(
                    "directives",
                    list(vec![s.get("client_action")?.call(vec![
                        v("sound_set_level"),
                        dict(vec![
                            (v("new_level"), s.get("level")?),
                            (
                                v("new_percent_level"),
                                op("mul", vec![s.get("level")?, v(10i64)])?,
                            ),
                        ])?,
                    ])?])?,
                )],
            )?));
        }
    }
    return Ok(Flow::Return(s.get("IntentResult")?.call(vec![v(
        "Громкость не меняю. Можно задать уровень от нуля до десяти, например «громкость на пять».",
    )])?));
    Ok(Flow::Next)
}

// «восьмое» → «восьмого», «третье» → «третьего».
fn handle_day_gen(s: Scope) -> Body {
    s.set("w", s.get("_day_words")?.call(vec![s.get("day")?])?)?;

    if s.get("w")?.m("endswith", vec![v("ое")])?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                s.get("w")?
                    .at(slice(none(), op("neg", vec![v(2i64)])?, none())?)?,
                v("ого"),
            ],
        )?));
    }
    if s.get("w")?.m("endswith", vec![v("ее")])?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                s.get("w")?
                    .at(slice(none(), op("neg", vec![v(2i64)])?, none())?)?,
                v("его"),
            ],
        )?));
    }
    if s.get("w")?.m("endswith", vec![v("ье")])?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                s.get("w")?
                    .at(slice(none(), op("neg", vec![v(1i64)])?, none())?)?,
                v("его"),
            ],
        )?));
    }
    Ok(Flow::Return(s.get("w")?))
}

// «среда, двадцать третье декабря две тысячи двадцать шестого года».
fn handle_date_spelled(s: Scope) -> Body {
    return Ok(Flow::Return(combine(vec![
        format_field(
            s.get("_WEEKDAYS_FULL")?
                .at(s.get("d")?.m("weekday", vec![])?)?,
            "",
            v(""),
        )?,
        v(", "),
        format_field(
            s.get("_day_words")?.call(vec![s.get("d")?.attr("day")?])?,
            "",
            v(""),
        )?,
        v(" "),
        format_field(
            s.get("_MONTHS_GEN")?
                .at(op("sub", vec![s.get("d")?.attr("month")?, v(1i64)])?)?,
            "",
            v(""),
        )?,
        v(" "),
        format_field(
            s.get("_year_words")?
                .call(vec![s.get("d")?.attr("year")?])?,
            "",
            v(""),
        )?,
        v(" года."),
    ])?));
    Ok(Flow::Next)
}

// «9 дней 9 часов» / «4 часа 15 минут» / «ноль минут».
fn handle_span_spoken(s: Scope) -> Body {
    s.set(
        "seconds",
        s.get("max")?
            .call(vec![v(0i64), s.get("int")?.call(vec![s.get("seconds")?])?])?,
    )?;

    {
        let [part0, part1] = s
            .get("divmod")?
            .call(vec![s.get("seconds")?, v(86400i64)])?
            .unpack()?;
        s.set("days", part0)?;
        s.set("rem", part1)?;
    }
    {
        let [part0, part1] = s
            .get("divmod")?
            .call(vec![s.get("rem")?, v(3600i64)])?
            .unpack()?;
        s.set("hours", part0)?;
        s.set("rem", part1)?;
    }
    s.set("minutes", op("floordiv", vec![s.get("rem")?, v(60i64)])?)?;

    s.set("parts", list(vec![])?)?;

    if s.get("days")?.truth()? {
        let _ = s.get("parts")?.m(
            "append",
            vec![combine(vec![
                format_field(
                    s.get("_count_words")?.call(vec![s.get("days")?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    s.get("_plural")?
                        .call(vec![s.get("days")?, v("день"), v("дня"), v("дней")])?,
                    "",
                    v(""),
                )?,
            ])?],
        )?;
    }
    if s.get("hours")?.truth()? {
        let _ = s.get("parts")?.m(
            "append",
            vec![combine(vec![
                format_field(
                    s.get("_count_words")?.call(vec![s.get("hours")?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    s.get("_plural")?.call(vec![
                        s.get("hours")?,
                        v("час"),
                        v("часа"),
                        v("часов"),
                    ])?,
                    "",
                    v(""),
                )?,
            ])?],
        )?;
    }
    if (s.get("minutes")?.truth()? || !(s.get("parts")?.truth()?)) {
        let _ = s.get("parts")?.m(
            "append",
            vec![combine(vec![
                format_field(
                    s.get("_count_words")?.call(vec![s.get("minutes")?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    s.get("_plural")?.call(vec![
                        s.get("minutes")?,
                        v("минута"),
                        v("минуты"),
                        v("минут"),
                    ])?,
                    "",
                    v(""),
                )?,
            ])?],
        )?;
    }
    Ok(Flow::Return(v(" ").m("join", vec![s.get("parts")?])?))
}

// 1 → «первый», 26 → «двадцать шестой» (для «какой сейчас год?»).
fn handle_ordinal_nom(s: Scope) -> Body {
    if op("lt", vec![s.get("n")?, v(10i64)])?.truth()? {
        return Ok(Flow::Return(s.get("_ORD_NOM_UNITS")?.at(s.get("n")?)?));
    }
    if op("lt", vec![s.get("n")?, v(20i64)])?.truth()? {
        return Ok(Flow::Return(
            s.get("_ORD_NOM_TEENS")?
                .at(op("sub", vec![s.get("n")?, v(9i64)])?)?,
        ));
    }
    {
        let [part0, part1] = s
            .get("divmod")?
            .call(vec![s.get("n")?, v(10i64)])?
            .unpack()?;
        s.set("tens", part0)?;
        s.set("units", part1)?;
    }
    if !(s.get("units")?.truth()?) {
        return Ok(Flow::Return(s.get("_ORD_NOM_TENS")?.at(s.get("tens")?)?));
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    s.get("_number")?
                        .call(vec![op("mul", vec![s.get("tens")?, v(10i64)])?])?,
                    v(" "),
                ],
            )?,
            s.get("_ORD_NOM_UNITS")?.at(s.get("units")?)?,
        ],
    )?));
    Ok(Flow::Next)
}

// 2026 → «две тысячи двадцать шестой» (именительный падеж для ответа голосом).
fn handle_year_nom(s: Scope) -> Body {
    if op("eq", vec![s.get("year")?, v(2000i64)])?.truth()? {
        return Ok(Flow::Return(v("двухтысячный")));
    }
    if {
        let left = v(2001i64);
        let right = s.get("year")?;
        if op("le", vec![left.clone(), right.clone()])?.truth()? {
            let left = right;
            let right = v(2099i64);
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
        return Ok(Flow::Return(op(
            "add",
            vec![
                v("две тысячи "),
                s.get("_ordinal_nom")?
                    .call(vec![op("sub", vec![s.get("year")?, v(2000i64)])?])?,
            ],
        )?));
    }
    return Ok(Flow::Return(
        s.get("_year_words")?.call(vec![s.get("year")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_month_shift(s: Scope) -> Body {
    s.set(
        "total",
        op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        op("mul", vec![s.get("year")?, v(12i64)])?,
                        op("sub", vec![s.get("month")?, v(1i64)])?,
                    ],
                )?,
                s.get("delta")?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(tuple(vec![
        op("floordiv", vec![s.get("total")?, v(12i64)])?,
        op(
            "add",
            vec![op("mod", vec![s.get("total")?, v(12i64)])?, v(1i64)],
        )?,
    ])?));
    Ok(Flow::Next)
}

fn handle_add_months(s: Scope) -> Body {
    s.set("monthrange", s.import("calendar", 0, "monthrange")?)?;
    {
        let [part0, part1] = s
            .get("_month_shift")?
            .call(vec![
                s.get("d")?.attr("year")?,
                s.get("d")?.attr("month")?,
                s.get("months")?,
            ])?
            .unpack()?;
        s.set("year", part0)?;
        s.set("month", part1)?;
    }
    return Ok(Flow::Return(s.get("date")?.call(vec![
        s.get("year")?,
        s.get("month")?,
        s.get("min")?.call(vec![
                s.get("d")?.attr("day")?,
                s.get("monthrange")?
                    .call(vec![s.get("year")?, s.get("month")?])?
                    .at(v(1i64))?,
            ])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_days_in_month(s: Scope) -> Body {
    s.set("monthrange", s.import("calendar", 0, "monthrange")?)?;
    return Ok(Flow::Return(
        s.get("monthrange")?
            .call(vec![s.get("year")?, s.get("month")?])?
            .at(v(1i64))?,
    ));
    Ok(Flow::Next)
}

fn handle_match(s: Scope) -> Body {
    s.set(
        "t",
        s.get("_norm")?
            .call(vec![s.get("strip_wake_word")?.call(vec![
                s.get("strip_wake_word")?.call(vec![s.get("text")?])?,
            ])?])?,
    )?;

    s.set(
        "t",
        s.get("re")?.m(
            "sub",
            vec![v("^(алиса|слушай алиса)\\s+"), v(""), s.get("t")?],
        )?,
    )?;

    s.set("words", s.get("t")?.m("split", vec![])?)?;

    if !(s.get("words")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    if s.get("is_end_dialog")?.call(vec![s.get("t")?])?.truth()? {
        return Ok(Flow::Return(
            s.get("IntentResult")?
                .kw(vec![], vec![("end_dialog", v(true))])?,
        ));
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:включи|выключи|приглуши|погаси)(?: основной|главный|верхний)? (?:свет|лампу|светильник|люстру)(?: пожалуйста)?"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(s.get("IntentResult")?.call(vec![v("Светильник пока не подключён к голосовому управлению.")])?));

}
    s.set(
        "clock_query",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:(?:пожалуйста|скажи|подскажи) )+| пожалуйста$"),
                v(""),
                s.get("t")?,
            ],
        )?,
    )?;

    s.set(
        "date_query",
        v(" ").m(
            "join",
            vec![
                s.get("re")?
                    .m(
                        "sub",
                        vec![v("\\b(?:сегодня|сейчас)\\b"), v(" "), s.get("clock_query")?],
                    )?
                    .m("split", vec![])?,
            ],
        )?,
    )?;

    s.set(
        "via_days",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:а |ну )?через сколько (?:дней|дня|день|суток) (?:до )?(.+)"),
                s.get("clock_query")?,
            ],
        )?,
    )?;

    if s.get("via_days")?.truth()? {
        s.set(
            "tail",
            dict(vec![
                (v("новый год"), v("нового года")),
                (v("лето"), v("лета")),
                (v("весну"), v("весны")),
                (v("осень"), v("осени")),
                (v("зиму"), v("зимы")),
            ])?
            .m(
                "get",
                vec![
                    s.get("via_days")?.at(v(1i64))?.m("strip", vec![])?,
                    s.get("via_days")?.at(v(1i64))?.m("strip", vec![])?,
                ],
            )?,
        )?;

        s.set(
            "clock_query",
            op("add", vec![v("сколько дней осталось до "), s.get("tail")?])?,
        )?;
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:(?:какая|какое|какой) (?:дата|число)|какой день(?: недели)?|дат[ау]|сегодняшн(?:яя|юю) дат[ау]|число)(?: и (?:день недели|день))?|(?:день недели|день) (?:какой|какой сейчас|сейчас какой)"),s.get("date_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

s.set("weekdays", tuple(vec![v("понедельник"),v("вторник"),v("среда"),v("четверг"),v("пятница"),v("суббота"),v("воскресенье")])?)?;

s.set("months", tuple(vec![v("января"),v("февраля"),v("марта"),v("апреля"),v("мая"),v("июня"),v("июля"),v("августа"),v("сентября"),v("октября"),v("ноября"),v("декабря")])?)?;

return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(vec![v("Сегодня "),format_field(s.get("weekdays")?.at(s.get("now")?.m("weekday",vec![])?)?,"",v(""))?,v(", "),format_field(s.get("_day_words")?.call(vec![s.get("now")?.attr("day")?])?,"",v(""))?,v(" "),format_field(s.get("months")?.at(op("sub",vec![s.get("now")?.attr("month")?,v(1i64)])?)?,"",v(""))?,v(" "),format_field(s.get("_year_words")?.call(vec![s.get("now")?.attr("year")?])?,"",v(""))?,v(" года.")])?])?));

}
    if s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:дней |дня |день |суток |времени )?(?:осталось |еще )?до (?:нового года|нового 20\\d\\d года)"),s.get("clock_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

s.set("days", op("sub",vec![s.get("date")?.call(vec![op("add",vec![s.get("now")?.attr("year")?,v(1i64)])?,v(1i64),v(1i64)])?,s.get("now")?.m("date",vec![])?])?.attr("days")?)?;

return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(vec![v("До Нового года осталось "),format_field(s.get("_count_words")?.call(vec![s.get("days")?])?,"",v(""))?,v(" "),format_field(s.get("_plural")?.call(vec![s.get("days")?,v("день"),v("дня"),v("дней")])?,"",v(""))?,v(".")])?])?));

}
    if s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?(?:когда|какого числа) (?:будет |наступит |отмечают |празднуют )?новый год"),s.get("clock_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(vec![v("Новый год — "),format_field(s.get("_day_words")?.call(vec![v(1i64)])?,"",v(""))?,v(" января "),format_field(s.get("_year_words")?.call(vec![op("add",vec![s.get("now")?.attr("year")?,v(1i64)])?])?,"",v(""))?,v(" года.")])?])?));

}
    s.set("rel", s.get("re")?.m("fullmatch",vec![v("(?:(?:какая|какое|какой) (?:дата|число|день(?: недели)?)|(?:назови|скажи) (?:дату|число|день недели))(?: (?:будет|был[оа]?|наступит|наступает|наступил[оа]?))? (завтра|послезавтра|вчера|позавчера)"),s.get("clock_query")?])?)?;

    if s.get("rel")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set(
            "delta",
            dict(vec![
                (v("завтра"), v(1i64)),
                (v("послезавтра"), v(2i64)),
                (v("вчера"), op("neg", vec![v(1i64)])?),
                (v("позавчера"), op("neg", vec![v(2i64)])?),
            ])?
            .at(s.get("rel")?.at(v(1i64))?)?,
        )?;

        s.set(
            "day",
            op(
                "add",
                vec![
                    s.get("now")?,
                    s.get("timedelta")?
                        .kw(vec![], vec![("days", s.get("delta")?)])?,
                ],
            )?
            .m("date", vec![])?,
        )?;

        s.set(
            "lead",
            dict(vec![
                (v("завтра"), v("Завтра")),
                (v("послезавтра"), v("Послезавтра")),
                (v("вчера"), v("Вчера —")),
                (v("позавчера"), v("Позавчера —")),
            ])?
            .at(s.get("rel")?.at(v(1i64))?)?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                format_field(s.get("lead")?, "", v(""))?,
                v(" "),
                format_field(
                    s.get("_date_spelled")?.call(vec![s.get("day")?])?,
                    "",
                    v(""),
                )?,
            ],
        )?])?));
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:(?:какая|какое|какой) (?:дата|число|день(?: недели)?)|(?:назови|скажи) (?:дату|число|день недели))(?: будет)? через неделю"),s.get("clock_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

return Ok(Flow::Return(s.get("IntentResult")?.call(vec![op("add",vec![v("Через неделю — "),s.get("_date_spelled")?.call(vec![op("add",vec![s.get("now")?,s.get("timedelta")?.kw(vec![],vec![("days",v(7i64))])?])?.m("date",vec![])?])?])?])?));

}
    if s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до конца года"),s.get("clock_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

s.set("days", op("sub",vec![s.get("date")?.call(vec![s.get("now")?.attr("year")?,v(12i64),v(31i64)])?,s.get("now")?.m("date",vec![])?])?.attr("days")?)?;

return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(vec![v("До конца года осталось "),format_field(s.get("_count_words")?.call(vec![s.get("days")?])?,"",v(""))?,v(" "),format_field(s.get("_plural")?.call(vec![s.get("days")?,v("день"),v("дня"),v("дней")])?,"",v(""))?,v(".")])?])?));

}
    s.set("season", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до (весны|лета|осени|зимы)"),s.get("clock_query")?])?)?;

    if s.get("season")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set(
            "month",
            dict(vec![
                (v("весны"), v(3i64)),
                (v("лета"), v(6i64)),
                (v("осени"), v(9i64)),
                (v("зимы"), v(12i64)),
            ])?
            .at(s.get("season")?.at(v(1i64))?)?,
        )?;

        s.set(
            "target",
            s.get("date")?
                .call(vec![s.get("now")?.attr("year")?, s.get("month")?, v(1i64)])?,
        )?;

        if op(
            "le",
            vec![s.get("target")?, s.get("now")?.m("date", vec![])?],
        )?
        .truth()?
        {
            s.set(
                "target",
                s.get("date")?.call(vec![
                    op("add", vec![s.get("now")?.attr("year")?, v(1i64)])?,
                    s.get("month")?,
                    v(1i64),
                ])?,
            )?;
        }
        s.set(
            "days",
            op(
                "sub",
                vec![s.get("target")?, s.get("now")?.m("date", vec![])?],
            )?
            .attr("days")?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                    v("До "),
                    format_field(s.get("season")?.at(v(1i64))?, "", v(""))?,
                    v(" осталось "),
                    format_field(
                        s.get("_count_words")?.call(vec![s.get("days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_plural")?.call(vec![
                            s.get("days")?,
                            v("день"),
                            v("дня"),
                            v("дней"),
                        ])?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
        )?])?));
    }
    s.set(
        "holiday",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до (.+)"),
                s.get("clock_query")?,
            ],
        )?,
    )?;

    if (s.get("holiday")?.truth()? && s.get("_HOLIDAYS")?.has(s.get("holiday")?.at(v(1i64))?)?) {
        {
            let [part0, part1, part2] = s
                .get("_HOLIDAYS")?
                .at(s.get("holiday")?.at(v(1i64))?)?
                .unpack()?;
            s.set("label", part0)?;
            s.set("month", part1)?;
            s.set("day", part2)?;
        }
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set(
            "target",
            s.get("date")?.call(vec![
                s.get("now")?.attr("year")?,
                s.get("month")?,
                s.get("day")?,
            ])?,
        )?;

        if op(
            "lt",
            vec![s.get("target")?, s.get("now")?.m("date", vec![])?],
        )?
        .truth()?
        {
            s.set(
                "target",
                s.get("date")?.call(vec![
                    op("add", vec![s.get("now")?.attr("year")?, v(1i64)])?,
                    s.get("month")?,
                    s.get("day")?,
                ])?,
            )?;
        }
        s.set(
            "days",
            op(
                "sub",
                vec![s.get("target")?, s.get("now")?.m("date", vec![])?],
            )?
            .attr("days")?,
        )?;

        if !(s.get("days")?.truth()?) {
            return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                vec![
                    v("Сегодня "),
                    format_field(s.get("_day_words")?.call(vec![s.get("day")?])?, "", v(""))?,
                    v(" "),
                    format_field(
                        s.get("_MONTHS_GEN")?
                            .at(op("sub", vec![s.get("month")?, v(1i64)])?)?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
            )?])?));
        }
        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                    v("До "),
                    format_field(s.get("label")?, "", v(""))?,
                    v(" осталось "),
                    format_field(
                        s.get("_count_words")?.call(vec![s.get("days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_plural")?.call(vec![
                            s.get("days")?,
                            v("день"),
                            v("дня"),
                            v("дней"),
                        ])?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
        )?])?));
    }
    s.set("weekday_q", s.get("re")?.m("fullmatch",vec![v("(?:в )?(?:какой|какой именно) день недели(?: (был[оа]?|будет|выпадает|приходится|наступает|наступит|отмечается))?(?: (?:на|у))? (.+)"),s.get("clock_query")?])?)?;

    if s.get("weekday_q")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        {
            let [part0, part1] = tuple(vec![
                {
                    let value = s.get("weekday_q")?.at(v(1i64))?;
                    if value.truth()? { value } else { v("") }
                },
                s.get("weekday_q")?.at(v(2i64))?.m("strip", vec![])?,
            ])?
            .unpack()?;
            s.set("tense", part0)?;
            s.set("tail", part1)?;
        }
        s.set("when", none())?;

        if tuple(vec![v("новый год"), v("нового года")])?.has(s.get("tail")?)? {
            s.set(
                "when",
                s.get("date")?.call(vec![
                    op("add", vec![s.get("now")?.attr("year")?, v(1i64)])?,
                    v(1i64),
                    v(1i64),
                ])?,
            )?;
        } else {
            s.set("dm", s.get("re")?.m("fullmatch",vec![v("(\\d{1,2}) (января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря)(?: (\\d{4})(?: года)?)?"),s.get("tail")?])?)?;

            if s.get("dm")?.truth()? {
                s.set(
                    "month",
                    op(
                        "add",
                        vec![
                            s.get("_MONTHS_GEN")?
                                .m("index", vec![s.get("dm")?.at(v(2i64))?])?,
                            v(1i64),
                        ],
                    )?,
                )?;

                s.set("year", {
                    if s.get("dm")?.at(v(3i64))?.truth()? {
                        s.get("int")?.call(vec![s.get("dm")?.at(v(3i64))?])?
                    } else {
                        s.get("now")?.attr("year")?
                    }
                })?;

                match (match (|| -> Body {
                    s.set(
                        "when",
                        s.get("date")?.call(vec![
                            s.get("year")?,
                            s.get("month")?,
                            s.get("int")?.call(vec![s.get("dm")?.at(v(1i64))?])?,
                        ])?,
                    )?;

                    Ok(Flow::Next)
                })() {
                    Err(failure) if matches(&failure, s.get("ValueError")?) => (|| -> Body {
                        s.set("when", none())?;

                        Ok(Flow::Next)
                    })(
                    ),
                    value => value,
                })? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
                if (!s.get("when")?.is(none()) && !(s.get("dm")?.at(v(3i64))?.truth()?)) {
                    if s.get("tense")?.m("startswith", vec![v("был")])?.truth()? {
                        if op("gt", vec![s.get("when")?, s.get("now")?.m("date", vec![])?])?
                            .truth()?
                        {
                            match (match (|| -> Body {
                                s.set(
                                    "when",
                                    s.get("date")?.call(vec![
                                        op("sub", vec![s.get("year")?, v(1i64)])?,
                                        s.get("month")?,
                                        s.get("when")?.attr("day")?,
                                    ])?,
                                )?;

                                Ok(Flow::Next)
                            })() {
                                Err(failure) if matches(&failure, s.get("ValueError")?) => {
                                    (|| -> Body {
                                        s.set("when", none())?;

                                        Ok(Flow::Next)
                                    })()
                                }
                                value => value,
                            })? {
                                Flow::Next => {}
                                other => return Ok(other),
                            }
                        }
                    } else {
                        if op("lt", vec![s.get("when")?, s.get("now")?.m("date", vec![])?])?
                            .truth()?
                        {
                            match (match (|| -> Body {
                                s.set(
                                    "when",
                                    s.get("date")?.call(vec![
                                        op("add", vec![s.get("year")?, v(1i64)])?,
                                        s.get("month")?,
                                        s.get("when")?.attr("day")?,
                                    ])?,
                                )?;

                                Ok(Flow::Next)
                            })() {
                                Err(failure) if matches(&failure, s.get("ValueError")?) => {
                                    (|| -> Body {
                                        s.set("when", none())?;

                                        Ok(Flow::Next)
                                    })()
                                }
                                value => value,
                            })? {
                                Flow::Next => {}
                                other => return Ok(other),
                            }
                        }
                    }
                }
            }
        }
        if !s.get("when")?.is(none()) {
            s.set(
                "titled",
                s.get("_day_words")?
                    .call(vec![s.get("when")?.attr("day")?])?,
            )?;

            return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                vec![
                    format_field(s.get("titled")?.at(v(0i64))?.m("upper", vec![])?, "", v(""))?,
                    format_field(
                        s.get("titled")?.at(slice(v(1i64), none(), none())?)?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_MONTHS_GEN")?
                            .at(op("sub", vec![s.get("when")?.attr("month")?, v(1i64)])?)?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_year_words")?
                            .call(vec![s.get("when")?.attr("year")?])?,
                        "",
                        v(""),
                    )?,
                    v(" года — "),
                    format_field(
                        s.get("_WEEKDAYS_FULL")?
                            .at(s.get("when")?.m("weekday", vec![])?)?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
            )?])?));
        }
    }
    s.set("wd_rel", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?(?:какой|какой именно) (завтра|послезавтра|вчера|позавчера) день недели(?: (?:будет|был[оа]?))?"),s.get("clock_query")?])?)?;

    if s.get("wd_rel")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set(
            "delta",
            dict(vec![
                (v("завтра"), v(1i64)),
                (v("послезавтра"), v(2i64)),
                (v("вчера"), op("neg", vec![v(1i64)])?),
                (v("позавчера"), op("neg", vec![v(2i64)])?),
            ])?
            .at(s.get("wd_rel")?.at(v(1i64))?)?,
        )?;

        s.set(
            "day",
            op(
                "add",
                vec![
                    s.get("now")?,
                    s.get("timedelta")?
                        .kw(vec![], vec![("days", s.get("delta")?)])?,
                ],
            )?
            .m("date", vec![])?,
        )?;

        s.set(
            "lead",
            dict(vec![
                (v("завтра"), v("Завтра")),
                (v("послезавтра"), v("Послезавтра")),
                (v("вчера"), v("Вчера")),
                (v("позавчера"), v("Позавчера")),
            ])?
            .at(s.get("wd_rel")?.at(v(1i64))?)?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                format_field(s.get("lead")?, "", v(""))?,
                v(" "),
                format_field(
                    s.get("_WEEKDAYS_FULL")?
                        .at(s.get("day")?.m("weekday", vec![])?)?,
                    "",
                    v(""),
                )?,
                v("."),
            ],
        )?])?));
    }
    s.set(
        "dim_this",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:а |ну )?сколько (?:дней|дня|суток) (?:в|во) (этом|следующем|прошлом) месяце"),
                s.get("clock_query")?,
            ],
        )?,
    )?;

    if s.get("dim_this")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        {
            let [part0, part1] = s
                .get("_month_shift")?
                .call(vec![
                    s.get("now")?.attr("year")?,
                    s.get("now")?.attr("month")?,
                    dict(vec![
                        (v("этом"), v(0i64)),
                        (v("следующем"), v(1i64)),
                        (v("прошлом"), op("neg", vec![v(1i64)])?),
                    ])?
                    .at(s.get("dim_this")?.at(v(1i64))?)?,
                ])?
                .unpack()?;
            s.set("year", part0)?;
            s.set("month", part1)?;
        }
        s.set(
            "days",
            s.get("_days_in_month")?
                .call(vec![s.get("year")?, s.get("month")?])?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                v("В "),
                format_field(
                    s.get("_MONTHS_PREP")?
                        .at(op("sub", vec![s.get("month")?, v(1i64)])?)?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(s.get("year")?, "", v(""))?,
                v(" года — "),
                format_field(
                    s.get("_count_words")?.call(vec![s.get("days")?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    s.get("_plural")?
                        .call(vec![s.get("days")?, v("день"), v("дня"), v("дней")])?,
                    "",
                    v(""),
                )?,
                v("."),
            ],
        )?])?));
    }
    s.set("dim_named", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:дней|дня|суток) (?:в|во) ([а-я]+)(?: (\\d{4})(?: года)?)?"),s.get("clock_query")?])?)?;

    if (s.get("dim_named")?.truth()?
        && s.get("_MONTHS_PREP")?
            .has(s.get("dim_named")?.at(v(1i64))?)?)
    {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set(
            "month",
            op(
                "add",
                vec![
                    s.get("_MONTHS_PREP")?
                        .m("index", vec![s.get("dim_named")?.at(v(1i64))?])?,
                    v(1i64),
                ],
            )?,
        )?;

        s.set("year", {
            if s.get("dim_named")?.at(v(2i64))?.truth()? {
                s.get("int")?.call(vec![s.get("dim_named")?.at(v(2i64))?])?
            } else {
                s.get("now")?.attr("year")?
            }
        })?;

        if (!(s.get("dim_named")?.at(v(2i64))?.truth()?)
            && op("lt", vec![s.get("month")?, s.get("now")?.attr("month")?])?.truth()?)
        {
            s.set("year", op("iadd", vec![s.get("year")?, v(1i64)])?)?;
        }
        s.set(
            "days",
            s.get("_days_in_month")?
                .call(vec![s.get("year")?, s.get("month")?])?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                v("В "),
                format_field(
                    s.get("_MONTHS_PREP")?
                        .at(op("sub", vec![s.get("month")?, v(1i64)])?)?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(s.get("year")?, "", v(""))?,
                v(" года — "),
                format_field(
                    s.get("_count_words")?.call(vec![s.get("days")?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    s.get("_plural")?
                        .call(vec![s.get("days")?, v("день"), v("дня"), v("дней")])?,
                    "",
                    v(""),
                )?,
                v("."),
            ],
        )?])?));
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?(?:(?:какой|какой сейчас|сейчас какой) (?:сейчас )?месяц(?: (?:идет|сейчас|на дворе))?|месяц (?:какой|какой сейчас|сейчас какой)(?: (?:идет|сейчас|на дворе))?)"),s.get("clock_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(vec![v("Сейчас "),format_field(s.get("_MONTHS_NOM")?.at(op("sub",vec![s.get("now")?.attr("month")?,v(1i64)])?)?,"",v(""))?,v(".")])?])?));

}
    s.set("year_now", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?(?:(?:какой|какой сейчас|сейчас какой) (?:сейчас )?год(?: сейчас| идет)?|год (?:какой|какой сейчас|сейчас какой)(?: сейчас| идет)?)"),s.get("clock_query")?])?)?;

    if s.get("year_now")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                v("Сейчас "),
                format_field(
                    s.get("_year_nom")?
                        .call(vec![s.get("now")?.attr("year")?])?,
                    "",
                    v(""),
                )?,
                v(" год."),
            ],
        )?])?));
    }
    s.set(
        "season_now",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:а |ну )?(?:какое|какой) (?:сейчас )?(?:время года|сезон)(?: сейчас)?"),
                s.get("clock_query")?,
            ],
        )?,
    )?;

    if s.get("season_now")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set("season", {
            if tuple(vec![v(12i64), v(1i64), v(2i64)])?.has(s.get("now")?.attr("month")?)? {
                v("зима")
            } else {
                {
                    if tuple(vec![v(3i64), v(4i64), v(5i64)])?.has(s.get("now")?.attr("month")?)? {
                        v("весна")
                    } else {
                        {
                            if tuple(vec![v(6i64), v(7i64), v(8i64)])?
                                .has(s.get("now")?.attr("month")?)?
                            {
                                v("лето")
                            } else {
                                v("осень")
                            }
                        }
                    }
                }
            }
        })?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                v("Сейчас "),
                format_field(s.get("season")?, "", v(""))?,
                v("."),
            ],
        )?])?));
    }
    s.set("year_days", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:дней|дня|суток) (?:в|во) (?:(\\d{4}) |(этом|следующем|прошлом) )?году"),s.get("clock_query")?])?)?;

    if s.get("year_days")?.truth()? {
        s.set("isleap", s.import("calendar", 0, "isleap")?)?;
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set("year", {
            if s.get("year_days")?.at(v(1i64))?.truth()? {
                s.get("int")?.call(vec![s.get("year_days")?.at(v(1i64))?])?
            } else {
                op(
                    "add",
                    vec![
                        s.get("now")?.attr("year")?,
                        dict(vec![
                            (v("этом"), v(0i64)),
                            (v("следующем"), v(1i64)),
                            (v("прошлом"), op("neg", vec![v(1i64)])?),
                        ])?
                        .m("get", vec![s.get("year_days")?.at(v(2i64))?, v(0i64)])?,
                    ],
                )?
            }
        })?;

        s.set("days", {
            if s.get("isleap")?.call(vec![s.get("year")?])?.truth()? {
                v(366i64)
            } else {
                v(365i64)
            }
        })?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                    v("В "),
                    format_field(s.get("year")?, "", v(""))?,
                    v(" году — "),
                    format_field(
                        s.get("_count_words")?.call(vec![s.get("days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_plural")?.call(vec![
                            s.get("days")?,
                            v("день"),
                            v("дня"),
                            v("дней"),
                        ])?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
        )?])?));
    }
    s.set("week_days", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:недель|недели|неделя) (?:в|во) (?:(\\d{4}) |(этом|следующем|прошлом) )?году"),s.get("clock_query")?])?)?;

    if s.get("week_days")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set("year", {
            if s.get("week_days")?.at(v(1i64))?.truth()? {
                s.get("int")?.call(vec![s.get("week_days")?.at(v(1i64))?])?
            } else {
                op(
                    "add",
                    vec![
                        s.get("now")?.attr("year")?,
                        dict(vec![
                            (v("этом"), v(0i64)),
                            (v("следующем"), v(1i64)),
                            (v("прошлом"), op("neg", vec![v(1i64)])?),
                        ])?
                        .m("get", vec![s.get("week_days")?.at(v(2i64))?, v(0i64)])?,
                    ],
                )?
            }
        })?;

        s.set(
            "weeks",
            s.get("date")?
                .call(vec![s.get("year")?, v(12i64), v(28i64)])?
                .m("isocalendar", vec![])?
                .at(v(1i64))?,
        )?;

        s.set(
            "spoken",
            s.get("_count_words")?.call(vec![s.get("weeks")?])?,
        )?;

        if s.get("spoken")?.m("endswith", vec![v("два")])?.truth()? {
            s.set(
                "spoken",
                op(
                    "add",
                    vec![
                        s.get("spoken")?
                            .at(slice(none(), op("neg", vec![v(3i64)])?, none())?)?,
                        v("две"),
                    ],
                )?,
            )?;
        }
        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                v("В "),
                format_field(s.get("year")?, "", v(""))?,
                v(" году — "),
                format_field(s.get("spoken")?, "", v(""))?,
                v(" "),
                format_field(
                    s.get("_plural")?.call(vec![
                        s.get("weeks")?,
                        v("неделя"),
                        v("недели"),
                        v("недель"),
                    ])?,
                    "",
                    v(""),
                )?,
                v("."),
            ],
        )?])?));
    }
    s.set("leap_q", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?(?:високосный ли|високосен ли|високосный) (\\d{4})(?: год)?|(?:а |ну )?(\\d{4})(?: год)? високосный"),s.get("clock_query")?])?)?;

    if s.get("leap_q")?.truth()? {
        s.set("isleap", s.import("calendar", 0, "isleap")?)?;
        s.set(
            "year",
            s.get("int")?.call(vec![{
                let value = s.get("leap_q")?.at(v(1i64))?;
                if value.truth()? {
                    value
                } else {
                    s.get("leap_q")?.at(v(2i64))?
                }
            }])?,
        )?;

        s.set("days", {
            if s.get("isleap")?.call(vec![s.get("year")?])?.truth()? {
                v(366i64)
            } else {
                v(365i64)
            }
        })?;

        if s.get("isleap")?.call(vec![s.get("year")?])?.truth()? {
            return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                vec![
                    v("Да, "),
                    format_field(s.get("year")?, "", v(""))?,
                    v(" год високосный — в нём "),
                    format_field(
                        s.get("_count_words")?.call(vec![s.get("days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_plural")?.call(vec![
                            s.get("days")?,
                            v("день"),
                            v("дня"),
                            v("дней"),
                        ])?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
            )?])?));
        }
        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                    v("Нет, "),
                    format_field(s.get("year")?, "", v(""))?,
                    v(" год не високосный — в нём "),
                    format_field(
                        s.get("_count_words")?.call(vec![s.get("days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_plural")?.call(vec![
                            s.get("days")?,
                            v("день"),
                            v("дня"),
                            v("дней"),
                        ])?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
        )?])?));
    }
    s.set("season_start", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?когда (?:начинается|наступает|начнется|начнётся) (весна|лето|осень|зима)"),s.get("clock_query")?])?)?;

    if s.get("season_start")?.truth()? {
        s.set(
            "start",
            dict(vec![
                (v("весна"), tuple(vec![v(3i64), v("Весна")])?),
                (v("лето"), tuple(vec![v(6i64), v("Лето")])?),
                (v("осень"), tuple(vec![v(9i64), v("Осень")])?),
                (v("зима"), tuple(vec![v(12i64), v("Зима")])?),
            ])?
            .at(s.get("season_start")?.at(v(1i64))?)?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                format_field(s.get("start")?.at(v(1i64))?, "", v(""))?,
                v(" начинается "),
                format_field(s.get("_day_gen")?.call(vec![v(1i64)])?, "", v(""))?,
                v(" "),
                format_field(
                    s.get("_MONTHS_GEN")?
                        .at(op("sub", vec![s.get("start")?.at(v(0i64))?, v(1i64)])?)?,
                    "",
                    v(""),
                )?,
                v("."),
            ],
        )?])?));
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:(?:какая|какое|какой) (?:дата|число|день(?: недели)?)|(?:назови|скажи) (?:дату|число|день недели))(?: будет)? через месяц"),s.get("clock_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

return Ok(Flow::Return(s.get("IntentResult")?.call(vec![op("add",vec![v("Через месяц — "),s.get("_date_spelled")?.call(vec![s.get("_add_months")?.call(vec![s.get("now")?.m("date",vec![])?,v(1i64)])?])?])?])?));

}
    s.set("today_wd", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сегодня (понедельник|вторник|среда|четверг|пятница|суббота|воскресенье)"),s.get("clock_query")?])?)?;

    if s.get("today_wd")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set(
            "actual",
            s.get("_WEEKDAYS_FULL")?
                .at(s.get("now")?.m("weekday", vec![])?)?,
        )?;

        if op(
            "eq",
            vec![s.get("actual")?, s.get("today_wd")?.at(v(1i64))?],
        )?
        .truth()?
        {
            return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                vec![
                    v("Да, сегодня "),
                    format_field(s.get("actual")?, "", v(""))?,
                    v("."),
                ],
            )?])?));
        }
        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                v("Нет, сегодня "),
                format_field(s.get("actual")?, "", v(""))?,
                v("."),
            ],
        )?])?));
    }
    s.set("today_dm", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сегодня (\\d{1,2}) (января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря)(?: (\\d{4})(?: года)?)?"),s.get("clock_query")?])?)?;

    if s.get("today_dm")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set(
            "month",
            op(
                "add",
                vec![
                    s.get("_MONTHS_GEN")?
                        .m("index", vec![s.get("today_dm")?.at(v(2i64))?])?,
                    v(1i64),
                ],
            )?,
        )?;

        s.set(
            "day",
            s.get("int")?.call(vec![s.get("today_dm")?.at(v(1i64))?])?,
        )?;

        s.set("year", {
            if s.get("today_dm")?.at(v(3i64))?.truth()? {
                s.get("int")?.call(vec![s.get("today_dm")?.at(v(3i64))?])?
            } else {
                none()
            }
        })?;

        s.set(
            "actual",
            combine(vec![
                format_field(
                    s.get("_day_words")?
                        .call(vec![s.get("now")?.attr("day")?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    s.get("_MONTHS_GEN")?
                        .at(op("sub", vec![s.get("now")?.attr("month")?, v(1i64)])?)?,
                    "",
                    v(""),
                )?,
            ])?,
        )?;

        if (op("eq", vec![s.get("now")?.attr("day")?, s.get("day")?])?.truth()?
            && op("eq", vec![s.get("now")?.attr("month")?, s.get("month")?])?.truth()?
            && (s.get("year")?.is(none())
                || op("eq", vec![s.get("now")?.attr("year")?, s.get("year")?])?.truth()?))
        {
            return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                vec![
                    v("Да, сегодня "),
                    format_field(s.get("actual")?, "", v(""))?,
                    v("."),
                ],
            )?])?));
        }
        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                v("Нет, сегодня "),
                format_field(s.get("actual")?, "", v(""))?,
                v("."),
            ],
        )?])?));
    }
    s.set("hol_today", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?(?:какой|какие) (сегодня|сейчас|завтра|послезавтра|вчера) (?:праздник|праздники)(?: (?:отмечают|празднуют))?|(?:а |ну )?(?:какой )?праздник (?:(?:отмечают|празднуют) |(?:был[оа]?|будет) )?(сегодня|сейчас|завтра|послезавтра|вчера)|(?:а |ну )?(сегодня|сейчас|завтра|послезавтра|вчера) (?:(?:есть|был[оа]?|будет) )?(?:какой-нибудь |какой )?праздник(?: (?:есть|отмечается))?"),s.get("clock_query")?])?)?;

    if s.get("hol_today")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set("when", {
            let value = s.get("hol_today")?.at(v(1i64))?;
            if value.truth()? {
                value
            } else {
                {
                    let value = s.get("hol_today")?.at(v(2i64))?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("hol_today")?.at(v(3i64))?
                    }
                }
            }
        })?;

        s.set(
            "delta",
            dict(vec![
                (v("сегодня"), v(0i64)),
                (v("сейчас"), v(0i64)),
                (v("завтра"), v(1i64)),
                (v("послезавтра"), v(2i64)),
                (v("вчера"), op("neg", vec![v(1i64)])?),
            ])?
            .at(s.get("when")?)?,
        )?;

        s.set(
            "d",
            op(
                "add",
                vec![
                    s.get("now")?,
                    s.get("timedelta")?
                        .kw(vec![], vec![("days", s.get("delta")?)])?,
                ],
            )?
            .m("date", vec![])?,
        )?;

        s.set(
            "lead",
            dict(vec![
                (v("сегодня"), v("Сегодня")),
                (v("сейчас"), v("Сегодня")),
                (v("завтра"), v("Завтра")),
                (v("послезавтра"), v("Послезавтра")),
                (v("вчера"), v("Вчера")),
            ])?
            .at(s.get("when")?)?,
        )?;

        s.set(
            "name",
            s.get("_HOLIDAY_NAMES")?.m(
                "get",
                vec![tuple(vec![
                    s.get("d")?.attr("month")?,
                    s.get("d")?.attr("day")?,
                ])?],
            )?,
        )?;

        if s.get("name")?.truth()? {
            if op("eq", vec![s.get("when")?, v("вчера")])?.truth()? {
                return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                    vec![
                                v("Вчера "),
                                format_field(
                                    s.get("_day_gen")?.call(vec![s.get("d")?.attr("day")?])?,
                                    "",
                                    v(""),
                                )?,
                                v(" "),
                                format_field(
                                    s.get("_MONTHS_GEN")?.at(op(
                                        "sub",
                                        vec![s.get("d")?.attr("month")?, v(1i64)],
                                    )?)?,
                                    "",
                                    v(""),
                                )?,
                                v(" — "),
                                format_field(s.get("name")?, "", v(""))?,
                                v("."),
                            ],
                )?])?));
            }
            return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                vec![
                    format_field(s.get("lead")?, "", v(""))?,
                    v(" "),
                    format_field(
                        s.get("_day_words")?.call(vec![s.get("d")?.attr("day")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_MONTHS_GEN")?
                            .at(op("sub", vec![s.get("d")?.attr("month")?, v(1i64)])?)?,
                        "",
                        v(""),
                    )?,
                    v(" — "),
                    format_field(s.get("name")?, "", v(""))?,
                    v("."),
                ],
            )?])?));
        }
        if op("eq", vec![s.get("when")?, v("вчера")])?.truth()? {
            return Ok(Flow::Return(
                s.get("IntentResult")?
                    .call(vec![v("Вчера праздника не было.")])?,
            ));
        }
        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                format_field(s.get("lead")?, "", v(""))?,
                v(" праздника нет."),
            ],
        )?])?));
    }
    s.set(
        "hol_date",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:а |ну )?(?:какой|что за) праздник(?: (?:отмечают|празднуют))? (.+)"),
                s.get("clock_query")?,
            ],
        )?,
    )?;

    if s.get("hol_date")?.truth()? {
        s.set(
            "md",
            s.get("_HOLIDAY_BY_NAME")?.m(
                "get",
                vec![s.get("hol_date")?.at(v(1i64))?.m("strip", vec![])?],
            )?,
        )?;

        if s.get("md")?.truth()? {
            {
                let [part0, part1] = s.get("md")?.unpack()?;
                s.set("month", part0)?;
                s.set("day", part1)?;
            }
            s.set(
                "spelled",
                combine(vec![
                    format_field(s.get("_day_gen")?.call(vec![s.get("day")?])?, "", v(""))?,
                    v(" "),
                    format_field(
                        s.get("_MONTHS_GEN")?
                            .at(op("sub", vec![s.get("month")?, v(1i64)])?)?,
                        "",
                        v(""),
                    )?,
                ])?,
            )?;

            return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                vec![
                    format_field(
                        s.get("spelled")?.at(v(0i64))?.m("upper", vec![])?,
                        "",
                        v(""),
                    )?,
                    format_field(
                        s.get("spelled")?.at(slice(v(1i64), none(), none())?)?,
                        "",
                        v(""),
                    )?,
                    v(" — "),
                    format_field(s.get("_HOLIDAY_NAMES")?.at(s.get("md")?)?, "", v(""))?,
                    v("."),
                ],
            )?])?));
        }
    }
    s.set(
        "hol_when",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:а |ну )?когда (?:будет |наступает |наступит |отмечают |празднуют )?(.+)"),
                s.get("clock_query")?,
            ],
        )?,
    )?;

    if s.get("hol_when")?.truth()? {
        s.set(
            "md",
            s.get("_HOLIDAY_BY_NAME")?.m(
                "get",
                vec![s.get("hol_when")?.at(v(1i64))?.m("strip", vec![])?],
            )?,
        )?;

        if (s.get("md")?.truth()?
            && op("ne", vec![s.get("md")?, tuple(vec![v(1i64), v(1i64)])?])?.truth()?)
        {
            return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                vec![
                    format_field(s.get("_HOLIDAY_NAMES")?.at(s.get("md")?)?, "", v(""))?,
                    v(" — "),
                    format_field(
                        s.get("_day_gen")?.call(vec![s.get("md")?.at(v(1i64))?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_MONTHS_GEN")?
                            .at(op("sub", vec![s.get("md")?.at(v(0i64))?, v(1i64)])?)?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
            )?])?));
        }
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до конца месяца"),s.get("clock_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

s.set("last", s.get("date")?.call(vec![s.get("now")?.attr("year")?,s.get("now")?.attr("month")?,s.get("_days_in_month")?.call(vec![s.get("now")?.attr("year")?,s.get("now")?.attr("month")?])?])?)?;

s.set("days", op("sub",vec![s.get("last")?,s.get("now")?.m("date",vec![])?])?.attr("days")?)?;

if !(s.get("days")?.truth()?){
return Ok(Flow::Return(s.get("IntentResult")?.call(vec![v("Сегодня последний день месяца.")])?));

}
return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(vec![v("До конца месяца осталось "),format_field(s.get("_count_words")?.call(vec![s.get("days")?])?,"",v(""))?,v(" "),format_field(s.get("_plural")?.call(vec![s.get("days")?,v("день"),v("дня"),v("дней")])?,"",v(""))?,v(".")])?])?));

}
    if s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:осталось |еще )?до конца недели"),s.get("clock_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

s.set("days", op("sub",vec![v(6i64),s.get("now")?.m("weekday",vec![])?])?)?;

if !(s.get("days")?.truth()?){
return Ok(Flow::Return(s.get("IntentResult")?.call(vec![v("Сегодня воскресенье — последний день недели.")])?));

}
return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(vec![v("До конца недели осталось "),format_field(s.get("_count_words")?.call(vec![s.get("days")?])?,"",v(""))?,v(" "),format_field(s.get("_plural")?.call(vec![s.get("days")?,v("день"),v("дня"),v("дней")])?,"",v(""))?,v(".")])?])?));

}
    s.set("since_q", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:дней |дня |день |суток )?(?:прошло|прошл[оа]) (?:с|со) (?:нового года|начала года|(\\d{1,2}) (января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря)(?: (\\d{4})(?: года)?)?)"),s.get("clock_query")?])?)?;

    if s.get("since_q")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        if s.get("since_q")?.at(v(1i64))?.truth()? {
            s.set(
                "month",
                op(
                    "add",
                    vec![
                        s.get("_MONTHS_GEN")?
                            .m("index", vec![s.get("since_q")?.at(v(2i64))?])?,
                        v(1i64),
                    ],
                )?,
            )?;

            s.set(
                "day",
                s.get("int")?.call(vec![s.get("since_q")?.at(v(1i64))?])?,
            )?;

            s.set("year", {
                if s.get("since_q")?.at(v(3i64))?.truth()? {
                    s.get("int")?.call(vec![s.get("since_q")?.at(v(3i64))?])?
                } else {
                    s.get("now")?.attr("year")?
                }
            })?;

            match (match (|| -> Body {
                s.set(
                    "start",
                    s.get("date")?
                        .call(vec![s.get("year")?, s.get("month")?, s.get("day")?])?,
                )?;

                if (!(s.get("since_q")?.at(v(3i64))?.truth()?)
                    && op(
                        "gt",
                        vec![s.get("start")?, s.get("now")?.m("date", vec![])?],
                    )?
                    .truth()?)
                {
                    s.set(
                        "start",
                        s.get("date")?.call(vec![
                            op("sub", vec![s.get("year")?, v(1i64)])?,
                            s.get("month")?,
                            s.get("day")?,
                        ])?,
                    )?;
                }
                Ok(Flow::Next)
            })() {
                Err(failure) if matches(&failure, s.get("ValueError")?) => {
                    (|| -> Body { Ok(Flow::Return(none())) })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            if op(
                "gt",
                vec![s.get("start")?, s.get("now")?.m("date", vec![])?],
            )?
            .truth()?
            {
                return Ok(Flow::Return(none()));
            }
            s.set(
                "days",
                op(
                    "sub",
                    vec![s.get("now")?.m("date", vec![])?, s.get("start")?],
                )?
                .attr("days")?,
            )?;

            if op(
                "eq",
                vec![
                    s.get("start")?,
                    s.get("date")?
                        .call(vec![s.get("now")?.attr("year")?, v(1i64), v(1i64)])?,
                ],
            )?
            .truth()?
            {
                return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                    vec![
                        v("С начала года прошло "),
                        format_field(
                            s.get("_count_words")?.call(vec![s.get("days")?])?,
                            "",
                            v(""),
                        )?,
                        v(" "),
                        format_field(
                            s.get("_plural")?.call(vec![
                                s.get("days")?,
                                v("день"),
                                v("дня"),
                                v("дней"),
                            ])?,
                            "",
                            v(""),
                        )?,
                        v("."),
                    ],
                )?])?));
            }
            return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                vec![
                    v("С "),
                    format_field(s.get("_day_gen")?.call(vec![s.get("day")?])?, "", v(""))?,
                    v(" "),
                    format_field(
                        s.get("_MONTHS_GEN")?
                            .at(op("sub", vec![s.get("month")?, v(1i64)])?)?,
                        "",
                        v(""),
                    )?,
                    v(" прошло "),
                    format_field(
                        s.get("_count_words")?.call(vec![s.get("days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_plural")?.call(vec![
                            s.get("days")?,
                            v("день"),
                            v("дня"),
                            v("дней"),
                        ])?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
            )?])?));
        }
        s.set(
            "days",
            op(
                "sub",
                vec![
                    s.get("now")?.m("date", vec![])?,
                    s.get("date")?
                        .call(vec![s.get("now")?.attr("year")?, v(1i64), v(1i64)])?,
                ],
            )?
            .attr("days")?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                    v("С начала года прошло "),
                    format_field(
                        s.get("_count_words")?.call(vec![s.get("days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_plural")?.call(vec![
                            s.get("days")?,
                            v("день"),
                            v("дня"),
                            v("дней"),
                        ])?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ],
        )?])?));
    }
    s.set("span_q", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?сколько (?:часов|час|часа|минут|минуты|минута)? ?(?:осталось |еще )?(?:до )?(нового года|конца года|полуночи)"),s.get("clock_query")?])?)?;

    if s.get("span_q")?.truth()? {
        s.set(
            "now",
            s.get("datetime")?.m(
                "now",
                vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?],
            )?,
        )?;

        s.set("kind", s.get("span_q")?.at(v(1i64))?)?;

        if op("eq", vec![s.get("kind")?, v("полуночи")])?.truth()? {
            s.set(
                "target",
                op(
                    "add",
                    vec![
                        s.get("now")?,
                        s.get("timedelta")?.kw(vec![], vec![("days", v(1i64))])?,
                    ],
                )?
                .attr("replace")?
                .kw(
                    vec![],
                    vec![
                        ("hour", v(0i64)),
                        ("minute", v(0i64)),
                        ("second", v(0i64)),
                        ("microsecond", v(0i64)),
                    ],
                )?,
            )?;

            s.set("lead", v("До полуночи"))?;
        } else {
            s.set(
                "target",
                s.get("now")?.attr("replace")?.kw(
                    vec![],
                    vec![
                        (
                            "year",
                            op("add", vec![s.get("now")?.attr("year")?, v(1i64)])?,
                        ),
                        ("month", v(1i64)),
                        ("day", v(1i64)),
                        ("hour", v(0i64)),
                        ("minute", v(0i64)),
                        ("second", v(0i64)),
                        ("microsecond", v(0i64)),
                    ],
                )?,
            )?;

            s.set("lead", {
                if op("eq", vec![s.get("kind")?, v("нового года")])?.truth()? {
                    v("До Нового года")
                } else {
                    v("До конца года")
                }
            })?;
        }
        s.set(
            "seconds",
            op("sub", vec![s.get("target")?, s.get("now")?])?.m("total_seconds", vec![])?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
            vec![
                format_field(s.get("lead")?, "", v(""))?,
                v(" осталось "),
                format_field(
                    s.get("_span_spoken")?.call(vec![s.get("seconds")?])?,
                    "",
                    v(""),
                )?,
                v("."),
            ],
        )?])?));
    }
    s.set("city_time", s.get("re")?.m("fullmatch",vec![v("(?:а |ну )?(?:который (?:сейчас )?час|сколько (?:сейчас )?(?:времени|время)|какое (?:сейчас )?время) (?:в|во) (.+)"),s.get("clock_query")?])?)?;

    if s.get("city_time")?.truth()? {
        s.set(
            "found",
            s.get("_CITY_TZ")?.m(
                "get",
                vec![s.get("city_time")?.at(v(1i64))?.m("strip", vec![])?],
            )?,
        )?;

        if s.get("found")?.truth()? {
            {
                let [part0, part1] = s.get("found")?.unpack()?;
                s.set("city", part0)?;
                s.set("zone", part1)?;
            }
            match (match (|| -> Body {
                s.set(
                    "now",
                    s.get("datetime")?
                        .m("now", vec![s.get("ZoneInfo")?.call(vec![s.get("zone")?])?])?,
                )?;

                Ok(Flow::Next)
            })() {
                Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body {
                    s.set("now", none())?;

                    Ok(Flow::Next)
                })(),
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            if !s.get("now")?.is(none()) {
                s.set(
                    "where",
                    op(
                        "add",
                        vec![
                            s.get("city")?.at(v(0i64))?.m("upper", vec![])?,
                            s.get("city")?.at(slice(v(1i64), none(), none())?)?,
                        ],
                    )?,
                )?;

                return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(
                    vec![
                        format_field(s.get("where")?, "", v(""))?,
                        v(" сейчас "),
                        format_field(
                            s.get("_number")?.call(vec![s.get("now")?.attr("hour")?])?,
                            "",
                            v(""),
                        )?,
                        v(" "),
                        format_field(
                            s.get("_plural")?.call(vec![
                                s.get("now")?.attr("hour")?,
                                v("час"),
                                v("часа"),
                                v("часов"),
                            ])?,
                            "",
                            v(""),
                        )?,
                        v(" "),
                        format_field(
                            s.get("_number")?.kw(
                                vec![s.get("now")?.attr("minute")?],
                                vec![("feminine", v(true))],
                            )?,
                            "",
                            v(""),
                        )?,
                        v(" "),
                        format_field(
                            s.get("_plural")?.call(vec![
                                s.get("now")?.attr("minute")?,
                                v("минута"),
                                v("минуты"),
                                v("минут"),
                            ])?,
                            "",
                            v(""),
                        )?,
                        v("."),
                    ],
                )?])?));
            }
        }
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:сейчас )?(?:который (?:сейчас )?час|сколько (?:сейчас )?(?:времени|время)(?: сейчас)?|какое (?:сейчас )?время|текущее время|время(?: сейчас)?|время (?:сколько|который (?:сейчас )?час|сейчас сколько))"),s.get("clock_query")?])?.truth()?{
s.set("now", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![s.get("timezone")?])?])?)?;

return Ok(Flow::Return(s.get("IntentResult")?.call(vec![combine(vec![v("Сейчас "),format_field(s.get("_number")?.call(vec![s.get("now")?.attr("hour")?])?,"",v(""))?,v(" "),format_field(s.get("_plural")?.call(vec![s.get("now")?.attr("hour")?,v("час"),v("часа"),v("часов")])?,"",v(""))?,v(" "),format_field(s.get("_number")?.kw(vec![s.get("now")?.attr("minute")?],vec![("feminine",v(true))])?,"",v(""))?,v(" "),format_field(s.get("_plural")?.call(vec![s.get("now")?.attr("minute")?,v("минута"),v("минуты"),v("минут")])?,"",v(""))?,v(".")])?])?));

}
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(хватит|молчи|отмена|тихо|помолчи)( пожалуйста)?"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![])?));
    }
    s.set(
        "polite",
        v(" ").m(
            "join",
            vec![
                s.get("re")?
                    .m("sub", vec![v("\\bпожалуйста\\b"), v(" "), s.get("t")?])?
                    .m("split", vec![])?,
            ],
        )?,
    )?;

    s.set(
        "volume",
        v(" ").m(
            "join",
            vec![
                s.get("re")?
                    .m(
                        "sub",
                        vec![
                            v("\\b(?:чуть|немного|чуточку|слегка)\\b"),
                            v(" "),
                            s.get("polite")?,
                        ],
                    )?
                    .m("split", vec![])?,
            ],
        )?,
    )?;

    if !(s
        .get("text")?
        .m("rstrip", vec![])?
        .m("endswith", vec![v("?")])?
        .truth()?)
    {
        s.set(
            "correction",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("не (?:по)?(громче|тише) а (?:по)?(тише|громче)"),
                    s.get("volume")?,
                ],
            )?,
        )?;

        if (s.get("correction")?.truth()?
            && op(
                "ne",
                vec![
                    s.get("correction")?.at(v(1i64))?,
                    s.get("correction")?.at(v(2i64))?,
                ],
            )?
            .truth()?)
        {
            s.set("volume", s.get("correction")?.at(v(2i64))?)?;
        }
    }
    s.set(
        "_what",
        v("( музыку| музыка| звук| громкость| песню| трек)?"),
    )?;

    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(музыку|звук|громкость),? (?:потише|тише)(?:,? пожалуйста)?"),
                s.get("volume")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("IntentResult")?.kw(
            vec![],
            vec![(
                "directives",
                list(vec![s.get("client_action")?.call(vec![v("sound_quiter")])?])?,
            )],
        )?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(музыку|звук),? (?:погромче|громче)(?:,? пожалуйста)?"),
                s.get("volume")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("IntentResult")?.kw(
            vec![],
            vec![(
                "directives",
                list(vec![s.get("client_action")?.call(vec![v("sound_louder")])?])?,
            )],
        )?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("приглуши(?: музыку| звук| громкость| телевизор| колонку)?(?:,? пожалуйста)?"),
                s.get("volume")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("IntentResult")?.kw(
            vec![],
            vec![(
                "directives",
                list(vec![s.get("client_action")?.call(vec![v("sound_quiter")])?])?,
            )],
        )?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(убавь|прибавь)(?: звук| громкость| музыку)?(?: на колонке)?(?:,? пожалуйста)?"),
                s.get("volume")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("IntentResult")?.kw(
            vec![],
            vec![(
                "directives",
                list(vec![s.get("client_action")?.call(vec![{
                    if s.get("volume")?
                        .m("startswith", vec![v("убавь")])?
                        .truth()?
                    {
                        v("sound_quiter")
                    } else {
                        v("sound_louder")
                    }
                }])?])?,
            )],
        )?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                combine(vec![
                    v("(сделай|сделать|поставь|можно)?"),
                    format_field(s.get("_what")?, "", v(""))?,
                    v(" ?(погромче|громче|прибавь|увеличь громкость|еще громче)"),
                    format_field(s.get("_what")?, "", v(""))?,
                ])?,
                s.get("volume")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("IntentResult")?.kw(
            vec![],
            vec![(
                "directives",
                list(vec![s.get("client_action")?.call(vec![v("sound_louder")])?])?,
            )],
        )?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                combine(vec![
                    v("(сделай|сделать|поставь|можно)?"),
                    format_field(s.get("_what")?, "", v(""))?,
                    v(" ?(потише|тише|убавь|уменьши громкость|еще тише)"),
                    format_field(s.get("_what")?, "", v(""))?,
                ])?,
                s.get("volume")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("IntentResult")?.kw(
            vec![],
            vec![(
                "directives",
                list(vec![s.get("client_action")?.call(vec![v("sound_quiter")])?])?,
            )],
        )?));
    }
    if s.bind(
        "result",
        s.get("_volume")?
            .call(vec![s.get("text")?, s.get("polite")?])?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(s.get("result")?));
    }
    if s.get("re")?
        .m(
            "search",
            vec![
                v("\\b(включи|запусти)\\b.*\\b(блютуз|bluetooth)\\b"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![
            v("Включаю блютуз."),
            list(vec![
                s.get("client_action")?.call(vec![v("start_bluetooth")])?,
            ])?,
        ])?));
    }
    if s.get("re")?
        .m(
            "search",
            vec![
                v("\\b(выключи|отключи)\\b.*\\b(блютуз|bluetooth)\\b"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("IntentResult")?.call(vec![
            v("Выключаю блютуз."),
            list(vec![
                s.get("client_action")?.call(vec![v("stop_bluetooth")])?,
            ])?,
        ])?));
    }
    if s.get("re")?.m("fullmatch",vec![v("(давай )?(начнем сначала|новый (диалог|разговор)|забудь (все|наш разговор)|сбрось (диалог|контекст))"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(s.get("IntentResult")?.kw(vec![v("Хорошо, начнём заново.")],vec![("reset_dialog",v(true))])?));

}
    Ok(Flow::Return(none()))
}

// Единый диспетчер встроенных маршрутов для ОБОИХ каналов.
//
// Голос (uniproxy) ходит через match()/match_music() напрямую — они остаются
// совместимыми обёртками. Панель/чат (/assistant/ask) и любой будущий потребитель
// вызывают route(): сначала общий match(), затем match_music(); результат один,
// фразы «что дальше в очереди ЗГПД?» одинаково распознаются во всех каналах.
//
// «queue» возвращается не пустым текстом (панель не уходит в LLM и не озвучивает
// служебный маркер), а kind="queue" — вызывающий слой сам строит ответ об очереди
// (голос уже умеет в uniproxy._queue_preview).
fn handle_route(s: Scope) -> Body {
    s.set(
        "r",
        s.get("match")?
            .call(vec![s.get("text")?, s.get("timezone")?])?,
    )?;

    if !s.get("r")?.is(none()) {
        return Ok(Flow::Return(s.get("r")?));
    }
    s.set("m", s.get("match_music")?.call(vec![s.get("text")?])?)?;

    if s.get("m")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1] = s.get("m")?.unpack()?;
        s.set("action", part0)?;
        s.set("query", part1)?;
    }
    if op("eq", vec![s.get("action")?, v("queue")])?.truth()? {
        return Ok(Flow::Return(s.get("IntentResult")?.kw(
            vec![],
            vec![
                (
                    "text",
                    v("Вопрос об очереди обрабатывается голосовым слоем."),
                ),
                ("kind", v("queue")),
            ],
        )?));
    }
    if tuple(vec![
        v("wave"),
        v("search"),
        v("next"),
        v("prev"),
        v("pause"),
        v("resume"),
        v("what"),
        v("like"),
        v("dislike"),
        v("enqueue"),
        v("seek"),
        v("position"),
        v("remaining"),
    ])?
    .has(s.get("action")?)?
    {
        s.set(
            "reply",
            op(
                "add",
                vec![
                    op(
                        "add",
                        vec![v("Музыкальная команда колонке: "), s.get("action")?],
                    )?,
                    {
                        if s.get("query")?.truth()? {
                            op(
                                "add",
                                vec![op("add", vec![v(" «"), s.get("query")?])?, v("»")],
                            )?
                        } else {
                            v("")
                        }
                    },
                ],
            )?,
        )?;

        return Ok(Flow::Return(s.get("IntentResult")?.kw(
            vec![],
            vec![
                (
                    "text",
                    op(
                        "add",
                        vec![
                            s.get("reply")?,
                            v(". Её запускает колонка голосом — панель плеером не управляет."),
                        ],
                    )?,
                ),
                ("kind", v("music")),
            ],
        )?));
    }
    Ok(Flow::Return(none()))
}

fn handle_plural(s: Scope) -> Body {
    return Ok(Flow::Return({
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
            s.get("many")?
        } else {
            {
                if op("eq", vec![op("mod", vec![s.get("n")?, v(10i64)])?, v(1i64)])?.truth()? {
                    s.get("one")?
                } else {
                    {
                        if {
                            let left = v(2i64);
                            let right = op("mod", vec![s.get("n")?, v(10i64)])?;
                            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                                let left = right;
                                let right = v(4i64);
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
                            s.get("few")?
                        } else {
                            s.get("many")?
                        }
                    }
                }
            }
        }
    }));
    Ok(Flow::Next)
}

fn handle_number(s: Scope) -> Body {
    s.set(
        "units",
        list(vec![
            v("ноль"),
            {
                if s.get("feminine")?.truth()? {
                    v("одна")
                } else {
                    v("один")
                }
            },
            {
                if s.get("feminine")?.truth()? {
                    v("две")
                } else {
                    v("два")
                }
            },
            v("три"),
            v("четыре"),
            v("пять"),
            v("шесть"),
            v("семь"),
            v("восемь"),
            v("девять"),
            v("десять"),
            v("одиннадцать"),
            v("двенадцать"),
            v("тринадцать"),
            v("четырнадцать"),
            v("пятнадцать"),
            v("шестнадцать"),
            v("семнадцать"),
            v("восемнадцать"),
            v("девятнадцать"),
        ])?,
    )?;

    if op("lt", vec![s.get("n")?, v(20i64)])?.truth()? {
        return Ok(Flow::Return(s.get("units")?.at(s.get("n")?)?));
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            list(vec![
                v(""),
                v(""),
                v("двадцать"),
                v("тридцать"),
                v("сорок"),
                v("пятьдесят"),
                v("шестьдесят"),
                v("семьдесят"),
                v("восемьдесят"),
                v("девяносто"),
            ])?
            .at(op("floordiv", vec![s.get("n")?, v(10i64)])?)?,
            {
                if op("mod", vec![s.get("n")?, v(10i64)])?.truth()? {
                    op(
                        "add",
                        vec![
                            v(" "),
                            s.get("units")?
                                .at(op("mod", vec![s.get("n")?, v(10i64)])?)?,
                        ],
                    )?
                } else {
                    v("")
                }
            },
        ],
    )?));
    Ok(Flow::Next)
}

// Количественное числительное до 999: «десять дней», «триста шестьдесят пять дней».
fn handle_count_words(s: Scope) -> Body {
    if op("lt", vec![s.get("n")?, v(100i64)])?.truth()? {
        return Ok(Flow::Return(s.get("_number")?.call(vec![s.get("n")?])?));
    }
    s.set(
        "hundreds",
        tuple(vec![
            v(""),
            v("сто"),
            v("двести"),
            v("триста"),
            v("четыреста"),
            v("пятьсот"),
            v("шестьсот"),
            v("семьсот"),
            v("восемьсот"),
            v("девятьсот"),
        ])?,
    )?;

    s.set("rest", op("mod", vec![s.get("n")?, v(100i64)])?)?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            s.get("hundreds")?
                .at(op("floordiv", vec![s.get("n")?, v(100i64)])?)?,
            {
                if s.get("rest")?.truth()? {
                    op(
                        "add",
                        vec![v(" "), s.get("_number")?.call(vec![s.get("rest")?])?],
                    )?
                } else {
                    v("")
                }
            },
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_day_words(s: Scope) -> Body {
    s.set(
        "first",
        tuple(vec![
            v(""),
            v("первое"),
            v("второе"),
            v("третье"),
            v("четвёртое"),
            v("пятое"),
            v("шестое"),
            v("седьмое"),
            v("восьмое"),
            v("девятое"),
            v("десятое"),
            v("одиннадцатое"),
            v("двенадцатое"),
            v("тринадцатое"),
            v("четырнадцатое"),
            v("пятнадцатое"),
            v("шестнадцатое"),
            v("семнадцатое"),
            v("восемнадцатое"),
            v("девятнадцатое"),
        ])?,
    )?;

    if op("lt", vec![s.get("day")?, v(20i64)])?.truth()? {
        return Ok(Flow::Return(s.get("first")?.at(s.get("day")?)?));
    }
    if tuple(vec![v(20i64), v(30i64)])?.has(s.get("day")?)? {
        return Ok(Flow::Return({
            if op("eq", vec![s.get("day")?, v(20i64)])?.truth()? {
                v("двадцатое")
            } else {
                v("тридцатое")
            }
        }));
    }
    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    s.get("_number")?.call(vec![op(
                        "mul",
                        vec![op("floordiv", vec![s.get("day")?, v(10i64)])?, v(10i64)],
                    )?])?,
                    v(" "),
                ],
            )?,
            s.get("first")?
                .at(op("mod", vec![s.get("day")?, v(10i64)])?)?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_year_words(s: Scope) -> Body {
    // Родительный падеж: «две тысячи двадцать шестого года». Никаких цифр в TTS.
    s.set(
        "thousands",
        tuple(vec![
            v(""),
            v("тысяча"),
            v("две тысячи"),
            v("три тысячи"),
            v("четыре тысячи"),
            v("пять тысяч"),
            v("шесть тысяч"),
            v("семь тысяч"),
            v("восемь тысяч"),
            v("девять тысяч"),
        ])?,
    )?;

    s.set(
        "hundreds",
        tuple(vec![
            v(""),
            v("сто"),
            v("двести"),
            v("триста"),
            v("четыреста"),
            v("пятьсот"),
            v("шестьсот"),
            v("семьсот"),
            v("восемьсот"),
            v("девятьсот"),
        ])?,
    )?;

    s.set(
        "first",
        tuple(vec![
            v(""),
            v("первого"),
            v("второго"),
            v("третьего"),
            v("четвёртого"),
            v("пятого"),
            v("шестого"),
            v("седьмого"),
            v("восьмого"),
            v("девятого"),
            v("десятого"),
            v("одиннадцатого"),
            v("двенадцатого"),
            v("тринадцатого"),
            v("четырнадцатого"),
            v("пятнадцатого"),
            v("шестнадцатого"),
            v("семнадцатого"),
            v("восемнадцатого"),
            v("девятнадцатого"),
        ])?,
    )?;

    s.set(
        "tens",
        dict(vec![
            (v(20i64), v("двадцатого")),
            (v(30i64), v("тридцатого")),
            (v(40i64), v("сорокового")),
            (v(50i64), v("пятидесятого")),
            (v(60i64), v("шестидесятого")),
            (v(70i64), v("семидесятого")),
            (v(80i64), v("восьмидесятого")),
            (v(90i64), v("девяностого")),
        ])?,
    )?;

    {
        let [part0, part1, part2] = tuple(vec![
            op("floordiv", vec![s.get("year")?, v(1000i64)])?,
            op(
                "floordiv",
                vec![op("mod", vec![s.get("year")?, v(1000i64)])?, v(100i64)],
            )?,
            op("mod", vec![s.get("year")?, v(100i64)])?,
        ])?
        .unpack()?;
        s.set("k", part0)?;
        s.set("h", part1)?;
        s.set("rest", part2)?;
    }
    if s.get("rest")?.truth()? {
        s.set("ending", {
            if op("lt", vec![s.get("rest")?, v(20i64)])?.truth()? {
                s.get("first")?.at(s.get("rest")?)?
            } else {
                {
                    if op(
                        "eq",
                        vec![op("mod", vec![s.get("rest")?, v(10i64)])?, v(0i64)],
                    )?
                    .truth()?
                    {
                        s.get("tens")?.at(s.get("rest")?)?
                    } else {
                        op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        s.get("_number")?.call(vec![op(
                                            "mul",
                                            vec![
                                                op("floordiv", vec![s.get("rest")?, v(10i64)])?,
                                                v(10i64),
                                            ],
                                        )?])?,
                                        v(" "),
                                    ],
                                )?,
                                s.get("first")?
                                    .at(op("mod", vec![s.get("rest")?, v(10i64)])?)?,
                            ],
                        )?
                    }
                }
            }
        })?;

        return Ok(Flow::Return(v(" ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = tuple(vec![
                    s.get("thousands")?.at(s.get("k")?)?,
                    s.get("hundreds")?.at(s.get("h")?)?,
                    s.get("ending")?,
                ])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("x", item?)?;
                        if !(s.get("x")?.truth()?) {
                            continue;
                        }
                        io.emit(s.get("x")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?));
    }
    if s.get("h")?.truth()? {
        s.set(
            "ending",
            tuple(vec![
                v(""),
                v("сотого"),
                v("двухсотого"),
                v("трёхсотого"),
                v("четырёхсотого"),
                v("пятисотого"),
                v("шестисотого"),
                v("семисотого"),
                v("восьмисотого"),
                v("девятисотого"),
            ])?
            .at(s.get("h")?)?,
        )?;

        return Ok(Flow::Return(v(" ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = tuple(vec![s.get("thousands")?.at(s.get("k")?)?, s.get("ending")?])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("x", item?)?;
                        if !(s.get("x")?.truth()?) {
                            continue;
                        }
                        io.emit(s.get("x")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?));
    }
    return Ok(Flow::Return(
        tuple(vec![
            v(""),
            v("тысячного"),
            v("двухтысячного"),
            v("трёхтысячного"),
            v("четырёхтысячного"),
            v("пятитысячного"),
            v("шеститысячного"),
            v("семитысячного"),
            v("восьмитысячного"),
            v("девятитысячного"),
        ])?
        .at(s.get("k")?)?,
    ));
    Ok(Flow::Next)
}

fn handle_resume_after_return(s: Scope) -> Body {
    s.set("back", v("я (?:вернул(?:ся|ась)|снова здесь)"))?;

    s.set(
        "resume",
        v("(?:давай )?(?:дальше|продолжай|продолжим)(?: давай)?"),
    )?;

    return Ok(Flow::Return({
        let value = v(!(s
            .get("text")?
            .m("rstrip", vec![])?
            .m("endswith", vec![v("?")])?
            .truth()?));
        if !value.truth()? {
            value
        } else {
            s.get("bool")?.call(vec![s.get("re")?.m(
                "fullmatch",
                vec![
                    combine(vec![
                        v("(?:ну )?(?:"),
                        format_field(s.get("resume")?, "", v(""))?,
                        v(" "),
                        format_field(s.get("back")?, "", v(""))?,
                        v("|"),
                        format_field(s.get("back")?, "", v(""))?,
                        v(" "),
                        format_field(s.get("resume")?, "", v(""))?,
                        v(")(?: пожалуйста)?"),
                    ])?,
                    s.get("_norm")?.call(vec![s.get("text")?])?,
                ],
            )?])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_volume_request(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("bool")?.call(vec![s.get("re")?.m(
        "match",
        vec![
            s.get("_VOLUME_REQUEST")?,
            s.get("_norm")?.call(vec![s.get("text")?])?,
        ],
    )?])?));
    Ok(Flow::Next)
}

fn handle_named_song(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("bool")?.call(vec![s.get("re")?.m(
        "fullmatch",
        vec![
            op(
                "add",
                vec![
                    s.get("_PLAY")?,
                    v(" (?:пожалуйста )?(?:песню|трек|композицию) .+"),
                ],
            )?,
            s.get("_norm")?.call(vec![s.get("text")?])?,
        ],
    )?])?));
    Ok(Flow::Next)
}

// Музыкальная команда -> (действие, запрос).
//
// Действия: wave, search, next, prev, pause, resume, what, like, dislike.
fn handle_match_music(s: Scope) -> Body {
    s.set(
        "t",
        s.get("_norm")?
            .call(vec![s.get("strip_wake_word")?.call(vec![
                s.get("strip_wake_word")?.call(vec![s.get("text")?])?,
            ])?])?,
    )?;

    if !(s.get("t")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    if s.get("length_timer")?.call(vec![s.get("text")?])?.truth()? {
        return Ok(Flow::Return(none()));
    }
    if s.bind("move", s.get("media_move")?.call(vec![s.get("text")?])?)?
        .truth()?
    {
        if op("eq", vec![s.get("move")?.attr("target")?, v("music")])?.truth()? {
            return Ok(Flow::Return(tuple(vec![
                v("seek"),
                s.get("str")?.call(vec![s.get("move")?.attr("seconds")?])?,
            ])?));
        }
        return Ok(Flow::Return(none()));
    }
    s.set(
        "question",
        s.get("text")?
            .m("strip", vec![])?
            .m("endswith", vec![v("?")])?,
    )?;

    if s.get("_tracks")?.truth()? {
        return Ok(Flow::Return(
            s.get("_tracks")?
                .m("resolve", vec![s.get("t")?, s.get("question")?])?,
        ));
    }
    s.set("words", s.get("t")?.m("split", vec![])?)?;

    s.set("rating", {
let value=op("le",vec![s.get("len")?.call(vec![s.get("words")?])?,v(6i64)])?;if !value.truth()? {value} else { {
let value=v(!tuple(vec![v("что"),v("кто"),v("почему"),v("как"),v("какая"),v("какой"),v("какие")])?.has(s.get("words")?.at(v(0i64))?)?);if !value.truth()? {value} else { {
let value=v(!s.get("words")?.has(v("тебе"))?);if !value.truth()? {value} else { {
let value=v(!(s.get("question")?.truth()?));if !value.truth()? {value} else { {
let value=v(!(s.get("re")?.m("search",vec![v("\\b(фильм\\w*|сериал\\w*|телевизор\\w*|кино)\\b"),s.get("t")?])?.truth()?));if value.truth()? {value} else { s.get("re")?.m("search",vec![v("\\b(песн\\w*|трек\\w*|саундтрек\\w*|музык\\w*)\\b"),s.get("t")?])? }
} }
} }
} }
} }
})?;

    for item in s.get("_TRACK_RULES")?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("action", part0)?;
            s.set("pattern", part1)?;
        }
        s.set(
            "match",
            s.get("re")?
                .m("fullmatch", vec![s.get("pattern")?, s.get("t")?])?,
        )?;

        if !(s.get("match")?.truth()?) {
            if (s.get("rating")?.truth()?
                && op("eq", vec![s.get("action")?, v("dislike")])?.truth()?
                && s.get("re")?
                    .m(
                        "search",
                        vec![v("\\bне (нравится|понравилось|нравятся)\\b"), s.get("t")?],
                    )?
                    .truth()?)
            {
                return Ok(Flow::Return(tuple(vec![v("dislike"), v("")])?));
            }
            if (s.get("rating")?.truth()?
                && op("eq", vec![s.get("action")?, v("like")])?.truth()?
                && s.get("re")?
                    .m(
                        "search",
                        vec![v("\\b(нравится|понравилось|нравятся)\\b"), s.get("t")?],
                    )?
                    .truth()?)
            {
                return Ok(Flow::Return(tuple(vec![v("like"), v("")])?));
            }
            continue;
        }
        if op("eq", vec![s.get("action")?, v("enqueue_suffix")])?.truth()? {
            return Ok(Flow::Return(tuple(vec![
                v("enqueue"),
                s.get("re")?
                    .m(
                        "sub",
                        vec![
                            v("(?:^|\\s)пожалуйста(?:\\s|$)"),
                            v(" "),
                            s.get("match")?.at(v(1i64))?,
                        ],
                    )?
                    .m("strip", vec![])?,
            ])?));
        }
        if op("eq", vec![s.get("action")?, v("enqueue_prefix")])?.truth()? {
            return Ok(Flow::Return(tuple(vec![
                v("enqueue"),
                s.get("match")?
                    .at(v(1i64))?
                    .m("removesuffix", vec![v(" пожалуйста")])?
                    .m("strip", vec![])?,
            ])?));
        }
        if op("ne", vec![s.get("action")?, v("search")])?.truth()? {
            return Ok(Flow::Return(tuple(vec![s.get("action")?, v("")])?));
        }
        if s.get("volume_request")?.call(vec![s.get("t")?])?.truth()? {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "query",
            s.get("match")?
                .at(v(4i64))?
                .m("removesuffix", vec![v(" пожалуйста")])?
                .m("strip", vec![])?,
        )?;

        if !(s.get("match")?.at(v(3i64))?.truth()?) {
            if tuple(vec![v("погромче"), v("потише")])?.has(s.get("query")?)? {
                return Ok(Flow::Return(none()));
            }
            s.set(
                "query",
                s.get("re")?.m(
                    "sub",
                    vec![v("^(погромче|потише)\\s+"), v(""), s.get("query")?],
                )?,
            )?;

            s.set("guard", s.get("query")?.m("split", vec![])?)?;

            for item in s.get("range")?.call(vec![v(2i64)])?.items()? {
                s.set("_", item?)?;
                if (!(s.get("guard")?.truth()?)
                    || !s.get("_TRACK_MODS")?.has(s.get("guard")?.at(v(0i64))?)?)
                {
                    break;
                }
                let _ = s.get("guard")?.m("pop", vec![v(0i64)])?;
            }
            if s.get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("_TRACK_BLOCK")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("p", item?)?;
                            io.emit(s.get("re")?.m(
                                "fullmatch",
                                vec![s.get("p")?, v(" ").m("join", vec![s.get("guard")?])?],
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
        }
        if (s
            .get("query")?
            .m("startswith", vec![v("на паузу")])?
            .truth()?
            && s.get("query")?.has(v("таймер"))?)
        {
            return Ok(Flow::Return(none()));
        }
        if s.get("query")?.truth()? {
            return Ok(Flow::Return(tuple(vec![v("search"), s.get("query")?])?));
        }
    }
    Ok(Flow::Return(none()))
}
