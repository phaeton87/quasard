use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "torrmon._title" => finish(handle_title(s)),
        "torrmon._number" => finish(handle_number(s)),
        "torrmon._cinema" => finish(handle_cinema(s)),
        "torrmon._particles" => finish(handle_particles(s)),
        "torrmon.parse" => finish(handle_parse(s)),
        "torrmon.request" => task(io.clone(), handle_request(s, io)),
        "torrmon._reply" => finish(handle_reply(s)),
        "torrmon.dialogue" => task(io.clone(), handle_dialogue(s, io)),
        "torrmon.shared" => task(io.clone(), handle_shared(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_title(s: Scope) -> Body {
    s.set(
        "title",
        {
            let value = s.get("value")?;
            if value.truth()? { value } else { v("") }
        }
        .m("strip", vec![v(" «»")])?,
    )?;

    return Ok(Flow::Return(
        dict(vec![(v("клиники"), v("Клиника"))])?
            .m("get", vec![s.get("title")?, s.get("title")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_number(s: Scope) -> Body {
    s.set(
        "single_number",
        s.import("emby_commands", 1, "single_number")?,
    )?;
    return Ok(Flow::Return(
        s.get("single_number")?.call(vec![s.get("words")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_cinema(s: Scope) -> Body {
    if s.get("_commands")?.truth()? {
        if s.bind(
            "match",
            s.get("_commands")?.m("lookup", vec![s.get("text")?])?,
        )?
        .truth()?
        {
            return Ok(Flow::Return(s.get("match")?));
        }
    } else {
        for item in s.get("_VERSION_COMMANDS")?.m("items", vec![])?.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("intent", part0)?;
                s.set("pattern", part1)?;
            }
            if s.bind(
                "m",
                s.get("re")?
                    .m("fullmatch", vec![s.get("pattern")?, s.get("text")?])?,
            )?
            .truth()?
            {
                return Ok(Flow::Return(tuple(vec![s.get("intent")?, {
                    if s.get("m")?.m("groups", vec![])?.truth()? {
                        s.get("m")?.at(v(1i64))?
                    } else {
                        v("")
                    }
                }])?));
            }
        }
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("какие (?:еще )?озвучки (?:есть|доступны) (?:у|для) этой серии"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("episode-audio"), v("")])?));
    }
    if s.bind("m", s.get("re")?.m("fullmatch",vec![v("(?:включи|поставь) эту серию (?:в (?:озвучке )?|с озвучкой )([а-яa-z0-9 .-]{1,45})"),s.get("text")?])?)?.truth()?{
return Ok(Flow::Return(tuple(vec![v("play-audio"),s.get("m")?.at(v(1i64))?])?));

}
    if s.bind("m", s.get("re")?.m("fullmatch",vec![v("какие серии (?:уже )?(?:есть|доступны) (?:в (?:озвучке )?|с озвучкой )([а-яa-z0-9 .-]{1,45})"),s.get("text")?])?)?.truth()?{
return Ok(Flow::Return(tuple(vec![v("episodes-in"),s.get("m")?.at(v(1i64))?])?));

}
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(?:скачай|загрузи) (?:мне )?(?:недостающие|пропущенные) серии этого сезона"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("repair-season"), v("")])?));
    }
    if s.bind("m", s.get("re")?.m("fullmatch",vec![v("если до завтра не будет (?:озвучки )?([а-яa-z0-9 .-]{1,45}?),? (?:то )?(?:скачай|загрузи) (?:в озвучке )?([а-яa-z0-9 .-]{1,45})"),s.get("text")?])?)?.truth()?{
return Ok(Flow::Return(tuple(vec![v("fallback-audio"),s.get("json")?.attr("dumps")?.kw(vec![s.get("list")?.call(vec![s.get("m")?.m("groups",vec![])?])?],vec![("ensure_ascii",v(false))])?])?));

}
    if s.get("re")?
        .m(
            "fullmatch",
            vec![v("какие сериалы я (?:сейчас )?жду"), s.get("text")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("waiting"), v("")])?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("что (?:нового )?появилось (?:с|после) (?:моего )?последнего просмотра"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("since-view"), v("")])?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("почему (?:была )?выбрана (?:именно )?эта раздача"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("why-release"), v("")])?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(?:включи|поставь) следующую серию (?:с той же озвучкой|в той же озвучке)"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("next-same"), v("")])?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(?:больше не предлагай|не предлагай больше) эту озвучку для этого сериала"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("ignore-audio"), v("")])?));
    }
    if s.get("re")?.m("fullmatch",vec![v("что (?:у меня )?(?:сегодня вышло|вышло сегодня)(?: из моих сериалов)?,? и (?:уже )?можно (?:уже )?(?:смотреть|посмотреть)"),s.get("text")?])?.truth()?{
return Ok(Flow::Return(tuple(vec![v("ready-today"),v("")])?));

}
    if s.get("re")?.m("fullmatch",vec![v("какие сериалы я (?:начал[аи]?|смотрел[аи]?),? (?:и|но) (?:еще )?не досмотрел[аи]?"),s.get("text")?])?.truth()?{
return Ok(Flow::Return(tuple(vec![v("unfinished"),v("")])?));

}
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:почему нет|где) следующ(?:ей серии|ая серия)(?: (?:сериала )?(.{1,100}))?"),
                s.get("text")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(tuple(vec![
            v("missing"),
            s.get("_title")?.call(vec![s.get("m")?.at(v(1i64))?])?,
        ])?));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:найди|поищи) (?:этот сериал|сериал (.{1,100})) в другой озвучке"),
                s.get("text")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(tuple(vec![
            v("other-audio"),
            s.get("_title")?.call(vec![s.get("m")?.at(v(1i64))?])?,
        ])?));
    }
    if s.bind("m", s.get("re")?.m("fullmatch",vec![v("какие (?:еще )?озвучки (?:есть|доступны)(?: (?:у|для) (?:сериала )?(.{1,100}))?"),s.get("text")?])?)?.truth()?{
return Ok(Flow::Return(tuple(vec![v("other-audio"),s.get("_title")?.call(vec![s.get("m")?.at(v(1i64))?])?])?));

}
    if s.bind("m", s.get("re")?.m("fullmatch",vec![v("напомни (?:мне )?(вечером|сегодня вечером|завтра|на выходных) посмотреть последнюю серию(?: (?:сериала )?(.{1,100}))?"),s.get("text")?])?)?.truth()?{
s.set("when", dict(vec![(v("завтра"),v("tomorrow")),(v("на выходных"),v("weekend"))])?.m("get",vec![s.get("m")?.at(v(1i64))?,v("evening")])?)?;

return Ok(Flow::Return(tuple(vec![v("later-series"),op("add",vec![op("add",vec![s.get("when")?,v(":")])?,s.get("_title")?.call(vec![s.get("m")?.at(v(2i64))?])?])?])?));

}
    if s.bind("m", s.get("re")?.m("fullmatch",vec![v("что (?:я могу|можно) посмотреть за (полчаса|пол часа|час|[а-я0-9 ]{1,30} минут(?:у|ы)?)"),s.get("text")?])?)?.truth()?{
s.set("words", s.get("m")?.at(v(1i64))?)?;

s.set("minutes", {
if set(vec![v("полчаса"),v("пол часа")])?.has(s.get("words")?)? { v(30i64) } else { {
if op("eq",vec![s.get("words")?,v("час")])?.truth()? { v(60i64) } else { s.get("_number")?.call(vec![s.get("words")?.m("rsplit",vec![v(" "),v(1i64)])?.at(v(0i64))?])? }
} }
})?;

if (s.get("minutes")?.truth()? && {
let left=v(1i64);let right=s.get("minutes")?;if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=v(360i64);if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
}.truth()?){
return Ok(Flow::Return(tuple(vec![v("fits"),s.get("str")?.call(vec![s.get("minutes")?])?])?));

}

}
    if s.bind("m", s.get("re")?.m("fullmatch",vec![v("(?:скачай|загрузи) (?:мне )?([а-я0-9 ]{1,30}?) серию ([а-я0-9 ]{1,30}?) сезона(?: (?!в озвучке )(?:сериала )?(.{1,80}?))?(?: в озвучке ([а-яa-z0-9 .-]{1,32}))?,? и (?:сообщи|скажи|уведоми),? когда (?:она )?(?:будет готова|можно (?:будет )?смотреть)"),s.get("text")?])?)?.truth()?{
{
let [part0,part1]=tuple(vec![s.get("_number")?.call(vec![s.get("m")?.at(v(1i64))?])?,s.get("_number")?.call(vec![s.get("m")?.at(v(2i64))?])?])?.unpack()?;s.set("episode", part0)?;
s.set("season", part1)?;

}
if (s.get("season")?.is(none()) || s.get("episode")?.is(none())){
return Ok(Flow::Return(tuple(vec![v("clarify"),v("Уточните один номер сезона и одну серию. Подписку не создала.")])?));

}
if (s.get("season")?.truth()? && s.get("episode")?.truth()?){
s.set("audio", {
let value=s.get("m")?.at(v(4i64))?;if value.truth()? {value} else { v("") }
}.m("strip",vec![])?)?;

s.set("audio", dict(vec![(v("лостфильм"),v("LostFilm")),(v("лостфилм"),v("LostFilm")),(v("ти ви шоус"),v("TVShows")),(v("тивишоус"),v("TVShows")),(v("резка"),v("HDRezka")),(v("кубик в кубе"),v("Кубик в Кубе")),(v("ред хед саунд"),v("Red Head Sound"))])?.m("get",vec![s.get("audio")?,s.get("audio")?])?)?;

s.set("term", s.get("json")?.attr("dumps")?.kw(vec![list(vec![s.get("season")?,s.get("episode")?,s.get("_title")?.call(vec![s.get("m")?.at(v(3i64))?])?,s.get("audio")?])?],vec![("ensure_ascii",v(false))])?)?;

if op("le",vec![s.get("len")?.call(vec![s.get("term")?])?,v(150i64)])?.truth()?{
return Ok(Flow::Return(tuple(vec![v("episode-wait"),s.get("term")?])?));

}

}

}
    Ok(Flow::Next)
}

