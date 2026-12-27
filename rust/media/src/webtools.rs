use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "webtools._in_city" => finish(handle_in_city(s)),
        "webtools._location_text" => finish(handle_location_text(s)),
        "webtools._city_candidates" => finish(handle_city_candidates(s)),
        "webtools.spoken_place" => finish(handle_spoken_place(s)),
        "webtools._bare_city_words" => finish(handle_bare_city_words(s)),
        "webtools._remember_geo" => finish(handle_remember_geo(s)),
        "webtools._remember_geo_error" => finish(handle_remember_geo_error(s)),
        "webtools._resolve_city" => task(io.clone(), handle_resolve_city(s, io)),
        "webtools.forecast_indices" => finish(handle_forecast_indices(s)),
        "webtools._spoken_number" => finish(handle_spoken_number(s)),
        "webtools._temperature" => finish(handle_temperature(s)),
        "webtools._percentage" => finish(handle_percentage(s)),
        "webtools._forecast_date" => finish(handle_forecast_date(s)),
        "webtools._clock_time" => finish(handle_clock_time(s)),
        "webtools.current_brief" => task(io.clone(), handle_current_brief(s, io)),
        "webtools._weather" => task(io.clone(), handle_weather(s, io)),
        "webtools._cached_fetch" => task(io.clone(), handle_cached_fetch(s, io)),
        "webtools._currency" => task(io.clone(), handle_currency(s, io)),
        "webtools._news" => task(io.clone(), handle_news(s, io)),
        "webtools.horoscope_future" => finish(handle_horoscope_future(s)),
        "webtools.zodiac_sign" => finish(handle_zodiac_sign(s)),
        "webtools.horoscope_context" => task(io.clone(), handle_horoscope_context(s, io)),
        "webtools._news_search" => task(io.clone(), handle_news_search(s, io)),
        "webtools._search_plan_callback" => finish(handle_search_plan_callback(s)),
        "webtools._search_plan" => finish(handle_search_plan(s)),
        "webtools.explicit_search" => finish(handle_explicit_search(s)),
        "webtools.prefer_search" => finish(handle_prefer_search(s)),
        "webtools.topic_reply" => finish(handle_topic_reply(s)),
        "webtools._strip_tags" => finish(handle_strip_tags(s)),
        "webtools._real_url" => finish(handle_real_url(s)),
        "webtools._parse_results" => finish(handle_parse_results(s)),
        "webtools._ddg_search" => task(io.clone(), handle_ddg_search(s, io)),
        "webtools._mwmbl_search" => task(io.clone(), handle_mwmbl_search(s, io)),
        "webtools._wiki_search_callback_2" => finish(handle_wiki_search_callback_2(s)),
        "webtools._wiki_search" => task(io.clone(), handle_wiki_search(s, io)),
        "webtools._web_search" => task(io.clone(), handle_web_search(s, io)),
        "webtools.is_weather_query" => finish(handle_is_weather_query(s)),
        "webtools.context_for" => task(io.clone(), handle_context_for(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_in_city(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("_PREP")?.m(
        "get",
        vec![
            s.get("name")?,
            combine(vec![
                v("в городе "),
                format_field(s.get("name")?, "", v(""))?,
            ])?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_location_text(s: Scope) -> Body {
    // «В пятницу» задаёт дату. В «в пятницу в Туле» нужен только второй предлог.
    return Ok(Flow::Return(v(" ").m(
        "join",
        vec![
                s.get("_FORECAST_WHEN")?
                    .m("sub", vec![v(" "), s.get("text")?.m("lower", vec![])?])?
                    .m("split", vec![])?,
            ],
    )?));
    Ok(Flow::Next)
}

// Города-кандидаты: сначала известные, потом слово после «в»/«во»/«на» в любых падежах.
fn handle_city_candidates(s: Scope) -> Body {
    s.set("low", s.get("_location_text")?.call(vec![s.get("text")?])?)?;

    s.set("cands", list(vec![])?)?;

    for item in s.get("_CANON_CITIES")?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("pat", part0)?;
            s.set("canon", part1)?;
        }
        if s.get("re")?
            .m("search", vec![s.get("pat")?, s.get("low")?])?
            .truth()?
        {
            let _ = s.get("cands")?.m("append", vec![s.get("canon")?])?;
        }
    }
    // ASR отдаёт текст в нижнем регистре, поэтому регистр не учитываем
    s.set(
        "after",
        s.get("re")?.m(
            "findall",
            vec![v("\\b(?:в|во|на)\\s+([а-яёa-z\\-]{3,})"), s.get("low")?],
        )?,
    )?;

    for item in s.get("after")?.items()? {
        s.set("w", item?)?;
        if tuple(vec![
            v("москве"),
            v("москва"),
            v("погода"),
            v("городе"),
            v("сейчас"),
            v("сегодня"),
            v("завтра"),
            v("выходные"),
        ])?
        .has(s.get("w")?)?
        {
            continue;
        }
        s.set("forms", list(vec![s.get("w")?])?)?;

        for item in tuple(vec![v(1i64), v(2i64), v(3i64)])?.items()? {
            s.set("cut", item?)?;
            if op(
                "ge",
                vec![
                    op(
                        "sub",
                        vec![s.get("len")?.call(vec![s.get("w")?])?, s.get("cut")?],
                    )?,
                    v(3i64),
                ],
            )?
            .truth()?
            {
                let _ = s.get("forms")?.m(
                    "append",
                    vec![s.get("w")?.at(slice(
                        none(),
                        op("neg", vec![s.get("cut")?])?,
                        none(),
                    )?)?],
                )?;
            }
        }
        for item in s.get("forms")?.items()? {
            s.set("form", item?)?;
            if !s.get("cands")?.has(s.get("form")?)? {
                let _ = s.get("cands")?.m("append", vec![s.get("form")?])?;
            }
        }
    }
    let _ = s.get("cands")?.m("append", vec![s.get("DEFAULT_CITY")?])?;
    Ok(Flow::Return(s.get("cands")?))
}

// Город фразы для прогрессии диалога: каноническое имя или слово после «в/во».
fn handle_spoken_place(s: Scope) -> Body {
    s.set("low", s.get("_location_text")?.call(vec![s.get("text")?])?)?;

    if s.get("_HOME_MARKER")?
        .m("search", vec![s.get("low")?])?
        .truth()?
    {
        return Ok(Flow::Return(v("")));
    }
    for item in s.get("_CANON_CITIES")?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("pat", part0)?;
            s.set("canon", part1)?;
        }
        if s.get("re")?
            .m("search", vec![s.get("pat")?, s.get("low")?])?
            .truth()?
        {
            return Ok(Flow::Return(s.get("canon")?));
        }
    }
    s.set(
        "m",
        s.get("re")?.m(
            "search",
            vec![v("\\b(?:в|во) ([а-яёa-z\\-]{3,})"), s.get("low")?],
        )?,
    )?;

    if s.get("m")?.truth()? {
        return Ok(Flow::Return(combine(vec![
            v("в "),
            format_field(s.get("m")?.m("group", vec![v(1i64)])?, "", v(""))?,
        ])?));
    }
    s.set(
        "bare",
        s.get("_bare_city_words")?.call(vec![s.get("low")?])?,
    )?;

    return Ok(Flow::Return({
        if s.get("bare")?.truth()? {
            combine(vec![
                v("в "),
                format_field(s.get("bare")?.at(v(0i64))?, "", v(""))?,
            ])?
        } else {
            v("")
        }
    }));
    Ok(Flow::Next)
}

// Названный город без предлога: «погода Тула». Границы слова и стоп-слова,
// чтобы «погода хорошая» или «что сказано про погоду» не уехали в геокодинг.
fn handle_bare_city_words(s: Scope) -> Body {
    s.set("words", list(vec![])?)?;

    for item in s
        .get("re")?
        .m(
            "findall",
            vec![v("\\bпогод\\w*\\s+([а-яё\\-]{3,})\\b"), s.get("low")?],
        )?
        .items()?
    {
        s.set("w", item?)?;
        if s.get("_GEO_STOPWORDS")?.has(s.get("w")?)? {
            continue;
        }
        s.set("forms", list(vec![s.get("w")?])?)?;

        for item in tuple(vec![v(1i64), v(2i64), v(3i64)])?.items()? {
            s.set("cut", item?)?;
            if op(
                "ge",
                vec![
                    op(
                        "sub",
                        vec![s.get("len")?.call(vec![s.get("w")?])?, s.get("cut")?],
                    )?,
                    v(3i64),
                ],
            )?
            .truth()?
            {
                let _ = s.get("forms")?.m(
                    "append",
                    vec![s.get("w")?.at(slice(
                        none(),
                        op("neg", vec![s.get("cut")?])?,
                        none(),
                    )?)?],
                )?;
            }
        }
        for item in s.get("forms")?.items()? {
            s.set("form", item?)?;
            if !s.get("words")?.has(s.get("form")?)? {
                let _ = s.get("words")?.m("append", vec![s.get("form")?])?;
            }
        }
    }
    Ok(Flow::Return(s.get("words")?))
}

fn handle_remember_geo(s: Scope) -> Body {
    if op(
        "ge",
        vec![
            s.get("len")?.call(vec![s.get("_GEO_CACHE")?])?,
            s.get("_GEO_MAX")?,
        ],
    )?
    .truth()?
    {
        let _ = s.get("_GEO_CACHE")?.m("clear", vec![])?;
    }
    {
        let value = tuple(vec![
            op(
                "add",
                vec![s.get("time")?.m("monotonic", vec![])?, {
                    if s.get("place")?.truth()? {
                        s.get("_GEO_TTL")?
                    } else {
                        s.get("_GEO_MISS_TTL")?
                    }
                }],
            )?,
            s.get("place")?,
        ])?;
        s.get("_GEO_CACHE")?.put(s.get("name")?, value)?;
    }
    Ok(Flow::Next)
}

// Сбой геокодера не долбит API каждый запрос: короткая пауза на то же имя.
fn handle_remember_geo_error(s: Scope) -> Body {
    s.set("now", s.get("time")?.m("monotonic", vec![])?)?;

    for item in s
        .get("list")?
        .call(vec![s.get("_GEO_ERR")?.m("items", vec![])?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("k", part0)?;
            s.set("until", part1)?;
        }
        if op("le", vec![s.get("until")?, s.get("now")?])?.truth()? {
            let _ = s.get("_GEO_ERR")?.m("pop", vec![s.get("k")?, none()])?;
        }
    }
    if op(
        "ge",
        vec![
            s.get("len")?.call(vec![s.get("_GEO_ERR")?])?,
            s.get("_GEO_MAX")?,
        ],
    )?
    .truth()?
    {
        let _ = s.get("_GEO_ERR")?.m("clear", vec![])?;
    }
    {
        let value = op("add", vec![s.get("now")?, s.get("_GEO_ERR_TTL")?])?;
        s.get("_GEO_ERR")?.put(s.get("key")?, value)?;
    }
    Ok(Flow::Next)
}

// Город из геокодера: «ok» с местом, «missing» (это не город), «error» (сеть молчит).
// strict отсеивает деревни и аэродромы — для голых названий после «погода».
async fn handle_resolve_city(s: Scope, io: Events) -> Body {
    s.set("key", s.get("name")?.m("lower", vec![])?)?;

    s.set("hit", s.get("_GEO_CACHE")?.m("get", vec![s.get("key")?])?)?;

    if (s.get("hit")?.truth()?
        && op(
            "gt",
            vec![
                s.get("hit")?.at(v(0i64))?,
                s.get("time")?.m("monotonic", vec![])?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return({
            if s.get("hit")?.at(v(1i64))?.truth()? {
                tuple(vec![v("ok"), s.get("hit")?.at(v(1i64))?])?
            } else {
                tuple(vec![v("missing"), none()])?
            }
        }));
    }
    if op(
        "gt",
        vec![
            s.get("_GEO_ERR")?.m("get", vec![s.get("key")?, v(0i64)])?,
            s.get("time")?.m("monotonic", vec![])?,
        ],
    )?
    .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("error"), none()])?));
    }
    s.set("results", none())?;

    for item in s.get("range")?.call(vec![v(3i64)])?.items()? {
        s.set("attempt", item?)?;
        match (match async {
            s.set(
                "g",
                io.wait(s.get("c")?.attr("get")?.kw(
                    vec![s.get("_GEO_URL")?],
                    vec![
                        (
                            "params",
                            dict(vec![
                                (v("name"), s.get("name")?),
                                (v("count"), v(8i64)),
                                (v("language"), v("ru")),
                                (v("format"), v("json")),
                            ])?,
                        ),
                        ("timeout", s.get("_GEO_TIMEOUT")?),
                    ],
                )?)
                .await?,
            )?;

            let _ = s.get("g")?.m("raise_for_status", vec![])?;
            s.set("results", {
                let value = {
                    let value = s.get("g")?.m("json", vec![])?;
                    if value.truth()? { value } else { dict(vec![])? }
                }
                .m("get", vec![v("results")])?;
                if value.truth()? { value } else { list(vec![])? }
            })?;

            return Ok(Flow::Break);
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("Exception")?) => {
                async {
                    if op("eq", vec![s.get("attempt")?, v(2i64)])?.truth()? {
                        let _ = s.get("_remember_geo_error")?.call(vec![s.get("key")?])?;
                        return Ok(Flow::Return(tuple(vec![v("error"), none()])?));
                    }
                    let _ = io
                        .wait(s.get("asyncio")?.m(
                            "sleep",
                            vec![op(
                                "mul",
                                vec![
                                    s.get("_GEO_RETRY_BASE")?,
                                    op("add", vec![s.get("attempt")?, v(1i64)])?,
                                ],
                            )?],
                        )?)
                        .await?;
                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await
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
    {
        let [part0, part1] = tuple(vec![none(), op("neg", vec![v(1.0f64)])?])?.unpack()?;
        s.set("best", part0)?;
        s.set("best_score", part1)?;
    }
    for item in s.get("results")?.items()? {
        s.set("p", item?)?;
        s.set(
            "pname",
            {
                let value = s.get("p")?.m("get", vec![v("name")])?;
                if value.truth()? { value } else { v("") }
            }
            .m("lower", vec![])?,
        )?;

        if (!(s.get("pname")?.truth()?)
            || !(s
                .get("pname")?
                .m(
                    "startswith",
                    vec![s.get("key")?.at(slice(none(), v(3i64), none())?)?],
                )?
                .truth()?))
        {
            continue;
        }
        s.set(
            "code",
            s.get("str")?
                .call(vec![s.get("p")?.m("get", vec![v("feature_code"), v("")])?])?,
        )?;

        if (s.get("code")?.truth()?
            && !(s.get("code")?.m("startswith", vec![v("PPL")])?.truth()?))
        {
            continue;
        }
        s.set("pop", {
            let value = s.get("p")?.m("get", vec![v("population")])?;
            if value.truth()? { value } else { v(0i64) }
        })?;

        if (s.get("strict")?.truth()? && op("lt", vec![s.get("pop")?, v(1000i64)])?.truth()?) {
            continue;
        }
        s.set("score", {
            if op("eq", vec![s.get("pname")?, s.get("key")?])?.truth()? {
                v(100.0f64)
            } else {
                {
                    if s.get("pname")?
                        .m("startswith", vec![s.get("key")?])?
                        .truth()?
                    {
                        v(50.0f64)
                    } else {
                        v(0.0f64)
                    }
                }
            }
        })?;

        s.set(
            "score",
            op(
                "iadd",
                vec![
                    s.get("score")?,
                    op(
                        "add",
                        vec![
                            v(30.0f64),
                            op(
                                "truediv",
                                vec![
                                    s.get("min")?.call(vec![s.get("pop")?, v(20000000i64)])?,
                                    v(1000000i64),
                                ],
                            )?,
                        ],
                    )?,
                ],
            )?,
        )?;

        if op("gt", vec![s.get("score")?, s.get("best_score")?])?.truth()? {
            {
                let [part0, part1] = tuple(vec![s.get("p")?, s.get("score")?])?.unpack()?;
                s.set("best", part0)?;
                s.set("best_score", part1)?;
            }
        }
    }
    if s.get("best")?.is(none()) {
        let _ = s.get("_remember_geo")?.call(vec![s.get("key")?, none()])?;
        return Ok(Flow::Return(tuple(vec![v("missing"), none()])?));
    }
    let _ = s
        .get("_remember_geo")?
        .call(vec![s.get("key")?, s.get("best")?])?;
    Ok(Flow::Return(tuple(vec![v("ok"), s.get("best")?])?))
}

fn handle_forecast_indices(s: Scope) -> Body {
    if s.get("text")?.has(v("послезавтра"))? {
        return Ok(Flow::Return(list(vec![v(2i64)])?));
    }
    if s.get("text")?.has(v("завтра"))? {
        return Ok(Flow::Return(list(vec![v(1i64)])?));
    }
    if s.get("text")?.has(v("выходн"))? {
        s.set(
            "saturday",
            op(
                "mod",
                vec![
                    op("sub", vec![v(5i64), s.get("today")?.m("weekday", vec![])?])?,
                    v(7i64),
                ],
            )?,
        )?;

        return Ok(Flow::Return(list(vec![
            s.get("saturday")?,
            op("add", vec![s.get("saturday")?, v(1i64)])?,
        ])?));
    }
    if s.get("text")?.has(v("недел"))? {
        return Ok(Flow::Return(
            s.get("list")?
                .call(vec![s.get("range")?.call(vec![v(7i64)])?])?,
        ));
    }
    for item in s
        .get("enumerate")?
        .call(vec![s.get("_FORECAST_WEEKDAYS")?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("day", part0)?;
            s.set("patterns", part1)?;
        }
        if s.get("re")?
            .m(
                "search",
                vec![
                    combine(vec![
                        v("\\b"),
                        format_field(s.get("patterns")?, "", v(""))?,
                        v("\\b"),
                    ])?,
                    s.get("text")?,
                ],
            )?
            .truth()?
        {
            return Ok(Flow::Return(list(vec![op(
                "mod",
                vec![
                    op(
                        "sub",
                        vec![s.get("day")?, s.get("today")?.m("weekday", vec![])?],
                    )?,
                    v(7i64),
                ],
            )?])?));
        }
    }
    s.set(
        "date",
        s.get("re")?.m(
            "search",
            vec![v("\\b(\\d{1,2})[./](\\d{1,2})\\b"), s.get("text")?],
        )?,
    )?;

    if !(s.get("date")?.truth()?) {
        s.set(
            "months",
            v("января февраля марта апреля мая июня июля августа сентября октября ноября декабря")
                .m("split", vec![])?,
        )?;

        s.set(
            "named",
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
                                    v("|").m("join", vec![s.get("months")?])?,
                                ],
                            )?,
                            v(")\\b"),
                        ],
                    )?,
                    s.get("text")?,
                ],
            )?,
        )?;

        if s.get("named")?.truth()? {
            s.set("Date", s.import("datetime", 0, "date")?)?;
            match (match (|| -> Body {
                s.set(
                    "target",
                    s.get("Date")?.call(vec![
                        s.get("today")?.attr("year")?,
                        op(
                            "add",
                            vec![
                                s.get("months")?
                                    .m("index", vec![s.get("named")?.at(v(2i64))?])?,
                                v(1i64),
                            ],
                        )?,
                        s.get("int")?.call(vec![s.get("named")?.at(v(1i64))?])?,
                    ])?,
                )?;

                Ok(Flow::Next)
            })() {
                Err(failure) if matches(&failure, s.get("ValueError")?) => {
                    (|| -> Body { Ok(Flow::Return(list(vec![])?)) })()
                }
                value => value,
            })? {
                Flow::Next => {}
                other => return Ok(other),
            }
            s.set(
                "days",
                op("sub", vec![s.get("target")?, s.get("today")?])?.attr("days")?,
            )?;

            return Ok(Flow::Return({
                if {
                    let left = v(0i64);
                    let right = s.get("days")?;
                    if op("le", vec![left.clone(), right.clone()])?.truth()? {
                        let left = right;
                        let right = v(7i64);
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
                    list(vec![s.get("days")?])?
                } else {
                    list(vec![])?
                }
            }));
        }
    }
    if s.get("date")?.truth()? {
        s.set("Date", s.import("datetime", 0, "date")?)?;
        match (match (|| -> Body {
            s.set(
                "days",
                op(
                    "sub",
                    vec![
                        s.get("Date")?.call(vec![
                            s.get("today")?.attr("year")?,
                            s.get("int")?.call(vec![s.get("date")?.at(v(2i64))?])?,
                            s.get("int")?.call(vec![s.get("date")?.at(v(1i64))?])?,
                        ])?,
                        s.get("today")?,
                    ],
                )?
                .attr("days")?,
            )?;

            Ok(Flow::Next)
        })() {
            Err(failure) if matches(&failure, s.get("ValueError")?) => {
                (|| -> Body { Ok(Flow::Return(list(vec![])?)) })()
            }
            value => value,
        })? {
            Flow::Next => {}
            other => return Ok(other),
        }
        return Ok(Flow::Return({
            if {
                let left = v(0i64);
                let right = s.get("days")?;
                if op("le", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = v(7i64);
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
                list(vec![s.get("days")?])?
            } else {
                list(vec![])?
            }
        }));
    }
    Ok(Flow::Return(list(vec![v(0i64)])?))
}

