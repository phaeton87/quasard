use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    match name {
        "voice_intent._schedule_list" => finish(handle_schedule_list(s)),
        "voice_intent.media_cancel" => finish(handle_media_cancel(s)),
        "voice_intent._conversational" => finish(handle_conversational(s)),
        "voice_intent._device_cancel" => finish(handle_device_cancel(s)),
        "voice_intent.interpret_voice" => finish(handle_interpret_voice(s)),
        "voice_intent.request_body" => finish(handle_request_body(s)),
        "voice_intent._interpret" => finish(handle_interpret(s)),
        "voice_intent.unhandled_device_request" => finish(handle_unhandled_device_request(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_schedule_list(s: Scope) -> Body {
    s.set("phrase", s.get("normal")?.call(vec![s.get("text")?])?)?;

    s.set("q", s.get("re")?.m("fullmatch",vec![v("(?:а )?(?:какие|покажи|прочитай|есть ли|есть)(?: сейчас| у меня| мои| активные| есть){0,4} (таймеры|будильники|напоминания)"),s.get("phrase")?])?)?;

    if s.get("q")?.truth()? {
        if (op("eq", vec![s.get("q")?.at(v(1i64))?, v("таймеры")])?.truth()?
            && s.get("phrase")?.m("split", vec![])?.has(v("активные"))?)
        {
            return Ok(Flow::Return(v("активные таймеры")));
        }
        return Ok(Flow::Return(s.get("q")?.at(v(1i64))?));
    }
    s.set(
        "q",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:а )?что(?: сейчас)?(?: у меня)? с (таймерами|будильниками|напоминаниями)"),
                s.get("phrase")?,
            ],
        )?,
    )?;

    return Ok(Flow::Return({
        if s.get("q")?.truth()? {
            s.get("_LIST_FORMS")?.at(s.get("q")?.at(v(1i64))?)?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

// A whole reply to an offer, never a phrase embedded in dictated text or a title.
fn handle_media_cancel(s: Scope) -> Body {
    // Отказ часто состоит из нескольких реплик без пунктуации в ASR.
    // Разрешаем только полный набор фраз отказа, без произвольного хвоста.
    if s.get("re")?
        .m("search", vec![v("[«»\"]"), s.get("text")?])?
        .truth()?
    {
        return Ok(Flow::Return(v(false)));
    }
    s.set("refusal", v("(?:(?:отмени|останови|закрой) (?:выбор|список) (?:фильма|фильмов|вариантов)|(?:я )?передумала?|отмена|отмени|отбой|забудь|не надо|не нужно|(?:только |давай )?(?:пока )?(?:ничего )?не (?:включай|запускай|воспроизводи)|не надо (?:ничего )?(?:включать|запускать)|не хочу|нет|ничего|ни то ни другое|ни од(?:ну|ин|ного|ной))"))?;

    return Ok(Flow::Return(s.get("bool")?.call(vec![s.get("re")?.m(
        "fullmatch",
        vec![
            combine(vec![
                v("(?:(?:ой|хотя|пожалуйста) )?"),
                format_field(s.get("refusal")?, "", v(""))?,
                v("(?: "),
                format_field(s.get("refusal")?, "", v(""))?,
                v("){0,4}(?: пожалуйста)?"),
            ])?,
            s.get("normal")?.call(vec![s.get("text")?])?,
        ],
    )?])?));
    Ok(Flow::Next)
}

fn handle_conversational(s: Scope) -> Body {
    s.set(
        "t",
        s.get("re")?.attr("sub")?.kw(
            vec![
                v("^(?:слушай|ну|пожалуйста)[ ,]+|[, ]+пожалуйста[.!?]*$"),
                v(""),
                s.get("text")?,
            ],
            vec![("flags", s.get("re")?.attr("I")?)],
        )?,
    )?;

    // «Покажи, пожалуйста, список покупок»: вежливое слово в середине не часть запроса.
    s.set("t", v(" ").m("join",vec![s.get("re")?.m("sub",vec![v("\\s*[,;]?\\s*(?:пожалуйста|будь добр[а]?|будь любезн[а]?)\\b[,;]?\\s*"),v(" "),s.get("t")?])?.m("split",vec![])?])?)?;

    s.set(
        "t",
        s.get("re")?.attr("sub")?.kw(
            vec![v("\\b([а-яё]{2,})-ка\\b"), v("\\1"), s.get("t")?],
            vec![("flags", s.get("re")?.attr("I")?)],
        )?,
    )?;

    s.set(
        "t",
        s.get("re")?
            .m("sub", vec![v("\\bже\\b\\s*"), v(""), s.get("t")?])?
            .m("strip", vec![])?,
    )?;

    s.set("phrase", s.get("normal")?.call(vec![s.get("t")?])?)?;

    if s.get("_SHOPPING_READ")?
        .m("fullmatch", vec![s.get("phrase")?])?
        .truth()?
    {
        return Ok(Flow::Return(v("список покупок")));
    }
    if (s
        .get("re")?
        .m("search", vec![v("[«»\"]"), s.get("t")?])?
        .truth()?
        && !(s
            .get("re")?
            .m(
                "match",
                vec![
                    v("(?:сделай заметку|в заметки|закинь в заметки)\\b"),
                    s.get("t")?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?))
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    for item in s.get("_MUSIC_FORMS")?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("pattern", part0)?;
            s.set("command", part1)?;
        }
        if s.get("re")?
            .m("fullmatch", vec![s.get("pattern")?, s.get("phrase")?])?
            .truth()?
        {
            return Ok(Flow::Return(s.get("command")?));
        }
    }
    if s.get("re")?.m("match",vec![v("^(?:(?:запиши|сохрани|создай) (?:в )?(?:заметк\\w*|идею)|(?:добавь|запиши) (?:дело|в (?:список )?дел))\\b"),s.get("t")?,s.get("re")?.attr("I")?])?.truth()?{
return Ok(Flow::Return(s.get("text")?));

}
    if s.bind(
        "note",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:и |а )?ещ[её] (?:добавь|запиши) в заметки[: ,]+(.+)"),
                s.get("t")?,
                s.get("re")?.attr("I")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(op(
            "add",
            vec![v("запиши в заметки "), s.get("note")?.at(v(1i64))?],
        )?));
    }
    if s.bind(
        "note",
        s.get("re")?.m(
            "fullmatch",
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
                                            vec![v("(?:сделай заметку|в заметки "), s.get("_ADD")?],
                                        )?,
                                        v("|"),
                                    ],
                                )?,
                                s.get("_ADD")?,
                            ],
                        )?,
                        v(" в заметки)[: ,]+(.+)"),
                    ],
                )?,
                s.get("t")?,
                s.get("re")?.attr("I")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(op(
            "add",
            vec![v("запиши в заметки "), s.get("note")?.at(v(1i64))?],
        )?));
    }
    if (s
        .get("_UNCERTAIN")?
        .m("search", vec![s.get("t")?])?
        .truth()?
        || s.get("_SECOND_ACTION")?
            .m("search", vec![s.get("t")?])?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    if s.bind("add", {
        let value = s.get("re")?.m(
            "fullmatch",
            vec![
                combine(vec![
                    v("(?:"),
                    format_field(s.get("_LIST")?, "", v(""))?,
                    v(" "),
                    format_field(s.get("_ADD")?, "", v(""))?,
                    v("|"),
                    format_field(s.get("_ADD")?, "", v(""))?,
                    v(" "),
                    format_field(s.get("_LIST")?, "", v(""))?,
                    v(")[: ,]+(.+)"),
                ])?,
                s.get("t")?,
                s.get("re")?.attr("I")?,
            ],
        )?;
        if value.truth()? {
            value
        } else {
            s.get("re")?.m(
                "fullmatch",
                vec![
                    combine(vec![
                        format_field(s.get("_ADD")?, "", v(""))?,
                        v(" (.+) "),
                        format_field(s.get("_LIST")?, "", v(""))?,
                    ])?,
                    s.get("t")?,
                    s.get("re")?.attr("I")?,
                ],
            )?
        }
    })?
    .truth()?
    {
        return Ok(Flow::Return(op(
            "add",
            vec![v("добавь в список покупок "), s.get("add")?.at(v(1i64))?],
        )?));
    }
    if s.get("_WISH")?.m("match", vec![s.get("t")?])?.truth()? {
        return Ok(Flow::Return(
            s.get("_WISH")?.m("sub", vec![v("нужно "), s.get("t")?])?,
        ));
    }
    if s.bind(
        "reminder",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:не дай (?:мне )?забыть|не забудь (?:мне )?напомнить)(?: мне)?[ ,]+(.+)"),
                s.get("t")?,
                s.get("re")?.attr("I")?,
            ],
        )?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(op(
            "add",
            vec![v("напомни "), s.get("reminder")?.at(v(1i64))?],
        )?));
    }
    if s.bind(
        "future",
        s.get("_FUTURE_TASK")?.m("fullmatch", vec![s.get("t")?])?,
    )?
    .truth()?
    {
        s.set(
            "verb",
            s.get("_FUTURE")?.at(s
                .get("future")?
                .at(v(1i64))?
                .m("lower", vec![])?
                .m("replace", vec![v("ё"), v("е")])?)?,
        )?;

        // Keep «поставишь фильм на паузу» out of the generic title rewrite below.
        if (op("eq", vec![s.get("verb")?, v("поставь")])?.truth()?
            && s.get("re")?
                .m(
                    "match",
                    vec![
                        v("(?:(?:фильм|видео) на паузу|на паузу (?:фильм|видео))\\b"),
                        s.get("normal")?.call(vec![s.get("future")?.at(v(2i64))?])?,
                    ],
                )?
                .truth()?)
        {
            // «Поставишь фильм на паузу?» is a direct polite request. Do not
            // generalize this to questions about titles or uncertain commands.
            if s.get("re")?
                .m(
                    "fullmatch",
                    vec![
                        v("фильм на паузу[.!?]?"),
                        s.get("future")?.at(v(2i64))?,
                        s.get("re")?.attr("I")?,
                    ],
                )?
                .truth()?
            {
                return Ok(Flow::Return(v("поставь фильм на паузу")));
            }
            return Ok(Flow::Return(op(
                "add",
                vec![
                    op("add", vec![s.get("verb")?, v(" ")])?,
                    s.get("future")?.at(v(2i64))?,
                ],
            )?));
        }
        if (tuple(vec![v("напомни"), v("разбуди"), v("засеки")])?.has(s.get("verb")?)?
            || s.get("re")?
                .m(
                    "match",
                    vec![
                        v("(?:таймер|будильник|напоминание)\\b"),
                        s.get("future")?.at(v(2i64))?,
                        s.get("re")?.attr("I")?,
                    ],
                )?
                .truth()?)
        {
            return Ok(Flow::Return(op(
                "add",
                vec![
                    op("add", vec![s.get("verb")?, v(" ")])?,
                    s.get("future")?.at(v(2i64))?,
                ],
            )?));
        }
    }
    if s.get("re")?.m("search",vec![v("\\b(?:завтра|послезавтра|позже|через|сначала|потом|затем|не|нет|только|можешь|попрошу)\\b"),s.get("phrase")?])?.truth()?{
return Ok(Flow::Return(s.get("text")?));

}
    if s.bind("play", s.get("re")?.m("fullmatch",vec![v("(?:а )?(?:ты )?(?:вруби|врубишь|включишь|поставишь|запустишь)(?: мне| нам)? (кино|фильм|сериал|песню|трек|альбом|музыку) (.+)"),s.get("t")?,s.get("re")?.attr("I")?])?)?.truth()?{
s.set("kind", {
if op("eq",vec![s.get("play")?.at(v(1i64))?.m("lower",vec![])?,v("кино")])?.truth()? { v("фильм") } else { s.get("play")?.at(v(1i64))?.m("lower",vec![])? }
})?;

return Ok(Flow::Return(combine(vec![v("включи "),format_field(s.get("kind")?,"",v(""))?,v(" "),format_field(s.get("play")?.at(v(2i64))?,"",v(""))?])?));

}
    Ok(Flow::Return(s.get("text")?))
}

