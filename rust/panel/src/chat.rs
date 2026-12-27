use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "chat.schema" => finish(handle_schema(s)),
        "chat.number" => finish(handle_number(s)),
        "chat.bounded" => finish(handle_bounded(s)),
        "chat.rows" => finish(handle_rows(s)),
        "chat.conflict" => finish(handle_conflict(s)),
        "chat.private" => finish(handle_private(s)),
        "chat.Transfer___init__" => finish(handle_transfer_init(s)),
        "chat.Transfer_cancel" => finish(handle_transfer_cancel(s)),
        "chat.Transfer_emit" => task(io.clone(), handle_transfer_emit(s, io)),
        "chat.Transfer_produce" => task(io.clone(), handle_transfer_produce(s, io)),
        "chat.Transfer_events" => task(io.clone(), handle_transfer_events(s, io)),
        "chat.Transfer_response" => finish(handle_transfer_response(s)),
        "chat.Hub___init__" => finish(handle_hub_init(s)),
        "chat.Hub_invalidate" => finish(handle_hub_invalidate(s)),
        "chat.Hub_purge" => finish(handle_hub_purge(s)),
        "chat.Hub_topic" => finish(handle_hub_topic(s)),
        "chat.Hub_page" => finish(handle_hub_page(s)),
        "chat.Hub_history" => finish(handle_hub_history(s)),
        "chat.Hub_message" => finish(handle_hub_message(s)),
        "chat.Hub_receipt" => finish(handle_hub_receipt(s)),
        "chat.Hub_launch" => finish(handle_hub_launch(s)),
        "chat.Hub_current" => finish(handle_hub_current(s)),
        "chat.Hub_save" => finish(handle_hub_save(s)),
        "chat.Hub_action" => task(io.clone(), handle_hub_action(s, io)),
        "chat.Hub_decision" => finish(handle_hub_decision(s)),
        "chat.Hub_relevant_callback" => finish(handle_hub_relevant_callback(s)),
        "chat.Hub_relevant" => task(io.clone(), handle_hub_relevant(s, io)),
        "chat.Hub_index" => task(io.clone(), handle_hub_index(s, io)),
        "chat.Hub_recall_callback_2" => finish(handle_hub_recall_callback_2(s)),
        "chat.Hub_recall" => task(io.clone(), handle_hub_recall(s, io)),
        "chat.Hub_sources" => finish(handle_hub_sources(s)),
        "chat.Hub_search_callback_3" => finish(handle_hub_search_callback_3(s)),
        "chat.Hub_search" => task(io.clone(), handle_hub_search(s, io)),
        _ => Err(unknown(name)),
    }
}

fn handle_schema(s: Scope) -> Body {
    let _ = s.get("db")?.m("executescript",vec![v("\n    CREATE TABLE IF NOT EXISTS chat_topics(\n        id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, title TEXT NOT NULL,\n        pinned INTEGER DEFAULT 0, archived INTEGER DEFAULT 0, rev INTEGER DEFAULT 1, updated REAL NOT NULL);\n    CREATE INDEX IF NOT EXISTS topics_owner ON chat_topics(owner,pinned,updated);\n    CREATE TABLE IF NOT EXISTS chat_messages(\n        id INTEGER PRIMARY KEY AUTOINCREMENT, topic INTEGER NOT NULL, role TEXT NOT NULL, content TEXT NOT NULL,\n        created REAL NOT NULL, source TEXT, effort TEXT, rid TEXT);\n    CREATE INDEX IF NOT EXISTS topic_history ON chat_messages(topic,id);\n    CREATE TABLE IF NOT EXISTS chat_receipts(\n        owner TEXT NOT NULL, rid TEXT NOT NULL, topic INTEGER NOT NULL, stamp TEXT NOT NULL, created REAL NOT NULL,\n        answer INTEGER, source TEXT, effort TEXT, PRIMARY KEY(owner,rid));\n    CREATE INDEX IF NOT EXISTS receipt_message ON chat_receipts(owner,topic,answer);\n    CREATE TRIGGER IF NOT EXISTS forget_receipt AFTER DELETE ON history BEGIN\n        UPDATE chat_receipts SET answer=NULL WHERE owner=old.device AND topic=0 AND answer=old.id;\n    END;\n    CREATE TABLE IF NOT EXISTS chat_decisions(\n        id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, topic INTEGER, message INTEGER,\n        text TEXT NOT NULL, created REAL NOT NULL, replaces INTEGER, current INTEGER DEFAULT 1);\n    CREATE TRIGGER IF NOT EXISTS forget_quick_source AFTER DELETE ON history BEGIN\n        UPDATE chat_decisions SET message=NULL WHERE owner=old.device AND topic=0 AND message=old.id;\n    END;\n    CREATE TABLE IF NOT EXISTS decision_vectors(id INTEGER PRIMARY KEY, model TEXT, vec BLOB);\n    CREATE TABLE IF NOT EXISTS decision_links(owner TEXT,topic INTEGER,answer INTEGER,decision INTEGER,\n        PRIMARY KEY(owner,topic,answer,decision));\n    CREATE TRIGGER IF NOT EXISTS clear_links AFTER DELETE ON chat_decisions BEGIN\n        DELETE FROM decision_vectors WHERE id=old.id;\n        DELETE FROM decision_links WHERE decision=old.id;\n    END;\n    CREATE TRIGGER IF NOT EXISTS clear_vector AFTER UPDATE OF current ON chat_decisions BEGIN\n        DELETE FROM decision_vectors WHERE id=old.id;\n    END;\n    CREATE TRIGGER IF NOT EXISTS clear_quick_links AFTER DELETE ON history BEGIN\n        DELETE FROM decision_links WHERE owner=old.device AND topic=0 AND answer=old.id;\n    END;\n    CREATE TRIGGER IF NOT EXISTS clear_topic_links AFTER DELETE ON chat_topics BEGIN\n        DELETE FROM decision_links WHERE owner=old.owner AND topic=old.id;\n    END;\n    CREATE INDEX IF NOT EXISTS decisions_owner ON chat_decisions(owner,current);\n    ")])?;
    Ok(Flow::Next)
}

fn handle_number(s: Scope) -> Body {
    if (!s
        .get("type")?
        .call(vec![s.get("value")?])?
        .is(s.get("int")?)
        || !({
            let left = v(0i64);
            let right = s.get("value")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = op("pow", vec![v(2i64), v(63i64)])?;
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
        .truth()?))
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Неверный номер")])?,
        ));
    }
    Ok(Flow::Return(s.get("value")?))
}

fn handle_bounded(s: Scope) -> Body {
    if (!(s
        .get("isinstance")?
        .call(vec![s.get("value")?, s.get("str")?])?
        .truth()?)
        || !({
            let left = v(1i64);
            let right = s
                .get("len")?
                .call(vec![s.get("value")?.m("strip", vec![])?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("limit")?;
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
        .truth()?))
    {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(422i64),
            combine(vec![
                v("Нужно от 1 до "),
                format_field(s.get("limit")?, "", v(""))?,
                v(" символов"),
            ])?,
        ])?));
    }
    Ok(Flow::Return(s.get("value")?.m("strip", vec![])?))
}