fn handle_spoken_number(s: Scope) -> Body {
    s.set(
        "n",
        s.get("int")?
            .call(vec![s.get("round")?.call(vec![s.get("value")?])?])?,
    )?;

    if op("lt", vec![s.get("n")?, v(0i64)])?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                v("минус "),
                s.get("_spoken_number")?
                    .call(vec![op("neg", vec![s.get("n")?])?, s.get("feminine")?])?,
            ],
        )?));
    }
    if op("lt", vec![s.get("n")?, v(100i64)])?.truth()? {
        return Ok(Flow::Return(
            s.get("_number")?
                .call(vec![s.get("n")?, s.get("feminine")?])?,
        ));
    }
    if op("eq", vec![s.get("n")?, v(100i64)])?.truth()? {
        return Ok(Flow::Return(v("сто")));
    }
    return Err(error(
        s.get("ValueError")?
            .call(vec![v("weather value out of range")])?,
    ));
    Ok(Flow::Next)
}

fn handle_temperature(s: Scope) -> Body {
    s.set(
        "n",
        s.get("int")?
            .call(vec![s.get("round")?.call(vec![s.get("value")?])?])?,
    )?;

    s.set("sign", {
        if op("gt", vec![s.get("n")?, v(0i64)])?.truth()? {
            v("плюс ")
        } else {
            v("")
        }
    })?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    op(
                        "add",
                        vec![
                            s.get("sign")?,
                            s.get("_spoken_number")?.call(vec![s.get("n")?])?,
                        ],
                    )?,
                    v(" "),
                ],
            )?,
            s.get("_plural")?.call(vec![
                s.get("abs")?.call(vec![s.get("n")?])?,
                v("градус"),
                v("градуса"),
                v("градусов"),
            ])?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_percentage(s: Scope) -> Body {
    if s.get("value")?.is(none()) {
        return Ok(Flow::Return(v("вероятность осадков неизвестна")));
    }
    s.set(
        "n",
        s.get("int")?
            .call(vec![s.get("round")?.call(vec![s.get("value")?])?])?,
    )?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    op(
                        "add",
                        vec![
                            v("вероятность осадков "),
                            s.get("_spoken_number")?.call(vec![s.get("n")?])?,
                        ],
                    )?,
                    v(" "),
                ],
            )?,
            s.get("_plural")?.call(vec![
                s.get("n")?,
                v("процент"),
                v("процента"),
                v("процентов"),
            ])?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_forecast_date(s: Scope) -> Body {
    s.set(
        "d",
        s.get("datetime")?
            .m("fromisoformat", vec![s.get("date")?])?,
    )?;

    s.set(
        "months",
        tuple(vec![
            v("января"),
            v("февраля"),
            v("марта"),
            v("апреля"),
            v("мая"),
            v("июня"),
            v("июля"),
            v("августа"),
            v("сентября"),
            v("октября"),
            v("ноября"),
            v("декабря"),
        ])?,
    )?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    s.get("_day_words")?.call(vec![s.get("d")?.attr("day")?])?,
                    v(" "),
                ],
            )?,
            s.get("months")?
                .at(op("sub", vec![s.get("d")?.attr("month")?, v(1i64)])?)?,
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_clock_time(s: Scope) -> Body {
    return Ok(Flow::Return(op(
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
                                    op(
                                        "add",
                                        vec![
                                            op(
                                                "add",
                                                vec![
                                                    s.get("_number")?.call(vec![
                                                        s.get("local")?.attr("hour")?,
                                                    ])?,
                                                    v(" "),
                                                ],
                                            )?,
                                            s.get("_plural")?.call(vec![
                                                s.get("local")?.attr("hour")?,
                                                v("час"),
                                                v("часа"),
                                                v("часов"),
                                            ])?,
                                        ],
                                    )?,
                                    v(" "),
                                ],
                            )?,
                            s.get("_number")?
                                .call(vec![s.get("local")?.attr("minute")?, v(true)])?,
                        ],
                    )?,
                    v(" "),
                ],
            )?,
            s.get("_plural")?.call(vec![
                s.get("local")?.attr("minute")?,
                v("минута"),
                v("минуты"),
                v("минут"),
            ])?,
        ],
    )?));
    Ok(Flow::Next)
}

