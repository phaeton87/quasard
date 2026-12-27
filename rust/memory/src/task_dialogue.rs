use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "task_dialogue.requested" => finish(handle_requested(s)),
        "task_dialogue.operation" => finish(handle_operation(s)),
        "task_dialogue.continues_draft" => finish(handle_continues_draft(s)),
        "task_dialogue.change" => task(io.clone(), handle_change(s, io)),
        "task_dialogue.PanelDrafts___init__" => finish(handle_paneldrafts_init(s)),
        "task_dialogue.PanelDrafts_forget" => finish(handle_paneldrafts_forget(s)),
        "task_dialogue.PanelDrafts_show" => finish(handle_paneldrafts_show(s)),
        "task_dialogue.PanelDrafts_handle" => task(io.clone(), handle_paneldrafts_handle(s, io)),
        _ => Err(unknown(name)),
    }
}

// Only explicit proposals and recognized scenarios get a draft.
fn handle_requested(s: Scope) -> Body {
    s.set("t", s.get("normal")?.call(vec![s.get("text")?])?)?;

    if s.bind("m", s.get("_START")?.m("fullmatch", vec![s.get("t")?])?)?
        .truth()?
    {
        return Ok(Flow::Return(s.get("m")?.at(v(1i64))?));
    }
    if (s.get("t")?.has(v("придут гости"))?
        && s.get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:убрать|убери|купить|купи|помой|пропылесось)\\b"),
                    s.get("t")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    if (s.get("re")?.m("match",vec![v("^(?:включи .*сери[юа]|после (?:серии|фильма))"),s.get("t")?])?.truth()? && s.get("re")?.m("search",vec![v("после (?:серии|фильма|просмотра)|когда (?:она |он )?(?:закончится|досмотрю)"),s.get("t")?])?.truth()? && s.get("re")?.m("search",vec![v("выключи (?:телевизор|тв)|напомни"),s.get("t")?])?.truth()?){
return Ok(Flow::Return(s.get("text")?));

}
    if (s.get("panel")?.truth()?
        && s.get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:убери|помой|пропылесось|вымой|убрать|отправь пылесос)\\b"),
                    s.get("t")?,
                ],
            )?
            .truth()?
        && s.get("re")?
            .m(
                "search",
                vec![
                    v("\\b(?:потом|затем|когда закончи\\w*|после уборки|к приходу гостей)\\b"),
                    s.get("t")?,
                ],
            )?
            .truth()?)
    {
        return Ok(Flow::Return(s.get("text")?));
    }
    Ok(Flow::Return(none()))
}

fn handle_operation(s: Scope) -> Body {
    s.set("t", s.get("normal")?.call(vec![s.get("text")?])?)?;

    if s.get("_REVIEW")?.has(s.get("t")?)? {
        return Ok(Flow::Return(v("review")));
    }
    if s.get("_UNDO")?.has(s.get("t")?)? {
        return Ok(Flow::Return(v("undo")));
    }
    if s.get("re")?
        .m(
            "search",
            vec![
                v("\\b(?:подтверди (?:поручение|задание)|(?:удали|отмени) черновик)\\b"),
                s.get("t")?,
            ],
        )?
        .truth()?
    {
        // normal() strips quotation marks and question marks. Approval needs
        // the entire turn, not a quoted, negated or compound instruction.
        s.set(
            "exact",
            v(" ")
                .m(
                    "join",
                    vec![s.get("text")?.m("lower", vec![])?.m("split", vec![])?],
                )?
                .m("rstrip", vec![v("!.")])?,
        )?;

        if s.get("_CONFIRM")?.has(s.get("exact")?)? {
            return Ok(Flow::Return(v("confirm")));
        }
        if s.get("_DELETE")?.has(s.get("exact")?)? {
            return Ok(Flow::Return(v("discard")));
        }
        if !(s
            .get("re")?
            .m(
                "match",
                vec![v("^(?:напомни|запиши|сохрани)\\b"), s.get("t")?],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(v("unsafe")));
        }
    }
    s.set("is_edit", s.import("draft_edits", 1, "is_edit")?)?;
    if s.get("is_edit")?.call(vec![s.get("text")?])?.truth()? {
        return Ok(Flow::Return(v("revise")));
    }
    Ok(Flow::Return(none()))
}

fn handle_continues_draft(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = v(!s.get("operation")?.call(vec![s.get("text")?])?.is(none()));
        if value.truth()? {
            value
        } else {
            v(set(vec![
                v("да"),
                v("нет"),
                v("запускай"),
                v("подтверждаю"),
                v("отмена"),
            ])?
            .has(s.get("normal")?.call(vec![s.get("text")?])?)?)
        }
    }));
    Ok(Flow::Next)
}

