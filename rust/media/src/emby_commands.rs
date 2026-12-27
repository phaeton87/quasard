use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "emby_commands.audio_name" => finish(handle_audio_name(s)),
        "emby_commands.single_number" => finish(handle_single_number(s)),
        "emby_commands.ambiguous_selector" => finish(handle_ambiguous_selector(s)),
        "emby_commands.spoken_numbers" => finish(handle_spoken_numbers(s)),
        "emby_commands._text" => finish(handle_text(s)),
        "emby_commands._duration" => finish(handle_duration(s)),
        "emby_commands._speed" => finish(handle_speed(s)),
        "emby_commands._movie_seek" => finish(handle_movie_seek(s)),
        "emby_commands.current_video" => finish(handle_current_video(s)),
        "emby_commands.match_extract" => finish(handle_match_extract(s)),
        "emby_commands.match" => finish(handle_match(s)),
        "emby_commands.availability_question" => finish(handle_availability_question(s)),
        "emby_commands.episode_read_only_request" => finish(handle_episode_read_only_request(s)),
        "emby_commands.season_catalog_question" => finish(handle_season_catalog_question(s)),
        "emby_commands.episode_catalog_question" => finish(handle_episode_catalog_question(s)),
        "emby_commands._mood" => finish(handle_mood(s)),
        "emby_commands.request" => finish(handle_request(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_audio_name(s: Scope) -> Body {
    s.set(
        "key",
        s.get("normal")?
            .call(vec![s.get("text")?])?
            .m("replace", vec![v(" "), v("")])?,
    )?;

    if set(vec![
        v("redheadsound"),
        v("редхедсаунд"),
        v("рэдхэдсаунд"),
        v("редхэдсаунд"),
        v("рэдхедсаунд"),
        v("рхс"),
        v("rhs"),
    ])?
    .has(s.get("key")?)?
    {
        return Ok(Flow::Return(v("redheadsound")));
    }
    return Ok(Flow::Return(
        dict(vec![
            (v("винмедиа"), v("winmedia")),
            (v("тивишоус"), v("tvshows")),
        ])?
        .m("get", vec![s.get("key")?, s.get("key")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_single_number(s: Scope) -> Body {
    if s.get("_numbers")?.truth()? {
        return Ok(Flow::Return(
            s.get("_numbers")?.m("single", vec![s.get("words")?])?,
        ));
    }
    if s.get("re")?
        .m("fullmatch", vec![v("[0-9]{1,3}"), s.get("words")?])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("int")?.call(vec![s.get("words")?])?));
    }
    // A spoken number may have hundreds and tens before its last word.
    // Two ordinals or two units can be a correction. Never add them together.
    s.set("parts", s.get("words")?.m("split", vec![])?)?;

    if s.get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("parts")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("word", item?)?;
                    io.emit({
                        let value = v(!s.get("_NUMBERS")?.has(s.get("word")?)?);
                        if !value.truth()? {
                            value
                        } else {
                            v(!(s
                                .get("re")?
                                .m("fullmatch", vec![v("[0-9]{1,3}"), s.get("word")?])?
                                .truth()?))
                        }
                    })
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }])?
        .truth()?
    {
        return Ok(Flow::Return(v(0i64)));
    }
    s.set("values", {
        let source = s.get("parts")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("word", item?)?;
            out.m(
                "append",
                vec![{
                    if s.get("_NUMBERS")?.has(s.get("word")?)? {
                        s.get("_NUMBERS")?.at(s.get("word")?)?
                    } else {
                        s.get("int")?.call(vec![s.get("word")?])?
                    }
                }],
            )?;
        }
        out
    })?;

    s.set(
        "hundreds",
        v("сто двести триста четыреста пятьсот шестьсот семьсот восемьсот девятьсот")
            .m("split", vec![])?,
    )?;

    s.set(
        "tens",
        v("двадцать тридцать сорок пятьдесят шестьдесят семьдесят восемьдесят девяносто")
            .m("split", vec![])?,
    )?;

    for item in s
        .get("zip")?
        .call(vec![
            s.get("parts")?,
            s.get("values")?.at(slice(v(1i64), none(), none())?)?,
        ])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("word", part0)?;
            s.set("following", part1)?;
        }
        s.set("limit", {
            if s.get("hundreds")?.has(s.get("word")?)? {
                v(100i64)
            } else {
                {
                    if s.get("tens")?.has(s.get("word")?)? {
                        v(10i64)
                    } else {
                        v(0i64)
                    }
                }
            }
        })?;

        if !({
            let left = v(0i64);
            let right = s.get("following")?;
            if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("limit")?;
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
            return Ok(Flow::Return(none()));
        }
    }
    Ok(Flow::Return(s.get("sum")?.call(vec![s.get("values")?])?))
}

fn handle_ambiguous_selector(s: Scope) -> Body {
    // Guard only adjacent episode/season selectors. Other numbers may be part of a title.
    s.set("parts", s.get("text")?.m("split", vec![])?)?;

    for item in s.get("enumerate")?.call(vec![s.get("parts")?])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("word", part1)?;
        }
        if !(s
            .get("re")?
            .m(
                "fullmatch",
                vec![v("сезон\\w*|сери[юия]|эпизод\\w*"), s.get("word")?],
            )?
            .truth()?)
        {
            continue;
        }
        for item in tuple(vec![op("neg", vec![v(1i64)])?, v(1i64)])?.items()? {
            s.set("step", item?)?;
            s.set("run", list(vec![])?)?;

            s.set("j", op("add", vec![s.get("i")?, s.get("step")?])?)?;

            while ({
                let left = v(0i64);
                let right = s.get("j")?;
                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = s.get("len")?.call(vec![s.get("parts")?])?;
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
            .truth()?
                && (s.get("_NUMBERS")?.has(s.get("parts")?.at(s.get("j")?)?)?
                    || s.get("parts")?
                        .at(s.get("j")?)?
                        .m("isdecimal", vec![])?
                        .truth()?))
            {
                let _ = s
                    .get("run")?
                    .m("append", vec![s.get("parts")?.at(s.get("j")?)?])?;
                s.set("j", op("iadd", vec![s.get("j")?, s.get("step")?])?)?;
            }
            if (op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("run")?])?, v(1i64)],
            )?
            .truth()?
                && s.get("single_number")?
                    .call(vec![v(" ").m(
                        "join",
                        vec![s.get("run")?.at(slice(none(), none(), s.get("step")?)?)?],
                    )?])?
                    .is(none()))
            {
                return Ok(Flow::Return(v(true)));
            }
        }
    }
    Ok(Flow::Return(v(false)))
}

fn handle_spoken_numbers(s: Scope) -> Body {
    if s.get("_numbers")?.truth()? {
        return Ok(Flow::Return(
            s.get("_numbers")?.m("spoken", vec![s.get("text")?])?,
        ));
    }
    {
        let [part0, part1, part2] = tuple(vec![list(vec![])?, none(), v(0i64)])?.unpack()?;
        s.set("out", part0)?;
        s.set("value", part1)?;
        s.set("thousands", part2)?;
    }
    for item in op(
        "add",
        vec![s.get("text")?.m("split", vec![])?, list(vec![v("")])?],
    )?
    .items()?
    {
        s.set("word", item?)?;
        if s.get("_NUMBERS")?.has(s.get("word")?)? {
            s.set(
                "value",
                op(
                    "add",
                    vec![
                        {
                            let value = s.get("value")?;
                            if value.truth()? { value } else { v(0i64) }
                        },
                        s.get("_NUMBERS")?.at(s.get("word")?)?,
                    ],
                )?,
            )?;
        } else {
            if tuple(vec![v("тысяча"), v("тысячи"), v("тысяч"), v("тысячу")])?
                .has(s.get("word")?)?
            {
                s.set(
                    "thousands",
                    op(
                        "iadd",
                        vec![
                            s.get("thousands")?,
                            op(
                                "mul",
                                vec![
                                    {
                                        let value = s.get("value")?;
                                        if value.truth()? { value } else { v(1i64) }
                                    },
                                    v(1000i64),
                                ],
                            )?,
                        ],
                    )?,
                )?;

                s.set("value", v(0i64))?;
            } else {
                if !s.get("value")?.is(none()) {
                    let _ =
                        s.get("out")?.m(
                            "append",
                            vec![s.get("str")?.call(vec![op(
                                "add",
                                vec![s.get("thousands")?, s.get("value")?],
                            )?])?],
                        )?;
                    {
                        let [part0, part1] = tuple(vec![none(), v(0i64)])?.unpack()?;
                        s.set("value", part0)?;
                        s.set("thousands", part1)?;
                    }
                }
                if s.get("word")?.truth()? {
                    let _ = s.get("out")?.m("append", vec![s.get("word")?])?;
                }
            }
        }
    }
    Ok(Flow::Return(v(" ").m("join", vec![s.get("out")?])?))
}

