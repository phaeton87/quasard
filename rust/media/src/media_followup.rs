use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "media_followup.selectors" => finish(handle_selectors(s)),
        "media_followup.MediaDialogue___init__" => finish(handle_mediadialogue_init(s)),
        "media_followup.MediaDialogue_remember" => finish(handle_mediadialogue_remember(s)),
        "media_followup.MediaDialogue_handle" => {
            task(io.clone(), handle_mediadialogue_handle(s, io))
        }
        "media_followup.MediaDialogue_execute" => {
            task(io.clone(), handle_mediadialogue_execute(s, io))
        }
        _ => Err(unknown(name)),
    }
}

fn handle_selectors(s: Scope) -> Body {
    s.set("n", s.get("normal")?.call(vec![s.get("text")?])?)?;

    s.set(
        "deny",
        s.get("bool")?
            .call(vec![s.get("DENY_RE")?.m("search", vec![s.get("n")?])?])?,
    )?;

    s.set(
        "n",
        v(" ").m(
            "join",
            vec![
                s.get("DENY_RE")?
                    .m("sub", vec![v(" "), s.get("n")?])?
                    .m("split", vec![])?,
            ],
        )?,
    )?;

    s.set(
        "n",
        s.get("re")?
            .m("sub", vec![v("(?:\\s+но)$"), v(""), s.get("n")?])?,
    )?;

    s.set(
        "n",
        s.get("re")?
            .m("sub", vec![v("^(?:а|тогда|давай)\\s+"), v(""), s.get("n")?])?,
    )?;

    s.set(
        "explicit",
        s.get("bool")?.call(vec![s.get("re")?.m(
            "match",
            vec![v("^(?:включи|поставь|запусти)\\b"), s.get("n")?],
        )?])?,
    )?;

    s.set("cmd", {
        if (s.get("explicit")?.truth()?
            || s.get("re")?
                .m("match", vec![v("^(?:найди|покажи|поищи)\\b"), s.get("n")?])?
                .truth()?)
        {
            s.get("match")?.call(vec![s.get("n")?])?
        } else {
            s.get("match")?
                .call(vec![op("add", vec![v("найди "), s.get("n")?])?])?
        }
    })?;

    if (s.get("cmd")?.truth()?
        && op("eq", vec![s.get("cmd")?.attr("kind")?, v("Series")])?.truth()?
        && !(s.get("cmd")?.attr("title")?.truth()?)
        && (s.get("cmd")?.attr("season")?.truth()? || s.get("cmd")?.attr("episode")?.truth()?)
        && tuple(vec![v("find"), v("episode"), v("season")])?.has(s.get("cmd")?.attr("action")?)?)
    {
        return Ok(Flow::Return(tuple(vec![
            s.get("cmd")?,
            s.get("explicit")?,
            s.get("deny")?,
        ])?));
    }
    Ok(Flow::Return(none()))
}