fn handle_device_cancel(s: Scope) -> Body {
    s.set(
        "suffix",
        s.get("_DEVICE_CANCEL")?
            .m("search", vec![s.get("phrase")?])?,
    )?;

    if !(s.get("suffix")?.truth()?) {
        return Ok(Flow::Return(v(false)));
    }
    s.set("lotok", s.import("", 1, "lotok")?)?;
    s.set("vacuum", s.import("", 1, "vacuum")?)?;
    s.set(
        "prefix",
        s.get("phrase")?
            .at(slice(none(), s.get("suffix")?.m("start", vec![])?, none())?)?,
    )?;

    s.set("command", {
        let value = s.get("spoken_control")?.call(vec![s.get("prefix")?])?;
        if value.truth()? {
            value
        } else {
            s.get("prefix")?
        }
    })?;

    if (s
        .get("lotok")?
        .m("match", vec![s.get("command")?])?
        .truth()?
        || s.get("re")?
            .m(
                "fullmatch",
                vec![v("(?:включи|выключи) (?:телевизор|тв)"), s.get("command")?],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(v(true)));
    }
    s.set(
        "robot",
        s.get("vacuum")?.m("match", vec![s.get("command")?])?,
    )?;

    return Ok(Flow::Return(s.get("bool")?.call(vec![{
        let value = s.get("robot")?;
        if !value.truth()? {
            value
        } else {
            {
                let value = s.get("robot")?.attr("room")?;
                if value.truth()? {
                    value
                } else {
                    {
                        let value = s.get("robot")?.attr("reuse_last")?;
                        if value.truth()? {
                            value
                        } else {
                            op("ne", vec![s.get("robot")?.attr("action")?, v("clean")])?
                        }
                    }
                }
            }
        }
    }])?));
    Ok(Flow::Next)
}