fn handle_text(s: Scope) -> Body {
    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("(?<=\\d)[.,](?=\\d)"),
                v(" decimalpoint "),
                s.get("text")?,
            ],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![v("(?<=\\d):(?=\\d)"), v(" timecolon "), s.get("text")?],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![v("\\b([а-яёА-ЯЁ]{2,})-ка\\b"), v("\\1"), s.get("text")?],
        )?,
    )?;

    s.set(
        "text",
        s.get("normal")?
            .call(vec![s.get("strip_wake_word")?.call(vec![s.get("text")?])?])?
            .m("replace", vec![v(" decimalpoint "), v(".")])?
            .m("replace", vec![v(" timecolon "), v(":")])?,
    )?;

    s.set(
        "text",
        s.get("re")?
            .m("sub", vec![v("\\bже\\b\\s*"), v(""), s.get("text")?])?
            .m("strip", vec![])?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(\\d+)\\s+(?:го|й|ю|ый|ой|ая|ого)\\b"),
                v("\\1"),
                s.get("text")?,
            ],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:(?:пожалуйста|можешь) )+| пожалуйста$"),
                v(""),
                s.get("text")?,
            ],
        )?,
    )?;

    {
        let [part0, part1, part2] = s.get("text")?.m("partition", vec![v(" ")])?.unpack()?;
        s.set("verb", part0)?;
        s.set("_", part1)?;
        s.set("rest", part2)?;
    }
    s.set(
        "verb",
        dict(vec![
            (v("включить"), v("включи")),
            (v("выключить"), v("выключи")),
            (v("поставить"), v("поставь")),
            (v("запустить"), v("запусти")),
            (v("продолжить"), v("продолжи")),
            (v("продолжим"), v("продолжи")),
            (v("возобновить"), v("возобнови")),
            (v("остановить"), v("останови")),
            (v("приостановить"), v("приостанови")),
            (v("перемотать"), v("перемотай")),
            (v("открыть"), v("открой")),
            (v("закрыть"), v("закрой")),
            (v("пропустить"), v("пропусти")),
            (v("прибавить"), v("прибавь")),
            (v("убавить"), v("убавь")),
            (v("отметить"), v("отметь")),
            (v("добавить"), v("добавь")),
            (v("удалить"), v("удали")),
            (v("выбрать"), v("выбери")),
            (v("вернуть"), v("верни")),
        ])?
        .m("get", vec![s.get("verb")?, s.get("verb")?])?,
    )?;

    return Ok(Flow::Return(op(
        "add",
        vec![s.get("verb")?, {
            if s.get("rest")?.truth()? {
                op("add", vec![v(" "), s.get("rest")?])?
            } else {
                v("")
            }
        }],
    )?));
    Ok(Flow::Next)
}

fn handle_duration(s: Scope) -> Body {
    s.set(
        "text",
        s.get("text")?
            .m("replace", vec![v("полторы минуты"), v("90 секунд")])?
            .m("replace", vec![v("полминуты"), v("30 секунд")])?
            .m("replace", vec![v("полчаса"), v("30 минут")])?,
    )?;

    s.set("text", s.get("spoken_numbers")?.call(vec![s.get("text")?])?)?;

    if tuple(vec![v("секунду"), v("минуту"), v("час")])?.has(s.get("text")?)? {
        s.set("text", op("add", vec![v("1 "), s.get("text")?])?)?;
    }
    s.set(
        "parts",
        s.get("list")?.call(vec![s.get("re")?.m(
            "finditer",
            vec![
                v("(\\d+(?:\\.\\d+)?)\\s*(час\\w*|минут\\w*|мин|секунд\\w*|сек)\\b"),
                s.get("text")?,
            ],
        )?])?,
    )?;

    if (!(s.get("parts")?.truth()?)
        || s.get("re")?
            .m(
                "sub",
                vec![
                    v("\\s|\\bи\\b"),
                    v(""),
                    s.get("re")?.m(
                        "sub",
                        vec![
                            v("\\d+(?:\\.\\d+)?\\s*(?:час\\w*|минут\\w*|мин|секунд\\w*|сек)\\b"),
                            v(""),
                            s.get("text")?,
                        ],
                    )?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(s.get("sum")?.call(vec![{
        let s_gen = s.get("_rust_iter")?;
        let source = s.get("parts")?;
        let s = s.child()?;
        let io = Events::default();
        let job = task(io.clone(), async move {
            for item in source.items()? {
                s.set("p", item?)?;
                io.emit(op(
                    "mul",
                    vec![s.get("float")?.call(vec![s.get("p")?.at(v(1i64))?])?, {
                        if s.get("p")?
                            .at(v(2i64))?
                            .m("startswith", vec![v("час")])?
                            .truth()?
                        {
                            v(3600i64)
                        } else {
                            {
                                if s.get("p")?
                                    .at(v(2i64))?
                                    .m("startswith", vec![v("мин")])?
                                    .truth()?
                                {
                                    v(60i64)
                                } else {
                                    v(1i64)
                                }
                            }
                        }
                    }],
                )?)
                .await?;
            }
            Ok(Flow::Next)
        })?;
        s_gen.call(vec![job])?
    }])?));
    Ok(Flow::Next)
}

fn handle_speed(s: Scope) -> Body {
    if tuple(vec![
        v("полтора"),
        v("полторы"),
        v("один с половиной"),
        v("одна с половиной"),
    ])?
    .has(s.get("text")?)?
    {
        return Ok(Flow::Return(v(1.5f64)));
    }
    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(?:целая|целых|точка|запятая)\\b"),
                v(" dot "),
                s.get("text")?,
            ],
        )?,
    )?;

    s.set("text", s.get("spoken_numbers")?.call(vec![s.get("text")?])?)?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![v(" (?:сотых|десятых|раза|раз)$"), v(""), s.get("text")?],
        )?,
    )?;

    s.set(
        "text",
        s.get("text")?.m("replace", vec![v(" dot "), v(".")])?,
    )?;

    if s.get("re")?
        .m("fullmatch", vec![v("\\d+(?:\\.\\d+)?"), s.get("text")?])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("float")?.call(vec![s.get("text")?])?));
    }
    Ok(Flow::Return(none()))
}