fn handle_rows(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source = s
            .get("db")?
            .m("execute", vec![s.get("sql")?, s.get("args")?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            out.m("append", vec![s.get("dict")?.call(vec![s.get("r")?])?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_conflict(s: Scope) -> Body {
    return Err(error(
        s.get("HTTPException")?
            .call(vec![v(409i64), v("Данные изменились. Открой ещё раз.")])?,
    ));
    Ok(Flow::Next)
}

fn handle_private(s: Scope) -> Body {
    s.set(
        "personal",
        s.get("store")?
            .m("setting", vec![s.get("owner")?, v("chat_private")])?,
    )?;

    if !s.get("personal")?.is(none()) {
        return Ok(Flow::Return(s.get("bool")?.call(vec![s.get("personal")?])?));
    }
    return Ok(Flow::Return(s.get("bool")?.call(vec![{
        let value = s
            .get("store")?
            .m("setting", vec![s.get("owner")?, v("private")])?;
        if value.truth()? {
            value
        } else {
            s.get("store")?.m(
                "setting",
                vec![
                    s.get("store")?
                        .m("household", vec![s.get("owner")?])?
                        .at(v(0i64))?,
                    v("private"),
                ],
            )?
        }
    }])?));
    Ok(Flow::Next)
}

fn handle_transfer_init(s: Scope) -> Body {
    {
        let [part0, part1, part2] =
            tuple(vec![s.get("hub")?, s.get("key")?, s.get("session")?])?.unpack()?;
        {
            let value = part0;
            s.get("self")?.field("hub", value)?;
        }
        {
            let value = part1;
            s.get("self")?.field("key", value)?;
        }
        {
            let value = part2;
            s.get("self")?.field("session", value)?;
        }
    }
    {
        let [part0, part1, part2] =
            tuple(vec![s.get("topic")?, s.get("stamp")?, s.get("temporary")?])?.unpack()?;
        {
            let value = part0;
            s.get("self")?.field("topic", value)?;
        }
        {
            let value = part1;
            s.get("self")?.field("stamp", value)?;
        }
        {
            let value = part2;
            s.get("self")?.field("temporary", value)?;
        }
    }
    {
        let value = {
            if s.get("core")?.truth()? {
                s.get("core")?.m("ChatFrames", vec![])?
            } else {
                list(vec![])?
            }
        };
        s.get("self")?.field("frames", value)?;
    }
    {
        let value = s.get("asyncio")?.m("Event", vec![])?;
        s.get("self")?.field("signal", value)?;
    }
    {
        let value = v(0i64);
        s.get("self")?.field("subscribers", value)?;
    }
    {
        let value = none();
        {
            let value = value.clone();
            s.get("self")?.field("expiry", value)?;
        }
        {
            let value = value.clone();
            s.get("self")?.field("task", value)?;
        }
    }
    {
        let value = v(false);
        s.get("self")?.field("closed", value)?;
    }
    Ok(Flow::Next)
}

fn handle_transfer_cancel(s: Scope) -> Body {
    {
        let value = v(true);
        s.get("self")?.field("closed", value)?;
    }
    if s.get("self")?
        .attr("hub")?
        .attr("active")?
        .m("get", vec![s.get("self")?.attr("key")?])?
        .is(s.get("self")?)
    {
        let _ = s
            .get("self")?
            .attr("hub")?
            .attr("active")?
            .m("pop", vec![s.get("self")?.attr("key")?])?;
    }
    if s.get("self")?.attr("expiry")?.truth()? {
        let _ = s.get("self")?.attr("expiry")?.m("cancel", vec![])?;
    }
    if (s.get("self")?.attr("task")?.truth()?
        && !(s.get("self")?.attr("task")?.m("done", vec![])?.truth()?)
        && !s
            .get("self")?
            .attr("task")?
            .is(s.get("asyncio")?.m("current_task", vec![])?))
    {
        let _ = s.get("self")?.attr("task")?.m("cancel", vec![])?;
    }
    let _ = s.get("self")?.attr("frames")?.m("clear", vec![])?;
    let _ = s.get("self")?.attr("signal")?.m("set", vec![])?;
    Ok(Flow::Next)
}

async fn handle_transfer_emit(s: Scope, io: Events) -> Body {
    if s.get("self")?.attr("closed")?.truth()? {
        return Err(error(s.get("asyncio")?.attr("CancelledError")?));
    }
    if s.get("core")?.truth()? {
        let _ = s.get("self")?.attr("frames")?.m(
            "append",
            vec![
                s.get("json")?
                    .attr("dumps")?
                    .kw(vec![s.get("event")?], vec![("ensure_ascii", v(false))])?,
            ],
        )?;
    } else {
        if (op(
            "ge",
            vec![
                s.get("len")?.call(vec![s.get("self")?.attr("frames")?])?,
                v(32768i64),
            ],
        )?
        .truth()?
            && op("eq", vec![s.get("event")?.at(v("type"))?, v("delta")])?.truth()?)
        {
            return Err(error(
                s.get("ValueError")?
                    .call(vec![v("Ответ слишком длинный")])?,
            ));
        }
        let _ = s.get("self")?.attr("frames")?.m(
            "append",
            vec![s.get("dict")?.kw(
                vec![s.get("event")?],
                vec![(
                    "seq",
                    op(
                        "add",
                        vec![
                            s.get("len")?.call(vec![s.get("self")?.attr("frames")?])?,
                            v(1i64),
                        ],
                    )?,
                )],
            )?],
        )?;
    }
    let _ = s.get("self")?.attr("signal")?.m("set", vec![])?;
    Ok(Flow::Next)
}

async fn handle_transfer_produce(s: Scope, io: Events) -> Body {
    match ({
        let pending: Body = match async {
            s.set(
                "result",
                io.wait(
                    s.get("callback")?
                        .call(vec![s.get("self")?.attr("emit")?])?,
                )
                .await?,
            )?;

            let _ = io
                .wait(s.get("self")?.m(
                    "emit",
                    vec![{
                        let map = dict(vec![])?;
                        map.put(v("type"), v("done"))?;
                        map.m("update", vec![s.get("result")?])?;
                        map
                    }],
                )?)
                .await?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("asyncio")?.attr("CancelledError")?) => {
                (|| -> Body {
                    return Err(failure);
                    Ok(Flow::Next)
                })()
            }
            Err(failure) if matches(&failure, s.get("Exception")?) => {
                async {
                    let _ = io
                        .wait(
                            s.get("self")?
                                .m("emit", vec![dict(vec![(v("type"), v("error"))])?])?,
                        )
                        .await?;
                    Ok::<Flow, PyErr>(Flow::Next)
                }
                .await
            }
            value => value,
        };
        match (|| -> Body {
            let _ = s.get("self")?.attr("signal")?.m("set", vec![])?;
            // A slow reader is still connected. Start the grace period on detach,
            // or here if the response never acquired a subscriber.
            if (!(s.get("self")?.attr("closed")?.truth()?)
                && !(s.get("self")?.attr("subscribers")?.truth()?)
                && !(s.get("self")?.attr("expiry")?.truth()?))
            {
                {
                    let value = s
                        .get("asyncio")?
                        .m("get_running_loop", vec![])?
                        .m("call_later", vec![v(30i64), s.get("self")?.attr("cancel")?])?;
                    s.get("self")?.field("expiry", value)?;
                }
            }
            Ok(Flow::Next)
        })()? {
            Flow::Next => {}
            other => return Ok(other),
        }
        pending
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

async fn handle_transfer_events(s: Scope, io: Events) -> Body {
    {
        let value = op("iadd", vec![s.get("self")?.attr("subscribers")?, v(1i64)])?;
        s.get("self")?.field("subscribers", value)?;
    }
    if s.get("self")?.attr("expiry")?.truth()? {
        let _ = s.get("self")?.attr("expiry")?.m("cancel", vec![])?;
        {
            let value = none();
            s.get("self")?.field("expiry", value)?;
        }
    }
    match ({
        let pending: Body = async {
            while !(s.get("self")?.attr("closed")?.truth()?) {
                if op(
                    "lt",
                    vec![
                        s.get("after")?,
                        s.get("len")?.call(vec![s.get("self")?.attr("frames")?])?,
                    ],
                )?
                .truth()?
                {
                    if s.get("core")?.truth()? {
                        {
                            let [part0, part1] = s
                                .get("self")?
                                .attr("frames")?
                                .m("read", vec![s.get("after")?])?
                                .unpack()?;
                            s.set("delta", part0)?;
                            s.set("data", part1)?;
                        }
                    } else {
                        s.set("event", s.get("self")?.attr("frames")?.at(s.get("after")?)?)?;

                        s.set(
                            "delta",
                            op("eq", vec![s.get("event")?.at(v("type"))?, v("delta")])?,
                        )?;

                        s.set(
                            "data",
                            op(
                                "add",
                                vec![
                                    s.get("json")?.attr("dumps")?.kw(
                                        vec![s.get("event")?],
                                        vec![("ensure_ascii", v(false))],
                                    )?,
                                    v("\n"),
                                ],
                            )?
                            .m("encode", vec![])?,
                        )?;
                    }
                    s.set("after", op("iadd", vec![s.get("after")?, v(1i64)])?)?;

                    let _ = io.emit(s.get("data")?).await?;
                    if !(s.get("delta")?.truth()?) {
                        break;
                    }
                } else {
                    if s.get("self")?.attr("task")?.m("done", vec![])?.truth()? {
                        break;
                    } else {
                        let _ = s.get("self")?.attr("signal")?.m("clear", vec![])?;
                        match (match async {
                            let _ = io
                                .wait(s.get("asyncio")?.m(
                                    "wait_for",
                                    vec![
                                        s.get("self")?.attr("signal")?.m("wait", vec![])?,
                                        v(15i64),
                                    ],
                                )?)
                                .await?;
                            Ok::<Flow, PyErr>(Flow::Next)
                        }
                        .await
                        {
                            Err(failure) if matches(&failure, s.get("TimeoutError")?) => {
                                async {
                                    let _ = io.emit(bytes(&[10])).await?;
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
                }
            }
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await;
        match (|| -> Body {
            {
                let value = op("isub", vec![s.get("self")?.attr("subscribers")?, v(1i64)])?;
                s.get("self")?.field("subscribers", value)?;
            }
            if (!(s.get("self")?.attr("closed")?.truth()?)
                && !(s.get("self")?.attr("subscribers")?.truth()?))
            {
                if s.get("self")?.attr("temporary")?.truth()? {
                    let _ = s.get("self")?.m("cancel", vec![])?;
                } else {
                    if !(s.get("self")?.attr("expiry")?.truth()?) {
                        {
                            let value = s
                                .get("asyncio")?
                                .m("get_running_loop", vec![])?
                                .m("call_later", vec![v(30i64), s.get("self")?.attr("cancel")?])?;
                            s.get("self")?.field("expiry", value)?;
                        }
                    }
                }
            }
            Ok(Flow::Next)
        })()? {
            Flow::Next => {}
            other => return Ok(other),
        }
        pending
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_transfer_response(s: Scope) -> Body {
    if op(
        "gt",
        vec![
            s.get("after")?,
            s.get("len")?.call(vec![s.get("self")?.attr("frames")?])?,
        ],
    )?
    .truth()?
    {
        let _ = s.get("conflict")?.call(vec![])?;
    }
    return Ok(Flow::Return(s.get("StreamingResponse")?.kw(
        vec![s.get("self")?.m("events", vec![s.get("after")?])?],
        vec![
            ("media_type", v("application/x-ndjson")),
            (
                "headers",
                dict(vec![
                    (v("X-Accel-Buffering"), v("no")),
                    (v("Cache-Control"), v("no-store, no-transform")),
                ])?,
            ),
        ],
    )?));
    Ok(Flow::Next)
}

fn handle_hub_init(s: Scope) -> Body {
    {
        let value = s.get("assistant")?;
        s.get("self")?.field("a", value)?;
    }
    {
        let value = s.get("assistant")?.attr("store")?;
        s.get("self")?.field("store", value)?;
    }
    {
        let value = s.get("self")?.attr("store")?.attr("db")?;
        s.get("self")?.field("db", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("active", value)?;
    }
    {
        let value = dict(vec![])?;
        s.get("self")?.field("generations", value)?;
    }
    s.set("PanelDrafts", s.import("task_dialogue", 1, "PanelDrafts")?)?;
    {
        let value = s.get("PanelDrafts")?.call(vec![])?;
        s.get("self")?.field("drafts", value)?;
    }
    Ok(Flow::Next)
}

fn handle_hub_invalidate(s: Scope) -> Body {
    let _ = s.get("self")?.attr("drafts")?.m(
        "forget",
        vec![s.get("owner")?, s.get("session")?, s.get("topic")?],
    )?;
    if (s.get("session")?.is(none()) && s.get("topic")?.is(none())) {
        {
            let value = op(
                "add",
                vec![
                    s.get("self")?
                        .attr("generations")?
                        .m("get", vec![s.get("owner")?, v(0i64)])?,
                    v(1i64),
                ],
            )?;
            s.get("self")?
                .attr("generations")?
                .put(s.get("owner")?, value)?;
        }
    }
    for item in s
        .get("list")?
        .call(vec![s.get("self")?.attr("active")?.m("items", vec![])?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            {
                let [part0, part1] = part0.unpack()?;
                s.set("user", part0)?;
                s.set("_", part1)?;
            }
            s.set("transfer", part1)?;
        }
        if (op("eq", vec![s.get("user")?, s.get("owner")?])?.truth()?
            && (s.get("session")?.is(none())
                || op(
                    "eq",
                    vec![s.get("transfer")?.attr("session")?, s.get("session")?],
                )?
                .truth()?)
            && (s.get("topic")?.is(none())
                || op(
                    "eq",
                    vec![s.get("topic")?, s.get("transfer")?.attr("topic")?],
                )?
                .truth()?))
        {
            let _ = s.get("transfer")?.m("cancel", vec![])?;
        }
    }
    let _ = s
        .get("getattr")?
        .call(vec![
            s.get("self")?.attr("a")?,
            v("last_answers"),
            dict(vec![])?,
        ])?
        .m("pop", vec![s.get("owner")?, none()])?;
    s.set(
        "reset",
        s.get("getattr")?.call(vec![
            s.get("getattr")?.call(vec![
                s.get("self")?.attr("a")?.attr("svc")?,
                v("dialog"),
                none(),
            ])?,
            v("reset"),
            none(),
        ])?,
    )?;

    if s.get("reset")?.truth()? {
        let _ = s.get("reset")?.call(vec![s.get("owner")?])?;
    }
    Ok(Flow::Next)
}

fn handle_hub_purge(s: Scope) -> Body {
    let _ = s.get("self")?.m("invalidate", vec![s.get("owner")?])?;
    let _ = s.get("self")?.attr("db")?.m("execute",vec![v("DELETE FROM chat_messages WHERE topic IN (SELECT id FROM chat_topics WHERE owner=?)"),tuple(vec![s.get("owner")?])?])?;
    for item in tuple(vec![
        v("chat_topics"),
        v("chat_receipts"),
        v("chat_decisions"),
        v("task_drafts"),
    ])?
    .items()?
    {
        s.set("table", item?)?;
        let _ = s.get("self")?.attr("db")?.m(
            "execute",
            vec![
                combine(vec![
                    v("DELETE FROM "),
                    format_field(s.get("table")?, "", v(""))?,
                    v(" WHERE owner=?"),
                ])?,
                tuple(vec![s.get("owner")?])?,
            ],
        )?;
    }
    Ok(Flow::Next)
}

fn handle_hub_topic(s: Scope) -> Body {
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT * FROM chat_topics WHERE owner=? AND id=?"),
                    tuple(vec![s.get("owner")?, s.get("topic")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    if !(s.get("row")?.truth()?) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(404i64), v("Тема недоступна")])?,
        ));
    }
    Ok(Flow::Return(s.get("row")?))
}

fn handle_hub_page(s: Scope) -> Body {
    if s.get("topic")?.truth()? {
        let _ = s
            .get("self")?
            .m("topic", vec![s.get("owner")?, s.get("topic")?])?;
        s.set("found", s.get("rows")?.call(vec![s.get("self")?.attr("db")?,v("SELECT id,role,content,created,source,effort AS reasoning_effort,rid\n                FROM chat_messages WHERE topic=? AND id<? ORDER BY id DESC LIMIT ?"),s.get("topic")?,{
let value=s.get("before")?;if value.truth()? {value} else { op("sub",vec![op("pow",vec![v(2i64),v(63i64)])?,v(1i64)])? }
},op("add",vec![s.get("limit")?,v(1i64)])?])?)?;
    } else {
        if s.get("private")?
            .call(vec![s.get("self")?.attr("store")?, s.get("owner")?])?
            .truth()?
        {
            s.set("found", list(vec![])?)?;
        } else {
            s.set("found", s.get("rows")?.call(vec![s.get("self")?.attr("db")?,v("SELECT h.id,h.role,h.content,h.created,r.source,r.effort AS reasoning_effort,r.rid\n                FROM history h LEFT JOIN chat_receipts r ON r.owner=h.device AND r.topic=0 AND r.answer=h.id\n                WHERE h.device=? AND h.id<? ORDER BY h.id DESC LIMIT ?"),s.get("owner")?,{
let value=s.get("before")?;if value.truth()? {value} else { op("sub",vec![op("pow",vec![v(2i64),v(63i64)])?,v(1i64)])? }
},op("add",vec![s.get("limit")?,v(1i64)])?])?)?;
        }
    }
    for item in s.get("found")?.items()? {
        s.set("item", item?)?;
        if op("eq", vec![s.get("item")?.at(v("role"))?, v("assistant")])?.truth()? {
            {
                let value = s.get("self")?.m(
                    "sources",
                    vec![
                        s.get("owner")?,
                        s.get("topic")?,
                        s.get("item")?.at(v("id"))?,
                    ],
                )?;
                s.get("item")?.put(v("sources"), value)?;
            }
        }
    }
    return Ok(Flow::Return(dict(vec![
        (
            v("messages"),
            s.get("list")?.call(vec![s.get("reversed")?.call(
                vec![s.get("found")?.at(slice(none(),s.get("limit")?,none())?)?],
            )?])?,
        ),
        (
            v("more"),
            op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("found")?])?, s.get("limit")?],
            )?,
        ),
    ])?));
    Ok(Flow::Next)
}

fn handle_hub_history(s: Scope) -> Body {
    {
        let [part0, part1] = tuple(vec![list(vec![])?, v(12000i64)])?.unpack()?;
        s.set("history", part0)?;
        s.set("budget", part1)?;
    }
    for item in s
        .get("reversed")?
        .call(vec![
            s.get("self")?
                .attr("page")?
                .kw(
                    vec![s.get("owner")?, s.get("topic")?],
                    vec![("limit", v(16i64))],
                )?
                .at(v("messages"))?,
        ])?
        .items()?
    {
        s.set("msg", item?)?;
        if (op("eq", vec![s.get("msg")?.at(v("role"))?, v("assistant")])?.truth()?
            && s.get("msg")?
                .at(v("content"))?
                .m("startswith", vec![v("Сохранённые решения")])?
                .truth()?)
        {
            continue;
        }
        s.set(
            "text",
            s.get("msg")?.at(v("content"))?.at(slice(
                op("neg", vec![s.get("budget")?])?,
                none(),
                none(),
            )?)?,
        )?;

        let _ = s.get("history")?.m(
            "append",
            vec![dict(vec![
                (v("role"), s.get("msg")?.at(v("role"))?),
                (v("content"), s.get("text")?),
            ])?],
        )?;
        s.set(
            "budget",
            op(
                "isub",
                vec![s.get("budget")?, s.get("len")?.call(vec![s.get("text")?])?],
            )?,
        )?;

        if !(s.get("budget")?.truth()?) {
            break;
        }
    }
    return Ok(Flow::Return(s.get("history")?.at(slice(
        none(),
        none(),
        op("neg", vec![v(1i64)])?,
    )?)?));
    Ok(Flow::Next)
}

fn handle_hub_message(s: Scope) -> Body {
    if s.get("topic")?.truth()? {
        let _ = s
            .get("self")?
            .m("topic", vec![s.get("owner")?, s.get("topic")?])?;
        s.set(
            "row",
            s.get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT content FROM chat_messages WHERE id=? AND topic=?"),
                        tuple(vec![s.get("mid")?, s.get("topic")?])?,
                    ],
                )?
                .m("fetchone", vec![])?,
        )?;
    } else {
        s.set(
            "row",
            s.get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT content FROM history WHERE id=? AND device=?"),
                        tuple(vec![s.get("mid")?, s.get("owner")?])?,
                    ],
                )?
                .m("fetchone", vec![])?,
        )?;
    }
    if !(s.get("row")?.truth()?) {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(404i64), v("Источник недоступен")])?,
        ));
    }
    Ok(Flow::Return(s.get("row")?.at(v(0i64))?))
}

fn handle_hub_receipt(s: Scope) -> Body {
    s.set(
        "r",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT * FROM chat_receipts WHERE owner=? AND rid=?"),
                    tuple(vec![s.get("owner")?, s.get("rid")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    if (!(s.get("r")?.truth()?) || !(s.get("r")?.at(v("answer"))?.truth()?)) {
        return Err(error(s.get("HTTPException")?.call(vec![
            v(409i64),
            v("Ответ прерван. Автоматического повтора не будет."),
        ])?));
    }
    return Ok(Flow::Return(dict(vec![
        (v("ok"), v(true)),
        (
            v("answer"),
            s.get("self")?.m(
                "message",
                vec![
                    s.get("owner")?,
                    s.get("r")?.at(v("topic"))?,
                    s.get("r")?.at(v("answer"))?,
                ],
            )?,
        ),
        (v("message_id"), s.get("r")?.at(v("answer"))?),
        (
            v("sources"),
            s.get("self")?.m(
                "sources",
                vec![
                    s.get("owner")?,
                    s.get("r")?.at(v("topic"))?,
                    s.get("r")?.at(v("answer"))?,
                ],
            )?,
        ),
        (v("source"), {
            let value = s.get("r")?.at(v("source"))?;
            if value.truth()? {
                value
            } else {
                v("Колонка")
            }
        }),
        (v("reasoning_effort"), s.get("r")?.at(v("effort"))?),
        (v("spoken"), v(true)),
        (v("replayed"), v(true)),
    ])?));
    Ok(Flow::Next)
}

fn handle_hub_launch(s: Scope) -> Body {
    s.set("rid", s.get("data")?.m("get", vec![v("request_id")])?)?;

    if (!(s
        .get("isinstance")?
        .call(vec![s.get("rid")?, s.get("str")?])?
        .truth()?)
        || !(s
            .get("re")?
            .m("fullmatch", vec![v("[\\w-]{12,80}"), s.get("rid")?])?
            .truth()?))
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Неверный идентификатор запроса")])?,
        ));
    }
    s.set(
        "topic",
        s.get("number")?
            .call(vec![s.get("data")?.m("get", vec![v("topic"), v(0i64)])?])?,
    )?;

    if !s
        .get("type")?
        .call(vec![
            s.get("data")?.m("get", vec![v("temporary"), v(false)])?,
        ])?
        .is(s.get("bool")?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(422i64), v("Неверный режим")])?,
        ));
    }
    if (s.get("topic")?.truth()?
        && s.get("self")?
            .m("topic", vec![s.get("owner")?, s.get("topic")?])?
            .at(v("archived"))?
            .truth()?)
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(409i64), v("Сначала верни тему из архива")])?,
        ));
    }
    s.set("transient", {
        let value = v(s.get("data")?.m("get", vec![v("temporary")])?.is(v(true)));
        if value.truth()? {
            value
        } else {
            s.get("private")?
                .call(vec![s.get("self")?.attr("store")?, s.get("owner")?])?
        }
    })?;

    s.set(
        "stamp",
        s.get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("json")?
                        .attr("dumps")?
                        .kw(vec![s.get("data")?], vec![("sort_keys", v(true))])?
                        .m("encode", vec![])?,
                ],
            )?
            .m("hexdigest", vec![])?,
    )?;

    s.set("key", tuple(vec![s.get("owner")?, s.get("rid")?])?)?;

    s.set(
        "running",
        s.get("self")?
            .attr("active")?
            .m("get", vec![s.get("key")?])?,
    )?;

    if s.get("running")?.truth()? {
        if (op(
            "ne",
            vec![s.get("running")?.attr("session")?, s.get("session")?],
        )?
        .truth()?
            || op(
                "ne",
                vec![s.get("running")?.attr("stamp")?, s.get("stamp")?],
            )?
            .truth()?)
        {
            let _ = s.get("conflict")?.call(vec![])?;
        }
        return Ok(Flow::Return(s.get("running")?.m("response", vec![])?));
    }
    if op(
        "ge",
        vec![
            s.get("sum")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("self")?.attr("active")?.m("items", vec![])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        {
                            let [part0, part1] = item?.unpack()?;
                            s.set("k", part0)?;
                            s.set("t", part1)?;
                        }
                        io.emit({
                            let value = op("eq", vec![s.get("k")?.at(v(0i64))?, s.get("owner")?])?;
                            if !value.truth()? {
                                value
                            } else {
                                v(!(s.get("t")?.attr("task")?.m("done", vec![])?.truth()?))
                            }
                        })
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?,
            v(4i64),
        ],
    )?
    .truth()?
    {
        return Err(error(
            s.get("HTTPException")?
                .call(vec![v(429i64), v("Дождись ответа в открытых темах")])?,
        ));
    }
    if !(s.get("transient")?.truth()?) {
        s.set(
            "existing",
            s.get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT stamp FROM chat_receipts WHERE owner=? AND rid=?"),
                        s.get("key")?,
                    ],
                )?
                .m("fetchone", vec![])?,
        )?;

        if s.get("existing")?.truth()? {
            if op("ne", vec![s.get("existing")?.at(v(0i64))?, s.get("stamp")?])?.truth()? {
                let _ = s.get("conflict")?.call(vec![])?;
            }
            return Ok(Flow::Return(
                s.get("self")?
                    .m("receipt", vec![s.get("owner")?, s.get("rid")?])?,
            ));
        }
        {
            let manager = s.get("self")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("DELETE FROM chat_receipts WHERE owner=? AND answer IS NULL AND created<?"),tuple(vec![s.get("owner")?,op("sub",vec![s.get("time")?.m("time",vec![])?,v(86400i64)])?])?])?;
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO chat_receipts(owner,rid,topic,stamp,created) VALUES(?,?,?,?,?)"),tuple(vec![s.get("owner")?,s.get("rid")?,s.get("topic")?,s.get("stamp")?,s.get("time")?.m("time",vec![])?])?])?;
                Ok(Flow::Next)
            })();
            let suppress = manager.m("__exit__", exit_args(&pending))?;
            if pending.is_ok() || !suppress.truth()? {
                match pending? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            }
        }
    }
    {
        let value = s.get("Transfer")?.call(vec![
            s.get("self")?,
            s.get("key")?,
            s.get("session")?,
            s.get("topic")?,
            s.get("stamp")?,
            s.get("transient")?,
        ])?;
        s.set("x", value.clone())?;
        {
            let value = value.clone();
            s.get("self")?.attr("active")?.put(s.get("key")?, value)?;
        }
    }
    {
        let value = s.get("asyncio")?.m(
            "create_task",
            vec![s.get("x")?.m("produce", vec![s.get("callback")?])?],
        )?;
        s.get("x")?.field("task", value)?;
    }
    Ok(Flow::Return(s.get("x")?.m("response", vec![])?))
}