// Короткая строка текущей погоды дома для карточки дня; None, если источник молчит.
async fn handle_current_brief(s: Scope, io: Events) -> Body {
    match (match async {
        {
            let manager = s
                .get("httpx")?
                .attr("AsyncClient")?
                .kw(vec![], vec![("timeout", v(6i64))])?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("c", entered)?;
                s.set(
                    "f",
                    io.wait(s.get("c")?.attr("get")?.kw(
                        vec![v("https://api.open-meteo.com/v1/forecast")],
                        vec![(
                            "params",
                            dict(vec![
                                (v("latitude"), s.get("_HOME_LAT")?),
                                (v("longitude"), s.get("_HOME_LON")?),
                                (v("current"), v("temperature_2m,weather_code")),
                                (v("timezone"), v("auto")),
                            ])?,
                        )],
                    )?)
                    .await?,
                )?;

                let _ = s.get("f")?.m("raise_for_status", vec![])?;
                s.set("cur", {
                    let value = {
                        let value = s.get("f")?.m("json", vec![])?;
                        if value.truth()? { value } else { dict(vec![])? }
                    }
                    .m("get", vec![v("current")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                })?;

                if s.get("cur")?
                    .m("get", vec![v("temperature_2m")])?
                    .is(none())
                {
                    return Ok(Flow::Return(none()));
                }
                s.set(
                    "desc",
                    s.get("_WEATHER_CODE")?.m(
                        "get",
                        vec![s.get("cur")?.m("get", vec![v("weather_code")])?],
                    )?,
                )?;

                return Ok(Flow::Return(op(
                    "add",
                    vec![
                        combine(vec![
                            v("Сейчас "),
                            format_field(
                                s.get("_temperature")?.call(vec![
                                    s.get("float")?
                                        .call(vec![s.get("cur")?.at(v("temperature_2m"))?])?,
                                ])?,
                                "",
                                v(""),
                            )?,
                        ])?,
                        {
                            if s.get("desc")?.truth()? {
                                combine(vec![v(", "), format_field(s.get("desc")?, "", v(""))?])?
                            } else {
                                v("")
                            }
                        },
                    ],
                )?));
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
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(none())) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_weather(s: Scope, io: Events) -> Body {
    match (match async{s.set("low", s.get("text")?.m("lower",vec![])?)?;

{
let manager=s.get("httpx")?.attr("AsyncClient")?.kw(vec![],vec![("timeout",v(8i64))])?;let entered=io.wait(manager.m("__aenter__",vec![])?).await?;let pending:Body=async{s.set("c", entered)?;
// город без предлога («погода Казань», «погода Тула») — тоже явное указание, а не дом
s.set("location", s.get("_location_text")?.call(vec![s.get("low")?])?)?;

s.set("bare", {
if !(s.get("_HOME_MARKER")?.m("search",vec![s.get("low")?])?.truth()?) { s.get("_bare_city_words")?.call(vec![s.get("location")?])? } else { list(vec![])? }
})?;

s.set("named", {
let value=s.get("bool")?.call(vec![s.get("re")?.m("search",vec![v("\\b(?:в|во) [а-яёa-z]"),s.get("location")?])?])?;if value.truth()? {value} else { s.get("any")?.call(vec![{
let s_gen=s.get("_rust_iter")?;let source=s.get("_CANON_CITIES")?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
{
let [part0,part1]=item?.unpack()?;s.set("pat", part0)?;
s.set("_", part1)?;

}io.emit(s.get("re")?.m("search",vec![s.get("pat")?,s.get("low")?])?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}])? }
})?;

s.set("home", {
let value=v(!((s.get("named")?.truth()? || s.get("bare")?.truth()?)));if value.truth()? {value} else { s.get("bool")?.call(vec![s.get("_HOME_MARKER")?.m("search",vec![s.get("low")?])?])? }
})?;

s.set("honest", v(""))?;

if s.get("home")?.truth()?{
s.set("place", dict(vec![(v("latitude"),v(55.47574f64)),(v("longitude"),v(37.53836f64)),(v("name"),v("посёлок Знамя Октября"))])?)?;


}else{
// Не подменяем неизвестный явно заданный город Москвой.
s.set("place", none())?;

s.set("geo_error", v(false))?;

// Сначала выверенные имена (канон и падежи после «в»), затем догадки
// после слова «погода» — иначе догадка с той же строчкой затрёт кэш канона.
for item in {
let source=s.get("_city_candidates")?.call(vec![s.get("text")?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("x", item?)?;
if !(op("ne",vec![s.get("x")?,s.get("DEFAULT_CITY")?])?.truth()?){continue;}out.m("append",vec![s.get("x")?])?;
}out
}.items()?{
s.set("candidate", item?)?;
{
let [part0,part1]=io.wait(s.get("_resolve_city")?.call(vec![s.get("c")?,s.get("candidate")?])?).await?.unpack()?;s.set("status", part0)?;
s.set("hit", part1)?;

}
s.set("geo_error", {
let value=s.get("geo_error")?;if value.truth()? {value} else { op("eq",vec![s.get("status")?,v("error")])? }
})?;

if op("eq",vec![s.get("status")?,v("ok")])?.truth()?{
s.set("place", s.get("hit")?)?;

break;

}

}
if s.get("place")?.is(none()){
for item in s.get("bare")?.items()?{
s.set("candidate", item?)?;
{
let [part0,part1]=io.wait(s.get("_resolve_city")?.kw(vec![s.get("c")?,s.get("candidate")?],vec![("strict",v(true))])?).await?.unpack()?;s.set("status", part0)?;
s.set("hit", part1)?;

}
s.set("geo_error", {
let value=s.get("geo_error")?;if value.truth()? {value} else { op("eq",vec![s.get("status")?,v("error")])? }
})?;

if op("eq",vec![s.get("status")?,v("ok")])?.truth()?{
s.set("place", s.get("hit")?)?;

break;

}

}

}
if (s.get("place")?.is(none()) && s.get("re")?.m("search",vec![v("москв"),s.get("low")?])?.truth()?){
{
let [part0,part1]=io.wait(s.get("_resolve_city")?.call(vec![s.get("c")?,v("Москва")])?).await?.unpack()?;s.set("status", part0)?;
s.set("hit", part1)?;

}
s.set("geo_error", {
let value=s.get("geo_error")?;if value.truth()? {value} else { op("eq",vec![s.get("status")?,v("error")])? }
})?;

s.set("place", s.get("hit")?)?;


}
if s.get("place")?.is(none()){
if s.get("named")?.truth()?{
return Ok(Flow::Return(v("Не удалось определить город для прогноза. Уточни его название.")));

}
s.set("place", dict(vec![(v("latitude"),v(55.47574f64)),(v("longitude"),v(37.53836f64)),(v("name"),v("посёлок Знамя Октября"))])?)?;

if s.get("geo_error")?.truth()?{
s.set("honest", v("Город проверить не удалось — показываю погоду дома. "))?;


}

}

}
s.set("f", io.wait(s.get("c")?.attr("get")?.kw(vec![v("https://api.open-meteo.com/v1/forecast")],vec![("params",dict(vec![(v("latitude"),s.get("place")?.at(v("latitude"))?),(v("longitude"),s.get("place")?.at(v("longitude"))?),(v("current"),v("temperature_2m,weather_code,wind_speed_10m,apparent_temperature")),(v("daily"),v("temperature_2m_max,temperature_2m_min,precipitation_probability_max,weather_code")),(v("hourly"),v("temperature_2m,precipitation_probability,weather_code")),(v("timezone"),v("auto")),(v("forecast_days"),v(8i64)),(v("wind_speed_unit"),v("ms"))])?)])?).await?)?;

let _ = s.get("f")?.m("raise_for_status",vec![])?;
s.set("d", s.get("f")?.m("json",vec![])?)?;

Ok::<Flow,PyErr>(Flow::Next)}.await;let suppress=io.wait(manager.m("__aexit__",exit_args(&pending))?).await?;if pending.is_ok() || !suppress.truth()?{match pending? {Flow::Next=>{},other=>return Ok(other),}}
}
s.set("local", s.get("datetime")?.m("now",vec![s.get("ZoneInfo")?.call(vec![{
let value=s.get("d")?.m("get",vec![v("timezone")])?;if value.truth()? {value} else { v("Europe/Moscow") }
}])?])?)?;

s.set("indices", s.get("forecast_indices")?.call(vec![s.get("low")?,s.get("local")?.m("date",vec![])?])?)?;

if !(s.get("indices")?.truth()?){
return Ok(Flow::Return(v("По этому запросу нет прогноза в пределах ближайших восьми дней. Уточни дату.")));

}
{
let [part0,part1,part2]=tuple(vec![s.get("d")?.m("get",vec![v("current"),dict(vec![])?])?,s.get("d")?.m("get",vec![v("daily"),dict(vec![])?])?,s.get("d")?.m("get",vec![v("hourly"),dict(vec![])?])?])?.unpack()?;s.set("cur", part0)?;
s.set("day", part1)?;
s.set("hourly", part2)?;

}
s.set("parts", list(vec![op("add",vec![op("add",vec![op("add",vec![s.get("honest")?,v("Погода: ")])?,s.get("place")?.at(v("name"))?])?,v(".")])?])?)?;

s.set("period", s.get("next")?.call(vec![{
let s_gen=s.get("_rust_iter")?;let source=tuple(vec![v("утром"),v("днем"),v("вечером"),v("ночью")])?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("p", item?)?;
if !(s.get("low")?.m("replace",vec![v("ё"),v("е")])?.has(s.get("p")?)?){continue;}io.emit(s.get("p")?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
},none()])?)?;

if s.get("period")?.truth()?{
s.set("hours", dict(vec![(v("утром"),tuple(vec![v(6i64),v(12i64)])?),(v("днем"),tuple(vec![v(12i64),v(18i64)])?),(v("вечером"),tuple(vec![v(18i64),v(24i64)])?),(v("ночью"),tuple(vec![v(0i64),v(6i64)])?)])?.at(s.get("period")?)?)?;

for item in s.get("indices")?.items()?{
s.set("i", item?)?;
s.set("date", s.get("day")?.at(v("time"))?.at(s.get("i")?)?)?;

s.set("selected", {
let source=s.get("enumerate")?.call(vec![s.get("hourly")?.at(v("time"))?])?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
{
let [part0,part1]=item?.unpack()?;s.set("k", part0)?;
s.set("stamp", part1)?;

}if !((s.get("stamp")?.m("startswith",vec![s.get("date")?])?.truth()? && {
let left=s.get("hours")?.at(v(0i64))?;let right=s.get("int")?.call(vec![s.get("stamp")?.at(slice(v(11i64),v(13i64),none())?)?])?;if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=s.get("hours")?.at(v(1i64))?;if op("lt",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
}.truth()?)){continue;}out.m("append",vec![s.get("k")?])?;
}out
})?;

s.set("temps", {
let source=s.get("selected")?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("k", item?)?;
if !(!s.get("hourly")?.at(v("temperature_2m"))?.at(s.get("k")?)?.is(none())){continue;}out.m("append",vec![s.get("hourly")?.at(v("temperature_2m"))?.at(s.get("k")?)?])?;
}out
})?;

s.set("rains", {
let source=s.get("selected")?;let s=s.child()?;let out=list(vec![])?;for item in source.items()?{
s.set("k", item?)?;
if !(!s.get("hourly")?.at(v("precipitation_probability"))?.at(s.get("k")?)?.is(none())){continue;}out.m("append",vec![s.get("hourly")?.at(v("precipitation_probability"))?.at(s.get("k")?)?])?;
}out
})?;

if s.get("temps")?.truth()?{
let _ = s.get("parts")?.m("append",vec![combine(vec![format_field(s.get("_forecast_date")?.call(vec![s.get("date")?])?,"",v(""))?,v(" "),format_field(s.get("period")?,"",v(""))?,v(": минимум "),format_field(s.get("_temperature")?.call(vec![s.get("min")?.call(vec![s.get("temps")?])?])?,"",v(""))?,v(", максимум "),format_field(s.get("_temperature")?.call(vec![s.get("max")?.call(vec![s.get("temps")?])?])?,"",v(""))?,v("; "),format_field(s.get("_percentage")?.call(vec![{
if s.get("rains")?.truth()? { s.get("max")?.call(vec![s.get("rains")?])? } else { none() }
}])?,"",v(""))?,v(".")])?])?;

}

}

}else{
if (op("eq",vec![s.get("indices")?,list(vec![v(0i64)])?])?.truth()? && !(s.get("re")?.m("search",vec![v("сегодня|недел|выходн"),s.get("low")?])?.truth()?)){
s.set("description", s.get("_WEATHER_CODE")?.m("get",vec![s.get("cur")?.m("get",vec![v("weather_code")])?,v("условия не уточнены")])?)?;

s.set("wind", s.get("int")?.call(vec![s.get("round")?.call(vec![s.get("cur")?.at(v("wind_speed_10m"))?])?])?)?;

let _ = s.get("parts")?.m("append",vec![combine(vec![v("Сейчас "),format_field(s.get("description")?,"",v(""))?,v(", "),format_field(s.get("_temperature")?.call(vec![s.get("cur")?.at(v("temperature_2m"))?])?,"",v(""))?,v(", ощущается как "),format_field(s.get("_temperature")?.call(vec![s.get("cur")?.at(v("apparent_temperature"))?])?,"",v(""))?,v(". Ветер "),format_field(s.get("_spoken_number")?.call(vec![s.get("wind")?])?,"",v(""))?,v(" "),format_field(s.get("_plural")?.call(vec![s.get("wind")?,v("метр"),v("метра"),v("метров")])?,"",v(""))?,v(" в секунду.")])?])?;

}
for item in s.get("indices")?.items()?{
s.set("i", item?)?;
s.set("date", s.get("day")?.at(v("time"))?.at(s.get("i")?)?)?;

s.set("description", s.get("_WEATHER_CODE")?.m("get",vec![s.get("day")?.at(v("weather_code"))?.at(s.get("i")?)?,v("условия не уточнены")])?)?;

let _ = s.get("parts")?.m("append",vec![combine(vec![format_field(s.get("_forecast_date")?.call(vec![s.get("date")?])?,"",v(""))?,v(": "),format_field(s.get("description")?,"",v(""))?,v(", минимум "),format_field(s.get("_temperature")?.call(vec![s.get("day")?.at(v("temperature_2m_min"))?.at(s.get("i")?)?])?,"",v(""))?,v(", максимум "),format_field(s.get("_temperature")?.call(vec![s.get("day")?.at(v("temperature_2m_max"))?.at(s.get("i")?)?])?,"",v(""))?,v(", "),format_field(s.get("_percentage")?.call(vec![s.get("day")?.at(v("precipitation_probability_max"))?.at(s.get("i")?)?])?,"",v(""))?,v(".")])?])?;

}

}
let _ = s.get("parts")?.m("append",vec![combine(vec![v("Источник Open Meteo, получено в "),format_field(s.get("_clock_time")?.call(vec![s.get("local")?])?,"",v(""))?,v(".")])?])?;
return Ok(Flow::Return(v(" ").m("join",vec![s.get("parts")?])?));
Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,s.get("Exception")?)=>{s.set("e",exception(&failure))?;(||->Body{let _ = s.get("log")?.m("warning",vec![v("погода недоступна: %s"),s.get("type")?.call(vec![s.get("e")?])?.attr("__name__")?])?;
return Ok(Flow::Return(none()));
Ok(Flow::Next)})()},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}
    Ok(Flow::Next)
}

// Кэш сырых ответов: курсы и лента меняются редко, долбить их каждый вопрос незачем.
async fn handle_cached_fetch(s: Scope, io: Events) -> Body {
    s.set("hit", s.get("_CACHE")?.m("get", vec![s.get("key")?])?)?;

    if (s.get("hit")?.truth()?
        && op(
            "gt",
            vec![
                s.get("hit")?.at(v(0i64))?,
                s.get("time")?.m("monotonic", vec![])?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(s.get("hit")?.at(v(1i64))?));
    }
    match (match async {
        {
            let manager = s
                .get("httpx")?
                .attr("AsyncClient")?
                .kw(vec![], vec![("timeout", v(8i64)), ("", s.get("kw")?)])?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("c", entered)?;
                s.set(
                    "r",
                    io.wait(
                        s.get("c")?
                            .attr("get")?
                            .kw(vec![s.get("url")?], vec![("params", s.get("params")?)])?,
                    )
                    .await?,
                )?;

                let _ = s.get("r")?.m("raise_for_status", vec![])?;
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
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("e", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("Источник недоступен (%s)"),
                        s.get("type")?.call(vec![s.get("e")?])?.attr("__name__")?,
                    ],
                )?;
                Ok(Flow::Return(none()))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    {
        let value = tuple(vec![
            op(
                "add",
                vec![s.get("time")?.m("monotonic", vec![])?, s.get("ttl")?],
            )?,
            s.get("r")?.attr("text")?,
        ])?;
        s.get("_CACHE")?.put(s.get("key")?, value)?;
    }
    Ok(Flow::Return(s.get("r")?.attr("text")?))
}

async fn handle_currency(s: Scope, io: Events) -> Body {
    if s.get("_CRYPTO_RE")?
        .m("search", vec![s.get("text")?])?
        .truth()?
    {
        return Ok(Flow::Return(v(
            "Курс криптовалют ЦБ РФ не устанавливает. Могу поискать в интернете — скажи «погугли курс биткоина».",
        )));
    }
    s.set(
        "xml",
        io.wait(s.get("_cached_fetch")?.call(vec![
            v("cbr"),
            op("mul", vec![v(6i64), v(3600i64)])?,
            v("https://www.cbr.ru/scripts/XML_daily.asp"),
        ])?)
        .await?,
    )?;

    if s.get("xml")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "names",
        dict(vec![
            (v("доллар"), v("USD")),
            (v("доллара"), v("USD")),
            (v("евро"), v("EUR")),
            (v("юан"), v("CNY")),
        ])?,
    )?;

    s.set("want", {
        let value = {
            let source = s.get("names")?.m("items", vec![])?;
            let s = s.child()?;
            let out = set(vec![])?;
            for item in source.items()? {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("key", part0)?;
                    s.set("code", part1)?;
                }
                if !(s.get("text")?.m("lower", vec![])?.has(s.get("key")?)?) {
                    continue;
                }
                out.m("add", vec![s.get("code")?])?;
            }
            out
        };
        if value.truth()? {
            value
        } else {
            set(vec![v("USD"), v("EUR")])?
        }
    })?;

    s.set("out", list(vec![])?)?;

    for item in s.get("want")?.items()? {
        s.set("code", item?)?;
        s.set(
            "m",
            s.get("re")?.m(
                "search",
                vec![
                    combine(vec![
                        v("<CharCode>"),
                        format_field(s.get("code")?, "", v(""))?,
                        v("</CharCode>.*?<Nominal>(\\d+)</Nominal>.*?<Value>([\\d,]+)</Value>"),
                    ])?,
                    s.get("xml")?,
                    s.get("re")?.attr("S")?,
                ],
            )?,
        )?;

        if s.get("m")?.truth()? {
            {
                let [part0, part1] = tuple(vec![
                    s.get("int")?
                        .call(vec![s.get("m")?.m("group", vec![v(1i64)])?])?,
                    s.get("float")?.call(vec![
                        s.get("m")?
                            .m("group", vec![v(2i64)])?
                            .m("replace", vec![v(","), v(".")])?,
                    ])?,
                ])?
                .unpack()?;
                s.set("nominal", part0)?;
                s.set("value", part1)?;
            }
            let _ = s.get("out")?.m(
                "append",
                vec![combine(vec![
                    format_field(s.get("nominal")?, "", v(""))?,
                    v(" "),
                    format_field(s.get("code")?, "", v(""))?,
                    v(" = "),
                    format_field(s.get("value")?, "", combine(vec![v(".2f")])?)?,
                    v(" ₽"),
                ])?],
            )?;
        }
    }
    s.set(
        "date",
        s.get("re")?.m(
            "search",
            vec![v("<ValCurs Date=\"([^\"]+)\""), s.get("xml")?],
        )?,
    )?;

    return Ok(Flow::Return({
        if s.get("out")?.truth()? {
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
                                        vec![v("Курс ЦБ РФ на "), {
                                            if s.get("date")?.truth()? {
                                                s.get("date")?.at(v(1i64))?
                                            } else {
                                                v("дату публикации")
                                            }
                                        }],
                                    )?,
                                    v(": "),
                                ],
                            )?,
                            v(", ").m("join", vec![s.get("out")?])?,
                        ],
                    )?,
                    v("."),
                ],
            )?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

async fn handle_news(s: Scope, io: Events) -> Body {
    s.set(
        "xml",
        io.wait(s.get("_cached_fetch")?.kw(
            vec![
                v("lenta"),
                op("mul", vec![v(15i64), v(60i64)])?,
                v("https://lenta.ru/rss/news"),
            ],
            vec![("follow_redirects", v(true))],
        )?)
        .await?,
    )?;

    if s.get("xml")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    s.set("root", s.get("ET")?.m("fromstring", vec![s.get("xml")?])?)?;

    s.set(
        "items",
        s.get("root")?.m("findall", vec![v("./channel/item")])?,
    )?;

    s.set("topic", s.get("re")?.m("sub",vec![v("\\b(?:расскажи|покажи|почитай|прочитай|зачитай|читай|включи|включай|вруби|дай|давай|дайте|хочу|хотел|хотела|хочется|посмотреть|послушать|узнать|скажи|огласи|озвучь|еще|ещё|какие|последние|свежие|новост\\w*|нового|что|сейчас|сегодня|про|о|об|в|мире|мир|мира|мировые|есть|там|тут|случилось|произошло|происходит|творится|делается|события|событие)\\b"),v(" "),s.get("text")?.m("lower",vec![])?])?)?;

    s.set("words", {
        let source = s.get("topic")?.m("split", vec![])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("w", item?)?;
            if !(op("gt", vec![s.get("len")?.call(vec![s.get("w")?])?, v(2i64)])?.truth()?) {
                continue;
            }
            out.m(
                "append",
                vec![s.get("w")?.at(slice(
                    none(),
                    s.get("max")?.call(vec![
                        v(4i64),
                        op("sub", vec![s.get("len")?.call(vec![s.get("w")?])?, v(2i64)])?,
                    ])?,
                    none(),
                )?)?],
            )?;
        }
        out
    })?;

    if s.get("words")?.truth()? {
        s.set("items", {
            let source = s.get("items")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("i", item?)?;
                if !(s
                    .get("any")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("words")?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("w", item?)?;
                                io.emit(v(op(
                                    "add",
                                    vec![
                                        op(
                                            "add",
                                            vec![
                                                {
                                                    let value = s
                                                        .get("i")?
                                                        .m("findtext", vec![v("title")])?;
                                                    if value.truth()? { value } else { v("") }
                                                },
                                                v(" "),
                                            ],
                                        )?,
                                        {
                                            let value = s
                                                .get("i")?
                                                .m("findtext", vec![v("description")])?;
                                            if value.truth()? { value } else { v("") }
                                        },
                                    ],
                                )?
                                .m("lower", vec![])?
                                .has(s.get("w")?)?))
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
                out.m("append", vec![s.get("i")?])?;
            }
            out
        })?;
    }
    if !(s.get("items")?.truth()?) {
        return Ok(Flow::Return({
            if s.get("search")?.truth()? {
                none()
            } else {
                v("В текущей ленте Lenta.ru новостей по этой теме не нашла.")
            }
        }));
    }
    s.set("titles", {
        let source = s.get("items")?.at(slice(none(), v(4i64), none())?)?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("i", item?)?;
            out.m(
                "append",
                vec![
                    {
                        let value = s.get("i")?.m("findtext", vec![v("title")])?;
                        if value.truth()? { value } else { v("") }
                    }
                    .m("strip", vec![])?,
                ],
            )?;
        }
        out
    })?;

    s.set(
        "now",
        s.get("datetime")?.m(
            "now",
            vec![s.get("ZoneInfo")?.call(vec![v("Europe/Moscow")])?],
        )?,
    )?;

    return Ok(Flow::Return(op(
        "add",
        vec![
            op(
                "add",
                vec![
                    combine(vec![
                        v("Заголовки Lenta.ru, проверено "),
                        format_field(s.get("now")?, "", combine(vec![v("%d.%m в %H:%M")])?)?,
                        v(": "),
                    ])?,
                    v("; ").m("join", vec![s.get("titles")?])?,
                ],
            )?,
            v("."),
        ],
    )?));
    Ok(Flow::Next)
}

// «Гороскоп на завтра»: бесплатный API отдаёт только сегодняшний прогноз.
fn handle_horoscope_future(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("bool")?.call(vec![s.get("re")?.m(
        "search",
        vec![
            v("завтра"),
            {
                let value = s.get("text")?;
                if value.truth()? { value } else { v("") }
            },
            s.get("re")?.attr("I")?,
        ],
    )?])?));
    Ok(Flow::Next)
}

// (русское имя, английское имя для API) знака зодиака, названного во фразе.
fn handle_zodiac_sign(s: Scope) -> Body {
    s.set("low", s.get("text")?.m("lower", vec![])?)?;

    for item in s.get("_ZODIAC")?.items()? {
        {
            let [part0, part1, part2] = item?.unpack()?;
            s.set("pat", part0)?;
            s.set("ru", part1)?;
            s.set("en", part2)?;
        }
        if s.get("re")?
            .m("search", vec![s.get("pat")?, s.get("low")?])?
            .truth()?
        {
            return Ok(Flow::Return(tuple(vec![s.get("ru")?, s.get("en")?])?));
        }
    }
    Ok(Flow::Return(none()))
}

// Гороскоп знака на сегодня из бесплатного API; None при неудаче.
async fn handle_horoscope_context(s: Scope, io: Events) -> Body {
    {
        let [part0, part1] = s.get("sign")?.unpack()?;
        s.set("ru", part0)?;
        s.set("en", part1)?;
    }
    s.set(
        "raw",
        io.wait(s.get("_cached_fetch")?.kw(
            vec![
                combine(vec![
                    v("horoscope-"),
                    format_field(s.get("en")?, "", v(""))?,
                ])?,
                op("mul", vec![v(6i64), v(3600i64)])?,
                v("https://freehoroscopeapi.com/api/v1/get-horoscope/daily"),
            ],
            vec![
                (
                    "params",
                    dict(vec![(v("sign"), s.get("en")?), (v("day"), v("TODAY"))])?,
                ),
                ("follow_redirects", v(true)),
            ],
        )?)
        .await?,
    )?;

    if s.get("raw")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    match (match (|| -> Body {
        s.set("data", {
            let value = s
                .get("json")?
                .m("loads", vec![s.get("raw")?])?
                .m("get", vec![v("data")])?;
            if value.truth()? { value } else { dict(vec![])? }
        })?;

        s.set(
            "horo",
            {
                let value = s.get("data")?.m("get", vec![v("horoscope")])?;
                if value.truth()? { value } else { v("") }
            }
            .m("strip", vec![])?,
        )?;

        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(none())) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if !(s.get("horo")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(combine(vec![
        v("Гороскоп для знака "),
        format_field(s.get("ru")?, "", v(""))?,
        v(" на сегодня (дата "),
        format_field(s.get("data")?.m("get", vec![v("date"), v("")])?, "", v(""))?,
        v(", источник freehoroscopeapi.com), оригинал: "),
        format_field(s.get("horo")?, "", v(""))?,
        v(
            ". Перескажи его по-русски в своём обычном стиле, сохранив смысл; не выдумывай деталей сверх текста.",
        ),
    ])?));
    Ok(Flow::Next)
}

async fn handle_news_search(s: Scope, io: Events) -> Body {
    // Filter the cached feed here. Do not send search terms to the news site.
    if !(s
        .get("_NEWS_RE")?
        .m("search", vec![s.get("query")?])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    return Ok(Flow::Return(
        io.wait(
            s.get("_news")?
                .kw(vec![s.get("query")?], vec![("search", v(true))])?,
        )
        .await?,
    ));
    Ok(Flow::Next)
}

fn handle_search_plan_callback(s: Scope) -> Body {
    Ok(Flow::Return(s.get("mark")?.m("start", vec![])?))
}

// Remove only the request and its channel, retaining the topic on either side.
fn handle_search_plan(s: Scope) -> Body {
    if (!(s.get("text")?.truth()?)
        || op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("text")?])?, v(1000i64)],
        )?
        .truth()?
        || s.get("_FORBID_WEB")?
            .m("search", vec![s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(tuple(vec![v(false), v("")])?));
    }
    s.set(
        "body",
        s.get("_LEAD")?
            .m(
                "sub",
                vec![v(""), s.get("text")?.m("strip", vec![s.get("_TRIM")?])?],
            )?
            .m("strip", vec![s.get("_TRIM")?])?,
    )?;

    if s.get("_LOCAL_LEAD")?
        .m("match", vec![s.get("body")?])?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v(false), v("")])?));
    }
    if s.get("re")?.m("search",vec![v("\\b(?:в (?:моих |наших )?(?:заметках|делах|покупках|напоминаниях|записях)|в (?:эмби|emby|згпд)|мои (?:дела|заметки|напоминания|покупки))\\b"),s.get("body")?,s.get("re")?.attr("I")?])?.truth()?{
return Ok(Flow::Return(tuple(vec![v(false),v("")])?));

}
    s.set("net", s.get("_NET_RE")?.m("search", vec![s.get("body")?])?)?;

    s.set(
        "verbs",
        list(vec![
            s.get("_COLLOQUIAL_SEARCH_RE")?
                .m("search", vec![s.get("body")?])?,
            s.get("_SEARCH_VERB_RE")?
                .m("search", vec![s.get("body")?])?,
        ])?,
    )?;

    if s.get("net")?.truth()? {
        let _ = s.get("verbs")?.m(
            "append",
            vec![s.get("_LOOK_RE")?.m("search", vec![s.get("body")?])?],
        )?;
    }
    s.set(
        "verb",
        s.get("min")?.kw(
            vec![s.get("filter")?.call(vec![none(), s.get("verbs")?])?],
            vec![
                (
                    "key",
                    s.get("_make__search_plan_callback")?
                        .call(vec![s.captures()?])?,
                ),
                ("default", none()),
            ],
        )?,
    )?;

    if !(s.get("verb")?.truth()?) {
        if s.get("_FRESH")?.m("match", vec![s.get("body")?])?.truth()? {
            return Ok(Flow::Return(tuple(vec![v(true), s.get("body")?])?));
        }
        return Ok(Flow::Return(tuple(vec![v(false), v("")])?));
    }
    if (s.get("verb")?.m("start", vec![])?.truth()?
        && s.get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:не|никогда|отмена|цитата|сказал\\w*|пример|фраз\\w*)\\b"),
                    s.get("body")?.at(slice(
                        none(),
                        s.get("verb")?.m("start", vec![])?,
                        none(),
                    )?)?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(tuple(vec![v(false), v("")])?));
    }
    if (s.get("verb")?.m("start", vec![])?.truth()?
        && !(s.get("net")?.truth()?)
        && !(s
            .get("_COLLOQUIAL_SEARCH_RE")?
            .m("search", vec![s.get("body")?])?
            .truth()?))
    {
        return Ok(Flow::Return(tuple(vec![v(false), v("")])?));
    }
    if (!(s.get("net")?.truth()?)
        && set(vec![v("найти"), v("поискать"), v("узнать")])?
            .has(s.get("verb")?.at(v(0i64))?.m("lower", vec![])?)?
        && op(
            "eq",
            vec![
                s.get("body")?,
                s.get("text")?.m("strip", vec![s.get("_TRIM")?])?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(tuple(vec![v(false), v("")])?));
    }
    // A trailing "в интернете" used to erase everything between the two markers.
    {
        let [part0, part1] = tuple(vec![
            s.get("body")?
                .at(slice(none(), s.get("verb")?.m("start", vec![])?, none())?)?,
            s.get("body")?
                .at(slice(s.get("verb")?.m("end", vec![])?, none(), none())?)?,
        ])?
        .unpack()?;
        s.set("left", part0)?;
        s.set("right", part1)?;
    }
    if s.get("net")?.truth()? {
        if op(
            "le",
            vec![
                s.get("net")?.m("end", vec![])?,
                s.get("verb")?.m("start", vec![])?,
            ],
        )?
        .truth()?
        {
            s.set(
                "left",
                s.get("_NET_RE")?
                    .attr("sub")?
                    .kw(vec![v(" "), s.get("left")?], vec![("count", v(1i64))])?,
            )?;
        } else {
            if (!(s
                .get("re")?
                .attr("sub")?
                .kw(
                    vec![
                        v("\\b(?:мне|нам|пожалуйста|ка)\\b"),
                        v(""),
                        s.get("right")?.at(slice(
                            none(),
                            op(
                                "sub",
                                vec![
                                    s.get("net")?.m("start", vec![])?,
                                    s.get("verb")?.m("end", vec![])?,
                                ],
                            )?,
                            none(),
                        )?)?,
                    ],
                    vec![("flags", s.get("re")?.attr("I")?)],
                )?
                .m("strip", vec![s.get("_TRIM")?])?
                .truth()?)
                || (!(s
                    .get("body")?
                    .at(slice(s.get("net")?.m("end", vec![])?, none(), none())?)?
                    .m("strip", vec![s.get("_TRIM")?])?
                    .truth()?)
                    && !(s
                        .get("_COLLOQUIAL_SEARCH_RE")?
                        .m("search", vec![s.get("body")?])?
                        .truth()?)))
            {
                s.set(
                    "right",
                    s.get("_NET_RE")?
                        .attr("sub")?
                        .kw(vec![v(" "), s.get("right")?], vec![("count", v(1i64))])?,
                )?;
            }
        }
    }
    {
        let [part0, part1] = {
            let s_gen = s.get("_rust_iter")?;
            let source = tuple(vec![s.get("left")?, s.get("right")?])?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("part", item?)?;
                    io.emit(s.get("part")?.m("strip", vec![s.get("_TRIM")?])?)
                        .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }
        .unpack()?;
        s.set("left", part0)?;
        s.set("right", part1)?;
    }
    if (set(vec![
        v("выполни"),
        v("сделай"),
        v("запусти"),
        v("произведи"),
    ])?
    .has(s.get("left")?.m("lower", vec![])?)?
        || (op(
            "eq",
            vec![
                s.get("len")?
                    .call(vec![s.get("left")?.m("split", vec![])?])?,
                v(1i64),
            ],
        )?
        .truth()?
            && s.get("body")?
                .at(slice(none(), s.get("verb")?.m("start", vec![])?, none())?)?
                .m("rstrip", vec![])?
                .m("endswith", vec![v(",")])?
                .truth()?
            && !(s.get("right")?.truth()?)))
    {
        s.set("left", v(""))?;
    }
    if (op(
        "eq",
        vec![s.get("verb")?.at(v(0i64))?.m("lower", vec![])?, v("поиск")],
    )?
    .truth()?
        && set(vec![v("через"), v("используй")])?.has(s.get("left")?.m("lower", vec![])?)?)
    {
        s.set("left", v(""))?;
    }
    s.set(
        "query",
        v(" ")
            .m(
                "join",
                vec![
                    op(
                        "add",
                        vec![op("add", vec![s.get("left")?, v(" ")])?, s.get("right")?],
                    )?
                    .m("split", vec![])?,
                ],
            )?
            .m("strip", vec![s.get("_TRIM")?])?,
    )?;

    s.set(
        "query",
        s.get("re")?.attr("sub")?.kw(
            vec![
                v("^(?:(?:мне|нам|пожалуйста|ка|информацию (?:о|про))\\b[\\s,.:—-]*)+"),
                v(""),
                s.get("query")?,
            ],
            vec![("flags", s.get("re")?.attr("I")?)],
        )?,
    )?;

    s.set(
        "query",
        s.get("re")?
            .attr("sub")?
            .kw(
                vec![v("[\\s,]+пожалуйста$"), v(""), s.get("query")?],
                vec![("flags", s.get("re")?.attr("I")?)],
            )?
            .m("strip", vec![s.get("_TRIM")?])?,
    )?;

    if set(vec![
        v("это"),
        v("об этом"),
        v("про это"),
        v("там"),
        v("информацию"),
        v("что-нибудь"),
    ])?
    .has(s.get("query")?.m("lower", vec![])?)?
    {
        s.set("query", v(""))?;
    }
    Ok(Flow::Return(tuple(vec![v(true), s.get("query")?])?))
}