// Частицы «-ка»/«же» и «пожалуйста» не часть запроса TorrMon.
//
// «же» снимается только после глагола или вопросительного слова, чтобы не
// ломать смысловые «той же озвучкой», «так же».
fn handle_particles(s: Scope) -> Body {
    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![v("\\b([а-яё]{2,})-ка\\b"), v("\\1"), s.get("text")?],
        )?,
    )?;

    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\s*[,;]?\\s*пожалуйста\\b[,;]?\\s*"),
                v(" "),
                s.get("text")?,
            ],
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
                        op("add", vec![v("\\b("), s.get("_PARTICLE_WORD")?])?,
                        v(")\\s+же\\b\\s*"),
                    ],
                )?,
                v("\\1 "),
                s.get("text")?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(
        v(" ").m("join", vec![s.get("text")?.m("split", vec![])?])?,
    ));
    Ok(Flow::Next)
}

fn handle_parse(s: Scope) -> Body {
    s.set(
        "text",
        v(" ").m(
            "join",
            vec![
                s.get("text")?
                    .m("casefold", vec![])?
                    .m("replace", vec![v("ё"), v("е")])?
                    .m("strip", vec![v(" !?.")])?
                    .m("split", vec![])?,
            ],
        )?,
    )?;

    s.set("text", s.get("_particles")?.call(vec![s.get("text")?])?)?;

    s.set("named", v(false))?;

    if s.bind(
        "m",
        s.get("re")?.m(
            "match",
            vec![
                v("^(?:torrmon|торр?мон\\w*)\\s*[,:!\\-]?\\s*"),
                s.get("text")?,
            ],
        )?,
    )?
    .truth()?
    {
        s.set(
            "text",
            s.get("text")?
                .at(slice(s.get("m")?.m("end", vec![])?, none(), none())?)?
                .m("strip", vec![])?,
        )?;

        s.set("named", v(true))?;
    }
    if (s.get("named")?.truth()?
        && s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("что (?:нового|новенького)(?: (?:есть|появилось|вышло))?"),
                    s.get("text")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(tuple(vec![v("since-view"), v("")])?));
    }
    if s.bind("intent", s.get("_cinema")?.call(vec![s.get("text")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(s.get("intent")?));
    }
    if s.get("re")?.m("fullmatch",vec![v("(?:включи|поставь) следующую серию,? и выключи (?:телевизор|тв) после (?:нее|серии|просмотра)"),s.get("text")?])?.truth()?{
return Ok(Flow::Return(tuple(vec![v("next-after"),v("")])?));

}
    if s.bind("m", s.get("re")?.m("fullmatch",vec![v("(?:скачай|загрузи) (?:мне )?фильм(?: (.{1,105}?))?,? и (?:сообщи|скажи|уведоми),? когда (?:его )?можно (?:будет )?смотреть"),s.get("text")?])?)?.truth()?{
return Ok(Flow::Return(tuple(vec![v("movie-wait"),{
let value=s.get("m")?.at(v(1i64))?;if value.truth()? {value} else { v("") }
}.m("strip",vec![v(" «»")])?])?));

}
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:скачай|загрузи) (?:мне )?последний сезон (?:сериала )?(.{1,110})"),
                s.get("text")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(tuple(vec![
            v("latest"),
            s.get("_title")?.call(vec![s.get("m")?.at(v(1i64))?])?,
        ])?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(?:найди|поищи) этот фильм в (?:хорошем|лучшем) качестве"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("better"), v("")])?));
    }
    if s.get("re")?.m("fullmatch",vec![v("что (?:(?:нового|новенького) )?(?:(?:сегодня )?вышло(?: сегодня)?) (?:из|в) моих сериал(?:ов|ах)"),s.get("text")?])?.truth()?{
return Ok(Flow::Return(tuple(vec![v("today"),v("")])?));

}
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(?:покажи|включи) то,? что (?:только что|недавно) скачалось"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("last"), v("")])?));
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("поменяй озвучку на (?:дорожку )?(?:номер )?([а-яa-z0-9 .-]{1,45})"),
                s.get("text")?,
            ],
        )?,
    )?
    .truth()?
    {
        s.set(
            "number",
            s.get("_number")?.call(vec![
                s.get("m")?
                    .at(v(1i64))?
                    .m("removesuffix", vec![v(" дорожку")])?,
            ])?,
        )?;

        if s.get("number")?.is(none()) {
            return Ok(Flow::Return(tuple(vec![
                v("clarify"),
                v("Уточните один номер дорожки."),
            ])?));
        }
        return Ok(Flow::Return(tuple(vec![v("audio"), {
            if s.get("number")?.truth()? {
                s.get("str")?.call(vec![s.get("number")?])?
            } else {
                s.get("m")?.at(v(1i64))?
            }
        }])?));
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("выключи (?:телевизор|тв) после (?:этой серии|этого фильма|просмотра)"),
                s.get("text")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![v("after"), v("")])?));
    }
    Ok(Flow::Return(none()))
}