fn handle_hub_current(s: Scope) -> Body {
    s.set("rid", s.get("data")?.m("get", vec![v("request_id")])?)?;

    if !(s.get("rid")?.truth()?) {
        return Ok(Flow::Return(v(true)));
    }
    s.set(
        "transfer",
        s.get("self")?
            .attr("active")?
            .m("get", vec![tuple(vec![s.get("owner")?, s.get("rid")?])?])?,
    )?;

    return Ok(Flow::Return({
        let value = v(!s.get("transfer")?.is(none()));
        if !value.truth()? {
            value
        } else {
            op(
                "eq",
                vec![
                    s.get("transfer")?.attr("emit")?,
                    s.get("data")?.m("get", vec![v("_send")])?,
                ],
            )?
        }
    }));
    Ok(Flow::Next)
}

fn handle_hub_save(s: Scope) -> Body {
    s.set("rid", s.get("data")?.m("get", vec![v("request_id")])?)?;

    s.set("topic", s.get("data")?.m("get", vec![v("topic"), v(0i64)])?)?;

    if !(s
        .get("self")?
        .m("current", vec![s.get("owner")?, s.get("data")?])?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if (s
        .get("private")?
        .call(vec![s.get("self")?.attr("store")?, s.get("owner")?])?
        .truth()?
        || s.get("data")?.m("get", vec![v("temporary")])?.is(v(true)))
    {
        return Ok(Flow::Return(none()));
    }
    s.set("now", s.get("time")?.m("time", vec![])?)?;

    if !(s.get("topic")?.truth()?) {
        let _ = s.get("self")?.attr("a")?.m(
            "record",
            vec![s.get("owner")?, s.get("text")?, s.get("answer")?],
        )?;
        if !(s.get("rid")?.truth()?) {
            return Ok(Flow::Return(none()));
        }
        s.set(
            "mid",
            s.get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT max(id) FROM history WHERE device=?"),
                        tuple(vec![s.get("owner")?])?,
                    ],
                )?
                .m("fetchone", vec![])?
                .at(v(0i64))?,
        )?;
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            if s.get("topic")?.truth()? {
                let _ = s
                    .get("self")?
                    .m("topic", vec![s.get("owner")?, s.get("topic")?])?;
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO chat_messages(topic,role,content,created) VALUES(?,'user',?,?)"),tuple(vec![s.get("topic")?,s.get("text")?,s.get("now")?])?])?;
                s.set("mid", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO chat_messages(topic,role,content,created,source,effort,rid)\n                    VALUES(?,'assistant',?,?,?,?,?)"),tuple(vec![s.get("topic")?,s.get("answer")?,s.get("now")?,s.get("meta")?.m("get",vec![v("source")])?,s.get("meta")?.m("get",vec![v("reasoning_effort")])?,s.get("rid")?])?])?.attr("lastrowid")?)?;

                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE chat_topics SET updated=?,rev=rev+1 WHERE id=?"),
                        tuple(vec![s.get("now")?, s.get("topic")?])?,
                    ],
                )?;
            }
            for item in s
                .get("meta")?
                .m("get", vec![v("sources"), list(vec![])?])?
                .items()?
            {
                s.set("source", item?)?;
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("INSERT INTO decision_links VALUES(?,?,?,?)"),
                        tuple(vec![
                            s.get("owner")?,
                            s.get("topic")?,
                            s.get("mid")?,
                            s.get("source")?.at(v("id"))?,
                        ])?,
                    ],
                )?;
            }
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE chat_receipts SET answer=?,source=?,effort=? WHERE owner=? AND rid=?"),tuple(vec![s.get("mid")?,s.get("meta")?.m("get",vec![v("source")])?,s.get("meta")?.m("get",vec![v("reasoning_effort")])?,s.get("owner")?,s.get("rid")?])?])?;
            Ok(Flow::Next)
        })();
        let suppress = manager.m("__exit__", exit_args(&pending))?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    Ok(Flow::Return(s.get("mid")?))
}