fn handle_explicit_search(s: Scope) -> Body {
    s.set(
        "lead",
        s.get("_LEAD")?.m(
            "sub",
            vec![v(""), s.get("text")?.m("strip", vec![s.get("_TRIM")?])?],
        )?,
    )?;

    s.set("marked", {
let value=s.get("_NET_RE")?.m("search",vec![s.get("text")?])?;if value.truth()? {value} else { {
let value=s.get("_COLLOQUIAL_SEARCH_RE")?.m("search",vec![s.get("text")?])?;if value.truth()? {value} else { {
let value=s.get("_FRESH")?.m("match",vec![s.get("lead")?])?;if value.truth()? {value} else { s.get("re")?.m("match",vec![v("(?:поищи|найди|узнай|провер[ьи]) (?:мне )?(?:информацию|инфу|сведения|(?:свежие |последние )?новости|отзывы|дату выхода)\\b"),s.get("lead")?,s.get("re")?.attr("I")?])? }
} }
} }
})?;

    return Ok(Flow::Return(s.get("bool")?.call(vec![{
        let value = s.get("marked")?;
        if !value.truth()? {
            value
        } else {
            s.get("_search_plan")?
                .call(vec![s.get("text")?])?
                .at(v(0i64))?
        }
    }])?));
    Ok(Flow::Next)
}

