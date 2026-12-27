use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "draft_edits._reject" => finish(handle_reject(s)),
        "draft_edits._room" => finish(handle_room(s)),
        "draft_edits._position" => finish(handle_position(s)),
        "draft_edits._unused_room" => finish(handle_unused_room(s)),
        "draft_edits._add_room" => finish(handle_add_room(s)),
        "draft_edits._add_items" => finish(handle_add_items(s)),
        "draft_edits._remove" => finish(handle_remove(s)),
        "draft_edits._edit_steps" => finish(handle_edit_steps(s)),
        "draft_edits._schedule" => finish(handle_schedule(s)),
        "draft_edits._timing" => finish(handle_timing(s)),
        "draft_edits._edit_text" => finish(handle_edit_text(s)),
        "draft_edits.is_edit" => finish(handle_is_edit(s)),
        "draft_edits.revise" => finish(handle_revise(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_reject(s: Scope) -> Body {
    return Err(error(
        s.get("HTTPException")?
            .call(vec![v(422i64), s.get("message")?])?,
    ));
    Ok(Flow::Next)
}

fn handle_room(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("_ROOMS")?.m(
        "get",
        vec![s.get("re")?.m("sub",vec![v("^(?:в|на) "),v(""),s.get("text")?])?],
    )?));
    Ok(Flow::Next)
}

fn handle_position(s: Scope) -> Body {
    s.set(
        "ref",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:шаг|пункт)(?: номер)? | (?:шаг|пункт|действие)$"),
                v(""),
                s.get("text")?,
            ],
        )?,
    )?;

    if s.bind(
        "match",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(\\d{1,2})(?:-?(?:й|е|ой|ый))?"), s.get("ref")?],
        )?,
    )?
    .truth()?
    {
        s.set("n", s.get("int")?.call(vec![s.get("match")?.at(v(1i64))?])?)?;
    } else {
        if tuple(vec![v("последний"), v("последнее"), v("последнюю")])?.has(s.get("ref")?)?
        {
            s.set("n", s.get("len")?.call(vec![s.get("steps")?])?)?;
        } else {
            s.set("n", s.get("_ORDINALS")?.m("get", vec![s.get("ref")?])?)?;
        }
    }
    if !s.get("n")?.is(none()) {
        if {
            let left = v(1i64);
            let right = s.get("n")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("len")?.call(vec![s.get("steps")?])?;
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
            return Ok(Flow::Return(op("sub", vec![s.get("n")?, v(1i64)])?));
        }
        let _ = s.get("_reject")?.call(vec![combine(vec![
            v("В черновике нет шага с номером "),
            format_field(s.get("n")?, "", v(""))?,
        ])?])?;
    }
    s.set("room", s.get("_room")?.call(vec![s.get("text")?])?)?;

    s.set(
        "kind",
        dict(vec![
            (v("напоминание"), v("remind")),
            (v("объявление"), v("notify")),
            (v("лоток"), v("lotok")),
        ])?
        .m("get", vec![s.get("text")?])?,
    )?;

    s.set("hits", {
        let source = s.get("enumerate")?.call(vec![s.get("steps")?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("i", part0)?;
                s.set("s", part1)?;
            }
            if !(op("eq", vec![s.get("s")?.at(v("kind"))?, s.get("kind")?])?.truth()?
                || (s.get("room")?.truth()?
                    && op("eq", vec![s.get("s")?.at(v("kind"))?, v("vacuum")])?.truth()?
                    && op(
                        "eq",
                        vec![
                            s.get("s")?.at(v("params"))?.m("get", vec![v("room")])?,
                            s.get("room")?,
                        ],
                    )?
                    .truth()?))
            {
                continue;
            }
            out.m("append", vec![s.get("i")?])?;
        }
        out
    })?;

    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("hits")?])?, v(1i64)],
    )?
    .truth()?
    {
        let _ = s.get("_reject")?.call(vec![{
            if s.get("hits")?.truth()? {
                v("Укажи номер шага. Подходит несколько действий.")
            } else {
                v("Не нашла такой шаг в черновике. Назови номер.")
            }
        }])?;
    }
    Ok(Flow::Return(s.get("hits")?.at(v(0i64))?))
}