async fn handle_hub_action(s: Scope, io: Events) -> Body {
    s.set("op", s.get("data")?.m("get", vec![v("action"), v("list")])?)?;

    s.set(
        "tid",
        s.get("number")?
            .call(vec![s.get("data")?.m("get", vec![v("topic"), v(0i64)])?])?,
    )?;

    s.set("rid", s.get("data")?.m("get", vec![v("request_id")])?)?;

    if tuple(vec![v("resume"), v("stop")])?.has(s.get("op")?)? {
        if !(s
            .get("isinstance")?
            .call(vec![s.get("rid")?, s.get("str")?])?
            .truth()?)
        {
            let _ = s.get("conflict")?.call(vec![])?;
        }
        s.set(
            "transfer",
            s.get("self")?
                .attr("active")?
                .m("get", vec![tuple(vec![s.get("owner")?, s.get("rid")?])?])?,
        )?;

        if (s.get("transfer")?.truth()?
            && op(
                "eq",
                vec![s.get("transfer")?.attr("session")?, s.get("session")?],
            )?
            .truth()?)
        {
            if op("eq", vec![s.get("op")?, v("resume")])?.truth()? {
                return Ok(Flow::Return(s.get("transfer")?.m(
                    "response",
                    vec![
                            s.get("number")?
                                .call(vec![s.get("data")?.m("get", vec![v("after"), v(0i64)])?])?,
                        ],
                )?));
            }
            let _ = s.get("transfer")?.m("cancel", vec![])?;
        }
        if op("eq", vec![s.get("op")?, v("resume")])?.truth()? {
            return Ok(Flow::Return(
                s.get("self")?
                    .m("receipt", vec![s.get("owner")?, s.get("rid")?])?,
            ));
        }
        return Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?));
    }
    if op("eq", vec![s.get("op")?, v("page")])?.truth()? {
        s.set(
            "before",
            s.get("number")?
                .call(vec![s.get("data")?.m("get", vec![v("before"), v(0i64)])?])?,
        )?;

        s.set(
            "anchor",
            s.get("number")?
                .call(vec![s.get("data")?.m("get", vec![v("anchor"), v(0i64)])?])?,
        )?;

        if s.get("anchor")?.truth()? {
            let _ = s.get("self")?.m(
                "message",
                vec![s.get("owner")?, s.get("tid")?, s.get("anchor")?],
            )?;
            s.set("before", op("add", vec![s.get("anchor")?, v(1i64)])?)?;
        }
        return Ok(Flow::Return({
            let map = dict(vec![])?;
            map.put(v("ok"), v(true))?;
            map.m(
                "update",
                vec![s.get("self")?.m(
                    "page",
                    vec![s.get("owner")?, s.get("tid")?, s.get("before")?],
                )?],
            )?;
            map
        }));
    }
    if op("eq", vec![s.get("op")?, v("create")])?.truth()? {
        if s.get("private")?
            .call(vec![s.get("self")?.attr("store")?, s.get("owner")?])?
            .truth()?
        {
            return Err(error(
                s.get("HTTPException")?
                    .call(vec![v(409i64), v("Сначала отключи приватный режим")])?,
            ));
        }
        s.set(
            "title",
            s.get("bounded")?
                .call(vec![s.get("data")?.m("get", vec![v("title")])?])?,
        )?;

        {
            let manager = s.get("self")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                s.set(
                    "tid",
                    s.get("self")?
                        .attr("db")?
                        .m(
                            "execute",
                            vec![
                                v("INSERT INTO chat_topics(owner,title,updated) VALUES(?,?,?)"),
                                tuple(vec![
                                    s.get("owner")?,
                                    s.get("title")?,
                                    s.get("time")?.m("time", vec![])?,
                                ])?,
                            ],
                        )?
                        .attr("lastrowid")?,
                )?;

                Ok(Flow::Next)
            })();
            let suppress = manager.m("__exit__", exit_args(&pending))?;
            if pending.is_ok() || !suppress.truth()? {
                match pending? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            }
        }
    } else {
        if tuple(vec![v("rename"), v("pin"), v("archive"), v("delete")])?.has(s.get("op")?)? {
            s.set(
                "topic",
                s.get("self")?
                    .m("topic", vec![s.get("owner")?, s.get("tid")?])?,
            )?;

            if op(
                "ne",
                vec![
                    s.get("number")?
                        .call(vec![s.get("data")?.m("get", vec![v("rev")])?])?,
                    s.get("topic")?.at(v("rev"))?,
                ],
            )?
            .truth()?
            {
                let _ = s.get("conflict")?.call(vec![])?;
            }
            {
                let manager = s.get("self")?.attr("db")?;
                let entered = manager.m("__enter__", vec![])?;
                let pending: Body = (|| -> Body {
                    if op("eq", vec![s.get("op")?, v("delete")])?.truth()? {
                        let _ = s
                            .get("self")?
                            .attr("invalidate")?
                            .kw(vec![s.get("owner")?], vec![("topic", s.get("tid")?)])?;
                        let _ = s.get("self")?.attr("db")?.m(
                            "execute",
                            vec![
                                v("DELETE FROM chat_messages WHERE topic=?"),
                                tuple(vec![s.get("tid")?])?,
                            ],
                        )?;
                        let _ = s.get("self")?.attr("db")?.m(
                            "execute",
                            vec![
                                v("DELETE FROM chat_receipts WHERE topic=? AND owner=?"),
                                tuple(vec![s.get("tid")?, s.get("owner")?])?,
                            ],
                        )?;
                        let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE chat_decisions SET topic=NULL,message=NULL WHERE topic=? AND owner=?"),tuple(vec![s.get("tid")?,s.get("owner")?])?])?;
                        let _ = s.get("self")?.attr("db")?.m(
                            "execute",
                            vec![
                                v("DELETE FROM chat_topics WHERE id=?"),
                                tuple(vec![s.get("tid")?])?,
                            ],
                        )?;
                        s.set("tid", v(0i64))?;
                    } else {
                        s.set(
                            "field",
                            dict(vec![
                                (v("rename"), v("title")),
                                (v("pin"), v("pinned")),
                                (v("archive"), v("archived")),
                            ])?
                            .at(s.get("op")?)?,
                        )?;

                        s.set("value", {
                            if op("eq", vec![s.get("op")?, v("rename")])?.truth()? {
                                s.get("bounded")?
                                    .call(vec![s.get("data")?.m("get", vec![v("title")])?])?
                            } else {
                                s.get("int")?.call(vec![v(!(s
                                    .get("topic")?
                                    .at(s.get("field")?)?
                                    .truth()?))])?
                            }
                        })?;

                        let _ = s.get("self")?.attr("db")?.m(
                            "execute",
                            vec![
                                combine(vec![
                                    v("UPDATE chat_topics SET "),
                                    format_field(s.get("field")?, "", v(""))?,
                                    v("=?,rev=rev+1 WHERE id=?"),
                                ])?,
                                tuple(vec![s.get("value")?, s.get("tid")?])?,
                            ],
                        )?;
                    }
                    Ok(Flow::Next)
                })();
                let suppress = manager.m("__exit__", exit_args(&pending))?;
                if pending.is_ok() || !suppress.truth()? {
                    match pending? {
                        Flow::Next => {}
                        other => return Ok(other),
                    }
                }
            }
        } else {
            if tuple(vec![
                v("remember"),
                v("revise"),
                v("forget"),
                v("versions"),
                v("note"),
                v("share"),
            ])?
            .has(s.get("op")?)?
            {
                return Ok(Flow::Return(s.get("self")?.m(
                    "decision",
                    vec![s.get("owner")?, s.get("tid")?, s.get("data")?],
                )?));
            } else {
                if op("eq", vec![s.get("op")?, v("search")])?.truth()? {
                    return Ok(Flow::Return(
                        io.wait(s.get("self")?.m(
                            "search",
                            vec![
                                s.get("owner")?,
                                s.get("bounded")?.call(vec![
                                    s.get("data")?.m("get", vec![v("query")])?,
                                    v(300i64),
                                ])?,
                            ],
                        )?)
                        .await?,
                    ));
                } else {
                    if op("ne", vec![s.get("op")?, v("list")])?.truth()? {
                        return Err(error(
                            s.get("HTTPException")?
                                .call(vec![v(422i64), v("Неизвестное действие")])?,
                        ));
                    }
                }
            }
        }
    }
    Ok(Flow::Return(dict(vec![(v("ok"),v(true)),(v("topic"),s.get("tid")?),(v("topics"),s.get("rows")?.call(vec![s.get("self")?.attr("db")?,v("SELECT id,title,rev,pinned,archived,updated\n                FROM chat_topics WHERE owner=? ORDER BY pinned DESC, updated DESC,id DESC"),s.get("owner")?])?),(v("decisions"),s.get("rows")?.call(vec![s.get("self")?.attr("db")?,v("SELECT id,topic,message,text,created FROM chat_decisions\n                    WHERE owner=? AND current=1 ORDER BY id DESC LIMIT 100"),s.get("owner")?])?),(v("private"),s.get("private")?.call(vec![s.get("self")?.attr("store")?,s.get("owner")?])?)])?))
}