async fn handle_change(s: Scope, io: Events) -> Body {
    if op("eq", vec![s.get("op")?, v("review")])?.truth()? {
        return Ok(Flow::Return(
            s.get("board")?
                .m("current_draft", vec![s.get("owner")?, s.get("draft_id")?])?,
        ));
    }
    if !tuple(vec![v("revise"), v("undo")])?.has(s.get("op")?)? {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Неизвестная правка")])?,
        ));
    }
    s.set(
        "result",
        io.wait(s.get("board")?.m(
            "api",
            vec![
                s.get("owner")?,
                s.get("dict")?.kw(
                    vec![],
                    vec![
                        ("kind", v("draft")),
                        ("id", s.get("draft_id")?),
                        ("rev", s.get("rev")?),
                        ("action", s.get("op")?),
                        ("value", s.get("text")?),
                    ],
                )?,
            ],
        )?)
        .await?,
    )?;

    Ok(Flow::Return(s.get("result")?.at(v("card"))?))
}

fn handle_paneldrafts_init(s: Scope) -> Body {
    {
        let value = dict(vec![])?;
        s.get("self")?.field("focus", value)?;
    }
    Ok(Flow::Next)
}

fn handle_paneldrafts_forget(s: Scope) -> Body {
    if !s.get("session")?.is(none()) {
        s.set(
            "session",
            s.get("hashlib")?
                .m("sha256", vec![s.get("session")?.m("encode", vec![])?])?
                .m("digest", vec![])?,
        )?;
    }
    for item in s
        .get("list")?
        .call(vec![s.get("self")?.attr("focus")?])?
        .items()?
    {
        s.set("key", item?)?;
        {
            let [part0, part1, part2] = s.get("key")?.unpack()?;
            s.set("user", part0)?;
            s.set("login", part1)?;
            s.set("tid", part2)?;
        }
        if (op("eq", vec![s.get("user")?, s.get("owner")?])?.truth()?
            && (s.get("session")?.is(none())
                || op("eq", vec![s.get("session")?, s.get("login")?])?.truth()?)
            && (s.get("topic")?.is(none())
                || op("eq", vec![s.get("topic")?, s.get("tid")?])?.truth()?))
        {
            let _ = s
                .get("self")?
                .attr("focus")?
                .m("pop", vec![s.get("key")?, none()])?;
        }
    }
    Ok(Flow::Next)
}

fn handle_paneldrafts_show(s: Scope) -> Body {
    s.set(
        "key",
        tuple(vec![s.get("owner")?, s.get("session")?, s.get("topic")?])?,
    )?;

    // A new draft supersedes any different draft in the shared thread.
    // Keep peer revisions of this same draft for optimistic locking.
    for item in s
        .get("list")?
        .call(vec![s.get("self")?.attr("focus")?.m("items", vec![])?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("other", part0)?;
            s.set("ref", part1)?;
        }
        if (op("eq", vec![s.get("other")?.at(v(0i64))?, s.get("owner")?])?.truth()?
            && op("eq", vec![s.get("other")?.at(v(2i64))?, s.get("topic")?])?.truth()?
            && op(
                "ne",
                vec![s.get("ref")?.attr("id")?, s.get("card")?.at(v("id"))?],
            )?
            .truth()?)
        {
            let _ = s
                .get("self")?
                .attr("focus")?
                .m("pop", vec![s.get("other")?])?;
        }
    }
    let _ = s
        .get("self")?
        .attr("focus")?
        .m("pop", vec![s.get("key")?, none()])?;
    if op(
        "ge",
        vec![
            s.get("len")?.call(vec![s.get("self")?.attr("focus")?])?,
            v(256i64),
        ],
    )?
    .truth()?
    {
        let _ = s.get("self")?.attr("focus")?.m(
            "pop",
            vec![s.get("next")?.call(vec![
                s.get("iter")?.call(vec![s.get("self")?.attr("focus")?])?,
            ])?],
        )?;
    }
    {
        let value = s.get("Focus")?.call(vec![
            s.get("card")?.at(v("id"))?,
            s.get("card")?.at(v("rev"))?,
            op(
                "add",
                vec![s.get("time")?.m("monotonic", vec![])?, v(1800i64)],
            )?,
        ])?;
        s.get("self")?.attr("focus")?.put(s.get("key")?, value)?;
    }
    return Ok(Flow::Return(v("\n").m(
        "join",
        vec![list({
            let mut args = Vec::new();
            args.push(op(
                "add",
                vec![
                    v("Черновик в «Поручениях» · "),
                    s.get("card")?.at(v("label"))?,
                ],
            )?);
            args.push(s.get("card")?.at(v("summary"))?);
            for item in s.get("card")?.at(v("lines"))?.items()? {
                args.push(item?);
            }
            args.push({
                if s.get("any")?
                    .call(vec![{
                        let s_gen = s.get("_rust_iter")?;
                        let source = s.get("card")?.at(v("actions"))?;
                        let s = s.child()?;
                        let io = Events::default();
                        let job = task(io.clone(), async move {
                            for item in source.items()? {
                                s.set("a", item?)?;
                                io.emit(op(
                                    "eq",
                                    vec![s.get("a")?.at(v("action"))?, v("confirm")],
                                )?)
                                .await?;
                            }
                            Ok(Flow::Next)
                        })?;
                        s_gen.call(vec![job])?
                    }])?
                    .truth()?
                {
                    v("Можешь написать правку. Для запуска открой «Поручения» и подтверди шаги.")
                } else {
                    v("Укажи время начала до срока, например «Начни завтра в шесть вечера».")
                }
            });
            args
        })?],
    )?));
    Ok(Flow::Next)
}