fn handle_unused_room(s: Scope) -> Body {
    s.set("room", s.get("_room")?.call(vec![s.get("text")?])?)?;

    if !(s.get("room")?.truth()?) {
        let _ = s
            .get("_reject")?
            .call(vec![v("Назови одну комнату, например «кухню»")])?;
    }
    if s.get("any")?
        .call(vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("steps")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("s", item?)?;
                    io.emit({
                        let value = op("eq", vec![s.get("s")?.at(v("kind"))?, v("vacuum")])?;
                        if !value.truth()? {
                            value
                        } else {
                            v(tuple(vec![s.get("room")?, v("все")])?
                                .has(s.get("s")?.at(v("params"))?.m("get", vec![v("room")])?)?)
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
        let _ = s
            .get("_reject")?
            .call(vec![v("Эта комната уже есть в уборке")])?;
    }
    Ok(Flow::Return(s.get("room")?))
}

fn handle_add_room(s: Scope) -> Body {
    s.set("mode", none())?;

    if s.bind(
        "match",
        s.get("re")?.m(
            "fullmatch",
            vec![v("(уборку|мытье|мойку) (.+)"), s.get("title")?],
        )?,
    )?
    .truth()?
    {
        s.set("mode", {
            if op("eq", vec![s.get("match")?.at(v(1i64))?, v("уборку")])?.truth()? {
                v("vacuum")
            } else {
                v("mop")
            }
        })?;

        s.set("title", s.get("match")?.at(v(2i64))?)?;
    }
    s.set(
        "room",
        s.get("_unused_room")?
            .call(vec![s.get("steps")?, s.get("title")?])?,
    )?;

    s.set("indices", {
        let source = s.get("enumerate")?.call(vec![s.get("steps")?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("i", part0)?;
                s.set("s", part1)?;
            }
            if !(op("eq", vec![s.get("s")?.at(v("kind"))?, v("vacuum")])?.truth()?) {
                continue;
            }
            out.m("append", vec![s.get("i")?])?;
        }
        out
    })?;

    if s.get("mode")?.is(none()) {
        s.set("modes", {
            let source = s.get("indices")?;
            let s = s.child()?;
            let out = set(vec![])?;
            for item in source.items()? {
                s.set("i", item?)?;
                out.m(
                    "add",
                    vec![
                        s.get("steps")?
                            .at(s.get("i")?)?
                            .at(v("params"))?
                            .at(v("mode"))?,
                    ],
                )?;
            }
            out
        })?;

        if op(
            "ne",
            vec![s.get("len")?.call(vec![s.get("modes")?])?, v(1i64)],
        )?
        .truth()?
        {
            let _ = s.get("_reject")?.call(vec![v(
                "Уточни режим, например «добавь уборку кухни» или «добавь мытьё кухни»",
            )])?;
        }
        s.set("mode", s.get("modes")?.m("pop", vec![])?)?;
    }
    // Extend the cleaning sequence before its dependent reminder or return to dock.
    s.set("pos", {
        if s.get("indices")?.truth()? {
            op(
                "add",
                vec![s.get("indices")?.at(op("neg", vec![v(1i64)])?)?, v(1i64)],
            )?
        } else {
            s.get("len")?.call(vec![s.get("steps")?])?
        }
    })?;

    let _ = s.get("steps")?.m(
        "insert",
        vec![
            s.get("pos")?,
            dict(vec![
                (v("kind"), v("vacuum")),
                (
                    v("params"),
                    dict(vec![
                        (v("room"), s.get("room")?),
                        (v("mode"), s.get("mode")?),
                    ])?,
                ),
            ])?,
        ],
    )?;
    Ok(Flow::Next)
}

// Append only validated list data to the caller's working copy.
fn handle_add_items(s: Scope) -> Body {
    s.set("_parts", s.import("shopping", 1, "_parts")?)?;
    s.set("kind", {
        if op("eq", vec![s.get("target")?, v("дела")])?.truth()? {
            v("todo")
        } else {
            v("shopping")
        }
    })?;

    s.set("parts", s.get("_parts")?.call(vec![s.get("titles")?])?)?;

    if (!(s.get("parts")?.truth()?)
        || s.get("_UNSAFE")?
            .m("search", vec![s.get("titles")?])?
            .truth()?
        || s.get("_SHOP_ACTION")?
            .m("search", vec![s.get("titles")?])?
            .truth()?
        || !(s
            .get("re")?
            .m("fullmatch", vec![v("[\\w ,%.'’-]+"), s.get("titles")?])?
            .truth()?))
    {
        let _ = s.get("_reject")?.call(vec![v(
            "В списке укажи только названия. Другую команду скажи отдельно.",
        )])?;
    }
    s.set("seen", {
        let source = s.get("steps")?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("s", item?)?;
            if !(op("eq", vec![s.get("s")?.at(v("kind"))?, s.get("kind")?])?.truth()?) {
                continue;
            }
            out.m(
                "add",
                vec![
                    s.get("normal")?
                        .call(vec![s.get("s")?.at(v("params"))?.at(v("text"))?])?,
                ],
            )?;
        }
        out
    })?;

    for item in s.get("parts")?.items()? {
        s.set("title", item?)?;
        if (!({
            let left = v(1i64);
            let right = s.get("len")?.call(vec![s.get("title")?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(160i64);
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
            || !(s
                .get("re")?
                .m("search", vec![v("\\w"), s.get("title")?])?
                .truth()?)
            || s.get("re")?
                .m("search", vec![v("^(?:и\\b)|\\bи$"), s.get("title")?])?
                .truth()?)
        {
            let _ = s.get("_reject")?.call(vec![v(
                "Назови каждую позицию списка отдельно, до 160 символов",
            )])?;
        }
        if s.get("seen")?.has(s.get("title")?)? {
            let _ = s
                .get("_reject")?
                .call(vec![v("Такая позиция уже есть в черновике")])?;
        }
    }
    let _ = s.get("steps")?.m(
        "extend",
        vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("parts")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("title", item?)?;
                    io.emit(dict(vec![
                        (v("kind"), s.get("kind")?),
                        (v("params"), dict(vec![(v("text"), s.get("title")?)])?),
                    ])?)
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }],
    )?;
    Ok(Flow::Next)
}

fn handle_remove(s: Scope) -> Body {
    s.set("selected", s.get("steps")?.at(s.get("pos")?)?)?;

    if s.get("only")?.truth()? {
        if s.get("_REMINDERS")?
            .has(s.get("selected")?.at(v("kind"))?)?
        {
            let _ = s
                .get("_reject")?
                .call(vec![v("Нельзя оставить напоминание без условия")])?;
        }
        {
            let value = list(vec![s.get("selected")?])?;
            s.get("steps")?.put(slice(none(), none(), none())?, value)?;
        }
        return Ok(Flow::Return(none()));
    }
    if op(
        "eq",
        vec![s.get("len")?.call(vec![s.get("steps")?])?, v(1i64)],
    )?
    .truth()?
    {
        let _ = s
            .get("_reject")?
            .call(vec![v("В черновике должен остаться хотя бы один шаг")])?;
    }
    // Shopping and todo entries are committed immediately. They cannot stand in
    // for the event that releases a reminder, even if they precede it in the UI.
    s.set("kind", s.get("selected")?.at(v("kind"))?)?;

    if !op("or_", vec![s.get("_LISTS")?, s.get("_REMINDERS")?])?.has(s.get("kind")?)? {
        for item in s
            .get("range")?
            .call(vec![
                op("add", vec![s.get("pos")?, v(1i64)])?,
                s.get("len")?.call(vec![s.get("steps")?])?,
            ])?
            .items()?
        {
            s.set("i", item?)?;
            if (s
                .get("_REMINDERS")?
                .has(s.get("steps")?.at(s.get("i")?)?.at(v("kind"))?)?
                && !(s
                    .get("any")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("steps")?.at(slice(none(), s.get("i")?, none())?)?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("s", item?)?;
                                io.emit({
                                    let value = v(!s.get("s")?.is(s.get("selected")?));
                                    if !value.truth()? {
                                        value
                                    } else {
                                        op("eq", vec![s.get("s")?.at(v("kind"))?, s.get("kind")?])?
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
                let _ = s.get("_reject")?.call(vec![v(
                    "Сначала убери зависимое напоминание или замени шаг",
                )])?;
            }
        }
    }
    let _ = s.get("steps")?.m("pop", vec![s.get("pos")?])?;
    Ok(Flow::Next)
}

fn handle_edit_steps(s: Scope) -> Body {
    // One explicit replacement. Never drop the old room first: it may be
    // the only cleaning step gating a reminder, and its mode must survive.
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                combine(vec![
                    v("(?:(.+?) (?:убери|удали)|(?:убери|удали) (.+?)) из "),
                    format_field(s.get("_DRAFT")?, "", v(""))?,
                    v(",? (?:а )?вместо (?:него|нее) (.+)"),
                ])?,
                s.get("text")?,
            ],
        )?,
    )?
    .truth()?
    {
        s.set(
            "text",
            combine(vec![
                v("замени "),
                format_field(
                    {
                        let value = s.get("m")?.at(v(1i64))?;
                        if value.truth()? {
                            value
                        } else {
                            s.get("m")?.at(v(2i64))?
                        }
                    },
                    "",
                    v(""),
                )?,
                v(" на "),
                format_field(s.get("m")?.at(v(3i64))?, "", v(""))?,
            ])?,
        )?;
    }
    if s.bind(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:поменяй|переставь) местами (.+?) и (.+)"),
                s.get("text")?,
            ],
        )?,
    )?
    .truth()?
    {
        {
            let [part0, part1] = s
                .get("sorted")?
                .call(vec![tuple(vec![
                    s.get("_position")?
                        .call(vec![s.get("steps")?, s.get("m")?.at(v(1i64))?])?,
                    s.get("_position")?
                        .call(vec![s.get("steps")?, s.get("m")?.at(v(2i64))?])?,
                ])?])?
                .unpack()?;
            s.set("a", part0)?;
            s.set("b", part1)?;
        }
        if s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("steps")?.at(slice(
                    s.get("a")?,
                    op("add", vec![s.get("b")?, v(1i64)])?,
                    none(),
                )?)?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("s", item?)?;
                        io.emit(v(s.get("_REMINDERS")?.has(s.get("s")?.at(v("kind"))?)?))
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?
        {
            let _ = s
                .get("_reject")?
                .call(vec![v("Нельзя менять порядок через условие напоминания")])?;
        }
        {
            let [part0, part1] = tuple(vec![
                s.get("steps")?.at(s.get("b")?)?,
                s.get("steps")?.at(s.get("a")?)?,
            ])?
            .unpack()?;
            {
                let value = part0;
                s.get("steps")?.put(s.get("a")?, value)?;
            }
            {
                let value = part1;
                s.get("steps")?.put(s.get("b")?, value)?;
            }
        }
    } else {
        if s.bind(
            "m",
            s.get("re")?
                .m("fullmatch", vec![v("оставь только (.+)"), s.get("text")?])?,
        )?
        .truth()?
        {
            let _ = s.get("_remove")?.call(vec![
                s.get("steps")?,
                s.get("_position")?
                    .call(vec![s.get("steps")?, s.get("m")?.at(v(1i64))?])?,
                v(true),
            ])?;
        } else {
            if s.bind("m", s.get("re")?.m("fullmatch",vec![combine(vec![v("(?:(?:исключи|пропусти) (.+?)|(.+?) пропусти|(.+?) (?:убери|удали) из "),format_field(s.get("_DRAFT")?,"",v(""))?,v("|(?:убери|удали) (?:из "),format_field(s.get("_DRAFT")?,"",v(""))?,v(" )?(.+?))(?: из "),format_field(s.get("_DRAFT")?,"",v(""))?,v(")?")])?,s.get("text")?])?)?.truth()?{
s.set("ref", s.get("next")?.call(vec![{
let s_gen=s.get("_rust_iter")?;let source=s.get("m")?.m("groups",vec![])?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("value", item?)?;
if !(s.get("value")?.truth()?){continue;}io.emit(s.get("value")?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}])?)?;

let _ = s.get("_remove")?.call(vec![s.get("steps")?,s.get("_position")?.call(vec![s.get("steps")?,s.get("ref")?])?,v(false)])?;

}else{
if s.bind("m", s.get("re")?.m("fullmatch",vec![v("добавь (?:еще )?в (покупки|список покупок|дела):? (.+)"),s.get("text")?])?)?.truth()?{
let _ = s.get("_add_items")?.call(vec![s.get("steps")?,s.get("m")?.at(v(1i64))?,s.get("m")?.at(v(2i64))?])?;

}else{
if s.bind("m", s.get("re")?.m("fullmatch",vec![v("добавь (?:еще )?(.+)"),s.get("text")?])?)?.truth()?{
let _ = s.get("_add_room")?.call(vec![s.get("steps")?,s.get("m")?.at(v(1i64))?])?;

}else{
if s.bind("m", s.get("re")?.m("fullmatch",vec![v("(?:(.+?) (помой|вымой|пропылесось)|(помой|вымой|пропылесось) (.+?)) вместо (уборки|мытья|мойки)"),s.get("text")?])?)?.truth()?{
s.set("step", s.get("steps")?.at(s.get("_position")?.call(vec![s.get("steps")?,{
let value=s.get("m")?.at(v(1i64))?;if value.truth()? {value} else { s.get("m")?.at(v(4i64))? }
}])?)?)?;

s.set("expected", {
if op("eq",vec![s.get("m")?.at(v(5i64))?,v("уборки")])?.truth()? { v("vacuum") } else { v("mop") }
})?;

if (op("ne",vec![s.get("step")?.at(v("kind"))?,v("vacuum")])?.truth()? || op("ne",vec![s.get("step")?.at(v("params"))?.at(v("mode"))?,s.get("expected")?])?.truth()?){
let _ = s.get("_reject")?.call(vec![v("В этом шаге указан другой режим уборки")])?;

}
{
let value={
if op("eq",vec![{
let value=s.get("m")?.at(v(2i64))?;if value.truth()? {value} else { s.get("m")?.at(v(3i64))? }
},v("пропылесось")])?.truth()? { v("vacuum") } else { v("mop") }
};s.get("step")?.at(v("params"))?.put(v("mode"),value)?;
}

}else{
if s.bind("m", s.get("re")?.m("fullmatch",vec![v("(?:замени|поменяй) (.+?) на (.+)|вместо (\\S+),? (.+)"),s.get("text")?])?)?.truth()?{
s.set("step", s.get("steps")?.at(s.get("_position")?.call(vec![s.get("steps")?,{
let value=s.get("m")?.at(v(1i64))?;if value.truth()? {value} else { s.get("m")?.at(v(3i64))? }
}.m("rstrip",vec![v(",")])?])?)?)?;

if op("ne",vec![s.get("step")?.at(v("kind"))?,v("vacuum")])?.truth()?{
let _ = s.get("_reject")?.call(vec![v("На комнату можно заменить только шаг уборки")])?;

}
{
let value=s.get("_unused_room")?.call(vec![s.get("steps")?,{
let value=s.get("m")?.at(v(2i64))?;if value.truth()? {value} else { s.get("m")?.at(v(4i64))? }
}])?;s.get("step")?.at(v("params"))?.put(v("room"),value)?;
}

}else{
let _ = s.get("_reject")?.call(vec![v("Уточни одну правку, например «замени коридор на спальню»")])?;

}

}

}

}

}
        }
    }
    Ok(Flow::Next)
}

fn handle_schedule(s: Scope) -> Body {
    s.set("due_at", s.import("taskboard", 1, "due_at")?)?;
    if s.get("_SHOP_ACTION")?
        .m("search", vec![s.get("phrase")?])?
        .truth()?
    {
        let _ = s
            .get("_reject")?
            .call(vec![v("Укажи только время без других команд")])?;
    }
    s.set(
        "phrase",
        s.get("phrase")?.m("removeprefix", vec![v("на ")])?,
    )?;

    if s.get("re")?
        .m(
            "fullmatch",
            vec![v("\\d{1,2}(?::\\d{2})?"), s.get("phrase")?],
        )?
        .truth()?
    {
        s.set("phrase", op("add", vec![v("в "), s.get("phrase")?])?)?;
    }
    if s.get("re")?
        .m(
            "match",
            vec![
                combine(vec![
                    v("^(?:"),
                    format_field(s.get("_WEEKDAY")?, "", v(""))?,
                    v(")\\b"),
                ])?,
                s.get("phrase")?,
            ],
        )?
        .truth()?
    {
        s.set("phrase", op("add", vec![v("в "), s.get("phrase")?])?)?;
    }
    if s.bind(
        "match",
        s.get("re")?.m(
            "match",
            vec![v("^(20\\d\\d)-(\\d\\d)-(\\d\\d)\\b"), s.get("phrase")?],
        )?,
    )?
    .truth()?
    {
        s.set(
            "phrase",
            op(
                "add",
                vec![
                    combine(vec![
                        format_field(s.get("match")?.at(v(3i64))?, "", v(""))?,
                        v("."),
                        format_field(s.get("match")?.at(v(2i64))?, "", v(""))?,
                        v("."),
                        format_field(s.get("match")?.at(v(1i64))?, "", v(""))?,
                    ])?,
                    s.get("phrase")?.at(slice(
                        s.get("match")?.m("end", vec![])?,
                        none(),
                        none(),
                    )?)?,
                ],
            )?,
        )?;
    }
    if op(
        "gt",
        vec![
            s.get("len")?.call(vec![s.get("re")?.m(
                "findall",
                vec![
                    combine(vec![
                        v("\\b"),
                        format_field(s.get("_DATE")?, "", v(""))?,
                        v("\\b"),
                    ])?,
                    s.get("phrase")?,
                ],
            )?])?,
            v(1i64),
        ],
    )?
    .truth()?
    {
        let _ = s.get("_reject")?.call(vec![v("Назови только одну дату")])?;
    }
    s.set(
        "phrase",
        s.get("re")?.m(
            "sub",
            vec![
                combine(vec![
                    v("^("),
                    format_field(s.get("_DATE")?, "", v(""))?,
                    v(") (\\d{1,2}:\\d\\d)$"),
                ])?,
                v("\\1 в \\2"),
                s.get("phrase")?,
            ],
        )?,
    )?;

    s.set(
        "date_only",
        s.get("re")?.m(
            "fullmatch",
            vec![
                combine(vec![
                    v("(?:в )?"),
                    format_field(s.get("_DATE")?, "", v(""))?,
                ])?,
                s.get("phrase")?,
            ],
        )?,
    )?;

    s.set("deadline", {
        let value = op("eq", vec![s.get("subject")?, v("срок")])?;
        if value.truth()? {
            value
        } else {
            s.get("bool")?.call(vec![
                s.get("re")?
                    .m("search", vec![v("\\bк "), s.get("phrase")?])?,
            ])?
        }
    })?;

    if (s.get("deadline")?.truth()?
        && (op("eq", vec![s.get("action")?, v("начни")])?.truth()?
            || op("eq", vec![s.get("subject")?, v("начало")])?.truth()?
            || s.get("phrase")?.has(v("после "))?))
    {
        let _ = s
            .get("_reject")?
            .call(vec![v("Отдельно назови начало и срок")])?;
    }
    if (s.get("date_only")?.truth()?
        && !(s.get("p")?.at(v("due"))?.truth()?)
        && s.get("p")?.at(v("deadline"))?.truth()?
        && op("ne", vec![s.get("action")?, v("начни")])?.truth()?
        && op("ne", vec![s.get("subject")?, v("начало")])?.truth()?)
    {
        s.set("deadline", v(true))?;
    }
    s.set("key", {
        if s.get("deadline")?.truth()? {
            v("deadline")
        } else {
            v("due")
        }
    })?;

    if s.get("date_only")?.truth()? {
        if !(s.get("p")?.at(s.get("key")?)?.truth()?) {
            let _ = s
                .get("_reject")?
                .call(vec![v("Уточни время, например «завтра в 18:00»")])?;
        }
        s.set(
            "clock",
            s.get("datetime")?
                .m(
                    "fromtimestamp",
                    vec![
                        s.get("p")?.at(s.get("key")?)?,
                        s.get("ZoneInfo")?.call(vec![s.get("tz")?])?,
                    ],
                )?
                .m("strftime", vec![v("%H:%M")])?,
        )?;

        s.set(
            "phrase",
            op(
                "iadd",
                vec![
                    s.get("phrase")?,
                    op("add", vec![v(" в "), s.get("clock")?])?,
                ],
            )?,
        )?;
    }
    if (!(s.get("phrase")?.truth()?)
        || (s.get("deadline")?.truth()?
            && op("eq", vec![s.get("phrase")?, v("сейчас")])?.truth()?))
    {
        let _ = s.get("_reject")?.call(vec![v("Нужны дата и время")])?;
    }
    s.set("due", {
        let value = s
            .get("due_at")?
            .call(vec![s.get("phrase")?, s.get("tz")?])?;
        if value.truth()? {
            value
        } else {
            s.get("time")?.m("time", vec![])?
        }
    })?;

    {
        let value = s.get("due")?;
        s.get("p")?.put(s.get("key")?, value)?;
    }
    if (s.get("p")?.at(v("deadline"))?.truth()?
        && op(
            "ge",
            vec![s.get("p")?.at(v("due"))?, s.get("p")?.at(v("deadline"))?],
        )?
        .truth()?)
    {
        let _ = s
            .get("_reject")?
            .call(vec![v("Начало должно быть раньше срока")])?;
    }
    if (s.get("deadline")?.truth()? && !(s.get("p")?.at(v("due"))?.truth()?)) {
        {
            let value = v("deadline");
            s.get("p")?.put(v("timing"), value)?;
        }
    } else {
        if (!(s.get("deadline")?.truth()?) && !(s.get("date_only")?.truth()?)) {
            {
                let value = {
                    if s.get("phrase")?.has(v("после "))? {
                        v("after")
                    } else {
                        v("start")
                    }
                };
                s.get("p")?.put(v("timing"), value)?;
            }
        }
    }
    Ok(Flow::Next)
}

fn handle_timing(s: Scope) -> Body {
    s.set("stamp", s.import("taskboard", 1, "stamp")?)?;
    s.set("caption", {
        if (s.get("p")?.at(v("deadline"))?.truth()? && !(s.get("p")?.at(v("due"))?.truth()?)) {
            v("Начало не задано")
        } else {
            op(
                "add",
                vec![
                    {
                        if op("eq", vec![s.get("p")?.at(v("timing"))?, v("after")])?.truth()? {
                            v("Не раньше ")
                        } else {
                            v("Начало ")
                        }
                    },
                    s.get("stamp")?
                        .call(vec![s.get("p")?.at(v("due"))?, s.get("tz")?])?,
                ],
            )?
        }
    })?;

    return Ok(Flow::Return(op(
        "add",
        vec![s.get("caption")?, {
            if s.get("p")?.at(v("deadline"))?.truth()? {
                op(
                    "add",
                    vec![
                        v(" · срок "),
                        s.get("stamp")?
                            .call(vec![s.get("p")?.at(v("deadline"))?, s.get("tz")?])?,
                    ],
                )?
            } else {
                v("")
            }
        }],
    )?));
    Ok(Flow::Next)
}

fn handle_edit_text(s: Scope) -> Body {
    s.set("t", s.get("normal")?.call(vec![s.get("text")?])?)?;

    s.set(
        "t",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:пожалуйста[, ]+|в (?:черновике|поручении|задании|плане)[, ]+)+"),
                v(""),
                s.get("t")?,
            ],
        )?,
    )?;

    s.set(
        "t",
        s.get("re")?
            .m("sub", vec![v(",? пожалуйста$"), v(""), s.get("t")?])?,
    )?;

    if s.get("re")?.m("match",vec![v("^(?:пропусти|поменяй|замени|добавь еще) (?:трек|песню|серию|рекламу|громкость|канал|фильм|язык|голос)\\b"),s.get("t")?])?.truth()?{
return Ok(Flow::Return(none()));

}
    if (s.get("_EDIT")?.m("match", vec![s.get("t")?])?.truth()?
        || (s.get("t")?.m("startswith", vec![v("добавь ")])?.truth()?
            && s.get("_room")?
                .call(vec![s.get("t")?.m("removeprefix", vec![v("добавь ")])?])?
                .truth()?))
    {
        return Ok(Flow::Return(s.get("t")?));
    }
    // Room-first requests and combined commands must reach the same validator.
    if (s.get("_EDIT")?.m("search", vec![s.get("t")?])?.truth()?
        && (s
            .get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:убери|удали|помой|вымой|пропылесось|пропусти)\\b"),
                    s.get("t")?,
                ],
            )?
            .truth()?
            || s.get("_UNSAFE")?.m("match", vec![s.get("t")?])?.truth()?
            || s.get("_SHOP_ACTION")?
                .m("match", vec![s.get("t")?])?
                .truth()?))
    {
        return Ok(Flow::Return(s.get("t")?));
    }
    Ok(Flow::Return(none()))
}