fn handle_mediadialogue_init(s: Scope) -> Body {
    // Never reconstructed from SQLite history, model text or a previous process.
    {
        let value = dict(vec![])?;
        s.get("self")?.field("references", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("pending", value)?;
    }
    Ok(Flow::Next)
}

fn handle_mediadialogue_remember(s: Scope) -> Body {
    if (s
        .get("isinstance")?
        .call(vec![s.get("series")?, s.get("dict")?])?
        .truth()?
        && s.get("series")?
            .m("get", vec![v("SeasonOptions")])?
            .truth()?)
    {
        let _ = s
            .get("self")?
            .attr("references")?
            .m("pop", vec![s.get("device")?, none()])?;
        let _ = s
            .get("self")?
            .attr("pending")?
            .m("pop", vec![s.get("device")?, none()])?;
        if (s.get("dialog")?.truth()?
            && !(s.get("deny")?.truth()?)
            && op("eq", vec![s.get("command")?.attr("action")?, v("episode")])?.truth()?
            && s.get("command")?.attr("episode")?.truth()?)
        {
            {
                let value = s.get("PendingSeason")?.call(vec![
                    s.get("replace")?.kw(
                        vec![s.get("command")?],
                        vec![("title", s.get("series")?.at(v("Name"))?)],
                    )?,
                    s.get("dict")?
                        .call(vec![s.get("series")?.at(v("SeasonOptions"))?])?,
                    s.get("series")?.at(v("UserId"))?,
                    s.get("dialog")?,
                    s.get("time")?.m("time", vec![])?,
                ])?;
                s.get("self")?
                    .attr("pending")?
                    .put(s.get("device")?, value)?;
            }
        }
        return Ok(Flow::Return(none()));
    }
    if (!(s.get("dialog")?.truth()?)
        || !(s
            .get("isinstance")?
            .call(vec![s.get("series")?, s.get("dict")?])?
            .truth()?)
        || op(
            "ne",
            vec![s.get("series")?.m("get", vec![v("Type")])?, v("Series")],
        )?
        .truth()?
        || !(s
            .get("all")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = tuple(vec![v("Id"), v("Name"), v("UserId")])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("k", item?)?;
                        io.emit({
                            let value = s.get("isinstance")?.call(vec![
                                s.get("series")?.m("get", vec![s.get("k")?])?,
                                s.get("str")?,
                            ])?;
                            if !value.truth()? {
                                value
                            } else {
                                s.get("series")?.at(s.get("k")?)?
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
        let _ = s
            .get("self")?
            .attr("references")?
            .m("pop", vec![s.get("device")?, none()])?;
        return Ok(Flow::Return(none()));
    }
    {
        let value = s.get("MediaReference")?.call(vec![
            s.get("series")?.at(v("Id"))?,
            s.get("series")?.at(v("Name"))?,
            s.get("series")?.at(v("UserId"))?,
            s.get("dialog")?,
            {
                if tuple(vec![v("play"), v("episode"), v("season")])?
                    .has(s.get("command")?.attr("action")?)?
                {
                    v("play")
                } else {
                    v("find")
                }
            },
            s.get("bool")?.call(vec![s.get("deny")?])?,
            s.get("time")?.m("time", vec![])?,
        ])?;
        s.get("self")?
            .attr("references")?
            .put(s.get("device")?, value)?;
    }
    Ok(Flow::Next)
}

async fn handle_mediadialogue_handle(s: Scope, io: Events) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set("parsed", s.get("selectors")?.call(vec![s.get("text")?])?)?;

    s.set(
        "pending",
        s.get("self")?
            .attr("pending")?
            .m("get", vec![s.get("device")?])?,
    )?;

    if s.get("isinstance")?
        .call(vec![s.get("pending")?, s.get("PendingSeason")?])?
        .truth()?
    {
        // Consume before any await. The answer denotes a season number,
        // never an index into the (arbitrarily ordered) search results.
        let _ = s
            .get("self")?
            .attr("pending")?
            .m("pop", vec![s.get("device")?, none()])?;
        s.set(
            "phrase",
            s.get("normal")?
                .call(vec![s.get("text")?])?
                .m("removesuffix", vec![v(" пожалуйста")])?,
        )?;

        s.set(
            "phrase",
            s.get("re")?.m(
                "sub",
                vec![
                    v("\\b(перв|втор|четверт|пят|шест|седьм|восьм|девят|десят)ом\\b"),
                    v("\\1ого"),
                    s.get("phrase")?,
                ],
            )?,
        )?;

        s.set(
            "phrase",
            s.get("re")?.m(
                "sub",
                vec![v("\\bтретьем\\b"), v("третьего"), s.get("phrase")?],
            )?,
        )?;

        s.set(
            "numbered",
            v(" ").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("phrase")?.m("split", vec![])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("w", item?)?;
                            io.emit(s.get("spoken_numbers")?.call(vec![s.get("w")?])?)
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?,
        )?;

        s.set("choice", s.get("re")?.m("fullmatch",vec![v("(?:(?:включи|поставь|запусти|давай|из|со|с|во|в) )?(?:(?:сезон )?(\\d{1,3})(?: (?:го |й )?сезон(?:а|е)?)?|последний(?: сезон)?)"),s.get("numbered")?])?)?;

        if (s.get("choice")?.truth()?
            || s.get("media_choices")?
                .m("repeat", vec![s.get("text")?])?
                .truth()?)
        {
            match (match (|| -> Body {
                s.set("valid", {
                    let value = s.get("dialog")?;
                    if !value.truth()? {
                        value
                    } else {
                        {
                            let value = op(
                                "eq",
                                vec![s.get("pending")?.attr("dialog")?, s.get("dialog")?],
                            )?;
                            if !value.truth()? {
                                value
                            } else {
                                {
                                    let value = {
                                        let left = v(0i64);
                                        let right = op(
                                            "sub",
                                            vec![
                                                s.get("time")?.m("time", vec![])?,
                                                s.get("pending")?.attr("updated")?,
                                            ],
                                        )?;
                                        if op("le", vec![left.clone(), right.clone()])?.truth()? {
                                            let left = right;
                                            let right = s.get("media_choices")?.attr("TTL")?;
                                            if op("lt", vec![left.clone(), right.clone()])?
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
                                    };
                                    if !value.truth()? {
                                        value
                                    } else {
                                        op(
                                            "eq",
                                            vec![
                                                s.get("json")?
                                                    .m(
                                                        "loads",
                                                        vec![
                                                            s.get("assistant")?
                                                                .attr("svc")?
                                                                .attr("emby")?
                                                                .attr("account")?
                                                                .m("read_text", vec![])?,
                                                        ],
                                                    )?
                                                    .m("get", vec![v("user_id")])?,
                                                s.get("pending")?.attr("profile_id")?,
                                            ],
                                        )?
                                    }
                                }
                            }
                        }
                    }
                })?;

                Ok(Flow::Next)
            })() {
                Err(failure)
                    if matches(
                        &failure,
                        tuple(vec![
                            s.get("OSError")?,
                            s.get("ValueError")?,
                            s.get("AttributeError")?,
                        ])?,
                    ) =>
                {
                    (|| -> Body {
                        s.set("valid", v(false))?;

                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            if !(s.get("valid")?.truth()?) {
                return Ok(Flow::Return(s.get("Reply")?.call(vec![
                    v("Выбор сезона устарел. Назови сериал, сезон и серию ещё раз."),
                    v(true),
                ])?));
            }
            s.set(
                "options",
                v(", ").m(
                    "join",
                    vec![s.get("map")?.call(vec![
                            s.get("str")?,
                            s.get("sorted")?
                                .call(vec![s.get("pending")?.attr("options")?])?,
                        ])?],
                )?,
            )?;

            s.set("number", {
                if (s.get("choice")?.truth()? && s.get("choice")?.at(v(1i64))?.truth()?) {
                    s.get("int")?.call(vec![s.get("choice")?.at(v(1i64))?])?
                } else {
                    s.get("max")?
                        .call(vec![s.get("pending")?.attr("options")?])?
                }
            })?;

            if (!(s.get("choice")?.truth()?)
                || s.get("media_choices")?
                    .m("uncertain", vec![s.get("text")?])?
                    .truth()?
                || !s.get("pending")?.attr("options")?.has(s.get("number")?)?
                || s.get("re")?
                    .m("search", vec![v("[-−–]\\s*\\d"), s.get("text")?])?
                    .truth()?)
            {
                {
                    let value = s.get("pending")?;
                    s.get("self")?
                        .attr("pending")?
                        .put(s.get("device")?, value)?;
                }
                return Ok(Flow::Return(s.get("Reply")?.call(vec![
                    combine(vec![
                        v("Доступные сезоны «"),
                        format_field(s.get("pending")?.attr("command")?.attr("title")?, "", v(""))?,
                        v("»: "),
                        format_field(s.get("options")?, "", v(""))?,
                        v(". Какой сезон включить?"),
                    ])?,
                    v(true),
                ])?));
            }
            s.set(
                "selected",
                s.get("replace")?.kw(
                    vec![s.get("pending")?.attr("command")?],
                    vec![
                        ("season", s.get("number")?),
                        (
                            "item_id",
                            s.get("pending")?.attr("options")?.at(s.get("number")?)?,
                        ),
                    ],
                )?,
            )?;

            return Ok(Flow::Return(
                io.wait(s.get("self")?.m(
                    "execute",
                    vec![
                        s.get("assistant")?,
                        s.get("device")?,
                        s.get("dialog")?,
                        s.get("selected")?,
                        v(false),
                    ],
                )?)
                .await?,
            ));
        }
        s.set("pending", none())?;
    }
    s.set("fresh_pending", {
        let value = s
            .get("isinstance")?
            .call(vec![s.get("pending")?, s.get("PendingSeries")?])?;
        if !value.truth()? {
            value
        } else {
            {
                let value = s.get("bool")?.call(vec![s.get("dialog")?])?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = op(
                            "eq",
                            vec![s.get("pending")?.attr("dialog")?, s.get("dialog")?],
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
                                        s.get("pending")?.attr("updated")?,
                                    ],
                                )?;
                                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                                    let left = right;
                                    let right = s.get("TTL")?;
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
                        }
                    }
                }
            }
        }
    })?;

    if s.get("parsed")?.truth()? {
        {
            let [part0, part1, part2] = s.get("parsed")?.unpack()?;
            s.set("cmd", part0)?;
            s.set("explicit", part1)?;
            s.set("deny", part2)?;
        }
        s.set(
            "ref",
            s.get("self")?
                .attr("references")?
                .m("get", vec![s.get("device")?])?,
        )?;

        s.set("fresh", {
            let value = s
                .get("isinstance")?
                .call(vec![s.get("ref")?, s.get("MediaReference")?])?;
            if !value.truth()? {
                value
            } else {
                {
                    let value = s.get("bool")?.call(vec![s.get("dialog")?])?;
                    if !value.truth()? {
                        value
                    } else {
                        {
                            let value =
                                op("eq", vec![s.get("ref")?.attr("dialog")?, s.get("dialog")?])?;
                            if !value.truth()? {
                                value
                            } else {
                                {
                                    let value = v(tuple(vec![v("play"), v("find")])?
                                        .has(s.get("ref")?.attr("intent")?)?);
                                    if !value.truth()? {
                                        value
                                    } else {
                                        {
                                            let left = v(0i64);
                                            let right = op(
                                                "sub",
                                                vec![
                                                    s.get("time")?.m("time", vec![])?,
                                                    s.get("ref")?.attr("updated")?,
                                                ],
                                            )?;
                                            if op("le", vec![left.clone(), right.clone()])?
                                                .truth()?
                                            {
                                                let left = right;
                                                let right = s.get("TTL")?;
                                                if op("lt", vec![left.clone(), right.clone()])?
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
                                    }
                                }
                            }
                        }
                    }
                }
            }
        })?;

        if s.get("fresh")?.truth()? {
            match (match (|| -> Body {
                s.set(
                    "fresh",
                    op(
                        "eq",
                        vec![
                            s.get("json")?
                                .m(
                                    "loads",
                                    vec![
                                        s.get("assistant")?
                                            .attr("svc")?
                                            .attr("emby")?
                                            .attr("account")?
                                            .m("read_text", vec![])?,
                                    ],
                                )?
                                .m("get", vec![v("user_id")])?,
                            s.get("ref")?.attr("profile_id")?,
                        ],
                    )?,
                )?;

                Ok(Flow::Next)
            })() {
                Err(failure)
                    if matches(
                        &failure,
                        tuple(vec![
                            s.get("OSError")?,
                            s.get("ValueError")?,
                            s.get("AttributeError")?,
                        ])?,
                    ) =>
                {
                    (|| -> Body {
                        s.set("fresh", v(false))?;

                        Ok(Flow::Next)
                    })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
        if s.get("fresh")?.truth()? {
            let _ = s
                .get("self")?
                .attr("pending")?
                .m("pop", vec![s.get("device")?, none()])?;
            s.set("play", {
                let value = {
                    let value = s.get("explicit")?;
                    if value.truth()? {
                        value
                    } else {
                        op("eq", vec![s.get("ref")?.attr("intent")?, v("play")])?
                    }
                };
                if !value.truth()? {
                    value
                } else {
                    v(!(s.get("deny")?.truth()? || s.get("ref")?.attr("deny_play")?.truth()?))
                }
            })?;

            // Explicit search always stays search, even after a playback request.
            if s.get("re")?
                .m(
                    "match",
                    vec![
                        v("^(?:найди|покажи|поищи)\\b"),
                        s.get("normal")?.call(vec![s.get("text")?])?,
                    ],
                )?
                .truth()?
            {
                s.set("play", v(false))?;
            }
            s.set("action", {
                if s.get("play")?.truth()? {
                    {
                        if s.get("cmd")?.attr("episode")?.truth()? {
                            v("episode")
                        } else {
                            v("season")
                        }
                    }
                } else {
                    v("find")
                }
            })?;

            s.set(
                "command",
                s.get("replace")?.kw(
                    vec![s.get("cmd")?],
                    vec![
                        ("action", s.get("action")?),
                        ("title", s.get("ref")?.attr("title")?),
                        ("item_id", s.get("ref")?.attr("series_id")?),
                    ],
                )?,
            )?;

            return Ok(Flow::Return(
                io.wait(s.get("self")?.m(
                    "execute",
                    vec![
                        s.get("assistant")?,
                        s.get("device")?,
                        s.get("dialog")?,
                        s.get("command")?,
                        {
                            let value = s.get("deny")?;
                            if value.truth()? {
                                value
                            } else {
                                s.get("ref")?.attr("deny_play")?
                            }
                        },
                    ],
                )?)
                .await?,
            ));
        }
        let _ = s
            .get("self")?
            .attr("references")?
            .m("pop", vec![s.get("device")?, none()])?;
        if s.get("dialog")?.truth()? {
            {
                let value = s.get("PendingSeries")?.call(vec![
                    s.get("cmd")?,
                    s.get("dialog")?,
                    {
                        let value = s.get("explicit")?;
                        if !value.truth()? {
                            value
                        } else {
                            v(!(s.get("deny")?.truth()?))
                        }
                    },
                    s.get("deny")?,
                    s.get("time")?.m("time", vec![])?,
                ])?;
                s.get("self")?
                    .attr("pending")?
                    .put(s.get("device")?, value)?;
            }
        }
        return Ok(Flow::Return(
            s.get("Reply")?.call(vec![v("Какого сериала?"), v(true)])?,
        ));
    }
    if !(s.get("fresh_pending")?.truth()?) {
        let _ = s
            .get("self")?
            .attr("pending")?
            .m("pop", vec![s.get("device")?, none()])?;
        return Ok(Flow::Return(none()));
    }
    s.set("title", s.get("normal")?.call(vec![s.get("text")?])?)?;

    if s.get("current_video")?
        .call(vec![s.get("title")?])?
        .truth()?
    {
        let _ = s
            .get("self")?
            .attr("pending")?
            .m("pop", vec![s.get("device")?, none()])?;
        return Ok(Flow::Return(none()));
    }
    if tuple(vec![
        v("отмена"),
        v("не надо"),
        v("забудь"),
        v("да"),
        v("нет"),
        v("дальше"),
        v("назад"),
        v("ещё"),
        v("еще"),
    ])?
    .has(s.get("title")?)?
    {
        let _ = s
            .get("self")?
            .attr("pending")?
            .m("pop", vec![s.get("device")?, none()])?;
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v("Отменила.")])?));
    }
    // Only a short title answer to our own question; commands keep their normal routes.
    if (!(s.get("re")?.m("fullmatch",vec![v("[а-яa-z0-9][а-яa-z0-9 \\-]{0,99}"),s.get("title")?])?.truth()?) || op("gt",vec![s.get("len")?.call(vec![s.get("title")?.m("split",vec![])?])?,v(8i64)])?.truth()? || s.get("re")?.m("match",vec![v("(?:стоп|пауза|останови|хватит|приостанови|продолжи|поставь|запусти)\\b"),s.get("title")?])?.truth()? || s.get("re")?.m("match",vec![v("(?:запиши|сохрани|добавь|удали|включи|выключи|найди|сколько|какая|который|привет|погода|таймер)\\b"),s.get("title")?])?.truth()?){
let _ = s.get("self")?.attr("pending")?.m("pop",vec![s.get("device")?,none()])?;
return Ok(Flow::Return(none()));

}
    s.set(
        "title",
        s.get("re")?.m(
            "sub",
            vec![v("^(?:сериал|сериала)\\s+"), v(""), s.get("title")?],
        )?,
    )?;

    let _ = s
        .get("self")?
        .attr("pending")?
        .m("pop", vec![s.get("device")?, none()])?;
    s.set("action", {
        if s.get("pending")?.attr("play")?.truth()? {
            {
                if s.get("pending")?
                    .attr("command")?
                    .attr("episode")?
                    .truth()?
                {
                    v("episode")
                } else {
                    v("season")
                }
            }
        } else {
            v("find")
        }
    })?;

    return Ok(Flow::Return(
        io.wait(s.get("self")?.m(
            "execute",
            vec![
                s.get("assistant")?,
                s.get("device")?,
                s.get("dialog")?,
                s.get("replace")?.kw(
                    vec![s.get("pending")?.attr("command")?],
                    vec![("action", s.get("action")?), ("title", s.get("title")?)],
                )?,
                s.get("pending")?.attr("deny_play")?,
            ],
        )?)
        .await?,
    ));
    Ok(Flow::Next)
}

async fn handle_mediadialogue_execute(s: Scope, io: Events) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set("tv", s.get("assistant")?.attr("svc")?.attr("emby")?)?;

    s.set(
        "speech",
        io.wait(
            s.get("tv")?
                .m("execute", vec![s.get("command")?, s.get("device")?])?,
        )
        .await?,
    )?;

    let _ = s.get("self")?.m(
        "remember",
        vec![
            s.get("device")?,
            s.get("dialog")?,
            s.get("getattr")?
                .call(vec![s.get("tv")?, v("last_series"), none()])?,
            s.get("command")?,
            s.get("deny")?,
        ],
    )?;
    s.set(
        "choices",
        s.get("getattr")?
            .call(vec![s.get("tv")?, v("last_choices"), list(vec![])?])?,
    )?;

    if s.get("choices")?.truth()? {
        let _ = s.get("assistant")?.attr("store")?.attr("set_context")?.kw(
            vec![s.get("device")?],
            vec![
                ("pending", v("media_choice")),
                ("choices", s.get("choices")?),
                (
                    "media_command",
                    dict(vec![(v("action"), v("find")), (v("kind"), v("Series"))])?,
                ),
                ("dialog", s.get("dialog")?),
                ("require_explicit_play", v(true)),
            ],
        )?;
    }
    return Ok(Flow::Return(s.get("Reply")?.call(vec![
        s.get("speech")?,
        {
            let value = s.get("bool")?.call(vec![s.get("choices")?])?;
            if value.truth()? {
                value
            } else {
                s.get("speech")?
                    .m("rstrip", vec![])?
                    .m("endswith", vec![v("?")])?
            }
        },
    ])?));
    Ok(Flow::Next)
}