// An explicit web channel takes priority over guessing a media title.
fn handle_prefer_search(s: Scope) -> Body {
    if !(s
        .get("explicit_search")?
        .call(vec![s.get("text")?])?
        .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    if !(s.get("assistant")?.truth()?) {
        return Ok(Flow::Return(v(true)));
    }
    return Ok(Flow::Return(v(!(s
        .get("assistant")?
        .attr("store")?
        .m("context", vec![s.get("device")?])?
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

// Only an otherwise unhandled topic may complete the one-shot voice prompt.
fn handle_topic_reply(s: Scope) -> Body {
    s.set(
        "bare",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\s+"),
                v(" "),
                s.get("text")?
                    .m("strip", vec![])?
                    .m("lower", vec![])?
                    .m("replace", vec![v("ё"), v("е")])?,
            ],
        )?,
    )?;

    s.set(
        "bare",
        s.get("re")?
            .m("sub", vec![v("[\\s,.!?]+$"), v(""), s.get("bare")?])?,
    )?;

    s.set(
        "bare",
        s.get("re")?
            .m(
                "sub",
                vec![
                    v("[\\s,.!?]+$"),
                    v(""),
                    s.get("bare")?.m("removesuffix", vec![v(" пожалуйста")])?,
                ],
            )?
            .m("strip", vec![])?,
    )?;

    s.set(
        "bare",
        s.get("re")?
            .m("sub", vec![v("[\\s,.!?]+$"), v(""), s.get("bare")?])?
            .m("strip", vec![])?,
    )?;

    if tuple(vec![
        v("еще"),
        v("дальше"),
        v("назад"),
        v("пауза"),
        v("продолжи"),
    ])?
    .has(s.get("bare")?)?
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return(s.get("bool")?.call(vec![{
let value=s.get("text")?.m("strip",vec![])?;if !value.truth()? {value} else { {
let value=v(!(s.get("_search_plan")?.call(vec![s.get("text")?])?.at(v(0i64))?.truth()?));if !value.truth()? {value} else { {
let value=v(!(s.get("_FORBID_WEB")?.m("search",vec![s.get("text")?])?.truth()?));if !value.truth()? {value} else { {
let value=v(!(s.get("_LOCAL_LEAD")?.m("match",vec![s.get("text")?])?.truth()?));if !value.truth()? {value} else { v(!(s.get("re")?.m("search",vec![v("\\b(?:нет|да|не|отмена|отмени|передумал\\w*|ничего|хватит|стоп|забудь|дел[ао]?|напоминани\\w*|замет\\w*|парол\\w*|покупк\\w*|будильник\\w*|таймер\\w*|сценари\\w*|пылесос\\w*|робот\\w*|лоток|включи|выключи|запусти)\\b"),s.get("text")?,s.get("re")?.attr("I")?])?.truth()?)) }
} }
} }
} }
}])?));
    Ok(Flow::Next)
}

fn handle_strip_tags(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("unescape")?
            .call(vec![
                s.get("re")?
                    .m("sub", vec![v("<[^>]+>"), v(""), s.get("s")?])?,
            ])?
            .m("strip", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_real_url(s: Scope) -> Body {
    if s.get("href")?.m("startswith", vec![v("//")])?.truth()? {
        s.set("href", op("add", vec![v("https:"), s.get("href")?])?)?;
    }
    s.set("parsed", s.get("urlparse")?.call(vec![s.get("href")?])?)?;

    if (s
        .get("parsed")?
        .attr("netloc")?
        .m("endswith", vec![v("duckduckgo.com")])?
        .truth()?
        && s.get("parsed")?
            .attr("path")?
            .m("startswith", vec![v("/l/")])?
            .truth()?)
    {
        s.set(
            "qs",
            s.get("parse_qs")?
                .call(vec![s.get("parsed")?.attr("query")?])?,
        )?;

        if s.get("qs")?.m("get", vec![v("uddg")])?.truth()? {
            return Ok(Flow::Return(s.get("qs")?.at(v("uddg"))?.at(v(0i64))?));
        }
    }
    Ok(Flow::Return(s.get("href")?))
}

// (заголовок, домен, сниппет) из HTML-выдачи DuckDuckGo.
fn handle_parse_results(s: Scope) -> Body {
    s.set("snippets", {
        let source = s.get("re")?.m(
            "findall",
            vec![
                v("<a\\b[^>]*class=\"[^\"]*result__snippet[^\"]*\"[^>]*>(.*?)</a>"),
                s.get("page")?,
                s.get("re")?.attr("S")?,
            ],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            out.m(
                "append",
                vec![s.get("_strip_tags")?.call(vec![s.get("s")?])?],
            )?;
        }
        out
    })?;

    s.set("out", list(vec![])?)?;

    for item in s
        .get("re")?
        .m(
            "finditer",
            vec![
                v("<a\\b([^>]*)>(.*?)</a>"),
                s.get("page")?,
                s.get("re")?.attr("S")?,
            ],
        )?
        .items()?
    {
        s.set("m", item?)?;
        {
            let [part0, part1] = tuple(vec![
                s.get("m")?.m("group", vec![v(1i64)])?,
                s.get("m")?.m("group", vec![v(2i64)])?,
            ])?
            .unpack()?;
            s.set("attrs", part0)?;
            s.set("inner", part1)?;
        }
        if !s.get("attrs")?.has(v("result__a"))? {
            continue;
        }
        s.set(
            "href",
            s.get("re")?
                .m("search", vec![v("href=\"([^\"]+)\""), s.get("attrs")?])?,
        )?;

        s.set("title", s.get("_strip_tags")?.call(vec![s.get("inner")?])?)?;

        if (!(s.get("href")?.truth()?) || !(s.get("title")?.truth()?)) {
            continue;
        }
        s.set(
            "url",
            s.get("_real_url")?
                .call(vec![s.get("href")?.m("group", vec![v(1i64)])?])?,
        )?;

        let _ = s.get("out")?.m(
            "append",
            vec![tuple(vec![
                s.get("title")?,
                {
                    let value = s
                        .get("urlparse")?
                        .call(vec![s.get("url")?])?
                        .attr("netloc")?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("url")?.at(slice(none(), v(60i64), none())?)?
                    }
                },
                {
                    if op(
                        "lt",
                        vec![
                            s.get("len")?.call(vec![s.get("out")?])?,
                            s.get("len")?.call(vec![s.get("snippets")?])?,
                        ],
                    )?
                    .truth()?
                    {
                        s.get("snippets")?
                            .at(s.get("len")?.call(vec![s.get("out")?])?)?
                    } else {
                        v("")
                    }
                }
                .at(slice(none(), v(300i64), none())?)?,
            ])?],
        )?;
        if op(
            "ge",
            vec![s.get("len")?.call(vec![s.get("out")?])?, s.get("limit")?],
        )?
        .truth()?
        {
            break;
        }
    }
    Ok(Flow::Return(s.get("out")?))
}

// Выдача DuckDuckGo; при блокировке (202/403) или сбое — None, без повторов.
async fn handle_ddg_search(s: Scope, io: Events) -> Body {
    match (match async {
        {
            let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
                vec![],
                vec![
                    ("timeout", v(8i64)),
                    ("follow_redirects", v(true)),
                    ("headers", s.get("_UA")?),
                ],
            )?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("c", entered)?;
                s.set(
                    "r",
                    io.wait(s.get("c")?.attr("get")?.kw(
                        vec![v("https://html.duckduckgo.com/html/")],
                        vec![("params", dict(vec![(v("q"), s.get("query")?)])?)],
                    )?)
                    .await?,
                )?;

                if op("ne", vec![s.get("r")?.attr("status_code")?, v(200i64)])?.truth()? {
                    let _ = s.get("log")?.m(
                        "info",
                        vec![
                            v("поиск: DuckDuckGo отдал %s"),
                            s.get("r")?.attr("status_code")?,
                        ],
                    )?;
                    return Ok(Flow::Return(none()));
                }
                return Ok(Flow::Return({
                    let value = s
                        .get("_parse_results")?
                        .call(vec![s.get("r")?.attr("text")?, s.get("limit")?])?;
                    if value.truth()? { value } else { none() }
                }));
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
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("e", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("поиск: DuckDuckGo недоступен: %s"),
                        s.get("type")?.call(vec![s.get("e")?])?.attr("__name__")?,
                    ],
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

// mwmbl.org — бесплатный независимый поисковый индекс; с этого IP отвечает (DDG блокируется).
async fn handle_mwmbl_search(s: Scope, io: Events) -> Body {
    s.set(
        "raw",
        io.wait(s.get("_cached_fetch")?.kw(
            vec![
                combine(vec![
                    v("mwmbl-"),
                    format_field(s.get("query")?.m("lower", vec![])?, "", v(""))?,
                ])?,
                v(300i64),
                v("https://api.mwmbl.org/api/v1/search/"),
            ],
            vec![
                ("params", dict(vec![(v("s"), s.get("query")?)])?),
                ("follow_redirects", v(true)),
            ],
        )?)
        .await?,
    )?;

    if s.get("raw")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    match (match (|| -> Body {
        s.set("items", s.get("json")?.m("loads", vec![s.get("raw")?])?)?;

        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            (|| -> Body { Ok(Flow::Return(none())) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    if (!(s
        .get("isinstance")?
        .call(vec![s.get("items")?, s.get("list")?])?
        .truth()?)
        || !(s.get("items")?.truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    s.set("out", list(vec![])?)?;

    for item in s.get("items")?.items()? {
        s.set("item", item?)?;
        if !(s
            .get("isinstance")?
            .call(vec![s.get("item")?, s.get("dict")?])?
            .truth()?)
        {
            continue;
        }
        s.set(
            "title",
            v("").m(
                "join",
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = {
                        let value = s.get("item")?.m("get", vec![v("title")])?;
                        if value.truth()? { value } else { list(vec![])? }
                    };
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("p", item?)?;
                            io.emit(s.get("p")?.m("get", vec![v("value"), v("")])?)
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
            )?,
        )?;

        s.set("url", {
            let value = s.get("item")?.m("get", vec![v("url")])?;
            if value.truth()? { value } else { v("") }
        })?;

        if (!(s.get("title")?.m("strip", vec![])?.truth()?) || !(s.get("url")?.truth()?)) {
            continue;
        }
        s.set(
            "snippet",
            v("")
                .m(
                    "join",
                    vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = {
                            let value = s.get("item")?.m("get", vec![v("extract")])?;
                            if value.truth()? { value } else { list(vec![])? }
                        };
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("p", item?)?;
                                io.emit(s.get("p")?.m("get", vec![v("value"), v("")])?)
                                    .await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }],
                )?
                .at(slice(none(), v(300i64), none())?)?,
        )?;

        let _ = s.get("out")?.m(
            "append",
            vec![tuple(vec![
                s.get("title")?.m("strip", vec![])?,
                {
                    let value = s
                        .get("urlparse")?
                        .call(vec![s.get("url")?])?
                        .attr("netloc")?;
                    if value.truth()? {
                        value
                    } else {
                        s.get("url")?.at(slice(none(), v(60i64), none())?)?
                    }
                },
                s.get("snippet")?,
            ])?],
        )?;
        if op(
            "ge",
            vec![s.get("len")?.call(vec![s.get("out")?])?, s.get("limit")?],
        )?
        .truth()?
        {
            break;
        }
    }
    return Ok(Flow::Return({
        let value = s.get("out")?;
        if value.truth()? { value } else { none() }
    }));
    Ok(Flow::Next)
}

fn handle_wiki_search_callback_2(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("p")?.m("get", vec![v("index"), v(0i64)])?,
    ));
    Ok(Flow::Next)
}

// Википедия: заголовки и вводные статьи — крайний запасной источник.
async fn handle_wiki_search(s: Scope, io: Events) -> Body {
    match (match async {
        {
            let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
                vec![],
                vec![("timeout", v(8i64)), ("headers", s.get("_WIKI_UA")?)],
            )?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("c", entered)?;
                s.set(
                    "r",
                    io.wait(s.get("c")?.attr("get")?.kw(
                        vec![v("https://ru.wikipedia.org/w/api.php")],
                        vec![(
                            "params",
                            dict(vec![
                                (v("action"), v("query")),
                                (v("generator"), v("search")),
                                (v("gsrsearch"), s.get("query")?),
                                (v("gsrlimit"), s.get("limit")?),
                                (v("prop"), v("extracts")),
                                (v("exintro"), v(1i64)),
                                (v("explaintext"), v(1i64)),
                                (v("format"), v("json")),
                                (v("redirects"), v(1i64)),
                            ])?,
                        )],
                    )?)
                    .await?,
                )?;

                let _ = s.get("r")?.m("raise_for_status", vec![])?;
                s.set("pages", {
                    let value = {
                        let value = s.get("r")?.m("json", vec![])?.m("get", vec![v("query")])?;
                        if value.truth()? { value } else { dict(vec![])? }
                    }
                    .m("get", vec![v("pages")])?;
                    if value.truth()? { value } else { dict(vec![])? }
                })?;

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
        Err(failure) if matches(&failure, s.get("Exception")?) => {
            s.set("e", exception(&failure))?;
            (|| -> Body {
                let _ = s.get("log")?.m(
                    "warning",
                    vec![
                        v("поиск: Википедия недоступна: %s"),
                        s.get("type")?.call(vec![s.get("e")?])?.attr("__name__")?,
                    ],
                )?;
                Ok(Flow::Return(list(vec![])?))
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    s.set("out", list(vec![])?)?;

    for item in s
        .get("sorted")?
        .kw(
            vec![s.get("pages")?.m("values", vec![])?],
            vec![(
                "key",
                s.get("_make__wiki_search_callback_2")?
                    .call(vec![s.captures()?])?,
            )],
        )?
        .items()?
    {
        s.set("page", item?)?;
        s.set(
            "extract",
            {
                let value = s.get("page")?.m("get", vec![v("extract")])?;
                if value.truth()? { value } else { v("") }
            }
            .m("strip", vec![])?,
        )?;

        if (s.get("page")?.m("get", vec![v("title")])?.truth()? && s.get("extract")?.truth()?) {
            let _ = s.get("out")?.m(
                "append",
                vec![dict(vec![
                    (v("title"), s.get("page")?.at(v("title"))?),
                    (
                        v("text"),
                        s.get("extract")?.at(slice(none(), v(600i64), none())?)?,
                    ),
                ])?],
            )?;
        }
    }
    Ok(Flow::Return(s.get("out")?))
}

// Справка для модели: mwmbl-поиск, DuckDuckGo, лента новостей и Википедия тянутся параллельно.
async fn handle_web_search(s: Scope, io: Events) -> Body {
    s.set("tasks", {
        let source = tuple(vec![
            s.get("_mwmbl_search")?
                .call(vec![s.get("query")?, s.get("limit")?])?,
            s.get("_ddg_search")?
                .call(vec![s.get("query")?, s.get("limit")?])?,
            s.get("_news_search")?.call(vec![s.get("query")?])?,
            s.get("_wiki_search")?.call(vec![s.get("query")?])?,
        ])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("fetch", item?)?;
            out.m(
                "append",
                vec![s.get("asyncio")?.m("create_task", vec![s.get("fetch")?])?],
            )?;
        }
        out
    })?;

    match ({
        let pending: Body = async {
            // Keep completed sources even if one of the four providers hangs.
            let _ = io
                .wait(s.get("asyncio")?.attr("wait")?.kw(
                    vec![s.get("tasks")?],
                    vec![("timeout", s.get("_SEARCH_BUDGET")?)],
                )?)
                .await?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match async {
            for item in s.get("tasks")?.items()? {
                s.set("task", item?)?;
                if !(s.get("task")?.m("done", vec![])?.truth()?) {
                    let _ = s.get("task")?.m("cancel", vec![])?;
                }
            }
            s.set(
                "results",
                io.wait(s.get("asyncio")?.attr("gather")?.kw(
                    {
                        let mut args = Vec::new();
                        for item in s.get("tasks")?.items()? {
                            args.push(item?);
                        }
                        args
                    },
                    vec![("return_exceptions", v(true))],
                )?)
                .await?,
            )?;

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
    {
        let [part0, part1, part2, part3] = {
            let source = s.get("results")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("x", item?)?;
                out.m(
                    "append",
                    vec![{
                        if s.get("isinstance")?
                            .call(vec![s.get("x")?, s.get("BaseException")?])?
                            .truth()?
                        {
                            none()
                        } else {
                            s.get("x")?
                        }
                    }],
                )?;
            }
            out
        }
        .unpack()?;
        s.set("mwmbl", part0)?;
        s.set("ddg", part1)?;
        s.set("news", part2)?;
        s.set("wiki", part3)?;
    }
    s.set("blocks", list(vec![])?)?;

    for item in tuple(vec![
        tuple(vec![v("mwmbl"), s.get("mwmbl")?])?,
        tuple(vec![v("DuckDuckGo"), s.get("ddg")?])?,
    ])?
    .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("src", part0)?;
            s.set("items", part1)?;
        }
        if s.get("items")?.truth()? {
            s.set(
                "lines",
                list(vec![combine(vec![
                    v("Поиск "),
                    format_field(s.get("src")?, "", v(""))?,
                    v(" по запросу «"),
                    format_field(s.get("query")?, "", v(""))?,
                    v("» (используй в ответе, называй источники):"),
                ])?])?,
            )?;

            for item in s
                .get("enumerate")?
                .call(vec![s.get("items")?, v(1i64)])?
                .items()?
            {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("i", part0)?;
                    {
                        let [part0, part1, part2] = part1.unpack()?;
                        s.set("title", part0)?;
                        s.set("domain", part1)?;
                        s.set("snip", part2)?;
                    }
                }
                let _ = s.get("lines")?.m(
                    "append",
                    vec![combine(vec![
                        format_field(s.get("i")?, "", v(""))?,
                        v(") "),
                        format_field(s.get("title")?, "", v(""))?,
                        v(" — "),
                        format_field(s.get("domain")?, "", v(""))?,
                        v(": "),
                        format_field(s.get("snip")?, "", v(""))?,
                    ])?],
                )?;
            }
            let _ = s
                .get("blocks")?
                .m("append", vec![v("\n").m("join", vec![s.get("lines")?])?])?;
        }
    }
    if s.get("news")?.truth()? {
        let _ = s.get("blocks")?.m("append", vec![s.get("news")?])?;
    }
    if s.get("wiki")?.truth()? {
        s.set(
            "lines",
            list(vec![combine(vec![
                v("Справка Википедии по запросу «"),
                format_field(s.get("query")?, "", v(""))?,
                v("» (используй в ответе):"),
            ])?])?,
        )?;

        s.set(
            "lines",
            op(
                "iadd",
                vec![s.get("lines")?, {
                    let source = s.get("enumerate")?.call(vec![s.get("wiki")?, v(1i64)])?;
                    let s = s.child()?;
                    let out = list(vec![])?;
                    for item in source.items()? {
                        {
                            let [part0, part1] = item?.unpack()?;
                            s.set("i", part0)?;
                            s.set("p", part1)?;
                        }
                        out.m(
                            "append",
                            vec![combine(vec![
                                format_field(s.get("i")?, "", v(""))?,
                                v(") "),
                                format_field(s.get("p")?.at(v("title"))?, "", v(""))?,
                                v(": "),
                                format_field(s.get("p")?.at(v("text"))?, "", v(""))?,
                            ])?],
                        )?;
                    }
                    out
                }],
            )?,
        )?;

        let _ = s
            .get("blocks")?
            .m("append", vec![v("\n").m("join", vec![s.get("lines")?])?])?;
    }
    return Ok(Flow::Return({
        if s.get("blocks")?.truth()? {
            v("\n\n").m("join", vec![s.get("blocks")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_is_weather_query(s: Scope) -> Body {
    if !(s
        .get("_WEATHER_RE")?
        .m("search", vec![s.get("text")?])?
        .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return({
        let value = s.get("bool")?.call(vec![s.get("re")?.m(
            "search",
            vec![v("погод"), s.get("text")?, s.get("re")?.attr("I")?],
        )?])?;
        if value.truth()? {
            value
        } else {
            v(!(s.get("re")?.m("search",vec![v("духовк|кипен|температура тела|температуру тела|температура воды|градус\\w* (?:цельсия|фаренгейта|алкогол)|в угле|треугольник|процессор|видеокарт"),s.get("text")?,s.get("re")?.attr("I")?])?.truth()?))
        }
    }));
    Ok(Flow::Next)
}

// Короткая справка из интернета под вопрос, либо None.
async fn handle_context_for(s: Scope, io: Events) -> Body {
    if (!(s.get("text")?.truth()?)
        || s.get("_FORBID_WEB")?
            .m("search", vec![s.get("text")?])?
            .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    match (match async{{
let [part0,part1]=s.get("_search_plan")?.call(vec![s.get("text")?])?.unpack()?;s.set("need", part0)?;
s.set("query", part1)?;

}
if (s.get("need")?.truth()? && s.get("explicit_search")?.call(vec![s.get("text")?])?.truth()?){
return Ok(Flow::Return({
if s.get("query")?.truth()? { io.wait(s.get("_web_search")?.call(vec![s.get("query")?])?).await? } else { s.get("_NO_TOPIC")? }
}));

}
if s.get("_HOROSCOPE_RE")?.m("search",vec![s.get("text")?])?.truth()?{
s.set("sign", s.get("zodiac_sign")?.call(vec![s.get("text")?])?)?;

if s.get("sign")?.truth()?{
s.set("horo", io.wait(s.get("horoscope_context")?.call(vec![s.get("sign")?])?).await?)?;

if s.get("horo")?.truth()?{
if s.get("horoscope_future")?.call(vec![s.get("text")?])?.truth()?{
return Ok(Flow::Return(op("add",vec![s.get("horo")?,s.get("_HOROSCOPE_FUTURE_NOTE")?])?));

}
return Ok(Flow::Return(s.get("horo")?));

}
return Ok(Flow::Return(io.wait(s.get("_web_search")?.call(vec![combine(vec![v("гороскоп для "),format_field(s.get("sign")?.at(v(0i64))?,"",v(""))?,v(" на сегодня")])?])?).await?));

}
return Ok(Flow::Return(v("Пользователь просит гороскоп, но не назвал знак зодиака. Коротко спроси, какой у него знак.")));

}
if s.get("is_weather_query")?.call(vec![s.get("text")?])?.truth()?{
return Ok(Flow::Return(io.wait(s.get("_weather")?.call(vec![s.get("text")?])?).await?));

}
if s.get("_CURRENCY_RE")?.m("search",vec![s.get("text")?])?.truth()?{
return Ok(Flow::Return(io.wait(s.get("_currency")?.call(vec![s.get("text")?])?).await?));

}
if s.get("need")?.truth()?{
return Ok(Flow::Return({
if s.get("query")?.truth()? { io.wait(s.get("_web_search")?.call(vec![s.get("query")?])?).await? } else { s.get("_NO_TOPIC")? }
}));

}
if s.get("_NEWS_RE")?.m("search",vec![s.get("text")?])?.truth()?{
return Ok(Flow::Return(io.wait(s.get("_news")?.call(vec![s.get("text")?])?).await?));

}
Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,s.get("Exception")?)=>{s.set("e",exception(&failure))?;(||->Body{let _ = s.get("log")?.m("warning",vec![v("webtools: %s"),s.get("type")?.call(vec![s.get("e")?])?.attr("__name__")?])?;
Ok(Flow::Next)})()},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}
    Ok(Flow::Return(none()))
}