fn handle_hub_decision(s: Scope) -> Body {
    s.set("op", s.get("data")?.at(v("action"))?)?;

    if tuple(vec![v("revise"), v("forget"), v("versions")])?.has(s.get("op")?)? {
        s.set(
            "prior",
            s.get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT * FROM chat_decisions WHERE owner=? AND id=? AND current=1"),
                        tuple(vec![
                            s.get("owner")?,
                            s.get("number")?
                                .call(vec![s.get("data")?.m("get", vec![v("id")])?])?,
                        ])?,
                    ],
                )?
                .m("fetchone", vec![])?,
        )?;

        if !(s.get("prior")?.truth()?) {
            let _ = s.get("conflict")?.call(vec![])?;
        }
        {
            let [part0, part1] = tuple(vec![
                s.get("prior")?.at(v("topic"))?,
                s.get("prior")?.at(v("message"))?,
            ])?
            .unpack()?;
            s.set("tid", part0)?;
            s.set("mid", part1)?;
        }
        if op("ne", vec![s.get("op")?, v("revise")])?.truth()? {
            s.set("versions", s.get("rows")?.call(vec![s.get("self")?.attr("db")?,v("WITH RECURSIVE chain(id,replaces,text,created) AS (\n                  SELECT id,replaces,text,created FROM chat_decisions WHERE owner=? AND id=? UNION ALL\n                  SELECT d.id,d.replaces,d.text,d.created FROM chat_decisions d JOIN chain ON d.id=chain.replaces\n                  WHERE d.owner=?) SELECT * FROM chain ORDER BY id DESC"),s.get("owner")?,s.get("prior")?.at(v("id"))?,s.get("owner")?])?)?;

            if op("eq", vec![s.get("op")?, v("versions")])?.truth()? {
                return Ok(Flow::Return(dict(vec![
                    (v("ok"), v(true)),
                    (v("versions"), s.get("versions")?),
                ])?));
            }
            {
                let manager = s.get("self")?.attr("db")?;
                let entered = manager.m("__enter__", vec![])?;
                let pending: Body = (|| -> Body {
                    let _ = s.get("self")?.attr("db")?.m(
                        "executemany",
                        vec![v("DELETE FROM chat_decisions WHERE owner=? AND id=?"), {
                            let source = s.get("versions")?;
                            let s = s.child()?;
                            let out = list(vec![])?;
                            for item in source.items()? {
                                s.set("v", item?)?;
                                out.m(
                                    "append",
                                    vec![tuple(vec![s.get("owner")?, s.get("v")?.at(v("id"))?])?],
                                )?;
                            }
                            out
                        }],
                    )?;
                    Ok(Flow::Next)
                })();
                let suppress = manager.m("__exit__", exit_args(&pending))?;
                if pending.is_ok() || !suppress.truth()? {
                    match pending? {
                        Flow::Next => {}
                        other => return Ok(other),
                    }
                }
            }
            return Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?));
        }
    } else {
        s.set(
            "mid",
            s.get("number")?
                .call(vec![s.get("data")?.m("get", vec![v("message"), v(0i64)])?])?,
        )?;

        if s.get("mid")?.truth()? {
            let _ = s.get("self")?.m(
                "message",
                vec![s.get("owner")?, s.get("tid")?, s.get("mid")?],
            )?;
        } else {
            if s.get("tid")?.truth()? {
                let _ = s
                    .get("self")?
                    .m("topic", vec![s.get("owner")?, s.get("tid")?])?;
            }
        }
    }
    s.set(
        "text",
        s.get("bounded")?
            .call(vec![s.get("data")?.m("get", vec![v("text")])?, {
                if op("eq", vec![s.get("op")?, v("note")])?.truth()? {
                    v(4000i64)
                } else {
                    v(1000i64)
                }
            }])?,
    )?;

    if tuple(vec![v("note"), v("share")])?.has(s.get("op")?)? {
        if !s.get("data")?.m("get", vec![v("confirm")])?.is(v(true)) {
            let _ = s.get("conflict")?.call(vec![])?;
        }
        if op("eq", vec![s.get("op")?, v("note")])?.truth()? {
            let _ = s.get("self")?.attr("store")?.m(
                "add_item",
                vec![
                    s.get("owner")?,
                    v("note"),
                    s.get("text")?.at(slice(none(), v(80i64), none())?)?,
                    s.get("text")?,
                ],
            )?;
        } else {
            s.set(
                "memory_id",
                s.get("self")?.attr("store")?.attr("add_memory")?.kw(
                    vec![
                        s.get("owner")?,
                        v("decision"),
                        s.get("text")?.at(slice(none(), v(200i64), none())?)?,
                        s.get("text")?,
                    ],
                    vec![("source", v("panel"))],
                )?,
            )?;

            let _ = s
                .get("self")?
                .attr("a")?
                .m("remember_background", vec![s.get("memory_id")?])?;
        }
        return Ok(Flow::Return(dict(vec![(v("ok"), v(true))])?));
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("old", {
                if op("eq", vec![s.get("op")?, v("revise")])?.truth()? {
                    s.get("prior")?.at(v("id"))?
                } else {
                    none()
                }
            })?;

            if s.get("old")?.truth()? {
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE chat_decisions SET current=0 WHERE id=?"),
                        tuple(vec![s.get("old")?])?,
                    ],
                )?;
            }
            s.set("new", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO chat_decisions(owner,topic,message,text,created,replaces)\n                VALUES(?,?,?,?,?,?)"),tuple(vec![s.get("owner")?,s.get("tid")?,s.get("mid")?,s.get("text")?,s.get("time")?.m("time",vec![])?,s.get("old")?])?])?.attr("lastrowid")?)?;

            Ok(Flow::Next)
        })();
        let suppress = manager.m("__exit__", exit_args(&pending))?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    if s.get("self")?
        .attr("a")?
        .attr("memory")?
        .attr("embedder")?
        .truth()?
    {
        let _ = s.get("self")?.attr("a")?.m(
            "background_task",
            vec![
                tuple(vec![v("decision"), s.get("new")?])?,
                s.get("self")?.m(
                    "index",
                    vec![s.get("owner")?, s.get("new")?, s.get("text")?],
                )?,
            ],
        )?;
    }
    return Ok(Flow::Return(dict(vec![
        (v("ok"), v(true)),
        (v("id"), s.get("new")?),
    ])?));
    Ok(Flow::Next)
}

