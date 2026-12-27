use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "maintenance._int" => finish(handle_int(s)),
        "maintenance.parse" => finish(handle_parse(s)),
        "maintenance.read" => task(io.clone(), handle_read(s, io)),
        "maintenance.waste_phrase" => finish(handle_waste_phrase(s)),
        "maintenance.issues" => finish(handle_issues(s)),
        "maintenance.kinds" => finish(handle_kinds(s)),
        "maintenance.short_line" => finish(handle_short_line(s)),
        "maintenance.report" => finish(handle_report(s)),
        "maintenance.run_action" => task(io.clone(), handle_run_action(s, io)),
        "maintenance.handle_voice" => task(io.clone(), handle_handle_voice(s, io)),
        "maintenance._plural_days" => finish(handle_plural_days(s)),
        "maintenance.plural_times" => finish(handle_plural_times(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_int(s: Scope) -> Body {
    match (match (|| -> Body {
        s.set("number", s.get("int")?.call(vec![s.get("value")?])?)?;

        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(none())) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    return Ok(Flow::Return({
        if op("ge", vec![s.get("number")?, v(0i64)])?.truth()? {
            s.get("number")?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

// Состояние лотка -> расходники. Неполные или битые поля не ломают отчёт.
fn handle_parse(s: Scope) -> Body {
    if !(s
        .get("isinstance")?
        .call(vec![s.get("device")?, s.get("dict")?])?
        .truth()?)
    {
        return Ok(Flow::Return(
            s.get("Consumables")?
                .kw(vec![], vec![("error", v("лоток ответил некорректно"))])?,
        ));
    }
    s.set(
        "out",
        s.get("Consumables")?.kw(
            vec![],
            vec![
                ("ok", v(true)),
                (
                    "state",
                    s.get("str")?.call(vec![{
                        let value = s.get("device")?.m("get", vec![v("state")])?;
                        if value.truth()? { value } else { v("") }
                    }])?,
                ),
            ],
        )?,
    )?;

    s.set("waste", {
        if s.get("isinstance")?
            .call(vec![
                s.get("device")?.m("get", vec![v("waste_bin")])?,
                s.get("dict")?,
            ])?
            .truth()?
        {
            s.get("device")?.m("get", vec![v("waste_bin")])?
        } else {
            dict(vec![])?
        }
    })?;

    {
        let value = s
            .get("_int")?
            .call(vec![s.get("waste")?.m("get", vec![v("percent")])?])?;
        s.get("out")?.field("waste_percent", value)?;
    }
    {
        let value = s
            .get("_int")?
            .call(vec![s.get("waste")?.m("get", vec![v("uses")])?])?;
        s.get("out")?.field("waste_uses", value)?;
    }
    {
        let value = s
            .get("_int")?
            .call(vec![s.get("waste")?.m("get", vec![v("max_uses")])?])?;
        s.get("out")?.field("waste_max", value)?;
    }
    {
        let value = {
            let value = s
                .get("bool")?
                .call(vec![s.get("waste")?.m("get", vec![v("needs_attention")])?])?;
            if value.truth()? {
                value
            } else {
                {
                    let value = v(!s.get("out")?.attr("waste_uses")?.is(none()));
                    if !value.truth()? {
                        value
                    } else {
                        {
                            let value = s.get("out")?.attr("waste_max")?;
                            if !value.truth()? {
                                value
                            } else {
                                op(
                                    "ge",
                                    vec![
                                        op(
                                            "truediv",
                                            vec![
                                                s.get("out")?.attr("waste_uses")?,
                                                s.get("out")?.attr("waste_max")?,
                                            ],
                                        )?,
                                        s.get("WASTE_WARN_RATIO")?,
                                    ],
                                )?
                            }
                        }
                    }
                }
            }
        };
        s.get("out")?.field("waste_attention", value)?;
    }
    s.set("deodorant", {
        if s.get("isinstance")?
            .call(vec![
                s.get("device")?.m("get", vec![v("deodorant")])?,
                s.get("dict")?,
            ])?
            .truth()?
        {
            s.get("device")?.m("get", vec![v("deodorant")])?
        } else {
            dict(vec![])?
        }
    })?;

    {
        let value = s
            .get("_int")?
            .call(vec![s.get("deodorant")?.m("get", vec![v("days_left")])?])?;
        s.get("out")?.field("deodorant_days", value)?;
    }
    s.set("today", {
        if s.get("isinstance")?
            .call(vec![
                s.get("device")?.m("get", vec![v("today")])?,
                s.get("dict")?,
            ])?
            .truth()?
        {
            s.get("device")?.m("get", vec![v("today")])?
        } else {
            dict(vec![])?
        }
    })?;

    {
        let value = s
            .get("_int")?
            .call(vec![s.get("today")?.m("get", vec![v("visits")])?])?;
        s.get("out")?.field("visits_today", value)?;
    }
    {
        let value = s
            .get("_int")?
            .call(vec![s.get("today")?.m("get", vec![v("cleanings")])?])?;
        s.get("out")?.field("cleanings_today", value)?;
    }
    s.set("visit", {
        if s.get("isinstance")?
            .call(vec![
                s.get("device")?.m("get", vec![v("last_visit")])?,
                s.get("dict")?,
            ])?
            .truth()?
        {
            s.get("device")?.m("get", vec![v("last_visit")])?
        } else {
            dict(vec![])?
        }
    })?;

    {
        let value = s.get("str")?.call(vec![{
            let value = s.get("visit")?.m("get", vec![v("cat_name")])?;
            if value.truth()? { value } else { v("") }
        }])?;
        s.get("out")?.field("cat_name", value)?;
    }
    s.set("stamp", {
        if s.get("isinstance")?
            .call(vec![
                s.get("device")?.m("get", vec![v("last_cleaning")])?,
                s.get("dict")?,
            ])?
            .truth()?
        {
            {
                let value = s.get("device")?.m("get", vec![v("last_cleaning")])?;
                if value.truth()? { value } else { dict(vec![])? }
            }
            .m("get", vec![v("ts")])?
        } else {
            none()
        }
    })?;

    if (s
        .get("isinstance")?
        .call(vec![
            s.get("stamp")?,
            tuple(vec![s.get("int")?, s.get("float")?])?,
        ])?
        .truth()?
        && op("gt", vec![s.get("stamp")?, v(0i64)])?.truth()?)
    {
        {
            let value = {
                if op("gt", vec![s.get("stamp")?, v(100000000000.0f64)])?.truth()? {
                    op("truediv", vec![s.get("stamp")?, v(1000i64)])?
                } else {
                    s.get("stamp")?
                }
            };
            s.get("out")?.field("last_cleaning", value)?;
        }
    }
    Ok(Flow::Return(s.get("out")?))
}

// Один запрос к лотку; любая неисправность превращается в ok=False, а не в исключение.
async fn handle_read(s: Scope, io: Events) -> Body {
    match (match async {
        return Ok(Flow::Return(s.get("parse")?.call(vec![
                io.wait(
                    s.get("asyncio")?.m(
                        "wait_for",
                        vec![
                            s.get("lotok")?
                                .m("_request", vec![v("GET"), v("/device")])?,
                            s.get("timeout")?,
                        ],
                    )?,
                )
                .await?,
            ])?));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("asyncio")?.attr("TimeoutError")?) => {
            (|| -> Body {
                return Ok(Flow::Return(
                    s.get("Consumables")?
                        .kw(vec![], vec![("error", v("лоток не ответил вовремя"))])?,
                ));
                Ok(Flow::Next)
            })()
        }
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body {
                return Ok(Flow::Return(s.get("Consumables")?.kw(
                    vec![],
                    vec![("error", {
                        let value = s.get("str")?.call(vec![s.get("exc")?])?;
                        if value.truth()? {
                            value
                        } else {
                            v("лоток не ответил")
                        }
                    })],
                )?));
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

fn handle_waste_phrase(s: Scope) -> Body {
    if s.get("c")?.attr("waste_attention")?.truth()? {
        s.set("detail", {
            if (!s.get("c")?.attr("waste_uses")?.is(none())
                && s.get("c")?.attr("waste_max")?.truth()?)
            {
                combine(vec![
                    v("использован "),
                    format_field(s.get("c")?.attr("waste_uses")?, "", v(""))?,
                    v(" раз из "),
                    format_field(s.get("c")?.attr("waste_max")?, "", v(""))?,
                ])?
            } else {
                {
                    if !s.get("c")?.attr("waste_percent")?.is(none()) {
                        combine(vec![
                            v("заполнен на "),
                            format_field(s.get("c")?.attr("waste_percent")?, "", v(""))?,
                            v(" процентов"),
                        ])?
                    } else {
                        v("")
                    }
                }
            }
        })?;

        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        v("Контейнер лотка пора опорожнить"),
                        {
                            if s.get("detail")?.truth()? {
                                op("add", vec![v(": "), s.get("detail")?])?
                            } else {
                                v("")
                            }
                        },
                    ],
                )?,
                v("."),
            ],
        )?));
    }
    if !s.get("c")?.attr("waste_percent")?.is(none()) {
        return Ok(Flow::Return(combine(vec![
            v("Контейнер лотка заполнен на "),
            format_field(s.get("c")?.attr("waste_percent")?, "", v(""))?,
            v(" процентов."),
        ])?));
    }
    Ok(Flow::Return(v("")))
}

// Что стоит озвучить непрошено: только то, что требует внимания.
fn handle_issues(s: Scope) -> Body {
    if !(s.get("c")?.attr("ok")?.truth()?) {
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set("out", list(vec![])?)?;

    s.set("waste", s.get("waste_phrase")?.call(vec![s.get("c")?])?)?;

    if (s.get("c")?.attr("waste_attention")?.truth()? && s.get("waste")?.truth()?) {
        let _ = s.get("out")?.m("append", vec![s.get("waste")?])?;
    }
    if (!s.get("c")?.attr("deodorant_days")?.is(none())
        && op(
            "le",
            vec![
                s.get("c")?.attr("deodorant_days")?,
                s.get("DEODORANT_WARN_DAYS")?,
            ],
        )?
        .truth()?)
    {
        let _ = s.get("out")?.m(
            "append",
            vec![combine(vec![
                v("Дезодорант в лотке заканчивается: хватит примерно на "),
                format_field(
                    s.get("_number")?
                        .call(vec![s.get("c")?.attr("deodorant_days")?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    s.get("_plural_days")?
                        .call(vec![s.get("c")?.attr("deodorant_days")?])?,
                    "",
                    v(""),
                )?,
                v(". Стоит заказать новый."),
            ])?],
        )?;
    }
    Ok(Flow::Return(s.get("out")?))
}

// Короткие метки проблем — чтобы одно и то же не напоминали дважды.
fn handle_kinds(s: Scope) -> Body {
    if !(s.get("c")?.attr("ok")?.truth()?) {
        return Ok(Flow::Return(list(vec![])?));
    }
    s.set("out", list(vec![])?)?;

    if s.get("c")?.attr("waste_attention")?.truth()? {
        let _ = s.get("out")?.m("append", vec![v("waste")])?;
    }
    if (!s.get("c")?.attr("deodorant_days")?.is(none())
        && op(
            "le",
            vec![
                s.get("c")?.attr("deodorant_days")?,
                s.get("DEODORANT_WARN_DAYS")?,
            ],
        )?
        .truth()?)
    {
        let _ = s.get("out")?.m("append", vec![v("deodorant")])?;
    }
    Ok(Flow::Return(s.get("out")?))
}

// Одна строка для отчёта о доме и для карточки «Сегодня»; пустая — если всё в порядке.
fn handle_short_line(s: Scope) -> Body {
    if !(s.get("c")?.attr("ok")?.truth()?) {
        return Ok(Flow::Return(v("")));
    }
    s.set("parts", list(vec![])?)?;

    if s.get("c")?.attr("waste_attention")?.truth()? {
        let _ = s.get("parts")?.m(
            "append",
            vec![combine(vec![
                v("Контейнер лотка заполнен на "),
                format_field(
                    {
                        let value = s.get("c")?.attr("waste_percent")?;
                        if value.truth()? { value } else { v("?") }
                    },
                    "",
                    v(""),
                )?,
                v(" процентов — пора опорожнить."),
            ])?],
        )?;
    }
    if (!s.get("c")?.attr("deodorant_days")?.is(none())
        && op(
            "le",
            vec![
                s.get("c")?.attr("deodorant_days")?,
                s.get("DEODORANT_WARN_DAYS")?,
            ],
        )?
        .truth()?)
    {
        let _ = s.get("parts")?.m(
            "append",
            vec![combine(vec![
                v("Дезодоранта хватит примерно на "),
                format_field(
                    s.get("_number")?
                        .call(vec![s.get("c")?.attr("deodorant_days")?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    s.get("_plural_days")?
                        .call(vec![s.get("c")?.attr("deodorant_days")?])?,
                    "",
                    v(""),
                )?,
                v("."),
            ])?],
        )?;
    }
    Ok(Flow::Return(v(" ").m("join", vec![s.get("parts")?])?))
}

// Подробный ответ на «что с расходниками».
fn handle_report(s: Scope) -> Body {
    if !(s.get("c")?.attr("ok")?.truth()?) {
        return Ok(Flow::Return(v(
            "Сейчас не удалось прочитать расходники лотка. Попробуй чуть позже.",
        )));
    }
    s.set("parts", list(vec![])?)?;

    if s.get("c")?.attr("waste_attention")?.truth()? {
        s.set("used", {
            if (!s.get("c")?.attr("waste_uses")?.is(none())
                && !s.get("c")?.attr("waste_max")?.is(none()))
            {
                combine(vec![
                    format_field(
                        s.get("_number")?
                            .call(vec![s.get("c")?.attr("waste_uses")?])?,
                        "",
                        v(""),
                    )?,
                    v(" из "),
                    format_field(
                        s.get("_number")?
                            .call(vec![s.get("c")?.attr("waste_max")?])?,
                        "",
                        v(""),
                    )?,
                    v(" использований"),
                ])?
            } else {
                v("")
            }
        })?;

        let _ = s.get("parts")?.m(
            "append",
            vec![op(
                "add",
                vec![
                    v("Контейнер лотка пора опорожнить"),
                    {
                        if s.get("used")?.truth()? {
                            combine(vec![
                                v(": "),
                                format_field(s.get("used")?, "", v(""))?,
                                v("."),
                            ])?
                        } else {
                            v(".")
                        }
                    },
                ],
            )?],
        )?;
    } else {
        if !s.get("c")?.attr("waste_percent")?.is(none()) {
            let _ = s.get("parts")?.m(
                "append",
                vec![combine(vec![
                    v("Контейнер лотка заполнен на "),
                    format_field(
                        s.get("_number")?
                            .call(vec![s.get("c")?.attr("waste_percent")?])?,
                        "",
                        v(""),
                    )?,
                    v(" процентов, всё в порядке."),
                ])?],
            )?;
        }
    }
    if !s.get("c")?.attr("deodorant_days")?.is(none()) {
        if op(
            "le",
            vec![
                s.get("c")?.attr("deodorant_days")?,
                s.get("DEODORANT_WARN_DAYS")?,
            ],
        )?
        .truth()?
        {
            let _ = s.get("parts")?.m(
                "append",
                vec![combine(vec![
                    v("Дезодоранта осталось примерно на "),
                    format_field(
                        s.get("_number")?
                            .call(vec![s.get("c")?.attr("deodorant_days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_plural_days")?
                            .call(vec![s.get("c")?.attr("deodorant_days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" — стоит заказать новый."),
                ])?],
            )?;
        } else {
            let _ = s.get("parts")?.m(
                "append",
                vec![combine(vec![
                    v("Дезодоранта хватит примерно на "),
                    format_field(
                        s.get("_number")?
                            .call(vec![s.get("c")?.attr("deodorant_days")?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("_plural_days")?
                            .call(vec![s.get("c")?.attr("deodorant_days")?])?,
                        "",
                        v(""),
                    )?,
                    v("."),
                ])?],
            )?;
        }
    }
    if s.get("c")?.attr("cleanings_today")?.truth()? {
        let _ = s.get("parts")?.m(
            "append",
            vec![combine(vec![
                v("Сегодня лоток убирался "),
                format_field(
                    s.get("_number")?
                        .call(vec![s.get("c")?.attr("cleanings_today")?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    s.get("plural_times")?
                        .call(vec![s.get("c")?.attr("cleanings_today")?])?,
                    "",
                    v(""),
                )?,
                v("."),
            ])?],
        )?;
    }
    if s.get("c")?.attr("last_cleaning")?.truth()? {
        let _ = s.get("parts")?.m(
            "append",
            vec![op(
                "add",
                vec![
                    op(
                        "add",
                        vec![
                            v("Последняя уборка — "),
                            s.get("say_due")?
                                .call(vec![s.get("c")?.attr("last_cleaning")?, s.get("tz")?])?,
                        ],
                    )?,
                    v("."),
                ],
            )?],
        )?;
    }
    return Ok(Flow::Return({
        let value = v(" ").m("join", vec![s.get("parts")?])?;
        if value.truth()? {
            value
        } else {
            v("Расходники лотка в порядке.")
        }
    }));
    Ok(Flow::Next)
}

// Запускает штатное действие лотка; результат проверяем по ответу устройства.
async fn handle_run_action(s: Scope, io: Events) -> Body {
    match (match async {
        s.set(
            "state",
            io.wait(
                s.get("lotok")?
                    .m("_request", vec![v("GET"), v("/device")])?,
            )
            .await?,
        )?;

        s.set(
            "action",
            s.get("next")?.call(vec![
                {
                    let s_gen = s.get("_rust_iter")?;
                    let source = s
                        .get("state")?
                        .m("get", vec![v("actions"), list(vec![])?])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("a", item?)?;
                            if !(op(
                                "eq",
                                vec![s.get("a")?.m("get", vec![v("id")])?, s.get("action_id")?],
                            )?
                            .truth()?)
                            {
                                continue;
                            }
                            io.emit(s.get("a")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                },
                none(),
            ])?,
        )?;

        if s.get("action")?.is(none()) {
            return Ok(Flow::Return(s.get("failure")?));
        }
        if !(s.get("action")?.m("get", vec![v("enabled")])?.truth()?) {
            return Ok(Flow::Return({
                let value = s.get("action")?.m("get", vec![v("reason")])?;
                if value.truth()? {
                    value
                } else {
                    s.get("failure")?
                }
            }));
        }
        s.set("serial", s.get("state")?.m("get", vec![v("serial")])?)?;

        if !(s.get("serial")?.truth()?) {
            return Ok(Flow::Return(s.get("failure")?));
        }
        s.set(
            "result",
            io.wait(s.get("lotok")?.m(
                "_request",
                vec![
                    v("POST"),
                    combine(vec![
                        v("/devices/"),
                        format_field(s.get("serial")?, "", v(""))?,
                        v("/actions"),
                    ])?,
                    dict(vec![(v("action"), s.get("action_id")?)])?,
                ],
            )?)
            .await?,
        )?;

        s.set("record", {
            if s.get("isinstance")?
                .call(vec![s.get("result")?, s.get("dict")?])?
                .truth()?
            {
                s.get("result")?.m("get", vec![v("action")])?
            } else {
                none()
            }
        })?;

        if (s
            .get("isinstance")?
            .call(vec![s.get("record")?, s.get("dict")?])?
            .truth()?
            && op(
                "eq",
                vec![s.get("record")?.m("get", vec![v("phase")])?, v("failed")],
            )?
            .truth()?)
        {
            return Ok(Flow::Return({
                let value = s.get("record")?.m("get", vec![v("message")])?;
                if value.truth()? {
                    value
                } else {
                    s.get("failure")?
                }
            }));
        }
        return Ok(Flow::Return(s.get("success")?));
        Ok::<Flow, PyErr>(Flow::Next)
    }
    .await
    {
        Err(failure) if matches(&failure, s.get("RuntimeError")?) => {
            s.set("exc", exception(&failure))?;
            (|| -> Body { Ok(Flow::Return(s.get("str")?.call(vec![s.get("exc")?])?)) })()
        }
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(s.get("failure")?)) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

// Голосовые команды обслуживания. Возвращает Reply или None (фраза не про нас).
async fn handle_handle_voice(s: Scope, io: Events) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    if (s
        .get("re")?
        .m("search", vec![v("\\bрасходник"), s.get("t")?])?
        .truth()?
        || s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("(?:что|как)\\s+(?:с\\s+)?(?:контейнер\\w*)(?:\\s+в\\s+порядке)?"),
                    s.get("t")?,
                ],
            )?
            .truth()?
        || s.get("re")?
            .m("fullmatch", vec![v("лоток\\s+в\\s+порядке"), s.get("t")?])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Reply")?.call(vec![
            s.get("report")?.call(vec![
                    io.wait(
                        s.get("read")?
                            .call(vec![s.get("assistant")?.attr("svc")?.attr("lotok")?])?,
                    )
                    .await?,
                    s.get("assistant")?.attr("tz")?,
                ])?,
        ])?));
    }
    if (s.get("re")?.m("search",vec![v("(?:опорожнил|опорожнила|спорожнил)\\b.*\\bконтейнер|(?:сброс|сбрасывай|обнул|обнов)\\w*\\s+сч[её]тчик|сч[её]тчик\\s+контейнера"),s.get("t")?])?.truth()? || s.get("re")?.m("fullmatch",vec![v("контейнер (?:опорожн[её]н|пустой)"),s.get("t")?])?.truth()?){
s.set("text", io.wait(s.get("run_action")?.call(vec![s.get("assistant")?.attr("svc")?.attr("lotok")?,v("reset_counter"),v("Счётчик контейнера обнулён. Спасибо, что опорожнил."),v("Не получилось обнулить счётчик. Проверь лоток в приложении.")])?).await?)?;

return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("text")?])?));

}
    if (s
        .get("re")?
        .m("search", vec![v("\\bразровн\\w+"), s.get("t")?])?
        .truth()?
        && s.get("re")?
            .m("search", vec![v("\\bнаполнител|\\bлоток"), s.get("t")?])?
            .truth()?)
    {
        s.set(
            "text",
            io.wait(s.get("run_action")?.call(vec![
                s.get("assistant")?.attr("svc")?.attr("lotok")?,
                v("start_flatten"),
                v("Разравниваю наполнитель."),
                v("Не получилось разровнять наполнитель. Проверь лоток в приложении."),
            ])?)
            .await?,
        )?;

        return Ok(Flow::Return(s.get("Reply")?.call(vec![s.get("text")?])?));
    }
    s.set(
        "cleaned",
        s.get("re")?.m(
            "search",
            vec![
                v("\\b(?:почистил\\w*|чистил\\w*|убирал\\w*|очищ\\w*л\\w*)\\b"),
                s.get("t")?,
            ],
        )?,
    )?;

    if ((s
        .get("re")?
        .m("search", vec![v("\\bлоток\\b"), s.get("t")?])?
        .truth()?
        && s.get("cleaned")?.truth()?)
        || (s
            .get("re")?
            .m("search", vec![v("\\bпоследн\\w+\\b"), s.get("t")?])?
            .truth()?
            && s.get("re")?
                .m("search", vec![v("\\bуборк\\w+\\b"), s.get("t")?])?
                .truth()?
            && s.get("re")?
                .m("search", vec![v("\\bлоток\\b"), s.get("t")?])?
                .truth()?))
    {
        s.set(
            "c",
            io.wait(
                s.get("read")?
                    .call(vec![s.get("assistant")?.attr("svc")?.attr("lotok")?])?,
            )
            .await?,
        )?;

        if !(s.get("c")?.attr("last_cleaning")?.truth()?) {
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![v("Не нашла время последней уборки лотка.")])?,
            ));
        }
        return Ok(Flow::Return(s.get("Reply")?.call(vec![op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        v("Последняя уборка лотка — "),
                        s.get("say_due")?.call(vec![
                            s.get("c")?.attr("last_cleaning")?,
                            s.get("assistant")?.attr("tz")?,
                        ])?,
                    ],
                )?,
                v("."),
            ],
        )?])?));
    }
    if (s
        .get("re")?
        .m(
            "search",
            vec![
                v("\\bсколько\\b.*\\b(?:ходил|заходил|бывал|посещени\\w*)"),
                s.get("t")?,
            ],
        )?
        .truth()?
        && s.get("re")?
            .m(
                "search",
                vec![v("\\bкот\\w*|\\bпитомец|\\bлоток"), s.get("t")?],
            )?
            .truth()?)
    {
        s.set(
            "c",
            io.wait(
                s.get("read")?
                    .call(vec![s.get("assistant")?.attr("svc")?.attr("lotok")?])?,
            )
            .await?,
        )?;

        if s.get("c")?.attr("visits_today")?.is(none()) {
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![v("Счётчик посещений сегодня недоступен.")])?,
            ));
        }
        s.set("who", {
            let value = s.get("c")?.attr("cat_name")?;
            if value.truth()? {
                value
            } else {
                v("питомец")
            }
        })?;

        return Ok(Flow::Return(s.get("Reply")?.call(vec![op(
            "add",
            vec![
                combine(vec![
                        v("Сегодня "),
                        format_field(s.get("who")?, "", v(""))?,
                        v(" был в лотке "),
                        format_field(
                            s.get("_number")?
                                .call(vec![s.get("c")?.attr("visits_today")?])?,
                            "",
                            v(""),
                        )?,
                        v(" "),
                        format_field(
                            s.get("plural_times")?
                                .call(vec![s.get("c")?.attr("visits_today")?])?,
                            "",
                            v(""),
                        )?,
                        v("."),
                    ])?,
                {
                    if s.get("c")?.attr("cleanings_today")?.truth()? {
                        combine(vec![
                            v(" Уборок: "),
                            format_field(
                                s.get("_number")?
                                    .call(vec![s.get("c")?.attr("cleanings_today")?])?,
                                "",
                                v(""),
                            )?,
                            v("."),
                        ])?
                    } else {
                        v("")
                    }
                },
            ],
        )?])?));
    }
    Ok(Flow::Return(none()))
}

fn handle_plural_days(s: Scope) -> Body {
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
            v("дней")
        } else {
            dict(vec![
                (v(1i64), v("день")),
                (v(2i64), v("дня")),
                (v(3i64), v("дня")),
                (v(4i64), v("дня")),
            ])?
            .m(
                "get",
                vec![op("mod", vec![s.get("n")?, v(10i64)])?, v("дней")],
            )?
        }
    }));
    Ok(Flow::Next)
}

fn handle_plural_times(s: Scope) -> Body {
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
        return Ok(Flow::Return(v("раз")));
    }
    return Ok(Flow::Return(
        dict(vec![
            (v(1i64), v("раз")),
            (v(2i64), v("раза")),
            (v(3i64), v("раза")),
            (v(4i64), v("раза")),
        ])?
        .m(
            "get",
            vec![op("mod", vec![s.get("n")?, v(10i64)])?, v("раз")],
        )?,
    ));
    Ok(Flow::Next)
}