async fn handle_paneldrafts_handle(s: Scope, io: Events) -> Body {
    s.set("report", s.import("task_status", 1, "report")?)?;
    s.set(
        "key",
        tuple(vec![
            s.get("owner")?,
            s.get("hashlib")?
                .m("sha256", vec![s.get("session")?.m("encode", vec![])?])?
                .m("digest", vec![])?,
            s.get("topic")?,
        ])?,
    )?;

    s.set(
        "previous",
        s.get("self")?
            .attr("focus")?
            .m("get", vec![s.get("key")?])?,
    )?;

    if (s.get("previous")?.truth()?
        && op(
            "le",
            vec![
                s.get("previous")?.attr("expires")?,
                s.get("time")?.m("monotonic", vec![])?,
            ],
        )?
        .truth()?)
    {
        let _ = s
            .get("self")?
            .attr("focus")?
            .m("pop", vec![s.get("key")?])?;
        s.set("previous", none())?;
    }
    s.set("op", s.get("operation")?.call(vec![s.get("text")?])?)?;

    s.set(
        "source",
        s.get("requested")?
            .kw(vec![s.get("text")?], vec![("panel", v(true))])?,
    )?;

    match (match async{if op("eq",vec![s.get("op")?,v("unsafe")])?.truth()?{
return Ok(Flow::Return(v("Ничего не меняю. Проверь шаги в «Поручениях».")));

}
if !s.get("source")?.is(none()){
let _ = s.get("self")?.attr("focus")?.m("pop",vec![s.get("key")?,none()])?;
if !(s.get("source")?.truth()?){
return Ok(Flow::Return(v("Что включить в поручение? Напиши, например, «Составь поручение, завтра в 18:00 убери кухню».")));

}
s.set("card", io.wait(s.get("board")?.m("api",vec![s.get("owner")?,s.get("dict")?.kw(vec![],vec![("action",v("preview")),("text",s.get("source")?)])?])?).await?.at(v("card"))?)?;

return Ok(Flow::Return(s.get("self")?.m("show",{
let mut args=Vec::new();for item in s.get("key")?.items()?{args.push(item?);}args.push(s.get("card")?);args
})?));

}
if tuple(vec![v("confirm"),v("discard")])?.has(s.get("op")?)?{
return Ok(Flow::Return(v("Открой «Поручения» и выбери действие в актуальной карточке. Ничего не меняю.")));

}
if (op("eq",vec![s.get("op")?,v("review")])?.truth()? && !(s.get("previous")?.truth()?)){
// A second client may explicitly request the one draft from this named topic.
s.set("refs", {
let source=s.get("self")?.attr("focus")?.m("items",vec![])?;let s=s.child()?;let out=set(vec![])?;for item in source.items()?{
{
let [part0,part1]=item?.unpack()?;{
let [part0,part1,part2]=part0.unpack()?;s.set("user", part0)?;
s.set("_", part1)?;
s.set("tid", part2)?;

}s.set("f", part1)?;

}if !((s.get("topic")?.truth()? && op("eq",vec![s.get("user")?,s.get("owner")?])?.truth()? && op("eq",vec![s.get("tid")?,s.get("topic")?])?.truth()? && op("gt",vec![s.get("f")?.attr("expires")?,s.get("time")?.m("monotonic",vec![])?])?.truth()?)){continue;}out.m("add",vec![s.get("f")?.attr("id")?])?;
}out
})?;

if op("ne",vec![s.get("len")?.call(vec![s.get("refs")?])?,v(1i64)])?.truth()?{
return Ok(Flow::Return(v("Открой нужную карточку в «Поручениях».")));

}
return Ok(Flow::Return(s.get("self")?.m("show",{
let mut args=Vec::new();for item in s.get("key")?.items()?{args.push(item?);}args.push(s.get("board")?.m("current_draft",vec![s.get("owner")?,s.get("refs")?.m("pop",vec![])?])?);args
})?));

}
if (s.get("previous")?.truth()? && s.get("op")?.truth()?){
s.set("card", io.wait(s.get("change")?.call(vec![s.get("board")?,s.get("owner")?,s.get("previous")?.attr("id")?,s.get("previous")?.attr("rev")?,s.get("op")?,s.get("text")?])?).await?)?;

return Ok(Flow::Return(s.get("self")?.m("show",{
let mut args=Vec::new();for item in s.get("key")?.items()?{args.push(item?);}args.push(s.get("card")?);args
})?));

}
if (!(s.get("previous")?.truth()?) && tuple(vec![v("revise"),v("undo")])?.has(s.get("op")?)?){
// A peer or a restarted server can see a preview in the shared
// transcript without having a revision it may safely change.
s.set("peers", s.get("any")?.call(vec![{
let s_gen=s.get("_rust_iter")?;let source=s.get("self")?.attr("focus")?.m("items",vec![])?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
{
let [part0,part1]=item?.unpack()?;{
let [part0,part1,part2]=part0.unpack()?;s.set("user", part0)?;
s.set("_", part1)?;
s.set("tid", part2)?;

}s.set("ref", part1)?;

}io.emit({
let value=op("eq",vec![s.get("user")?,s.get("owner")?])?;if !value.truth()? {value} else { {
let value=op("eq",vec![s.get("tid")?,s.get("topic")?])?;if !value.truth()? {value} else { op("gt",vec![s.get("ref")?.attr("expires")?,s.get("time")?.m("monotonic",vec![])?])? }
} }
}).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}])?)?;

s.set("last", {
if s.get("topic")?.truth()? { none() } else { s.get("board")?.attr("db")?.m("execute",vec![v("SELECT content FROM history WHERE device=? AND role='assistant'\n                       AND created>? ORDER BY id DESC LIMIT 1"),tuple(vec![s.get("owner")?,op("sub",vec![s.get("time")?.m("time",vec![])?,v(1800i64)])?])?])?.m("fetchone",vec![])? }
})?;

if (s.get("peers")?.truth()? || (s.get("last")?.truth()? && s.get("last")?.at(v(0i64))?.m("startswith",vec![v("Черновик в «Поручениях»")])?.truth()?)){
return Ok(Flow::Return(v("Черновик в «Поручениях» открыт в другом сеансе или устарел. Открой нужную карточку.")));

}

}
if (op("eq",vec![s.get("op")?,v("undo")])?.truth()? && s.get("normal")?.call(vec![s.get("text")?])?.has(v("правк"))?){
return Ok(Flow::Return(v("Открой нужную карточку в «Поручениях» и отмени правку там.")));

}
if s.bind("answer", s.get("report")?.call(vec![s.get("board")?.attr("a")?,s.get("owner")?,s.get("text")?])?)?.truth()?{
return Ok(Flow::Return(s.get("answer")?));

}
if s.get("batch")?.truth()?{
s.set("card", io.wait(s.get("board")?.m("api",vec![s.get("owner")?,s.get("dict")?.kw(vec![],vec![("action",v("preview")),("text",s.get("text")?)])?])?).await?.at(v("card"))?)?;

return Ok(Flow::Return(s.get("self")?.m("show",{
let mut args=Vec::new();for item in s.get("key")?.items()?{args.push(item?);}args.push(s.get("card")?);args
})?));

}
let _ = s.get("self")?.attr("forget")?.kw(vec![s.get("owner")?],vec![("topic",s.get("topic")?)])?;
Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,s.get("HTTPException")?)=>{s.set("error",exception(&failure))?;(||->Body{if (s.get("previous")?.truth()? && op("eq",vec![s.get("error")?.attr("status_code")?,v(409i64)])?.truth()? && op("ne",vec![s.get("op")?,v("review")])?.truth()?){
return Ok(Flow::Return(v("Черновик изменился или недоступен. Правку не применила. Напиши «Покажи черновик».")));

}
if op("eq",vec![s.get("error")?.attr("status_code")?,v(409i64)])?.truth()?{
let _ = s.get("self")?.attr("focus")?.m("pop",vec![s.get("key")?,none()])?;

}
return Ok(Flow::Return(s.get("str")?.call(vec![s.get("error")?.attr("detail")?])?));
Ok(Flow::Next)})()},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}
    Ok(Flow::Return(none()))
}