fn handle_hub_relevant_callback(s: Scope) -> Body {
    Ok(Flow::Return(op("neg", vec![s.get("r")?.at(v("score"))?])?))
}

async fn handle_hub_relevant(s: Scope, io: Events) -> Body {
    s.set("np", s.import("numpy", 0, "")?)?;
    s.set(
        "query",
        s.get("re")?
            .m(
                "sub",
                vec![
                    v("(?i)\\b(?:что|решили|мы|насчет|насчёт|договорились|запомнил[аи]?|про)\\b"),
                    v(" "),
                    s.get("query")?,
                ],
            )?
            .m("strip", vec![])?,
    )?;

    s.set(
        "embedder",
        s.get("self")?.attr("a")?.attr("memory")?.attr("embedder")?,
    )?;

    s.set("vector", none())?;

    if (s.get("query")?.truth()?
        && s.get("embedder")?.truth()?
        && s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT 1 FROM chat_decisions WHERE owner=? AND current=1"),
                    tuple(vec![s.get("owner")?])?,
                ],
            )?
            .m("fetchone", vec![])?
            .truth()?)
    {
        s.set(
            "vec",
            io.wait(
                s.get("embedder")?
                    .m("embed", vec![list(vec![s.get("query")?])?])?,
            )
            .await?,
        )?;

        if !s.get("vec")?.is(none()) {
            s.set("vector", s.get("vec")?.at(v(0i64))?)?;
        }
    }
    s.set("candidates", s.get("rows")?.call(vec![s.get("self")?.attr("db")?,v("SELECT d.id,d.text AS title,d.created,d.topic,d.message,v.vec\n                        FROM chat_decisions d LEFT JOIN decision_vectors v ON v.id=d.id AND v.model=?\n                        WHERE d.owner=? AND d.current=1 ORDER BY d.id DESC"),{
if s.get("embedder")?.truth()? { s.get("embedder")?.attr("model")? } else { v("") }
},s.get("owner")?])?)?;

    for item in s.get("candidates")?.items()? {
        s.set("item", item?)?;
        s.set("blob", s.get("item")?.m("pop", vec![v("vec")])?)?;

        s.set(
            "score",
            s.get("lexical_score")?
                .call(vec![s.get("query")?, s.get("item")?])?,
        )?;

        if (s.get("blob")?.truth()? && !s.get("vector")?.is(none())) {
            s.set(
                "stored",
                s.get("np")?.attr("frombuffer")?.kw(
                    vec![s.get("blob")?],
                    vec![("dtype", s.get("np")?.attr("float32")?)],
                )?,
            )?;

            if op(
                "eq",
                vec![
                    s.get("stored")?.attr("size")?,
                    s.get("vector")?.attr("size")?,
                ],
            )?
            .truth()?
            {
                s.set(
                    "cos",
                    op(
                        "truediv",
                        vec![
                            s.get("np")?
                                .m("dot", vec![s.get("stored")?, s.get("vector")?])?,
                            {
                                let value = s.get("float")?.call(vec![op(
                                    "mul",
                                    vec![
                                        s.get("np")?
                                            .attr("linalg")?
                                            .m("norm", vec![s.get("stored")?])?,
                                        s.get("np")?
                                            .attr("linalg")?
                                            .m("norm", vec![s.get("vector")?])?,
                                    ],
                                )?])?;
                                if value.truth()? { value } else { v(1i64) }
                            },
                        ],
                    )?,
                )?;

                if op("ge", vec![s.get("cos")?, v(0.52f64)])?.truth()? {
                    s.set(
                        "score",
                        s.get("max")?.call(vec![
                            s.get("score")?,
                            op(
                                "mul",
                                vec![s.get("float")?.call(vec![s.get("cos")?])?, v(0.8f64)],
                            )?,
                        ])?,
                    )?;
                }
            }
        }
        {
            let value = s.get("score")?;
            s.get("item")?.put(v("score"), value)?;
        }
    }
    return Ok(Flow::Return(
        s.get("sorted")?
            .kw(
                vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("candidates")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("r", item?)?;
                            if !(op("ge", vec![s.get("r")?.at(v("score"))?, v(0.32f64)])?
                                .truth()?)
                            {
                                continue;
                            }
                            io.emit(s.get("r")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
                vec![(
                    "key",
                    s.get("_make_Hub_relevant_callback")?
                        .call(vec![s.captures()?])?,
                )],
            )?
            .at(slice(none(), v(10i64), none())?)?,
    ));
    Ok(Flow::Next)
}