fn handle_interpret_voice(s: Scope) -> Body {
    if (!(s.get("re")?.m("search",vec![v("[«»\"]"),s.get("text")?])?.truth()?) && s.get("re")?.m("fullmatch",vec![v("не переключай [а-я]{3,12}|(?:пожалуйста )?не (?:переключай|меняй|пропускай|выключай|останавливай|приглушай|убавляй) (?:эту |этот )?(?:музыку|песню|трек|звук|громкость)(?: пожалуйста)?"),s.get("normal")?.call(vec![s.get("text")?])?])?.truth()?){
return Ok(Flow::Return(s.get("VoiceIntent")?.kw(vec![s.get("text")?],vec![("declined",v(true))])?));

}
    if !(s.get("dictating")?.truth()?) {
        if s.bind("request", {
            let value = s.get("timer_request")?.call(vec![s.get("text")?])?;
            if value.truth()? {
                value
            } else {
                s.get("spoken_control")?.call(vec![s.get("text")?])?
            }
        })?
        .truth()?
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?.call(vec![s.get("request")?])?,
            ));
        }
        if s.get("length_timer")?.call(vec![s.get("text")?])?.truth()? {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("text")?], vec![("declined", v(true))])?,
            ));
        }
    }
    s.set(
        "intent",
        s.get("_interpret")?.call(vec![
            s.get("_conversational")?
                .call(vec![s.get("text")?.m("strip", vec![])?])?,
        ])?,
    )?;

    s.set(
        "phrase",
        s.get("normal")?
            .call(vec![s.get("intent")?.attr("text")?])?
            .m("removesuffix", vec![v(" пожалуйста")])?,
    )?;

    if (!(s
        .get("re")?
        .m("search", vec![v("[«»\"“”]"), s.get("text")?])?
        .truth()?)
        && s.get("_device_cancel")?
            .call(vec![s.get("phrase")?])?
            .truth()?)
    {
        return Ok(Flow::Return(
            s.get("VoiceIntent")?
                .kw(vec![s.get("text")?], vec![("declined", v(true))])?,
        ));
    }
    if (s
        .get("_CHANGE")?
        .m("match", vec![s.get("phrase")?])?
        .truth()?
        && !(s
            .get("re")?
            .m("search", vec![v("[«»\"]"), s.get("text")?])?
            .truth()?))
    {
        if (s
            .get("_RETRACTED")?
            .m("search", vec![s.get("phrase")?])?
            .truth()?
            || s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:не ставь|не буди|не добавляй|или нет|или лучше не надо)$"),
                        s.get("phrase")?,
                    ],
                )?
                .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("text")?], vec![("declined", v(true))])?,
            ));
        }
        if (s.get("phrase")?.has(v("покуп"))?
            && s.get("_SECOND_ACTION")?
                .m("search", vec![s.get("intent")?.attr("text")?])?
                .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("text")?], vec![("multiple_actions", v(true))])?,
            ));
        }
        if s.get("re")?
            .m(
                "search",
                vec![v("\\bили (?:не надо|не нужно)$"), s.get("phrase")?],
            )?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("text")?], vec![("declined", v(true))])?,
            ));
        }
        if (s
            .get("re")?
            .m("search", vec![v("\\bесли\\b"), s.get("phrase")?])?
            .truth()?
            && !(s
                .get("re")?
                .m(
                    "match",
                    vec![v("(?:напомни|поставь напоминание)\\b"), s.get("phrase")?],
                )?
                .truth()?))
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("text")?], vec![("declined", v(true))])?,
            ));
        }
        if (s
            .get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:таймер|будильник|напомни|разбуди)\\b"),
                    s.get("phrase")?,
                ],
            )?
            .truth()?
            && s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:без интернета|без сети|если я попрошу|в принципе|это команда)\\b"),
                        s.get("phrase")?,
                    ],
                )?
                .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("text")?], vec![("declined", v(true))])?,
            ));
        }
        if (s
            .get("re")?
            .m(
                "match",
                vec![v("(?:включи|выключи|запусти|поставь) "), s.get("phrase")?],
            )?
            .truth()?
            && s.get("re")?
                .m(
                    "search",
                    vec![v("\\bбез (?:интернета|сети|пульта)\\b"), s.get("phrase")?],
                )?
                .truth()?
            && !(s
                .get("phrase")?
                .m("startswith", vec![v("поставь напоминание")])?
                .truth()?))
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("text")?], vec![("declined", v(true))])?,
            ));
        }
    }
    if (!(s.get("intent")?.attr("declined")?.truth()?)
        && !(s.get("intent")?.attr("multiple_actions")?.truth()?)
        && s.get("_PLAY_REQUEST")?
            .m("match", vec![s.get("intent")?.attr("text")?])?
            .truth()?)
    {
        if s.get("_WITHDRAW_PLAY")?
            .m("search", vec![s.get("intent")?.attr("text")?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("text")?], vec![("declined", v(true))])?,
            ));
        }
    }
    Ok(Flow::Return(s.get("intent")?))
}