fn handle_movie_seek(s: Scope) -> Body {
    s.set("m", s.get("re")?.m("fullmatch",vec![v("(отмотай|промотай|верни|перемотай|мотни) фильм(?: (вперед|назад))?(?: на)? (.+?)(?: (вперед|назад))?"),s.get("phrase")?])?)?;

    if !(s.get("m")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    if s.get("re")?
        .m(
            "match",
            vec![
                v("перемотай фильм (?:на отметку|к отметке|на момент) "),
                s.get("phrase")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    {
        let [part0, part1, part2, part3] = s.get("m")?.m("groups", vec![])?.unpack()?;
        s.set("verb", part0)?;
        s.set("first", part1)?;
        s.set("amount", part2)?;
        s.set("last", part3)?;
    }
    s.set(
        "implied",
        dict(vec![
            (v("отмотай"), v("назад")),
            (v("верни"), v("назад")),
            (v("промотай"), v("вперед")),
        ])?
        .m("get", vec![s.get("verb")?])?,
    )?;

    if (tuple(vec![v("вперед"), v("назад")])?.has(s.get("amount")?)?
        && !(s.get("first")?.truth()?)
        && !(s.get("last")?.truth()?))
    {
        {
            let [part0, part1] = tuple(vec![s.get("amount")?, v("30 секунд")])?.unpack()?;
            s.set("last", part0)?;
            s.set("amount", part1)?;
        }
    }
    s.set("direction", {
        let value = s.get("first")?;
        if value.truth()? {
            value
        } else {
            {
                let value = s.get("last")?;
                if value.truth()? {
                    value
                } else {
                    s.get("implied")?
                }
            }
        }
    })?;

    if (!(s.get("direction")?.truth()?)
        || (s.get("first")?.truth()? && s.get("last")?.truth()?)
        || (s.get("implied")?.truth()?
            && op("ne", vec![s.get("direction")?, s.get("implied")?])?.truth()?))
    {
        return Ok(Flow::Return(s.get("Command")?.call(vec![v("clarify")])?));
    }
    // Import lazily because assistant_time uses spoken_numbers from this module.
    s.set(
        "interval_from",
        s.import("assistant_time", 1, "interval_from")?,
    )?;
    if (!(s
        .get("re")?
        .m(
            "fullmatch",
            vec![v("[а-я0-9 ]+(?:\\.\\d+ [а-я]+)?"), s.get("amount")?],
        )?
        .truth()?)
        || s.get("re")?
            .m(
                "search",
                vec![v("\\b(?:минус|или|либо|не)\\b|\\bи$"), s.get("amount")?],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Command")?.call(vec![v("clarify")])?));
    }
    {
        let [part0, part1] = s
            .get("interval_from")?
            .call(vec![op("add", vec![v("через "), s.get("amount")?])?])?
            .unpack()?;
        s.set("seconds", part0)?;
        s.set("tail", part1)?;
    }
    if s.get("tail")?.m("strip", vec![])?.truth()? {
        return Ok(Flow::Return(s.get("Command")?.call(vec![v("clarify")])?));
    }
    if (!(s.get("seconds")?.truth()?) || op("gt", vec![s.get("seconds")?, v(86400i64)])?.truth()?) {
        return Ok(Flow::Return(s.get("Command")?.call(vec![v("clarify")])?));
    }
    return Ok(Flow::Return(s.get("Command")?.kw(
        vec![v("seek")],
        vec![
            ("kind", v("current")),
            ("value", {
                if op("eq", vec![s.get("direction")?, v("вперед")])?.truth()? {
                    s.get("seconds")?
                } else {
                    op("neg", vec![s.get("seconds")?])?
                }
            }),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_current_video(s: Scope) -> Body {
    for item in s.get("_MOVIE_CONTROL")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("action", part0)?;
            s.set("pattern", part1)?;
        }
        if s.get("pattern")?
            .m("fullmatch", vec![s.get("phrase")?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("Command")?
                    .kw(vec![s.get("action")?], vec![("kind", v("current"))])?,
            ));
        }
    }
    return Ok(Flow::Return(
        s.get("_movie_seek")?.call(vec![s.get("phrase")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_match_extract(s: Scope) -> Body {
    {
        let [part0, part1] = {
            if s.get("selector")?.at(v(1i64))?.truth()? {
                tuple(vec![
                    s.get("selector")?.at(v(1i64))?,
                    s.get("selector")?.at(v(2i64))?,
                ])?
            } else {
                tuple(vec![
                    s.get("selector")?.at(v(4i64))?,
                    s.get("selector")?.at(v(3i64))?,
                ])?
            }
        }
        .unpack()?;
        s.set("value", part0)?;
        s.set("word", part1)?;
    }
    s.set("key", {
        if s.get("word")?.m("startswith", vec![v("сезон")])?.truth()? {
            v("season")
        } else {
            v("episode")
        }
    })?;

    if s.get("values")?.has(s.get("key")?)? {
        return Ok(Flow::Return(s.get("selector")?.at(v(0i64))?));
    }
    {
        let value = {
            if s.get("value")?
                .m("startswith", vec![v("последн")])?
                .truth()?
            {
                op("neg", vec![v(1i64)])?
            } else {
                s.get("int")?.call(vec![s.get("value")?])?
            }
        };
        s.get("values")?.put(s.get("key")?, value)?;
    }
    Ok(Flow::Return(v(" ")))
}

fn handle_match(s: Scope) -> Body {
    s.set("n", s.get("_text")?.call(vec![s.get("text")?])?)?;

    s.set("aliases", v("(?:emby|эмби|эмбы|емби)"))?;

    s.set(
        "context",
        op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        v("(?:на телевизоре|на тв|в телевизоре|в "),
                        s.get("aliases")?,
                    ],
                )?,
                v(")"),
            ],
        )?,
    )?;

    s.set("explicit", s.get("bool")?.call(vec![s.get("re")?.m("search",vec![op("add",vec![op("add",vec![v("\\b(?:телевизор\\w*|тв|телик|фильм|сериал|видео|просмотр|воспроизведение|серию|серия|серии|сезон|субтитр\\w*|озвучк\\w*|(?:звуковую|звуковые|голосовую|голосовые) дорожк\\w*)\\b|\\b"),s.get("aliases")?])?,v("\\b")])?,s.get("n")?])?])?)?;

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
                                op(
                                    "add",
                                    vec![
                                        op("add", vec![v("^"), s.get("context")?])?,
                                        v("\\s+|\\s+"),
                                    ],
                                )?,
                                s.get("context")?,
                            ],
                        )?,
                        v("$"),
                    ],
                )?,
                v(""),
                s.get("n")?,
            ],
        )?,
    )?;

    if (s
        .get("re")?
        .m(
            "fullmatch",
            vec![v("(?:включи|запусти) (?:телевизор|тв|телик)"), s.get("n")?],
        )?
        .truth()?
        || s.get("re")?
            .m(
                "fullmatch",
                vec![
                    op(
                        "add",
                        vec![v("(?:включи|запусти|открой) "), s.get("aliases")?],
                    )?,
                    s.get("n")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Command")?.call(vec![v("on")])?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![v("выключи (?:телевизор|тв|телик)"), s.get("n")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(s.get("Command")?.call(vec![v("off")])?));
    }
    if (s.get("re")?.m("search",vec![v("\\sи\\s+(?:музык\\w*|свет\\w*|таймер\\w*|радио|волн\\w*|пылесос\\w*|лоток|сценари\\w*)"),s.get("n")?])?.truth()? && !(s.get("re")?.m("search",vec![v("[«»\"“”]"),s.get("text")?])?.truth()?)){
return Ok(Flow::Return(none()));

}
    if (!(s
        .get("re")?
        .m("search", vec![v("[«»\"“”]"), s.get("text")?])?
        .truth()?)
        && s.bind("video", s.get("current_video")?.call(vec![s.get("n")?])?)?
            .truth()?)
    {
        if (tuple(vec![
            v("pause"),
            v("resume"),
            v("stop"),
            v("start"),
            v("middle"),
            v("seek"),
        ])?
        .has(s.get("video")?.attr("action")?)?
            && s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\?|…|\\.{2,}|[-−–]\\s*\\d|\\d\\s*[-−–]\\s*\\d"),
                        s.get("text")?,
                    ],
                )?
                .truth()?)
        {
            return Ok(Flow::Return(s.get("Command")?.call(vec![v("clarify")])?));
        }
        return Ok(Flow::Return(s.get("video")?));
    }
    // An explicit song never acts on the screen. A bare replay needs an active TV.
    if (s.get("active")?.truth()?
        || s.get("explicit")?.truth()?
        || s.get("re")?
            .m("search", vec![v("\\b(?:фильма|сериала)\\b"), s.get("n")?])?
            .truth()?)
    {
        if s.bind("move", s.get("media_move")?.call(vec![s.get("text")?])?)?
            .truth()?
        {
            if op("eq", vec![s.get("move")?.attr("target")?, v("music")])?.truth()? {
                return Ok(Flow::Return(none()));
            }
            if (op("eq", vec![s.get("move")?.attr("target")?, v("video")])?.truth()?
                || s.get("active")?.truth()?)
            {
                return Ok(Flow::Return(s.get("Command")?.kw(
                    vec![v("seek")],
                    vec![
                        ("kind", v("current")),
                        ("value", s.get("move")?.attr("seconds")?),
                    ],
                )?));
            }
        }
    }
    // Selectors do not depend on the position of the series title.
    s.set("request", s.get("re")?.m("fullmatch",vec![v("(включи|поставь|запусти|найди|поищи|покажи|хочу посмотреть|давай посмотрим) (.+)"),s.get("n")?])?)?;

    s.set("wish", {
        if s.get("request")?.is(none()) {
            s.get("re")?
                .m("fullmatch", vec![v("хочу (.+)"), s.get("n")?])?
        } else {
            none()
        }
    })?;

    if (s.get("request")?.truth()? || s.get("wish")?.truth()?) {
        s.set("rest", {
            if s.get("request")?.truth()? {
                s.get("request")?.at(v(2i64))?
            } else {
                s.get("wish")?.at(v(1i64))?
            }
        })?;

        s.set("negative", v("\\b(?:но\\s+)?(?:не включай|не запускай|не воспроизводи|без запуска|просто покажи варианты)\\b"))?;

        s.set("lookup", {
            let value = s.get("bool")?.call(vec![{
                let value = s.get("request")?;
                if !value.truth()? {
                    value
                } else {
                    v(tuple(vec![v("найди"), v("поищи"), v("покажи")])?
                        .has(s.get("request")?.at(v(1i64))?)?)
                }
            }])?;
            if value.truth()? {
                value
            } else {
                s.get("bool")?.call(vec![
                    s.get("re")?
                        .m("search", vec![s.get("negative")?, s.get("rest")?])?,
                ])?
            }
        })?;

        if s.get("ambiguous_selector")?
            .call(vec![s.get("rest")?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("Command")?
                    .kw(vec![v("clarify")], vec![("kind", v("Series"))])?,
            ));
        }
        s.set(
            "rest",
            s.get("spoken_numbers")?.call(vec![
                s.get("re")?
                    .m("sub", vec![s.get("negative")?, v(" "), s.get("rest")?])?,
            ])?,
        )?;

        // A standalone «хочу» is a command only in the explicit «хочу 9 серию
        // ...» form with both numbers and a title. Do not route a wish like
        // «хочу сериал» or a discussion about an episode.
        if (s.get("wish")?.truth()?
            && !(s
                .get("re")?
                .m(
                    "match",
                    vec![v("^\\d+ (?:сери[юия]|эпизод)\\b"), s.get("rest")?],
                )?
                .truth()?))
        {
            return Ok(Flow::Return(none()));
        }
        s.set("values", dict(vec![])?)?;

        s.set("number", v("(?:\\d+|последн\\w*)"))?;

        s.set("noun", v("(?:сезон\\w*|сери[юия]|эпизод\\w*)"))?;

        s.set("pattern", op("add",vec![op("add",vec![op("add",vec![op("add",vec![op("add",vec![op("add",vec![op("add",vec![op("add",vec![v("(?:(?:\\bна|\\bс)\\s+)?\\b("),s.get("number")?])?,v(")\\s+(")])?,s.get("noun")?])?,v(")\\b|\\b(")])?,s.get("noun")?])?,v(")\\s+(")])?,s.get("number")?])?,v(")\\b")])?)?;

        s.set(
            "extract",
            s.get("_make_match_extract")?.call(vec![s.captures()?])?,
        )?;
        s.set(
            "bare",
            s.get("re")?.m(
                "search",
                vec![
                    v("\\b(\\d+)\\s+из\\s+(\\d+)\\s+сезон\\w*\\b"),
                    s.get("rest")?,
                ],
            )?,
        )?;

        if s.get("bare")?.truth()? {
            // «девятую из одиннадцатого сезона»: номер серии без существительного.
            {
                let value = s
                    .get("int")?
                    .call(vec![s.get("bare")?.m("group", vec![v(1i64)])?])?;
                s.get("values")?.put(v("episode"), value)?;
            }
            {
                let value = s
                    .get("int")?
                    .call(vec![s.get("bare")?.m("group", vec![v(2i64)])?])?;
                s.get("values")?.put(v("season"), value)?;
            }
            s.set(
                "rest",
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                s.get("rest")?.at(slice(
                                    none(),
                                    s.get("bare")?.m("start", vec![])?,
                                    none(),
                                )?)?,
                                v(" "),
                            ],
                        )?,
                        s.get("rest")?.at(slice(
                            s.get("bare")?.m("end", vec![])?,
                            none(),
                            none(),
                        )?)?,
                    ],
                )?,
            )?;
        }
        s.set(
            "rest",
            s.get("re")?.m(
                "sub",
                vec![s.get("pattern")?, s.get("extract")?, s.get("rest")?],
            )?,
        )?;

        if s.get("values")?.truth()? {
            s.set(
                "rest",
                s.get("re")?
                    .m("sub", vec![s.get("context")?, v(" "), s.get("rest")?])?,
            )?;

            s.set(
                "rest",
                s.get("re")?.m(
                    "sub",
                    vec![
                        v("\\b(?:сериала|сериал|просто|варианты)\\b"),
                        v(" "),
                        s.get("rest")?,
                    ],
                )?,
            )?;

            s.set(
                "rest",
                s.get("re")?
                    .m("sub", vec![v("\\bиз\\b"), v(" "), s.get("rest")?])?,
            )?;

            s.set(
                "title",
                v(" ")
                    .m("join", vec![s.get("rest")?.m("split", vec![])?])?
                    .m("strip", vec![v(" ,")])?,
            )?;

            if (s.get("wish")?.truth()?
                && (!(s.get("title")?.truth()?)
                    || !(op(
                        "le",
                        vec![
                            set(vec![v("season"), v("episode")])?,
                            s.get("values")?.m("keys", vec![])?,
                        ],
                    )?
                    .truth()?)))
            {
                return Ok(Flow::Return(none()));
            }
            return Ok(Flow::Return(s.get("Command")?.kw(
                vec![
                    {
                        if s.get("lookup")?.truth()? {
                            v("find")
                        } else {
                            {
                                if s.get("values")?.has(v("episode"))? {
                                    v("episode")
                                } else {
                                    v("season")
                                }
                            }
                        }
                    },
                    s.get("title")?,
                    v("Series"),
                ],
                vec![("", s.get("values")?)],
            )?));
        }
    }
    s.set(
        "numbered",
        s.get("spoken_numbers")?.call(vec![s.get("n")?])?,
    )?;

    s.set("episode", s.get("re")?.m("fullmatch",vec![v("(?:включи|поставь|запусти) (\\d+) (?:серию|эпизод)(?: (\\d+) сезона)?(?: сериала (.+))?"),s.get("numbered")?])?)?;

    if s.get("episode")?.truth()? {
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![v("episode")],
            vec![
                ("title", {
                    let value = s.get("episode")?.at(v(3i64))?;
                    if value.truth()? { value } else { v("") }
                }),
                ("kind", v("Series")),
                (
                    "season",
                    s.get("int")?.call(vec![{
                        let value = s.get("episode")?.at(v(2i64))?;
                        if value.truth()? { value } else { v(0i64) }
                    }])?,
                ),
                (
                    "episode",
                    s.get("int")?.call(vec![s.get("episode")?.at(v(1i64))?])?,
                ),
            ],
        )?));
    }
    s.set(
        "season",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:включи|поставь|запусти) (\\d+) сезон(?: (\\d+) серию)?(?: сериала (.+))?"),
                s.get("numbered")?,
            ],
        )?,
    )?;

    if s.get("season")?.truth()? {
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![{
                if s.get("season")?.at(v(2i64))?.truth()? {
                    v("episode")
                } else {
                    v("season")
                }
            }],
            vec![
                ("title", {
                    let value = s.get("season")?.at(v(3i64))?;
                    if value.truth()? { value } else { v("") }
                }),
                ("kind", v("Series")),
                (
                    "season",
                    s.get("int")?.call(vec![s.get("season")?.at(v(1i64))?])?,
                ),
                (
                    "episode",
                    s.get("int")?.call(vec![{
                        let value = s.get("season")?.at(v(2i64))?;
                        if value.truth()? { value } else { v(0i64) }
                    }])?,
                ),
            ],
        )?));
    }
    s.set(
        "found",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:включи|поставь|запусти|продолжи) (фильм|сериал|видео) (.+)"),
                s.get("n")?,
            ],
        )?,
    )?;

    if s.get("found")?.truth()? {
        s.set("title", s.get("found")?.at(v(2i64))?)?;

        s.set(
            "start",
            s.get("re")?.m(
                "search",
                vec![v(" (?:сначала|с начала|с самого начала)$"), s.get("title")?],
            )?,
        )?;

        if s.get("start")?.truth()? {
            s.set(
                "title",
                s.get("title")?
                    .at(slice(none(), s.get("start")?.m("start", vec![])?, none())?)?,
            )?;
        }
        s.set(
            "kind",
            dict(vec![
                (v("фильм"), v("Movie")),
                (v("сериал"), v("Series")),
                (v("видео"), v("Movie,Series")),
            ])?
            .at(s.get("found")?.at(v(1i64))?)?,
        )?;

        if s.get("DENY_RE")?
            .m("search", vec![s.get("title")?])?
            .truth()?
        {
            return Ok(Flow::Return(s.get("Command")?.call(vec![
                    v("find"),
                    s.get("normal")?
                        .call(vec![
                            s.get("DENY_RE")?.m("sub", vec![v(" "), s.get("title")?])?,
                        ])?
                        .m("removesuffix", vec![v(" но")])?
                        .m("strip", vec![])?,
                    s.get("kind")?,
                ])?));
        }
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![
                v("play"),
                s.get("normal")?.call(vec![s.get("title")?])?,
                s.get("kind")?,
            ],
            vec![("from_start", s.get("bool")?.call(vec![s.get("start")?])?)],
        )?));
    }
    if (s
        .get("re")?
        .m(
            "search",
            vec![v("\\bhdmi\\b|\\bвход(?:а|ы)?\\b"), s.get("n")?],
        )?
        .truth()?
        && s.get("re")?
            .m(
                "search",
                vec![v("(?:переключ|перейди|смени|выбери|включ)"), s.get("n")?],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Command")?.call(vec![v("input")])?));
    }
    // Поиск без запуска: только при явном Эмби/ТВ-слове или слове «фильм/сериал»,
    // чтобы не перехватывать «найди заметку ...» и «найди песню ...».
    s.set(
        "fm",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:найди|поищи|покажи|ищи)\\s+(?:в\\s+(?:эмби|эмбы|емби|emby)\\s+)?(.+)"),
                s.get("n")?,
            ],
        )?,
    )?;

    if (s.get("fm")?.truth()?
        && (s.get("explicit")?.truth()?
            || s.get("re")?
                .m(
                    "match",
                    vec![
                        v("(?:про\\s+)?(?:фильм|сериал)\\w*"),
                        s.get("fm")?.m("group", vec![v(1i64)])?,
                    ],
                )?
                .truth()?)
        && !(s
            .get("re")?
            .m(
                "match",
                vec![
                    v("(?:про\\s+)?(?:песн\\w*|трек\\w*|саундтрек\\w*)"),
                    s.get("fm")?.m("group", vec![v(1i64)])?,
                ],
            )?
            .truth()?))
    {
        s.set(
            "rest",
            v(" ").m(
                "join",
                vec![
                    s.get("re")?
                        .m(
                            "sub",
                            vec![
                                s.get("context")?,
                                v(" "),
                                s.get("fm")?.m("group", vec![v(1i64)])?,
                            ],
                        )?
                        .m("split", vec![])?,
                ],
            )?,
        )?;

        s.set(
            "rest",
            s.get("re")?
                .m("sub", vec![v("^просто\\s+"), v(""), s.get("rest")?])?,
        )?;

        s.set("rest", s.get("re")?.m("sub",vec![v("[,\\s]+(?:не включай|не запускай|не воспроизводь|чтобы не включала|чтоб не включала|без запуска|просто так)\\s*[.!]?$"),v(""),s.get("rest")?])?.m("strip",vec![v(" ,.")])?)?;

        // «на торрентах», «на торнтах» (ASR): источник, которого у Эмби нет,
        // не часть названия — снимаем такую подсказку в начале запроса.
        s.set(
            "rest",
            s.get("re")?.m(
                "sub",
                vec![
                    v("^(?:(?:на|в|с|из|по)\\s+)?тор[рн]?[а-я]{0,5}т\\w*\\s+"),
                    v(""),
                    s.get("rest")?,
                ],
            )?,
        )?;

        s.set("kind", v(""))?;

        s.set(
            "km",
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("(фильм\\w*|сериал\\w*)\\s*(?:про\\s+)?(.*)"),
                    s.get("rest")?,
                ],
            )?,
        )?;

        if s.get("km")?.truth()? {
            s.set("kind", {
                if s.get("km")?
                    .m("group", vec![v(1i64)])?
                    .m("startswith", vec![v("фильм")])?
                    .truth()?
                {
                    v("Movie")
                } else {
                    v("Series")
                }
            })?;

            s.set(
                "rest",
                s.get("km")?.m("group", vec![v(2i64)])?.m("strip", vec![])?,
            )?;
        }
        // «Найди ... фильм»: тип может стоять в конце, а не только в начале.
        s.set(
            "tail",
            s.get("re")?.m(
                "search",
                vec![v("\\s+(фильм\\w*|сериал\\w*|кино)\\s*$"), s.get("rest")?],
            )?,
        )?;

        if (s.get("tail")?.truth()? && !(s.get("kind")?.truth()?)) {
            s.set("kind", {
                if s.get("tail")?
                    .m("group", vec![v(1i64)])?
                    .m("startswith", vec![v("сериал")])?
                    .truth()?
                {
                    v("Series")
                } else {
                    v("Movie")
                }
            })?;

            s.set(
                "rest",
                s.get("rest")?
                    .at(slice(none(), s.get("tail")?.m("start", vec![])?, none())?)?
                    .m("strip", vec![])?,
            )?;
        }
        // Пара «сезон/серия» ищется по цифрам: числа словами и в естественном, и в прямом порядке.
        {
            let value = v(0i64);
            s.set("season", value.clone())?;
            s.set("episode", value.clone())?;
        }
        s.set(
            "numbered",
            s.get("spoken_numbers")?.call(vec![s.get("rest")?])?,
        )?;

        s.set(
            "m",
            s.get("re")?.m(
                "search",
                vec![
                    v("\\b(\\d+)\\s+сери[юия]\\b|\\bсери[юия]\\s+(\\d+)\\b"),
                    s.get("numbered")?,
                ],
            )?,
        )?;

        if s.get("m")?.truth()? {
            s.set(
                "episode",
                s.get("int")?.call(vec![{
                    let value = s.get("m")?.m("group", vec![v(1i64)])?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("m")?.m("group", vec![v(2i64)])?
                    }
                }])?,
            )?;

            s.set(
                "numbered",
                combine(vec![
                    format_field(
                        s.get("numbered")?.at(slice(
                            none(),
                            s.get("m")?.m("start", vec![])?,
                            none(),
                        )?)?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("numbered")?.at(slice(
                            s.get("m")?.m("end", vec![])?,
                            none(),
                            none(),
                        )?)?,
                        "",
                        v(""),
                    )?,
                ])?,
            )?;
        }
        s.set(
            "m",
            s.get("re")?.m(
                "search",
                vec![
                    v("\\b(\\d+)\\s+сезон\\w*\\b|\\bсезон\\w*\\s+(\\d+)\\b"),
                    s.get("numbered")?,
                ],
            )?,
        )?;

        if s.get("m")?.truth()? {
            s.set(
                "season",
                s.get("int")?.call(vec![{
                    let value = s.get("m")?.m("group", vec![v(1i64)])?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("m")?.m("group", vec![v(2i64)])?
                    }
                }])?,
            )?;

            s.set(
                "numbered",
                combine(vec![
                    format_field(
                        s.get("numbered")?.at(slice(
                            none(),
                            s.get("m")?.m("start", vec![])?,
                            none(),
                        )?)?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(
                        s.get("numbered")?.at(slice(
                            s.get("m")?.m("end", vec![])?,
                            none(),
                            none(),
                        )?)?,
                        "",
                        v(""),
                    )?,
                ])?,
            )?;
        }
        if (s.get("season")?.truth()? || s.get("episode")?.truth()?) {
            s.set("kind", {
                let value = s.get("kind")?;
                if value.truth()? { value } else { v("Series") }
            })?;
        }
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![
                v("find"),
                s.get("normal")?.call(vec![{
                    if (s.get("season")?.truth()? || s.get("episode")?.truth()?) {
                        s.get("numbered")?
                    } else {
                        s.get("rest")?
                    }
                }])?,
                s.get("kind")?,
            ],
            vec![("season", s.get("season")?), ("episode", s.get("episode")?)],
        )?));
    }
    if !(s.get("active")?.truth()? || s.get("explicit")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(?:телевизор|телевизоре|тв|телик|фильм|сериал|видео)\\b"),
                v(" "),
                s.get("n")?,
            ],
        )?,
    )?;

    s.set(
        "n",
        v(" ").m("join", vec![s.get("n")?.m("split", vec![])?])?,
    )?;

    s.set(
        "actions",
        dict(vec![
            (
                v("pause"),
                tuple(vec![
                    v("пауза"),
                    v("на паузу"),
                    v("останови"),
                    v("приостанови"),
                    v("поставь на паузу"),
                    v("поставь воспроизведение на паузу"),
                ])?,
            ),
            (
                v("resume"),
                tuple(vec![
                    v("продолжи"),
                    v("продолжай"),
                    v("возобнови"),
                    v("продолжи просмотр"),
                    v("продолжи воспроизведение"),
                    v("продолжи смотреть"),
                    v("играй"),
                    v("сними с паузы"),
                ])?,
            ),
            (
                v("stop"),
                tuple(vec![
                    v("стоп"),
                    v("выключи"),
                    v("останови просмотр"),
                    v("останови воспроизведение"),
                    v("закончи просмотр"),
                    v("закрой"),
                    v("выключи воспроизведение"),
                ])?,
            ),
            (
                v("next"),
                tuple(vec![
                    v("следующая серия"),
                    v("следующую серию"),
                    v("включи следующую серию"),
                    v("следующий"),
                    v("дальше"),
                ])?,
            ),
            (
                v("prev"),
                tuple(vec![
                    v("предыдущая серия"),
                    v("предыдущую серию"),
                    v("включи предыдущую серию"),
                    v("предыдущий"),
                ])?,
            ),
            (
                v("what"),
                tuple(vec![
                    v("что идет"),
                    v("что играет"),
                    v("что играет сейчас"),
                    v("что сейчас идет"),
                    v("что сейчас играет"),
                    v("какой сейчас играет"),
                    v("что я смотрю"),
                ])?,
            ),
            (
                v("remaining"),
                tuple(vec![
                    v("сколько осталось"),
                    v("сколько осталось до конца"),
                    v("сколько до конца"),
                ])?,
            ),
            (
                v("start"),
                tuple(vec![
                    v("сначала"),
                    v("начни сначала"),
                    v("включи сначала"),
                    v("с самого начала"),
                ])?,
            ),
            (v("mute"), tuple(vec![v("выключи звук"), v("без звука")])?),
            (v("unmute"), tuple(vec![v("включи звук"), v("верни звук")])?),
            (
                v("louder"),
                tuple(vec![
                    v("громче"),
                    v("погромче"),
                    v("сделай громче"),
                    v("сделай погромче"),
                    v("прибавь громкость"),
                ])?,
            ),
            (
                v("quieter"),
                tuple(vec![
                    v("тише"),
                    v("потише"),
                    v("сделай тише"),
                    v("сделай потише"),
                    v("убавь громкость"),
                ])?,
            ),
            (
                v("volume_get"),
                tuple(vec![
                    v("какая громкость"),
                    v("какая сейчас громкость"),
                    v("скажи громкость"),
                ])?,
            ),
            (
                v("sub_off"),
                tuple(vec![
                    v("выключи субтитры"),
                    v("убери субтитры"),
                    v("без субтитров"),
                ])?,
            ),
            (v("sub_on"), tuple(vec![v("включи субтитры")])?),
            (
                v("audio_list"),
                tuple(vec![
                    v("какие есть озвучки"),
                    v("какие есть звуковые дорожки"),
                    v("какие есть голосовые дорожки"),
                    v("список озвучек"),
                ])?,
            ),
            (
                v("sub_list"),
                tuple(vec![v("какие есть субтитры"), v("список субтитров")])?,
            ),
            (
                v("chapter_next"),
                tuple(vec![
                    v("следующая глава"),
                    v("следующую главу"),
                    v("пропусти главу"),
                ])?,
            ),
            (
                v("chapter_prev"),
                tuple(vec![v("предыдущая глава"), v("предыдущую главу")])?,
            ),
            (
                v("intro"),
                tuple(vec![
                    v("пропусти заставку"),
                    v("пропусти вступление"),
                    v("пропусти интро"),
                ])?,
            ),
            (
                v("home"),
                tuple(vec![v("главная страница"), v("открой главную")])?,
            ),
            (v("back"), tuple(vec![v("назад"), v("вернись назад")])?),
            (v("search"), tuple(vec![v("открой поиск")])?),
            (
                v("select"),
                tuple(vec![
                    v("выбери"),
                    v("нажми ок"),
                    v("нажми окей"),
                    v("нажми о кей"),
                    v("нажми ok"),
                    v("окей"),
                    v("о кей"),
                    v("ok"),
                ])?,
            ),
            (v("up"), tuple(vec![v("вверх")])?),
            (v("down"), tuple(vec![v("вниз")])?),
            (v("left"), tuple(vec![v("влево")])?),
            (v("right"), tuple(vec![v("вправо")])?),
            (v("settings"), tuple(vec![v("открой настройки")])?),
            (
                v("favorite"),
                tuple(vec![v("добавь в избранное"), v("добавь в любимое")])?,
            ),
            (
                v("unfavorite"),
                tuple(vec![v("убери из избранного"), v("удали из избранного")])?,
            ),
            (
                v("watched"),
                tuple(vec![
                    v("отметь просмотренным"),
                    v("я это посмотрел"),
                    v("я это посмотрела"),
                ])?,
            ),
            (
                v("unwatched"),
                tuple(vec![
                    v("отметь непросмотренным"),
                    v("отметь не просмотренным"),
                ])?,
            ),
            (
                v("help"),
                tuple(vec![
                    v("что ты умеешь"),
                    v("помощь"),
                    v("что можно делать"),
                    v("что ты умеешь делать"),
                    v("список команд"),
                ])?,
            ),
            (
                v("restart"),
                tuple(vec![
                    v("перезапусти эмби"),
                    v("перезагрузи эмби"),
                    v("перезапусти emby"),
                    v("перезагрузи emby"),
                    v("перезапуск эмби"),
                ])?,
            ),
        ])?,
    )?;

    for item in s.get("actions")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("action", part0)?;
            s.set("phrases", part1)?;
        }
        if s.get("phrases")?.has(s.get("n")?)? {
            return Ok(Flow::Return(
                s.get("Command")?.call(vec![s.get("action")?])?,
            ));
        }
    }
    s.set("seek", s.get("re")?.m("fullmatch",vec![v("(?:(?:перемотай|перемотка|промотай|отмотай|мотни) )?(вперед|назад)(?: на)? (.+)"),s.get("n")?])?)?;

    s.set(
        "reverse",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:(?:перемотай|промотай|отмотай|мотни) )?(?:на )?(.+) (вперед|назад)"),
                s.get("n")?,
            ],
        )?,
    )?;

    if (s.get("seek")?.truth()? || s.get("reverse")?.truth()?) {
        {
            let [part0, part1] = {
                if s.get("seek")?.truth()? {
                    tuple(vec![
                        s.get("seek")?.at(v(1i64))?,
                        s.get("seek")?.at(v(2i64))?,
                    ])?
                } else {
                    tuple(vec![
                        s.get("reverse")?.at(v(2i64))?,
                        s.get("reverse")?.at(v(1i64))?,
                    ])?
                }
            }
            .unpack()?;
            s.set("direction", part0)?;
            s.set("amount", part1)?;
        }
        s.set("seconds", s.get("_duration")?.call(vec![s.get("amount")?])?)?;

        if !s.get("seconds")?.is(none()) {
            return Ok(Flow::Return(s.get("Command")?.kw(
                vec![v("seek")],
                vec![("value", {
                    if op("eq", vec![s.get("direction")?, v("вперед")])?.truth()? {
                        s.get("seconds")?
                    } else {
                        op("neg", vec![s.get("seconds")?])?
                    }
                })],
            )?));
        }
    }
    s.set(
        "default_seek",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:перемотай|промотай|отмотай) (вперед|назад)"),
                s.get("n")?,
            ],
        )?,
    )?;

    if s.get("default_seek")?.truth()? {
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![v("seek")],
            vec![("value", {
                if op("eq", vec![s.get("default_seek")?.at(v(1i64))?, v("вперед")])?.truth()?
                {
                    v(30i64)
                } else {
                    op("neg", vec![v(30i64)])?
                }
            })],
        )?));
    }
    s.set(
        "absolute",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:(?:перемотай|перейди) )?(?:на отметку|к отметке|на момент) (.+)"),
                s.get("n")?,
            ],
        )?,
    )?;

    if s.get("absolute")?.truth()? {
        s.set("payload", s.get("absolute")?.at(v(1i64))?)?;

        if s.get("re")?
            .m(
                "fullmatch",
                vec![v("\\d+:\\d{1,2}(?::\\d{1,2})?"), s.get("payload")?],
            )?
            .truth()?
        {
            s.set("seconds", v(0i64))?;

            for item in s.get("payload")?.m("split", vec![v(":")])?.items()? {
                s.set("part", item?)?;
                s.set(
                    "seconds",
                    op(
                        "add",
                        vec![
                            op("mul", vec![s.get("seconds")?, v(60i64)])?,
                            s.get("int")?.call(vec![s.get("part")?])?,
                        ],
                    )?,
                )?;
            }
        } else {
            s.set(
                "seconds",
                s.get("_duration")?.call(vec![s.get("payload")?])?,
            )?;
        }
        if !s.get("seconds")?.is(none()) {
            return Ok(Flow::Return(s.get("Command")?.kw(
                vec![v("seek_absolute")],
                vec![("value", s.get("seconds")?)],
            )?));
        }
    }
    s.set(
        "speed",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:поставь |установи |сделай )?скорость (.+)"),
                s.get("n")?,
            ],
        )?,
    )?;

    if s.get("speed")?.truth()? {
        s.set(
            "value",
            s.get("_speed")?.call(vec![s.get("speed")?.at(v(1i64))?])?,
        )?;

        if !s.get("value")?.is(none()) {
            return Ok(Flow::Return(
                s.get("Command")?
                    .kw(vec![v("speed")], vec![("value", s.get("value")?)])?,
            ));
        }
    }
    if tuple(vec![
        v("обычная скорость"),
        v("нормальная скорость"),
        v("верни обычную скорость"),
    ])?
    .has(s.get("n")?)?
    {
        return Ok(Flow::Return(
            s.get("Command")?
                .kw(vec![v("speed")], vec![("value", v(1i64))])?,
        ));
    }
    s.set(
        "numbered",
        s.get("spoken_numbers")?.call(vec![s.get("n")?])?,
    )?;

    s.set(
        "volume",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:сделай |установи |поставь )?громкость (\\d+)(?: процентов)?"),
                s.get("numbered")?,
            ],
        )?,
    )?;

    if s.get("volume")?.truth()? {
        // Keep a question or minus sign from becoming an absolute volume on the active TV.
        if (s
            .get("re")?
            .m("search", vec![v("[-−]\\s*\\d"), s.get("text")?])?
            .truth()?
            || op(
                "gt",
                vec![
                    s.get("len")?.call(vec![s.get("volume")?.at(v(1i64))?])?,
                    v(3i64),
                ],
            )?
            .truth()?
            || op(
                "gt",
                vec![
                    s.get("int")?.call(vec![s.get("volume")?.at(v(1i64))?])?,
                    v(100i64),
                ],
            )?
            .truth()?
            || (s
                .get("n")?
                .m("startswith", vec![v("громкость ")])?
                .truth()?
                && s.get("text")?
                    .m("rstrip", vec![])?
                    .m("endswith", vec![v("?")])?
                    .truth()?))
        {
            return Ok(Flow::Return(none()));
        }
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![v("volume")],
            vec![(
                "value",
                s.get("int")?.call(vec![s.get("volume")?.at(v(1i64))?])?,
            )],
        )?));
    }
    s.set(
        "languages",
        dict(vec![
            (v("русскую"), v("rus")),
            (v("русский"), v("rus")),
            (v("русские"), v("rus")),
            (v("русском"), v("rus")),
            (v("английскую"), v("eng")),
            (v("английский"), v("eng")),
            (v("английские"), v("eng")),
            (v("английском"), v("eng")),
        ])?,
    )?;

    s.set("audio", s.get("re")?.m("fullmatch",vec![v("(?:включи |переключи на )?(русскую|английскую) (?:озвучку|звуковую дорожку)|(?:включи )?(русский|английский) звук|(?:включи )?звук на (русском|английском)"),s.get("n")?])?)?;

    if s.get("audio")?.truth()? {
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![v("audio")],
            vec![(
                "title",
                s.get("languages")?.at(s.get("next")?.call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("audio")?.m("groups", vec![])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("g", item?)?;
                            if !(s.get("g")?.truth()?) {
                                continue;
                            }
                            io.emit(s.get("g")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?)?,
            )],
        )?));
    }
    s.set(
        "subtitle",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(?:включи )?(русские|английские) субтитры"), s.get("n")?],
        )?,
    )?;

    if s.get("subtitle")?.truth()? {
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![{
                if op(
                    "eq",
                    vec![
                        s.get("languages")?.at(s.get("subtitle")?.at(v(1i64))?)?,
                        v("eng"),
                    ],
                )?
                .truth()?
                {
                    v("sub_eng")
                } else {
                    v("sub_on")
                }
            }],
            vec![(
                "title",
                s.get("languages")?.at(s.get("subtitle")?.at(v(1i64))?)?,
            )],
        )?));
    }
    s.set(
        "stream",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:включи |выбери )?(\\d+) (?:озвучку|(?:звуковую|голосовую) дорожку)"),
                s.get("numbered")?,
            ],
        )?,
    )?;

    if s.get("stream")?.truth()? {
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![v("audio_index")],
            vec![(
                "value",
                s.get("int")?.call(vec![s.get("stream")?.at(v(1i64))?])?,
            )],
        )?));
    }
    s.set("named_audio", s.get("re")?.m("fullmatch",vec![v("(?:включи|выбери|поставь|переключи(?: на)?|смени(?: на)?) (?:озвучку|(?:(?:звуковую|голосовую) )?дорожку) (?:на )?(.{1,80})"),s.get("n")?])?)?;

    if s.get("named_audio")?.truth()? {
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![v("audio_name")],
            vec![("title", s.get("named_audio")?.at(v(1i64))?)],
        )?));
    }
    s.set(
        "stream",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:включи |выбери )?(\\d+) (?:субтитры|дорожку субтитров)"),
                s.get("numbered")?,
            ],
        )?,
    )?;

    if s.get("stream")?.truth()? {
        return Ok(Flow::Return(s.get("Command")?.kw(
            vec![v("subtitle_index")],
            vec![(
                "value",
                s.get("int")?.call(vec![s.get("stream")?.at(v(1i64))?])?,
            )],
        )?));
    }
    s.set(
        "title",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(?:включи|поставь|запусти) (.+)"), s.get("n")?],
        )?,
    )?;

    if (s.get("active")?.truth()? && s.get("title")?.truth()? && (s.get("re")?.m("search",vec![v("[«»\"“”]"),s.get("text")?])?.truth()? || !(s.get("re")?.m("search",vec![v("\\b(?:музык\\w*|музычку|песн\\w*|трек\\w*|альбом\\w*|плейлист\\w*|группу|исполнителя|волну|радио|свет|блютуз|bluetooth|пылесос\\w*|робот\\w*|будильник|таймер|сценари\\w*|лоток|напоминани\\w*|погромче|потише)\\b"),s.get("title")?.at(v(1i64))?])?.truth()?))){
{
let [part0,part1]=tuple(vec![s.get("title")?.at(v(1i64))?,v("Movie,Series")])?.unpack()?;s.set("_t", part0)?;
s.set("_kind", part1)?;

}
s.set("_sm", s.get("re")?.m("match",vec![v("сери[юия]\\s+(.+)"),s.get("_t")?])?)?;

if s.get("_sm")?.truth()?{
{
let [part0,part1]=tuple(vec![s.get("_sm")?.at(v(1i64))?,v("Series")])?.unpack()?;s.set("_t", part0)?;
s.set("_kind", part1)?;

}

}
return Ok(Flow::Return(s.get("Command")?.call(vec![v("play"),s.get("normal")?.call(vec![s.get("_t")?])?,s.get("_kind")?])?));

}
    if (s.get("explicit")?.truth()?
        && s.get("re")?
            .m(
                "match",
                vec![
                    v("(?:включи|выключи|перемотай|останови|продолжи|поставь|выбери)\\b"),
                    s.get("n")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("Command")?.call(vec![v("clarify")])?));
    }
    Ok(Flow::Return(none()))
}