async fn handle_hub_index(s: Scope, io: Events) -> Body {
    s.set(
        "vec",
        io.wait(
            s.get("self")?
                .attr("a")?
                .attr("memory")?
                .attr("embedder")?
                .m("embed", vec![list(vec![s.get("text")?])?])?,
        )
        .await?,
    )?;

    if !s.get("vec")?.is(none()) {
        {
            let manager = s.get("self")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT OR REPLACE INTO decision_vectors SELECT id,?,? FROM chat_decisions\n                           WHERE id=? AND owner=? AND current=1 AND text=?"),tuple(vec![s.get("self")?.attr("a")?.attr("memory")?.attr("embedder")?.attr("model")?,s.get("vec")?.at(v(0i64))?.m("astype",vec![v("float32")])?.m("tobytes",vec![])?,s.get("mid")?,s.get("owner")?,s.get("text")?])?])?;
                Ok(Flow::Next)
            })();
            let suppress = manager.m("__exit__", exit_args(&pending))?;
            if pending.is_ok() || !suppress.truth()? {
                match pending? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            }
        }
    }
    Ok(Flow::Next)
}

fn handle_hub_recall_callback_2(s: Scope) -> Body {
    return Ok(Flow::Return(op(
        "add",
        vec![s.get("m")?.at(v(1i64))?, s.get("correction")?.at(v(2i64))?],
    )?));
    Ok(Flow::Next)
}