// Форма запроса для проверки структуры. Исходный текст диктовки не заменяем.
fn handle_request_body(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("_POLITE")?.m(
        "sub",
        vec![v(""),s.get("interpret_voice")?.call(vec![s.get("text")?])?.attr("text")?],
    )?));
    Ok(Flow::Next)
}

fn handle_interpret(s: Scope) -> Body {
    s.set("raw", s.get("text")?.m("strip", vec![])?)?;

    // Частицы «же» и «-ка» не часть команды: без них работает и снятие «мне» в rest.
    s.set(
        "raw",
        s.get("re")?.m(
            "sub",
            vec![v("\\b([а-яёА-ЯЁ]{2,})-ка\\b"), v("\\1"), s.get("raw")?],
        )?,
    )?;

    s.set(
        "raw",
        s.get("re")?
            .m("sub", vec![v("\\bже\\b\\s*"), v(""), s.get("raw")?])?
            .m("strip", vec![])?,
    )?;

    if (!(s.get("raw")?.truth()?) || s.get("_SELF")?.m("search", vec![s.get("raw")?])?.truth()?) {
        return Ok(Flow::Return(
            s.get("VoiceIntent")?.call(vec![s.get("raw")?])?,
        ));
    }
    // Only skip leading questions. Preserve commands, quoted text and explicit negation.
    s.set(
        "questions",
        s.get("re")?.attr("split")?.kw(
            vec![v("(?<=\\?)\\s+"), s.get("raw")?],
            vec![("maxsplit", v(1i64))],
        )?,
    )?;

    if (op(
        "eq",
        vec![s.get("len")?.call(vec![s.get("questions")?])?, v(2i64)],
    )?
    .truth()?
        && !(s
            .get("re")?
            .m(
                "search",
                vec![
                    op(
                        "add",
                        vec![s.get("_REQUEST_VERB")?, v("|\\bне (?:надо|нужно|стоит)\\b")],
                    )?,
                    s.get("questions")?.at(v(0i64))?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?))
    {
        s.set(
            "tail",
            s.get("_POLITE")?
                .m("sub", vec![v(""), s.get("questions")?.at(v(1i64))?])?,
        )?;

        if (s
            .get("re")?
            .m(
                "match",
                vec![
                    op("add", vec![s.get("_REQUEST_VERB")?, v("\\b")])?,
                    s.get("tail")?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?
            || s.get("_WANT")?.m("match", vec![s.get("tail")?])?.truth()?
            || s.get("_NEGATIVE")?
                .m("match", vec![s.get("tail")?])?
                .truth()?)
        {
            s.set("raw", s.get("questions")?.at(v(1i64))?)?;
        }
    }
    s.set(
        "plain",
        s.get("_POLITE")?.m("sub", vec![v(""), s.get("raw")?])?,
    )?;

    if s.bind(
        "lead",
        s.get("_SPOKEN_LEAD")?.m("match", vec![s.get("raw")?])?,
    )?
    .truth()?
    {
        s.set(
            "request",
            s.get("raw")?
                .at(slice(s.get("lead")?.m("end", vec![])?, none(), none())?)?,
        )?;

        if !(s
            .get("_ASK_ABOUT")?
            .m("search", vec![s.get("request")?])?
            .truth()?)
        {
            s.set("plain", s.get("request")?)?;
        }
    }
    s.set("phrase", s.get("normal")?.call(vec![s.get("plain")?])?)?;

    // Resolve contrasting objects only for an explicit pause. A bare «стоп»
    // during selection still dismisses the list without touching either player.
    if !(s
        .get("re")?
        .m("search", vec![v("[?«»\"“”…]|\\.{2,}"), s.get("raw")?])?
        .truth()?)
    {
        for item in tuple(vec![
            tuple(vec![v("фильм"), v("музыку"), v("поставь фильм на паузу")])?,
            tuple(vec![v("музыку"), v("фильм"), v("останови музыку")])?,
        ])?
        .items()?
        {
            {
                let [part0, part1, part2] = item?.unpack()?;
                s.set("target", part0)?;
                s.set("other", part1)?;
                s.set("command", part2)?;
            }
            if s.get("re")?
                .m(
                    "fullmatch",
                    vec![
                        combine(vec![
                            v("(?:останови|приостанови|поставь на паузу) не "),
                            format_field(s.get("other")?, "", v(""))?,
                            v(" а "),
                            format_field(s.get("target")?, "", v(""))?,
                            v("|(?:останови|приостанови|поставь на паузу) "),
                            format_field(s.get("target")?, "", v(""))?,
                            v(" а не "),
                            format_field(s.get("other")?, "", v(""))?,
                            v("|поставь "),
                            format_field(s.get("target")?, "", v(""))?,
                            v(" на паузу а не "),
                            format_field(s.get("other")?, "", v(""))?,
                            v("|не (?:трогай|останавливай) "),
                            format_field(s.get("other")?, "", v(""))?,
                            v(" (?:а )?поставь "),
                            format_field(s.get("target")?, "", v(""))?,
                            v(" на паузу"),
                        ])?,
                        s.get("phrase")?,
                    ],
                )?
                .truth()?
            {
                return Ok(Flow::Return(
                    s.get("VoiceIntent")?.call(vec![s.get("command")?])?,
                ));
            }
        }
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(?:стоп|останови) я (?:имела? в виду|про) (?:музыку|песню|трек)"),
                s.get("phrase")?,
            ],
        )?
        .truth()?
    {
        if !(s
            .get("re")?
            .m("search", vec![v("[?«»\"…]"), s.get("raw")?])?
            .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?.call(vec![v("останови музыку")])?,
            ));
        }
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(стоп|останови) я (?:имела? в виду|про) фильм"),
                s.get("phrase")?,
            ],
        )?
        .truth()?
    {
        if !(s
            .get("re")?
            .m("search", vec![v("[?«»\"…]"), s.get("raw")?])?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op(
                "add",
                vec![
                    s.get("phrase")?.m("split", vec![])?.at(v(0i64))?,
                    v(" фильм"),
                ],
            )?])?));
        }
    }
    if s.get("re")?.m("fullmatch",vec![v("не (?:включай|запускай|останавливай|продолжай) фильм (?:а |но )?(?:просто )?(?:скажи )?сколько(?: времени)? осталось(?: до конца(?: фильма)?)?(?: пожалуйста)?"),s.get("phrase")?])?.truth()?{
return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![v("сколько осталось до конца фильма")])?));

}
    if s.get("re")?.m("fullmatch",vec![v("не (?:включай|запускай|останавливай) фильм (?:а |но )?(?:просто )?(?:скажи )?что (?:сейчас )?идет"),s.get("phrase")?])?.truth()?{
return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![v("какой фильм сейчас идет")])?));

}
    if s.get("re")?.m("match",vec![v("не (?:надо |нужно |стоит )?(?:перематывай|перематывать|отматывай|отматывать|проматывай|проматывать|начинай|начинать|возвращай|возвращать) (?:просмотр |показ )?(?:фильм|видео)\\b"),s.get("phrase")?])?.truth()?{
return Ok(Flow::Return(s.get("VoiceIntent")?.kw(vec![s.get("raw")?],vec![("declined",v(true))])?));

}
    if s.get("re")?.m("match",vec![v("не (?:надо |нужно |стоит )?(?:останавливай|останавливать|приостанавливай|ставить|продолжать|возобновлять|включай|запускай|снимай) (?:просмотр|фильм|видео)\\b"),s.get("phrase")?])?.truth()?{
return Ok(Flow::Return(s.get("VoiceIntent")?.kw(vec![s.get("raw")?],vec![("declined",v(true))])?));

}
    // A prohibition on writing may be followed by a read-only note search.
    // Preserve the whole utterance for the notes handler, including the prohibition.
    if s.get("re")?.m("fullmatch",vec![v("не добавляй(?: ничего)?[ ,:]+(?:(?:найди|покажи) (?:заметку|заметки|в заметках)|какие у меня заметки) .+"),s.get("raw")?,s.get("re")?.attr("I")?])?.truth()?{
return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![s.get("raw")?])?));

}
    // Resolve only a closed set of read-only tails. Never execute arbitrary text after a refusal.
    if s.get("re")?
        .m(
            "fullmatch",
            vec![v("я продолжу все таймеры(?: кроме .+)?"), s.get("phrase")?],
        )?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("VoiceIntent")?
                .kw(vec![s.get("raw")?], vec![("declined", v(true))])?,
        ));
    }
    if (s.get("phrase")?.has(v("таймер"))?
        || s.get("re")?
            .m(
                "match",
                vec![v("не (?:отменяй|продлевай|трогай) "), s.get("phrase")?],
            )?
            .truth()?)
    {
        if s.bind("m", s.get("re")?.m("fullmatch",vec![v("не (?:отменяй|продлевай|трогай) ([а-яa-z-]+) (?:а |но )?(?:просто |лучше )?(?:скажи )?сколько(?: времени)? осталось"),s.get("phrase")?])?)?.truth()?{
if !tuple(vec![v("таймер"),v("таймеры"),v("все")])?.has(s.get("m")?.at(v(1i64))?)?{
return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op("add",vec![v("сколько осталось на таймере "),s.get("m")?.at(v(1i64))?])?])?));

}

}
        if s.bind("m", s.get("re")?.m("fullmatch",vec![v("не (?:надо |нужно )?(?:отменяй|отменять|останавливай|меняй|продлевай|трогай) (таймер(?: [а-яa-z0-9-]+){0,3}? |все таймеры )(?:а |но )?(?:просто |лучше )?(покажи таймеры|(?:скажи )?(?:сколько(?: времени)? осталось|(?:когда|во сколько) он сработает))"),s.get("phrase")?])?)?.truth()?{
if (op("eq",vec![s.get("m")?.at(v(2i64))?,v("покажи таймеры")])?.truth()? || op("eq",vec![s.get("m")?.at(v(1i64))?,v("все таймеры ")])?.truth()?){
return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![v("покажи таймеры")])?));

}
if s.get("m")?.at(v(2i64))?.m("endswith",vec![v("он сработает")])?.truth()?{
return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op("add",vec![v("когда сработает "),s.get("m")?.at(v(1i64))?.m("rstrip",vec![])?])?])?));

}
return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op("add",vec![v("сколько осталось на таймере"),s.get("m")?.at(v(1i64))?.m("rstrip",vec![])?.m("removeprefix",vec![v("таймер")])?])?])?));

}
        if (s.get("re")?.m("match",vec![v("^(?:(?:лучше|пока|пожалуйста) )?не (?:надо |нужно |стоит |хочу )?(?:отменять|останавливай|останавливать|приостанавливать|продлевать|удалять|убирай|возобновлять|продолжать|запускать|запускай|ставить|переименовывай|переименовывать|называй|меняй|менять|трогай|трогать|поменяй|переименуй|назови)\\b"),s.get("phrase")?])?.truth()? || s.get("re")?.m("fullmatch",vec![v("(?:отменять|отменить|отмени|останавливать|останови|удалять|удали|продлевать|продли|переименовывать|переименовать|переименуй|менять|трогать|ставить) .+ (?:пока )?не (?:надо|нужно|стоит)"),s.get("phrase")?])?.truth()?){
return Ok(Flow::Return(s.get("VoiceIntent")?.kw(vec![s.get("raw")?],vec![("declined",v(true))])?));

}
    }
    if (s.get("_NEGATIVE")?.m("match",vec![s.get("plain")?])?.truth()? || s.get("re")?.m("match",vec![v("^(?:(?:я )?не хочу|(?:мне )?не нужно|не надо) (?:смотреть|слушать|включать|выключать|запускать|убирать)\\b"),s.get("plain")?,s.get("re")?.attr("I")?])?.truth()?){
return Ok(Flow::Return(s.get("VoiceIntent")?.kw(vec![s.get("raw")?],vec![("declined",v(true))])?));

}
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("(?:продолжай|продолжи|возобнови) воспроизведение(?: пожалуйста)?[.!]*"),
                s.get("plain")?,
                s.get("re")?.attr("I")?,
            ],
        )?
        .truth()?
    {
        // Without a named player, use the same ambiguity checks as for bare «продолжай».
        return Ok(Flow::Return(
            s.get("VoiceIntent")?.call(vec![v("продолжай")])?,
        ));
    }
    if s.bind(
        "listing",
        s.get("_schedule_list")?.call(vec![s.get("plain")?])?,
    )?
    .truth()?
    {
        return Ok(Flow::Return(
            s.get("VoiceIntent")?
                .call(vec![op("add", vec![v("покажи "), s.get("listing")?])?])?,
        ));
    }
    s.set(
        "wanted",
        s.get("_WANT")?.m("sub", vec![v(""), s.get("plain")?])?,
    )?;

    s.set(
        "wants_action",
        op("ne", vec![s.get("wanted")?, s.get("plain")?])?,
    )?;

    s.set(
        "result",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:сделай(?: так)?[ ,]+чтобы|пусть) (.+)"),
                s.get("plain")?,
                s.get("re")?.attr("I")?,
            ],
        )?,
    )?;

    s.set("goal", {
        if s.get("result")?.truth()? {
            s.get("result")?.at(v(1i64))?
        } else {
            {
                if (s.get("wants_action")?.truth()?
                    && s.get("wanted")?
                        .m("lower", vec![])?
                        .m("startswith", vec![v("чтобы ")])?
                        .truth()?)
                {
                    s.get("wanted")?.at(slice(v(6i64), none(), none())?)?
                } else {
                    v("")
                }
            }
        }
    })?;

    if s.get("goal")?.truth()? {
        if s.get("_NO_ACTION_TAIL")?
            .m("search", vec![s.get("goal")?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("declined", v(true))])?,
            ));
        }
        if s.get("_SECOND_ACTION")?
            .m("search", vec![s.get("goal")?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("multiple_actions", v(true))])?,
            ));
        }
        for item in s.get("_RESULT_PHRASES")?.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("pattern", part0)?;
                s.set("rewrite", part1)?;
            }
            if s.bind(
                "match",
                s.get("re")?.m(
                    "fullmatch",
                    vec![
                        s.get("pattern")?,
                        s.get("normal")?.call(vec![s.get("goal")?])?,
                    ],
                )?,
            )?
            .truth()?
            {
                return Ok(Flow::Return(
                    s.get("VoiceIntent")?
                        .call(vec![s.get("rewrite")?.call(vec![s.get("match")?])?])?,
                ));
            }
        }
    }
    if (s.get("wants_action")?.truth()?
        && s.bind(
            "clause",
            s.get("re")?.m(
                "match",
                vec![
                    v("^чтобы ты (\\w+)\\b"),
                    s.get("wanted")?,
                    s.get("re")?.attr("I")?,
                ],
            )?,
        )?
        .truth()?)
    {
        s.set(
            "verb",
            s.get("_SUBJUNCTIVE")?.m(
                "get",
                vec![s.get("clause")?.at(v(1i64))?.m("lower", vec![])?],
            )?,
        )?;

        if s.get("verb")?.truth()? {
            s.set(
                "wanted",
                op(
                    "add",
                    vec![
                        s.get("verb")?,
                        s.get("wanted")?.at(slice(
                            s.get("clause")?.m("end", vec![])?,
                            none(),
                            none(),
                        )?)?,
                    ],
                )?,
            )?;
        }
    }
    // These are viewing/listening requests. An ordinary question about a title is unchanged.
    s.set("media", s.get("re")?.m("fullmatch",vec![v("(?:оформи(?:ть)?|начни|начать|запусти|запустить) просмотр (фильма|сериала) (.+)"),s.get("wanted")?,s.get("re")?.attr("I")?])?)?;

    if s.get("media")?.truth()? {
        if (s
            .get("_NO_ACTION_TAIL")?
            .m("search", vec![s.get("media")?.at(v(2i64))?])?
            .truth()?
            || s.get("_CANCEL_PLAY")?
                .m("search", vec![s.get("media")?.at(v(2i64))?])?
                .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("declined", v(true))])?,
            ));
        }
        if s.get("_SECOND_ACTION")?
            .m("search", vec![s.get("media")?.at(v(2i64))?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("multiple_actions", v(true))])?,
            ));
        }
        s.set("kind", {
            if op(
                "eq",
                vec![
                    s.get("media")?.at(v(1i64))?.m("lower", vec![])?,
                    v("фильма"),
                ],
            )?
            .truth()?
            {
                v("фильм")
            } else {
                v("сериал")
            }
        })?;

        return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op(
            "add",
            vec![
                    combine(vec![
                        v("включи "),
                        format_field(s.get("kind")?, "", v(""))?,
                        v(" "),
                    ])?,
                    s.get("_SPOKEN_TAIL")?
                        .m("sub", vec![v(""), s.get("media")?.at(v(2i64))?])?,
                ],
        )?])?));
    }
    s.set("proposed", {
        let value = op("ne", vec![s.get("plain")?, s.get("raw")?])?;
        if value.truth()? {
            value
        } else {
            s.get("wants_action")?
        }
    })?;

    s.set(
        "movie",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:посмотреть|посмотрим|глянуть|глянем)\\s+(.+)"),
                s.get("wanted")?,
                s.get("re")?.attr("I")?,
            ],
        )?,
    )?;

    if (s.get("movie")?.truth()?
        && s.get("proposed")?.truth()?
        && !(s
            .get("re")?
            .m(
                "match",
                vec![
                    v("что(?:[ -]|$)"),
                    s.get("movie")?.at(v(1i64))?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?))
    {
        if (s
            .get("_NO_ACTION_TAIL")?
            .m("search", vec![s.get("movie")?.at(v(1i64))?])?
            .truth()?
            || s.get("_CANCEL_PLAY")?
                .m("search", vec![s.get("movie")?.at(v(1i64))?])?
                .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("declined", v(true))])?,
            ));
        }
        if s.get("_SECOND_ACTION")?
            .m("search", vec![s.get("movie")?.at(v(1i64))?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("multiple_actions", v(true))])?,
            ));
        }
        s.set(
            "title",
            s.get("_SPOKEN_TAIL")?
                .m("sub", vec![v(""), s.get("movie")?.at(v(1i64))?])?,
        )?;

        s.set(
            "title",
            s.get("re")?.attr("sub")?.kw(
                vec![v("^кино\\s+"), v("фильм "), s.get("title")?],
                vec![("flags", s.get("re")?.attr("I")?)],
            )?,
        )?;

        return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op(
            "add",
            vec![v("включи "), {
                if s.get("re")?
                    .m(
                        "match",
                        vec![
                            v("(?:фильм|сериал|видео)\\b"),
                            s.get("title")?,
                            s.get("re")?.attr("I")?,
                        ],
                    )?
                    .truth()?
                {
                    s.get("title")?
                } else {
                    op("add", vec![v("видео "), s.get("title")?])?
                }
            }],
        )?])?));
    }
    s.set(
        "music",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:послушать|послушаем|слушать)\\s+(.+)"),
                s.get("wanted")?,
                s.get("re")?.attr("I")?,
            ],
        )?,
    )?;

    if (s.get("music")?.truth()? && s.get("proposed")?.truth()?) {
        if (s
            .get("_NO_ACTION_TAIL")?
            .m("search", vec![s.get("music")?.at(v(1i64))?])?
            .truth()?
            || s.get("_CANCEL_PLAY")?
                .m("search", vec![s.get("music")?.at(v(1i64))?])?
                .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("declined", v(true))])?,
            ));
        }
        if s.get("_SECOND_ACTION")?
            .m("search", vec![s.get("music")?.at(v(1i64))?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("multiple_actions", v(true))])?,
            ));
        }
        s.set(
            "title",
            s.get("_SPOKEN_TAIL")?
                .m("sub", vec![v(""), s.get("music")?.at(v(1i64))?])?,
        )?;

        return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op(
            "add",
            vec![v("включи "), {
                if s.get("re")?
                    .m(
                        "match",
                        vec![
                            v("(?:песню|трек|музыку|альбом|группу|радио)\\b"),
                            s.get("title")?,
                            s.get("re")?.attr("I")?,
                        ],
                    )?
                    .truth()?
                {
                    s.get("title")?
                } else {
                    op("add", vec![v("музыку "), s.get("title")?])?
                }
            }],
        )?])?));
    }
    s.set("schedule", s.get("re")?.m("fullmatch",vec![v("(таймер|будильник) (на [\\w :]+?)[ ,]+(?:пожалуйста[ ,]+)?(поставь|установи)[.!]?"),s.get("wanted")?,s.get("re")?.attr("I")?])?)?;

    if s.get("schedule")?.truth()? {
        // Only move the verb if the entire middle phrase is a time, never a label.
        s.set("when", s.import("assistant_time", 1, "when")?)?;
        {
            let [part0, part1, part2] = s
                .get("when")?
                .call(vec![s.get("schedule")?.at(v(2i64))?])?
                .unpack()?;
            s.set("due", part0)?;
            s.set("repeat", part1)?;
            s.set("rest", part2)?;
        }
        if (!s.get("due")?.is(none())
            && !(s.get("repeat")?.truth()?)
            && !(s.get("rest")?.truth()?))
        {
            s.set(
                "wanted",
                combine(vec![
                    format_field(s.get("schedule")?.at(v(3i64))?, "", v(""))?,
                    v(" "),
                    format_field(
                        s.get("schedule")?.at(v(1i64))?.m("lower", vec![])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(s.get("schedule")?.at(v(2i64))?, "", v(""))?,
                ])?,
            )?;
        }
    }
    s.set(
        "first",
        s.get("_OBJECT_FIRST")?
            .m("fullmatch", vec![s.get("wanted")?])?,
    )?;

    if s.get("first")?.truth()? {
        {
            let [part0, part1, part2] = s.get("first")?.m("groups", vec![])?.unpack()?;
            s.set("subject", part0)?;
            s.set("verb", part1)?;
            s.set("tail", part2)?;
        }
        s.set(
            "wanted",
            combine(vec![
                format_field(s.get("verb")?, "", v(""))?,
                v(" "),
                format_field(s.get("subject")?, "", v(""))?,
                format_field(s.get("tail")?, "", v(""))?,
            ])?,
        )?;
    }
    s.set("read_question", s.get("re")?.m("fullmatch",vec![v("(?:покажи|показать|скажи|сказать|расскажи|подскажи|подсказать)[ ,]+((?:какие есть|который|сколько|какой|какая|какое)\\b.+)"),s.get("wanted")?,s.get("re")?.attr("I")?])?)?;

    if s.get("read_question")?.truth()? {
        return Ok(Flow::Return(
            s.get("VoiceIntent")?
                .call(vec![s.get("read_question")?.at(v(1i64))?])?,
        ));
    }
    if tuple(vec![v("покажи список покупок"), v("покажи список дел")])?
        .has(s.get("normal")?.call(vec![s.get("wanted")?])?)?
    {
        return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![
                s.get("normal")?
                    .call(vec![s.get("wanted")?])?
                    .m("removeprefix", vec![v("покажи ")])?,
            ])?));
    }
    if (s.get("wants_action")?.truth()?
        && tuple(vec![v("музыку"), v("музыки"), v("музычку")])?
            .has(s.get("normal")?.call(vec![s.get("wanted")?])?)?)
    {
        return Ok(Flow::Return(
            s.get("VoiceIntent")?.call(vec![v("включи музыку")])?,
        ));
    }
    if (s.get("wants_action")?.truth()?
        && s.bind(
            "purchase",
            s.get("re")?.m(
                "fullmatch",
                vec![v("купить (.+)"), s.get("wanted")?, s.get("re")?.attr("I")?],
            )?,
        )?
        .truth()?)
    {
        if s.get("raw")?.has(v("?"))? {
            return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op(
                "add",
                vec![v("в списке покупок есть "), s.get("purchase")?.at(v(1i64))?],
            )?])?));
        }
        return Ok(Flow::Return(s.get("VoiceIntent")?.call(vec![op(
            "add",
            vec![
                v("добавь в список покупок "),
                s.get("purchase")?.at(v(1i64))?,
            ],
        )?])?));
    }
    s.set(
        "verb_match",
        s.get("re")?.m(
            "match",
            vec![
                op("add", vec![s.get("_REQUEST_VERB")?, v("\\b")])?,
                s.get("wanted")?,
                s.get("re")?.attr("I")?,
            ],
        )?,
    )?;

    if !(s.get("verb_match")?.truth()?) {
        if (s.get("wants_action")?.truth()?
            && s.get("re")?
                .m(
                    "match",
                    vec![
                        v("(?:таймер|будильник|напоминание)\\b"),
                        s.get("wanted")?,
                        s.get("re")?.attr("I")?,
                    ],
                )?
                .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .call(vec![op("add", vec![v("поставь "), s.get("wanted")?])?])?,
            ));
        }
        return Ok(Flow::Return(
            s.get("VoiceIntent")?.call(vec![s.get("text")?])?,
        ));
    }
    s.set(
        "verb",
        s.get("verb_match")?.at(v(0i64))?.m("lower", vec![])?,
    )?;

    s.set(
        "rest",
        s.get("wanted")?.at(slice(
            s.get("verb_match")?.m("end", vec![])?,
            none(),
            none(),
        )?)?,
    )?;

    if !set(vec![
        v("запиши"),
        v("записать"),
        v("сохрани"),
        v("сохранить"),
        v("напомни"),
        v("напомнить"),
        v("запомни"),
        v("запомнить"),
    ])?
    .has(s.get("verb")?)?
    {
        s.set(
            "rest",
            s.get("_SPOKEN_TAIL")?
                .m("sub", vec![v(""), s.get("rest")?])?,
        )?;
    }
    if (s
        .get("_DEVICE_ONLY")?
        .m(
            "match",
            vec![
                s.get("_IMPERATIVES")?
                    .m("get", vec![s.get("verb")?, s.get("verb")?])?,
            ],
        )?
        .truth()?
        || set(vec![
            v("покажи"),
            v("показать"),
            v("установи"),
            v("установить"),
        ])?
        .has(s.get("verb")?)?)
    {
        s.set(
            "rest",
            s.get("re")?.attr("sub")?.kw(
                vec![
                    v("^[ ,:]+(?:(?:мне|нам)[ ,:]+)?пожалуйста[ ,:]+(?=\\w)"),
                    v(" "),
                    s.get("rest")?,
                ],
                vec![("flags", s.get("re")?.attr("I")?)],
            )?,
        )?;
    }
    if set(vec![
        v("включи"),
        v("включить"),
        v("поставь"),
        v("поставить"),
        v("запусти"),
        v("запустить"),
        v("покажи"),
        v("показать"),
    ])?
    .has(s.get("verb")?)?
    {
        s.set(
            "rest",
            s.get("re")?.attr("sub")?.kw(
                vec![v("^\\s+(?:мне|нам)\\b"), v(""), s.get("rest")?],
                vec![("flags", s.get("re")?.attr("I")?)],
            )?,
        )?;
    }
    s.set(
        "rendered",
        op(
            "add",
            vec![
                s.get("_IMPERATIVES")?
                    .m("get", vec![s.get("verb")?, s.get("verb")?])?,
                s.get("rest")?,
            ],
        )?,
    )?;

    // Check the normalized verb and the whole tail. Unsupported conditions must not
    // become titles, even when followed by «на телевизоре» or a polite suffix.
    s.set("control", s.get("re")?.m("match",vec![v("(?:поставь (?:фильм|видео) на паузу|продолжи фильм (?:с паузы|дальше|с этого места)|поставь фильм (?:сначала|с начала|с самого начала)|поставь на паузу (?:фильм|видео))\\b(.*)"),s.get("normal")?.call(vec![s.get("rendered")?])?])?)?;

    if (s.get("control")?.truth()?
        && !(s
            .get("re")?
            .m("search", vec![v("[«»\"“”]"), s.get("raw")?])?
            .truth()?))
    {
        if !(s
            .get("re")?
            .m(
                "fullmatch",
                vec![
                    v("(?: на телевизоре| на тв| в эмби)?(?: пожалуйста)?"),
                    s.get("control")?.at(v(1i64))?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("declined", v(true))])?,
            ));
        }
        if s.get("re")?
            .m("search", vec![v("\\?|…"), s.get("raw")?])?
            .truth()?
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("declined", v(true))])?,
            ));
        }
    }
    if s.get("re")?
        .m(
            "fullmatch",
            vec![
                v("поставь[ ,]+(?:музыку на паузу|на паузу музыку)(?: пожалуйста)?[.!?]*"),
                s.get("rendered")?,
                s.get("re")?.attr("I")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(
            s.get("VoiceIntent")?.call(vec![v("останови музыку")])?,
        ));
    }
    s.set("cancel_play", {
        let value = s
            .get("_PLAY_REQUEST")?
            .m("match", vec![s.get("rendered")?])?;
        if !value.truth()? {
            value
        } else {
            s.get("_CANCEL_PLAY")?
                .m("search", vec![s.get("rendered")?])?
        }
    })?;

    if (s
        .get("_DEVICE_ONLY")?
        .m("match", vec![s.get("rendered")?])?
        .truth()?
        && (s
            .get("_NO_ACTION_TAIL")?
            .m("search", vec![s.get("rendered")?])?
            .truth()?
            || s.get("cancel_play")?.truth()?))
    {
        // Leave explicit catalogue 'find, don't play' and suggestions to their read-only route.
        if !(s
            .get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:предложи|подбери|просто покажи)\\b"),
                    s.get("rendered")?,
                    s.get("re")?.attr("I")?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(
                s.get("VoiceIntent")?
                    .kw(vec![s.get("raw")?], vec![("declined", v(true))])?,
            ));
        }
    }
    if (s
        .get("_DEVICE_ONLY")?
        .m("match", vec![s.get("rendered")?])?
        .truth()?
        && s.get("_SECOND_ACTION")?
            .m("search", vec![s.get("rendered")?])?
            .truth()?)
    {
        return Ok(Flow::Return(
            s.get("VoiceIntent")?
                .kw(vec![s.get("raw")?], vec![("multiple_actions", v(true))])?,
        ));
    }
    return Ok(Flow::Return(
        s.get("VoiceIntent")?.call(vec![s.get("rendered")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_unhandled_device_request(s: Scope) -> Body {
    s.set("phrase", s.get("normal")?.call(vec![s.get("text")?])?)?;

    if s.get("re")?
        .m(
            "match",
            vec![
                v("(?:покажи|прочитай|найди) (?:как|почему|зачем|инструкцию)\\b"),
                s.get("phrase")?,
            ],
        )?
        .truth()?
    {
        return Ok(Flow::Return(v(false)));
    }
    return Ok(Flow::Return(s.get("bool")?.call(vec![{
let value=s.get("re")?.m("match",vec![op("add",vec![op("add",vec![v("(?:"),s.get("_REQUEST_VERB")?])?,v("|сделай|пусть)\\b")])?,s.get("phrase")?])?;if !value.truth()? {value} else { s.get("re")?.m("search",vec![v("\\b(?:пылесос\\w*|лоток|лотк\\w*|телевизор\\w*|тв|эмби|emby|таймер\\w*|будильник\\w*|фильм\\w*|сериал\\w*|музык\\w*|трек\\w*|озвучк\\w*|сценари\\w*|заметк\\w*|покупк\\w*)\\b"),s.get("phrase")?])? }
}])?));
    Ok(Flow::Next)
}