// Самостоятельный вопрос о доступности точной серии, без запуска.
fn handle_availability_question(s: Scope) -> Body {
    s.set(
        "question",
        s.get("_AVAILABILITY_Q")?.m(
            "fullmatch",
            vec![s.get("_text")?.call(vec![s.get("text")?])?],
        )?,
    )?;

    if !(s.get("question")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    // Нормализация разбила «9-я серия» на «9 я серия». Восстанавливаем только этот селектор.
    s.set(
        "target",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\b(\\d+) я (?=серия\\b)"),
                v("\\1 "),
                s.get("question")?.at(v(1i64))?,
            ],
        )?,
    )?;

    // Явная вторая команда не становится частью названия сериала.
    if s.get("re")?
        .m(
            "search",
            vec![
                v("\\b(?:и|затем|потом|то|сразу) (?:включи|запусти|поставь|воспроизведи)\\b"),
                s.get("target")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "command",
        s.get("match")?
            .call(vec![op("add", vec![v("найди "), s.get("target")?])?])?,
    )?;

    if (!(s.get("command")?.truth()?)
        || op("ne", vec![s.get("command")?.attr("action")?, v("find")])?.truth()?
        || !(s.get("command")?.attr("title")?.truth()?)
        || !(s.get("command")?.attr("season")?.truth()?)
        || !(s.get("command")?.attr("episode")?.truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    Ok(Flow::Return(s.get("command")?))
}

// Точная серия, когда говорят разговорно или прямо просят не запускать.
fn handle_episode_read_only_request(s: Scope) -> Body {
    {
        let value = s.get("_text")?.call(vec![s.get("text")?])?;
        s.set("original", value.clone())?;
        s.set("n", value.clone())?;
    }
    s.set(
        "head",
        s.get("re")?.m(
            "match",
            vec![
                op(
                    "add",
                    vec![
                        op("add", vec![v("^(?:(?:пока|только) )?"), s.get("_NO_PLAY")?])?,
                        v(" "),
                    ],
                )?,
                s.get("n")?,
            ],
        )?,
    )?;

    s.set(
        "tail",
        s.get("re")?.m(
            "search",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v(" (?:(?:но|а) )?(?:(?:только|пока|сразу|сейчас) )*"),
                                s.get("_NO_PLAY")?,
                            ],
                        )?,
                        v("$"),
                    ],
                )?,
                s.get("n")?,
            ],
        )?,
    )?;

    if (s.get("head")?.truth()? || s.get("tail")?.truth()?) {
        s.set(
            "n",
            s.get("n")?
                .at(slice(
                    {
                        if s.get("head")?.truth()? {
                            s.get("head")?.m("end", vec![])?
                        } else {
                            v(0i64)
                        }
                    },
                    {
                        if s.get("tail")?.truth()? {
                            s.get("tail")?.m("start", vec![])?
                        } else {
                            none()
                        }
                    },
                    none(),
                )?)?
                .m("strip", vec![])?,
        )?;
    }
    s.set(
        "leading_filler",
        s.get("re")?
            .m("match", vec![s.get("_LOOKUP_FILLER")?, s.get("n")?])?,
    )?;

    if s.get("leading_filler")?.truth()? {
        s.set(
            "n",
            s.get("n")?.at(slice(
                s.get("leading_filler")?.m("end", vec![])?,
                none(),
                none(),
            )?)?,
        )?;
    }
    if (s.get("head")?.truth()? || s.get("tail")?.truth()?) {
        s.set(
            "question",
            s.get("availability_question")?.call(vec![s.get("n")?])?,
        )?;

        if (s.get("question")?.truth()?
            && op("gt", vec![s.get("question")?.attr("season")?, v(0i64)])?.truth()?
            && op("gt", vec![s.get("question")?.attr("episode")?, v(0i64)])?.truth()?)
        {
            return Ok(Flow::Return(s.get("Command")?.kw(
                vec![v("find_readonly")],
                vec![
                    ("title", s.get("question")?.attr("title")?),
                    ("kind", v("Series")),
                    ("season", s.get("question")?.attr("season")?),
                    ("episode", s.get("question")?.attr("episode")?),
                ],
            )?));
        }
    }
    s.set(
        "parsed",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(?:найди|поищи|покажи) (.+)"), s.get("n")?],
        )?,
    )?;

    if !(s.get("parsed")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set("target", s.get("parsed")?.at(v(1i64))?)?;

    if s.get("re")?.m("search",vec![v("\\b(?:и|затем|потом|то|сразу) (?:включи|включить|запусти|запустить|поставь|воспроизведи|выключи)\\b"),s.get("target")?])?.truth()?{
return Ok(Flow::Return(none()));

}
    s.set(
        "filler",
        s.get("re")?
            .m("match", vec![s.get("_LOOKUP_FILLER")?, s.get("target")?])?,
    )?;

    if s.get("filler")?.truth()? {
        s.set(
            "target",
            s.get("target")?
                .at(slice(s.get("filler")?.m("end", vec![])?, none(), none())?)?,
        )?;
    }
    s.set(
        "source_first",
        s.get("re")?.m(
            "match",
            vec![
                op("add", vec![s.get("_ASK_EMBY")?, v(" ")])?,
                s.get("target")?,
            ],
        )?,
    )?;

    s.set(
        "source_last",
        s.get("re")?.m(
            "search",
            vec![
                op(
                    "add",
                    vec![op("add", vec![v(" "), s.get("_ASK_EMBY")?])?, v("$")],
                )?,
                s.get("target")?,
            ],
        )?,
    )?;

    if !(s.get("head")?.truth()? || s.get("tail")?.truth()?) {
        // Do not change the usual find-and-select dialogue. This branch is for
        // explicit Emby lookups with added conversational lead-in or «на Эмби».
        if (!(s.get("source_first")?.truth()? || s.get("source_last")?.truth()?)
            || !(s.get("filler")?.truth()? || s.get("leading_filler")?.truth()? || {
                let value = s.get("source_first")?;
                if value.truth()? {
                    value
                } else {
                    s.get("source_last")?
                }
            }
            .at(v(0i64))?
            .m("strip", vec![])?
            .m("startswith", vec![v("на ")])?
            .truth()?))
        {
            return Ok(Flow::Return(none()));
        }
    }
    if s.get("source_first")?.truth()? {
        s.set(
            "target",
            s.get("target")?.at(slice(
                s.get("source_first")?.m("end", vec![])?,
                none(),
                none(),
            )?)?,
        )?;
    } else {
        if s.get("source_last")?.truth()? {
            s.set(
                "target",
                s.get("target")?.at(slice(
                    none(),
                    s.get("source_last")?.m("start", vec![])?,
                    none(),
                )?)?,
            )?;
        }
    }
    s.set(
        "target",
        s.get("re")?.m(
            "sub",
            vec![v("\\b(\\d+) я (?=серия\\b)"), v("\\1 "), s.get("target")?],
        )?,
    )?;

    s.set(
        "cmd",
        s.get("match")?
            .call(vec![op("add", vec![v("найди "), s.get("target")?])?])?,
    )?;

    if (!(s.get("cmd")?.truth()?)
        || op("ne", vec![s.get("cmd")?.attr("action")?, v("find")])?.truth()?
        || !(s.get("cmd")?.attr("title")?.truth()?)
        || op("lt", vec![s.get("cmd")?.attr("season")?, v(1i64)])?.truth()?
        || op("lt", vec![s.get("cmd")?.attr("episode")?, v(1i64)])?.truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    s.set("legacy", s.get("match")?.call(vec![s.get("text")?])?)?;

    s.set("plain_denial", {
        let value = s.get("re")?.m(
            "search",
            vec![v(" (?:но )?не включай$"), s.get("original")?],
        )?;
        if !value.truth()? {
            value
        } else {
            v(!(s
                .get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:только|пока|на телевизоре|на тв) не включай$"),
                        s.get("original")?,
                    ],
                )?
                .truth()?))
        }
    })?;

    if (s.get("plain_denial")?.truth()?
        && !(s.get("head")?.truth()?)
        && s.get("legacy")?.truth()?
        && op(
            "eq",
            vec![
                tuple(vec![
                    s.get("legacy")?.attr("action")?,
                    s.get("legacy")?.attr("title")?,
                    s.get("legacy")?.attr("season")?,
                    s.get("legacy")?.attr("episode")?,
                ])?,
                tuple(vec![
                    v("find"),
                    s.get("cmd")?.attr("title")?,
                    s.get("cmd")?.attr("season")?,
                    s.get("cmd")?.attr("episode")?,
                ])?,
            ],
        )?
        .truth()?)
    {
        // Keep a working catalogue-confirmed follow-up and its deny-play
        // constraint. Only repair utterances that previously parsed badly.
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(s.get("Command")?.kw(
        vec![v("find_readonly")],
        vec![
            ("title", s.get("cmd")?.attr("title")?),
            ("kind", v("Series")),
            ("season", s.get("cmd")?.attr("season")?),
            ("episode", s.get("cmd")?.attr("episode")?),
        ],
    )?));
    Ok(Flow::Next)
}