// Only correct a single, unambiguous value in the immediately preceding result.
async fn handle_hub_recall(s: Scope, io: Events) -> Body {
    s.set(
        "query",
        s.get("re")?.m(
            "search",
            vec![
                v("решили|договорились|запомнил"),
                s.get("text")?,
                s.get("re")?.attr("I")?,
            ],
        )?,
    )?;

    s.set(
        "correction",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("нет,?\\s+(ширина|длина|высота|глубина)\\s+(\\d{1,5})(?: см)?[.!]?"),
                s.get("text")?,
                s.get("re")?.attr("I")?,
            ],
        )?,
    )?;

    if (!(s.get("query")?.truth()?) && !(s.get("correction")?.truth()?)) {
        return Ok(Flow::Return(none()));
    }
    if s.get("query")?.truth()? {
        s.set(
            "matches",
            io.wait(
                s.get("self")?
                    .m("relevant", vec![s.get("owner")?, s.get("text")?])?,
            )
            .await?
            .at(slice(none(), v(4i64), none())?)?,
        )?;

        return Ok(Flow::Return(s.get("matches")?));
    }
    s.set(
        "prev",
        s.get("self")?
            .attr("page")?
            .kw(
                vec![s.get("owner")?, s.get("topic")?],
                vec![("limit", v(1i64))],
            )?
            .at(v("messages"))?,
    )?;

    if !(s.get("prev")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "linked",
        s.get("self")?.m(
            "sources",
            vec![
                s.get("owner")?,
                s.get("topic")?,
                s.get("prev")?.at(v(0i64))?.at(v("id"))?,
            ],
        )?,
    )?;

    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("linked")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set("item", s.get("linked")?.at(v(0i64))?)?;

    s.set(
        "pattern",
        op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        v("(\\b"),
                        s.get("correction")?.at(v(1i64))?.at(slice(
                            none(),
                            op("neg", vec![v(1i64)])?,
                            none(),
                        )?)?,
                    ],
                )?,
                v("\\w*\\s+)\\d+\\b(?![.,]\\d)"),
            ],
        )?,
    )?;

    {
        let [part0, part1] = s
            .get("re")?
            .attr("subn")?
            .kw(
                vec![
                    s.get("pattern")?,
                    s.get("_make_Hub_recall_callback_2")?
                        .call(vec![s.captures()?])?,
                    s.get("item")?.at(v("title"))?,
                ],
                vec![("flags", s.get("re")?.attr("I")?)],
            )?
            .unpack()?;
        s.set("value", part0)?;
        s.set("count", part1)?;
    }
    if op("ne", vec![s.get("count")?, v(1i64)])?.truth()? {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "new",
        s.get("self")?.m(
            "decision",
            vec![
                s.get("owner")?,
                s.get("topic")?,
                s.get("dict")?.kw(
                    vec![],
                    vec![
                        ("id", s.get("item")?.at(v("id"))?),
                        ("action", v("revise")),
                        ("text", s.get("value")?),
                    ],
                )?,
            ],
        )?,
    )?;

    return Ok(Flow::Return(list(vec![s.get("dict")?.kw(
        vec![s.get("item")?],
        vec![
            ("id", s.get("new")?.at(v("id"))?),
            ("title", s.get("value")?),
            ("created", s.get("time")?.m("time", vec![])?),
        ],
    )?])?));
    Ok(Flow::Next)
}

fn handle_hub_sources(s: Scope) -> Body {
    Ok(Flow::Return(s.get("rows")?.call(vec![s.get("self")?.attr("db")?,v("SELECT d.id,d.text AS title,d.topic,d.message,d.created FROM decision_links l\n                     JOIN chat_decisions d ON d.id=l.decision WHERE l.owner=? AND d.owner=? AND l.topic=?\n                     AND l.answer=? AND d.current=1"),s.get("owner")?,s.get("owner")?,s.get("topic")?,s.get("mid")?])?))
}

fn handle_hub_search_callback_3(s: Scope) -> Body {
    Ok(Flow::Return(op("neg", vec![s.get("r")?.at(v("score"))?])?))
}

async fn handle_hub_search(s: Scope, io: Events) -> Body {
    // Filter access before ranking. Private topics never enter the shared embedding index.
    s.set("q", s.get("query")?.m("casefold", vec![])?)?;

    s.set("candidates", list(vec![])?)?;

    s.set(
        "shared",
        io.wait(
            s.get("self")?
                .attr("a")?
                .attr("memory")?
                .attr("search")?
                .kw(
                    vec![s.get("owner")?, s.get("query")?],
                    vec![("limit", v(10i64))],
                )?,
        )
        .await?,
    )?;

    for item in io
        .wait(
            s.get("self")?
                .m("relevant", vec![s.get("owner")?, s.get("query")?])?,
        )
        .await?
        .items()?
    {
        s.set("item", item?)?;
        let _ = s.get("candidates")?.m(
            "append",
            vec![
                s.get("dict")?
                    .kw(vec![s.get("item")?], vec![("kind", v("decision"))])?,
            ],
        )?;
    }
    for item in s.get("rows")?.call(vec![s.get("self")?.attr("db")?,v("SELECT m.id AS message,t.id AS topic,t.title,m.content AS body,m.created\n                FROM chat_topics t JOIN chat_messages m ON m.topic=t.id WHERE t.owner=? AND\n                m.content NOT LIKE 'Сохранённые решения%' ORDER BY m.id DESC"),s.get("owner")?])?.items()?{
s.set("item", item?)?;
s.set("pos", s.get("item")?.at(v("body"))?.m("casefold",vec![])?.m("find",vec![s.get("q")?])?)?;

if (op("ge",vec![s.get("pos")?,v(0i64)])?.truth()? || s.get("item")?.at(v("title"))?.m("casefold",vec![])?.has(s.get("q")?)? || op("ge",vec![s.get("lexical_score")?.call(vec![s.get("q")?,s.get("dict")?.kw(vec![],vec![("title",s.get("item")?.at(v("title"))?),("body",s.get("item")?.at(v("body"))?.at(slice(none(),v(500i64),none())?)?)])?])?,v(0.6f64)])?.truth()?){
{
let value=s.get("item")?.at(v("body"))?.at(slice(s.get("max")?.call(vec![v(0i64),op("sub",vec![s.get("pos")?,v(50i64)])?])?,op("add",vec![s.get("max")?.call(vec![v(0i64),s.get("pos")?])?,v(140i64)])?,none())?)?;s.get("item")?.put(v("body"),value)?;
}
let _ = s.get("candidates")?.m("append",vec![s.get("dict")?.kw(vec![s.get("item")?],vec![("kind",v("topic")),("score",v(1i64))])?])?;
if op("ge",vec![s.get("len")?.call(vec![s.get("candidates")?])?,v(40i64)])?.truth()?{
break;

}

}

}
    for item in s
        .get("self")?
        .attr("store")?
        .m("items", vec![s.get("owner")?, v("note")])?
        .items()?
    {
        s.set("note", item?)?;
        s.set(
            "item",
            s.get("dict")?.kw(
                vec![],
                vec![
                    ("title", s.get("note")?.at(v("title"))?),
                    ("body", s.get("note")?.at(v("value"))?),
                    ("created", s.get("note")?.at(v("created"))?),
                    ("kind", v("note")),
                ],
            )?,
        )?;

        s.set(
            "score",
            s.get("lexical_score")?
                .call(vec![s.get("query")?, s.get("item")?])?,
        )?;

        if (op("ge", vec![s.get("score")?, v(0.32f64)])?.truth()?
            || s.get("item")?
                .at(v("body"))?
                .m("casefold", vec![])?
                .has(s.get("q")?)?)
        {
            let _ = s.get("candidates")?.m(
                "append",
                vec![s.get("dict")?.kw(
                    vec![s.get("item")?],
                    vec![
                            ("score", s.get("score")?),
                            (
                                "body",
                                s.get("item")?.at(v("body"))?.at(slice(
                                    none(),
                                    v(500i64),
                                    none(),
                                )?)?,
                            ),
                        ],
                )?],
            )?;
        }
    }
    for item in s.get("shared")?.items()? {
        s.set("match", item?)?;
        s.set("row", s.get("match")?.at(v("row"))?)?;

        s.set(
            "current",
            s.get("self")?
                .attr("store")?
                .m("memory", vec![s.get("row")?.at(v("id"))?, s.get("owner")?])?,
        )?;

        if (s.get("current")?.truth()?
            && op("eq", vec![s.get("current")?.at(v("status"))?, v("active")])?.truth()?
            && op(
                "eq",
                vec![
                    s.get("current")?.at(v("updated"))?,
                    s.get("row")?.at(v("updated"))?,
                ],
            )?
            .truth()?)
        {
            let _ = s.get("candidates")?.m(
                "append",
                vec![s.get("dict")?.kw(
                    vec![],
                    vec![
                            ("kind", v("memory")),
                            ("title", s.get("row")?.at(v("title"))?),
                            (
                                "body",
                                s.get("row")?.at(v("body"))?.at(slice(
                                    none(),
                                    v(500i64),
                                    none(),
                                )?)?,
                            ),
                            ("created", s.get("row")?.at(v("created"))?),
                            ("score", s.get("match")?.at(v("score"))?),
                        ],
                )?],
            )?;
        }
    }
    return Ok(Flow::Return(dict(vec![
        (v("ok"), v(true)),
        (
            v("results"),
            s.get("sorted")?
                .kw(
                    vec![s.get("candidates")?],
                    vec![(
                        "key",
                        s.get("_make_Hub_search_callback_3")?
                            .call(vec![s.captures()?])?,
                    )],
                )?
                .at(slice(none(), v(40i64), none())?)?,
        ),
    ])?));
    Ok(Flow::Next)
}