// Recognize a proposed edit, including ambiguous ones that need a 422.
fn handle_is_edit(s: Scope) -> Body {
    return Ok(Flow::Return(v(!s
        .get("_edit_text")?
        .call(vec![s.get("text")?])?
        .is(none()))));
    Ok(Flow::Next)
}

// Return a detached preview, None for unrelated speech, or 422 for unsafe edits.
fn handle_revise(s: Scope) -> Body {
    s.set("description", s.import("taskboard", 1, "description")?)?;
    s.set("t", s.get("_edit_text")?.call(vec![s.get("text")?])?)?;

    if s.get("t")?.is(none()) {
        return Ok(Flow::Return(none()));
    }
    if (op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("t")?])?, v(1000i64)],
    )?
    .truth()?
        || s.get("_UNSAFE")?.m("search", vec![s.get("t")?])?.truth()?
        || s.get("re")?
            .m("search", vec![v("[;?!]\\s*\\S"), s.get("text")?])?
            .truth()?)
    {
        let _ = s.get("_reject")?.call(vec![v(
            "Скажи одну правку без подтверждения, условий и других команд",
        )])?;
    }
    s.set("result", s.get("deepcopy")?.call(vec![s.get("payload")?])?)?;

    if s.bind("m", s.get("re")?.m("fullmatch",vec![v("(начни|перенеси|сдвинь|назначь|измени)(?: (задание|поручение|черновик|начало|срок))? (.+)"),s.get("t")?])?)?.truth()?{
let _ = s.get("_schedule")?.call(vec![s.get("result")?,s.get("m")?.at(v(1i64))?,s.get("m")?.at(v(2i64))?,s.get("m")?.at(v(3i64))?,s.get("tz")?])?;
{
let [part0,part1]=tuple(vec![s.get("_timing")?.call(vec![s.get("payload")?,s.get("tz")?])?,s.get("_timing")?.call(vec![s.get("result")?,s.get("tz")?])?])?.unpack()?;s.set("old", part0)?;
s.set("new", part1)?;

}

}else{
let _ = s.get("_edit_steps")?.call(vec![s.get("result")?.at(v("steps"))?,s.get("t")?])?;
if op("gt",vec![s.get("len")?.call(vec![s.get("result")?.at(v("steps"))?])?,v(12i64)])?.truth()?{
let _ = s.get("_reject")?.call(vec![v("В поручении может быть не больше 12 шагов")])?;

}
{
let [part0,part1]={
let s_gen=s.get("_rust_iter")?;let source=tuple(vec![s.get("payload")?,s.get("result")?])?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("p", item?)?;
io.emit(v(" / ").m("join",vec![s.get("map")?.call(vec![s.get("description")?,s.get("p")?.at(v("steps"))?])?])?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}.unpack()?;s.set("old", part0)?;
s.set("new", part1)?;

}

}
    if op("eq", vec![s.get("old")?, s.get("new")?])?.truth()? {
        let _ = s.get("_reject")?.call(vec![v("В черновике уже так")])?;
    }
    {
        let value = combine(vec![
            v("Было · "),
            format_field(s.get("old")?, "", v(""))?,
            v(". Теперь · "),
            format_field(s.get("new")?, "", v(""))?,
        ])?;
        s.get("result")?.put(v("difference"), value)?;
    }
    Ok(Flow::Return(s.get("result")?))
}