// Номера сезонов только из явно названного локального каталога Emby.
fn handle_season_catalog_question(s: Scope) -> Body {
    s.set("intent", s.get("re")?.m("fullmatch",vec![v("(?:(?:скажи|подскажи|посмотри|проверь|узнай)(?: пожалуйста)? )?(?:какие сезоны|сколько сезонов|(?:покажи|назови|перечисли) (?:(?:список )?сезонов|сезоны)) (.+)"),s.get("_text")?.call(vec![s.get("text")?])?])?)?;

    if !(s.get("intent")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set("target", s.get("intent")?.at(v(1i64))?)?;

    s.set(
        "source",
        v("(?:в|из) (?:(?:каталоге|каталога|библиотеке|библиотеки) )?(?:emby|эмби|эмбы|емби)"),
    )?;

    s.set(
        "tail",
        s.get("re")?.m(
            "fullmatch",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![v("(.+?) (?:(?:есть|доступны) )?"), s.get("source")?],
                        )?,
                        v("(?: (?:есть|доступны))?"),
                    ],
                )?,
                s.get("target")?,
            ],
        )?,
    )?;

    s.set("head", {
        if !(s.get("tail")?.truth()?) {
            s.get("re")?.m(
                "fullmatch",
                vec![
                    op(
                        "add",
                        vec![s.get("source")?, v(" (?:есть |доступны )?(.+)")],
                    )?,
                    s.get("target")?,
                ],
            )?
        } else {
            none()
        }
    })?;

    if (!(s.get("tail")?.truth()?) && !(s.get("head")?.truth()?)) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "title",
        s.get("re")?
            .m(
                "sub",
                vec![
                    v("^(?:у )?(?:сериала? )?"),
                    v(""),
                    {
                        let value = s.get("tail")?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("head")?
                        }
                    }
                    .at(v(1i64))?,
                ],
            )?
            .m("strip", vec![])?,
    )?;

    if (!(s.get("title")?.truth()?)
        || set(vec![
            v("этого"),
            v("этого сериала"),
            v("него"),
            v("нее"),
            v("неё"),
        ])?
        .has(s.get("title")?)?
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("title")?])?, v(160i64)],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("re")?
        .m(
            "search",
            vec![
                v("\\b(?:включи|запусти|поставь|воспроизведи|выключи|а потом)\\b"),
                s.get("title")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(s.get("Command")?.kw(
        vec![v("seasons")],
        vec![("title", s.get("title")?), ("kind", v("Series"))],
    )?));
    Ok(Flow::Next)
}