async fn handle_request(s: Scope, io: Events) -> Body {
    s.set(
        "transport",
        s.get("httpx")?
            .attr("AsyncHTTPTransport")?
            .kw(vec![], vec![("uds", s.get("socket_path")?)])?,
    )?;

    match (match async {
        {
            let manager = s.get("httpx")?.attr("AsyncClient")?.kw(
                vec![],
                vec![("transport", s.get("transport")?), ("timeout", v(56i64))],
            )?;
            let entered = io.wait(manager.m("__aenter__", vec![])?).await?;
            let pending: Body = async {
                s.set("client", entered)?;
                s.set(
                    "payload",
                    dict(vec![
                        (v("intent"), s.get("intent")?),
                        (v("term"), s.get("term")?),
                    ])?,
                )?;

                if (s.get("_VERSION_COMMANDS")?.has(s.get("intent")?)?
                    || tuple(vec![v("other-audio"), v("episode-audio"), v("voice-reply")])?
                        .has(s.get("intent")?)?)
                {
                    s.set(
                        "payload",
                        dict(vec![
                            (v("intent"), v("voice35")),
                            (
                                v("term"),
                                s.get("json")?.attr("dumps")?.kw(
                                    vec![list(vec![s.get("intent")?, s.get("term")?])?],
                                    vec![("ensure_ascii", v(false))],
                                )?,
                            ),
                        ])?,
                    )?;
                }
                s.set(
                    "response",
                    io.wait(s.get("client")?.attr("post")?.kw(
                        vec![v("http://localhost/TV/Voice")],
                        vec![("json", s.get("payload")?)],
                    )?)
                    .await?,
                )?;

                let _ = s.get("response")?.m("raise_for_status", vec![])?;
                s.set(
                    "result",
                    s.get("response")?.m("json", vec![])?.at(v("message"))?,
                )?;

                if (op("eq", vec![s.get("result")?, v("Неизвестная команда")])?.truth()?
                    && tuple(vec![v("other-audio"), v("episode-audio")])?.has(s.get("intent")?)?)
                {
                    s.set(
                        "response",
                        io.wait(s.get("client")?.attr("post")?.kw(
                            vec![v("http://localhost/TV/Voice")],
                            vec![(
                                "json",
                                dict(vec![
                                    (v("intent"), s.get("intent")?),
                                    (v("term"), s.get("term")?),
                                ])?,
                            )],
                        )?)
                        .await?,
                    )?;

                    let _ = s.get("response")?.m("raise_for_status", vec![])?;
                    s.set(
                        "result",
                        s.get("response")?.m("json", vec![])?.at(v("message"))?,
                    )?;
                }
                if s.get("isinstance")?
                    .call(vec![s.get("result")?, s.get("dict")?])?
                    .truth()?
                {
                    s.set(
                        "answer",
                        s.get("Answer")?
                            .call(vec![s.get("result")?.at(v("message"))?])?,
                    )?;

                    {
                        let [part0, part1] = tuple(vec![
                            s.get("result")?.at(v("ticket"))?,
                            s.get("result")?.at(v("mode"))?,
                        ])?
                        .unpack()?;
                        {
                            let value = part0;
                            s.get("answer")?.field("ticket", value)?;
                        }
                        {
                            let value = part1;
                            s.get("answer")?.field("mode", value)?;
                        }
                    }
                    return Ok(Flow::Return(s.get("answer")?));
                }
                return Ok(Flow::Return(s.get("result")?));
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
                    s.get("KeyError")?,
                    s.get("ValueError")?,
                ])?,
            ) =>
        {
            (|| -> Body {
                return Ok(Flow::Return(v(
                    "Нет ответа от TorrMon. Проверьте подключение в настройках.",
                )));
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

fn handle_reply(s: Scope) -> Body {
    {
        let [part0, part1, part2, part3] = s.get("offer")?.unpack()?;
        s.set("_", part0)?;
        s.set("_", part1)?;
        s.set("token", part2)?;
        s.set("mode", part3)?;
    }
    s.set(
        "clean",
        v(" ").m(
            "join",
            vec![
                s.get("text")?
                    .m("casefold", vec![])?
                    .m("replace", vec![v("ё"), v("е")])?
                    .m("strip", vec![v(" !.")])?
                    .m("split", vec![])?,
            ],
        )?,
    )?;

    s.set("clean", s.get("_particles")?.call(vec![s.get("clean")?])?)?;

    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("нет|отмена|отмени|не надо|не скачивай|не включай"),
                s.get("clean")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(tuple(vec![
            v("clarify"),
            v("Хорошо, ничего не меняю."),
        ])?));
    }
    if (op("eq", vec![s.get("mode")?, v("confirm")])?.truth()?
        && s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("да|подтверждаю|да подтверждаю|да, подтверждаю|подтверди"),
                    s.get("clean")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(tuple(vec![
            v("voice-reply"),
            s.get("json")?.m(
                "dumps",
                vec![list(vec![s.get("token")?, v("confirm"), v(0i64)])?],
            )?,
        ])?));
    }
    if op("eq", vec![s.get("mode")?, v("choose")])?.truth()? {
        s.set("match", s.get("re")?.m("fullmatch",vec![v("(?:(скачай|загрузи|включи|выбери) )?(?:(?:номер|вариант) )?([а-я0-9 ]{1,30}?)(?: из (?:них|названных))?(?: версию| озвучку| вариант)?"),s.get("clean")?])?)?;

        if s.get("match")?.truth()? {
            s.set("number", {
                if set(vec![v("последнюю"), v("последний")])?.has(s.get("match")?.at(v(2i64))?)?
                {
                    op("neg", vec![v(1i64)])?
                } else {
                    s.get("_number")?.call(vec![s.get("match")?.at(v(2i64))?])?
                }
            })?;

            if s.get("number")?.is(none()) {
                return Ok(Flow::Return(tuple(vec![
                    v("clarify"),
                    v("Уточните один номер версии. Повторите запрос списка."),
                ])?));
            }
            if s.get("number")?.truth()? {
                s.set(
                    "action",
                    dict(vec![
                        (v("скачай"), v("download")),
                        (v("загрузи"), v("download")),
                        (v("включи"), v("play")),
                    ])?
                    .m("get", vec![s.get("match")?.at(v(1i64))?, v("choose")])?,
                )?;

                return Ok(Flow::Return(tuple(vec![
                    v("voice-reply"),
                    s.get("json")?.m(
                        "dumps",
                        vec![list(vec![
                            s.get("token")?,
                            s.get("action")?,
                            s.get("number")?,
                        ])?],
                    )?,
                ])?));
            }
        }
    }
    Ok(Flow::Next)
}

async fn handle_dialogue(s: Scope, io: Events) -> Body {
    s.set("now", s.get("time")?.m("monotonic", vec![])?)?;

    s.set("key", s.get("str")?.call(vec![s.get("device")?])?)?;

    for item in tuple(vec![s.get("_subjects")?, s.get("_offers")?])?.items()? {
        s.set("cache", item?)?;
        for item in s.get("list")?.call(vec![s.get("cache")?])?.items()? {
            s.set("k", item?)?;
            if op(
                "le",
                vec![s.get("cache")?.at(s.get("k")?)?.at(v(0i64))?, s.get("now")?],
            )?
            .truth()?
            {
                s.get("cache")?.remove(s.get("k")?)?;
            }
        }
    }
    s.set(
        "offer",
        s.get("_offers")?.m("pop", vec![s.get("key")?, none()])?,
    )?;

    s.set("intent", s.get("parse")?.call(vec![s.get("text")?])?)?;

    if (!(s.get("intent")?.truth()?)
        && s.get("offer")?.truth()?
        && op("eq", vec![s.get("offer")?.at(v(1i64))?, s.get("dialog")?])?.truth()?)
    {
        s.set(
            "intent",
            s.get("_reply")?
                .call(vec![s.get("offer")?, s.get("text")?])?,
        )?;
    }
    if (!(s.get("intent")?.truth()?) && s.get("_subjects")?.has(s.get("key")?)?) {
        s.set("term", s.get("_subjects")?.at(s.get("key")?)?.at(v(1i64))?)?;

        s.set(
            "clean",
            v(" ").m(
                "join",
                vec![
                    s.get("text")?
                        .m("lower", vec![])?
                        .m("replace", vec![v("ё"), v("е")])?
                        .m("strip", vec![v(" !?.")])?
                        .m("split", vec![])?,
                ],
            )?,
        )?;

        if s.get("re")?
            .m(
                "fullmatch",
                vec![
                    v("(?:а )?сколько (?:там |в нем |в этом сезоне )?серий"),
                    s.get("clean")?,
                ],
            )?
            .truth()?
        {
            s.set("intent", tuple(vec![v("count"), s.get("term")?])?)?;
        } else {
            if s.get("re")?
                .m(
                    "fullmatch",
                    vec![
                        v("(?:включи|поставь) (?:мне )?первую(?: серию)?"),
                        s.get("clean")?,
                    ],
                )?
                .truth()?
            {
                s.set("intent", tuple(vec![v("first"), s.get("term")?])?)?;
            }
        }
    }
    if !(s.get("intent")?.truth()?) {
        let _ = s.get("_subjects")?.m("pop", vec![s.get("key")?, none()])?;
        return Ok(Flow::Return(none()));
    }
    if !tuple(vec![v("first"), v("count")])?.has(s.get("intent")?.at(v(0i64))?)? {
        let _ = s.get("_subjects")?.m("pop", vec![s.get("key")?, none()])?;
    }
    if op("eq", vec![s.get("intent")?.at(v(0i64))?, v("clarify")])?.truth()? {
        return Ok(Flow::Return(s.get("intent")?.at(v(1i64))?));
    }
    s.set(
        "answer",
        io.wait(s.get("request")?.call({
            let mut args = Vec::new();
            for item in s.get("intent")?.items()? {
                args.push(item?);
            }
            args
        })?)
        .await?,
    )?;

    if (s
        .get("isinstance")?
        .call(vec![s.get("answer")?, s.get("Answer")?])?
        .truth()?
        && s.get("answer")?.attr("ticket")?.truth()?
        && tuple(vec![v("choose"), v("confirm")])?.has(s.get("answer")?.attr("mode")?)?)
    {
        {
            let value = tuple(vec![
                op(
                    "add",
                    vec![s.get("time")?.m("monotonic", vec![])?, v(90i64)],
                )?,
                s.get("dialog")?,
                s.get("answer")?.attr("ticket")?,
                s.get("answer")?.attr("mode")?,
            ])?;
            s.get("_offers")?.put(s.get("key")?, value)?;
        }
    }
    if (op("eq", vec![s.get("intent")?.at(v(0i64))?, v("latest")])?.truth()?
        && s.get("answer")?
            .m(
                "startswith",
                vec![tuple(vec![
                    v("Добавлен сериал"),
                    v("Этот сезон уже добавлен"),
                    v("Уже добавлено"),
                ])?],
            )?
            .truth()?)
    {
        {
            let value = tuple(vec![
                op(
                    "add",
                    vec![s.get("time")?.m("monotonic", vec![])?, v(300i64)],
                )?,
                s.get("intent")?.at(v(1i64))?,
            ])?;
            s.get("_subjects")?.put(s.get("key")?, value)?;
        }
    }
    Ok(Flow::Return(s.get("answer")?))
}

async fn handle_shared(s: Scope, io: Events) -> Body {
    if (tuple(vec![
        v("pause"),
        v("resume"),
        v("stop"),
        v("next"),
        v("prev"),
    ])?
    .has(s.get("action")?)?
        && op(
            "eq",
            vec![
                s.get("account")?,
                s.get("Path")?
                    .call(vec![v("/opt/kolonka/home/emby-account.json")])?,
            ],
        )?
        .truth()?
        && s.get("Path")?
            .call(vec![s.get("SOCKET")?])?
            .m("is_socket", vec![])?
            .truth()?)
    {
        s.set(
            "result",
            io.wait(s.get("request")?.call(vec![s.get("action")?])?)
                .await?,
        )?;

        if !(s
            .get("result")?
            .m(
                "startswith",
                vec![tuple(vec![
                    v("Нет ответа от TorrMon"),
                    v("Сейчас на Samsung нет видео"),
                ])?],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("result")?));
        }
    }
    Ok(Flow::Next)
}