// Номера серий явно выбранного сезона, только из локального каталога Emby.
fn handle_episode_catalog_question(s: Scope) -> Body {
    s.set("n", s.get("_text")?.call(vec![s.get("text")?])?)?;

    s.set(
        "lead",
        v("(?:(?:скажи|подскажи|посмотри|проверь|узнай)(?: пожалуйста)? )?"),
    )?;

    s.set(
        "source",
        v("(?:в|из) (?:(?:каталоге|каталога|библиотеке|библиотеки) )?(?:emby|эмби|эмбы|емби)"),
    )?;

    s.set(
        "n",
        s.get("re")?.m(
            "sub",
            vec![op("add", vec![v("^"), s.get("lead")?])?, v(""), s.get("n")?],
        )?,
    )?;

    s.set(
        "prefix",
        s.get("re")?.m(
            "match",
            vec![op("add", vec![s.get("source")?, v(" ")])?, s.get("n")?],
        )?,
    )?;

    if s.get("prefix")?.truth()? {
        s.set(
            "n",
            s.get("re")?.m(
                "sub",
                vec![
                    op("add", vec![v("^"), s.get("lead")?])?,
                    v(""),
                    s.get("n")?
                        .at(slice(s.get("prefix")?.m("end", vec![])?, none(), none())?)?,
                ],
            )?,
        )?;
    } else {
        s.set(
            "suffix",
            s.get("re")?.m(
                "search",
                vec![
                    op(
                        "add",
                        vec![
                            op("add", vec![v(" (?:(?:есть|доступны) )?"), s.get("source")?])?,
                            v("(?: (?:есть|доступны))?$"),
                        ],
                    )?,
                    s.get("n")?,
                ],
            )?,
        )?;

        if !(s.get("suffix")?.truth()?) {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "n",
            s.get("n")?
                .at(slice(none(), s.get("suffix")?.m("start", vec![])?, none())?)?,
        )?;
    }
    s.set("question", s.get("re")?.m("fullmatch",vec![v("(?:какие (?:серии|эпизоды)|сколько (?:серий|эпизодов)|(?:покажи|назови|перечисли) (?:(?:список )?(?:серий|эпизодов)|серии|эпизоды)) (.+)"),s.get("n")?])?)?;

    if !(s.get("question")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set("target", s.get("question")?.at(v(1i64))?)?;

    s.set(
        "direct",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:в |из )?(.{1,40}?) сезон(?:а|е)? (.+?)(?: (?:есть|доступны))?"),
                s.get("target")?,
            ],
        )?,
    )?;

    s.set(
        "reverse",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(.+?) (?:(?:есть|доступны) )?(?:в|из) (.{1,40}?) сезон(?:а|е)?"),
                s.get("target")?,
            ],
        )?,
    )?;

    if s.get("direct")?.truth()? {
        {
            let [part0, part1] = s.get("direct")?.m("groups", vec![])?.unpack()?;
            s.set("number", part0)?;
            s.set("raw_title", part1)?;
        }
    } else {
        if s.get("reverse")?.truth()? {
            {
                let [part0, part1] = s.get("reverse")?.m("groups", vec![])?.unpack()?;
                s.set("raw_title", part0)?;
                s.set("number", part1)?;
            }
        } else {
            return Ok(Flow::Return(none()));
        }
    }
    s.set(
        "title",
        s.get("re")?
            .m(
                "sub",
                vec![v("^(?:у )?(?:сериала? )?"), v(""), s.get("raw_title")?],
            )?
            .m("strip", vec![])?,
    )?;

    if (!(s.get("title")?.truth()?)
        || set(vec![
            v("этого"),
            v("этого сериала"),
            v("него"),
            v("нее"),
            v("неё"),
        ])?
        .has(s.get("title")?)?
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("title")?])?, v(160i64)],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("re")?.m("search",vec![v("\\b(?:включи|включить|запусти|запустить|поставь|поставить|воспроизведи|выключи|а потом)\\b"),s.get("title")?])?.truth()?{
return Ok(Flow::Return(none()));

}
    s.set("words", list(vec![])?)?;

    for item in s.get("number")?.m("split", vec![])?.items()? {
        s.set("word", item?)?;
        if op("eq", vec![s.get("word")?, v("третьем")])?.truth()? {
            s.set("word", v("третьего"))?;
        } else {
            if (s.get("word")?.m("endswith", vec![v("ом")])?.truth()?
                && s.get("_NUMBERS")?.has(op(
                    "add",
                    vec![
                        s.get("word")?
                            .at(slice(none(), op("neg", vec![v(2i64)])?, none())?)?,
                        v("ого"),
                    ],
                )?)?)
            {
                s.set(
                    "word",
                    op(
                        "add",
                        vec![
                            s.get("word")?
                                .at(slice(none(), op("neg", vec![v(2i64)])?, none())?)?,
                            v("ого"),
                        ],
                    )?,
                )?;
            }
        }
        let _ = s.get("words")?.m("append", vec![s.get("word")?])?;
    }
    s.set(
        "season",
        s.get("spoken_numbers")?
            .call(vec![v(" ").m("join", vec![s.get("words")?])?])?,
    )?;

    if !(s
        .get("re")?
        .m("fullmatch", vec![v("[1-9][0-9]{0,2}"), s.get("season")?])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(s.get("Command")?.kw(
        vec![v("season_episodes")],
        vec![
            ("title", s.get("title")?),
            ("kind", v("Series")),
            ("season", s.get("int")?.call(vec![s.get("season")?])?),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_mood(s: Scope) -> Body {
    if s.get("re")?
        .m("search", vec![v("вечер"), s.get("t")?])?
        .truth()?
    {
        return Ok(Flow::Return(v("вечер")));
    }
    if s.get("re")?
        .m("search", vec![v("ноч"), s.get("t")?])?
        .truth()?
    {
        return Ok(Flow::Return(v("ночь")));
    }
    if s.get("re")?
        .m("search", vec![v("утр"), s.get("t")?])?
        .truth()?
    {
        return Ok(Flow::Return(v("утро")));
    }
    if s.get("re")?
        .m("search", vec![v("выходн"), s.get("t")?])?
        .truth()?
    {
        return Ok(Flow::Return(v("выходные")));
    }
    if s.get("re")?
        .m(
            "search",
            vec![v("\\bдн[яье]м\\b|\\bдень\\b|\\bдня\\b"), s.get("t")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(v("день")));
    }
    Ok(Flow::Return(v("")))
}

// Детерминированный разбор общей фразы подбора в Emby. None — правила фразу не типизируют.
fn handle_request(s: Scope) -> Body {
    s.set(
        "t",
        s.get("normal")?
            .call(vec![s.get("strip_wake_word")?.call(vec![s.get("text")?])?])?,
    )?;

    if (!(s
        .get("EMBY_MARK")?
        .m("search", vec![s.get("t")?])?
        .truth()?)
        || !(s
            .get("_SELECT_RE")?
            .m("search", vec![s.get("t")?])?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    if s.get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("t")?.m("split", vec![])?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("w", item?)?;
                    io.emit(v(!(s
                        .get("_FILLER")?
                        .m("fullmatch", vec![s.get("w")?])?
                        .truth()?)))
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
    s.set(
        "deny",
        s.get("bool")?
            .call(vec![s.get("DENY_RE")?.m("search", vec![s.get("t")?])?])?,
    )?;

    s.set("allow", {
        let value = s.get("bool")?.call(vec![s.get("re")?.m(
            "search",
            vec![v("\\b(?:включи|запусти|поставь)\\b"), s.get("t")?],
        )?])?;
        if !value.truth()? {
            value
        } else {
            v(!(s.get("deny")?.truth()?))
        }
    })?;

    s.set("kind", {
        if s.get("re")?
            .m("search", vec![v("\\bфильм\\w*"), s.get("t")?])?
            .truth()?
        {
            v("Movie")
        } else {
            {
                if s.get("re")?
                    .m("search", vec![v("\\bсериал\\w*"), s.get("t")?])?
                    .truth()?
                {
                    v("Series")
                } else {
                    v("")
                }
            }
        }
    })?;

    s.set(
        "genre",
        s.get("next")?.call(vec![
            {
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("_GENRE_PATTERNS")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        {
                            let [part0, part1] = item?.unpack()?;
                            s.set("pat", part0)?;
                            s.set("key", part1)?;
                        }
                        if !(s.get("pat")?.m("search", vec![s.get("t")?])?.truth()?) {
                            continue;
                        }
                        io.emit(s.get("key")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            },
            v(""),
        ])?,
    )?;

    return Ok(Flow::Return(s.get("EmbyRequest")?.kw(
        vec![],
        vec![
            ("goal", v("suggest")),
            ("kind", s.get("kind")?),
            ("genre", s.get("genre")?),
            ("mood", s.get("_mood")?.call(vec![s.get("t")?])?),
            ("deny_play", s.get("deny")?),
            ("allow_action", s.get("allow")?),
        ],
    )?));
    Ok(Flow::Next)
}
