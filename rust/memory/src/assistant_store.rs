use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "assistant_store.next_due" => finish(handle_next_due(s)),
        "assistant_store.AssistantStore___init__" => finish(handle_assistantstore_init(s)),
        "assistant_store.AssistantStore_setting" => finish(handle_assistantstore_setting(s)),
        "assistant_store.AssistantStore_set_setting" => {
            finish(handle_assistantstore_set_setting(s))
        }
        "assistant_store.AssistantStore_set_settings" => {
            finish(handle_assistantstore_set_settings(s))
        }
        "assistant_store.AssistantStore_context" => finish(handle_assistantstore_context(s)),
        "assistant_store.AssistantStore_set_context" => {
            finish(handle_assistantstore_set_context(s))
        }
        "assistant_store.AssistantStore_remember_station" => {
            finish(handle_assistantstore_remember_station(s))
        }
        "assistant_store.AssistantStore_household" => finish(handle_assistantstore_household(s)),
        "assistant_store.AssistantStore_add_job" => finish(handle_assistantstore_add_job(s)),
        "assistant_store.AssistantStore_recover_inflight" => {
            finish(handle_assistantstore_recover_inflight(s))
        }
        "assistant_store.AssistantStore_mark_missed" => {
            finish(handle_assistantstore_mark_missed(s))
        }
        "assistant_store.AssistantStore_retire_stale_ringing" => {
            finish(handle_assistantstore_retire_stale_ringing(s))
        }
        "assistant_store.AssistantStore_job" => finish(handle_assistantstore_job(s)),
        "assistant_store.AssistantStore_jobs" => finish(handle_assistantstore_jobs(s)),
        "assistant_store.AssistantStore_update_job" => finish(handle_assistantstore_update_job(s)),
        "assistant_store.AssistantStore_change_timers" => {
            finish(handle_assistantstore_change_timers(s))
        }
        "assistant_store.AssistantStore_set_timers_paused" => {
            finish(handle_assistantstore_set_timers_paused(s))
        }
        "assistant_store.AssistantStore_shift_timers" => {
            finish(handle_assistantstore_shift_timers(s))
        }
        "assistant_store.AssistantStore__commit_timers" => {
            finish(handle_assistantstore_commit_timers(s))
        }
        "assistant_store.AssistantStore__apply_timer_changes" => {
            finish(handle_assistantstore_apply_timer_changes(s))
        }
        "assistant_store.AssistantStore_retime" => finish(handle_assistantstore_retime(s)),
        "assistant_store.AssistantStore_claim_job" => finish(handle_assistantstore_claim_job(s)),
        "assistant_store.AssistantStore_enqueue" => finish(handle_assistantstore_enqueue(s)),
        "assistant_store.AssistantStore_fire_due" => finish(handle_assistantstore_fire_due(s)),
        "assistant_store.AssistantStore_pending" => finish(handle_assistantstore_pending(s)),
        "assistant_store.AssistantStore_defer" => finish(handle_assistantstore_defer(s)),
        "assistant_store.AssistantStore_delivery" => finish(handle_assistantstore_delivery(s)),
        "assistant_store.AssistantStore_attempted" => finish(handle_assistantstore_attempted(s)),
        "assistant_store.AssistantStore_confirm_delivery" => {
            finish(handle_assistantstore_confirm_delivery(s))
        }
        "assistant_store.AssistantStore_spoken" => finish(handle_assistantstore_spoken(s)),
        "assistant_store.AssistantStore_dismiss" => finish(handle_assistantstore_dismiss(s)),
        "assistant_store.AssistantStore_recent_alerts" => {
            finish(handle_assistantstore_recent_alerts(s))
        }
        "assistant_store.AssistantStore_spoken_alerts" => {
            finish(handle_assistantstore_spoken_alerts(s))
        }
        "assistant_store.AssistantStore_add_event" => finish(handle_assistantstore_add_event(s)),
        "assistant_store.AssistantStore_events" => finish(handle_assistantstore_events(s)),
        "assistant_store.AssistantStore_count_events" => {
            finish(handle_assistantstore_count_events(s))
        }
        "assistant_store.AssistantStore_record_pet_day" => {
            finish(handle_assistantstore_record_pet_day(s))
        }
        "assistant_store.AssistantStore_pet_days" => finish(handle_assistantstore_pet_days(s)),
        "assistant_store.AssistantStore_add_item" => finish(handle_assistantstore_add_item(s)),
        "assistant_store.AssistantStore_items" => finish(handle_assistantstore_items(s)),
        "assistant_store.AssistantStore_item_owner" => finish(handle_assistantstore_item_owner(s)),
        "assistant_store.AssistantStore_update_shopping" => {
            finish(handle_assistantstore_update_shopping(s))
        }
        "assistant_store.AssistantStore_change_item" => {
            finish(handle_assistantstore_change_item(s))
        }
        "assistant_store.AssistantStore_remember_turn" => {
            finish(handle_assistantstore_remember_turn(s))
        }
        "assistant_store.AssistantStore_history" => finish(handle_assistantstore_history(s)),
        "assistant_store.AssistantStore_forget_history" => {
            finish(handle_assistantstore_forget_history(s))
        }
        "assistant_store.AssistantStore_add_plan" => finish(handle_assistantstore_add_plan(s)),
        "assistant_store.AssistantStore_plan" => finish(handle_assistantstore_plan(s)),
        "assistant_store.AssistantStore_plans" => finish(handle_assistantstore_plans(s)),
        "assistant_store.AssistantStore_plans_active" => {
            finish(handle_assistantstore_plans_active(s))
        }
        "assistant_store.AssistantStore_update_plan" => {
            finish(handle_assistantstore_update_plan(s))
        }
        "assistant_store.AssistantStore_add_step" => finish(handle_assistantstore_add_step(s)),
        "assistant_store.AssistantStore_step" => finish(handle_assistantstore_step(s)),
        "assistant_store.AssistantStore_steps" => finish(handle_assistantstore_steps(s)),
        "assistant_store.AssistantStore_update_step" => {
            finish(handle_assistantstore_update_step(s))
        }
        "assistant_store.AssistantStore_recover_plans" => {
            finish(handle_assistantstore_recover_plans(s))
        }
        "assistant_store.AssistantStore_add_memory" => finish(handle_assistantstore_add_memory(s)),
        "assistant_store.AssistantStore_memories" => finish(handle_assistantstore_memories(s)),
        "assistant_store.AssistantStore_memory" => finish(handle_assistantstore_memory(s)),
        "assistant_store.AssistantStore_memory_row" => finish(handle_assistantstore_memory_row(s)),
        "assistant_store.AssistantStore_update_memory" => {
            finish(handle_assistantstore_update_memory(s))
        }
        "assistant_store.AssistantStore_replace_memory" => {
            finish(handle_assistantstore_replace_memory(s))
        }
        "assistant_store.AssistantStore_delete_memory" => {
            finish(handle_assistantstore_delete_memory(s))
        }
        "assistant_store.AssistantStore_clear_memory" => {
            finish(handle_assistantstore_clear_memory(s))
        }
        "assistant_store.AssistantStore_set_memory_vec" => {
            finish(handle_assistantstore_set_memory_vec(s))
        }
        "assistant_store.AssistantStore_memory_vecs" => {
            finish(handle_assistantstore_memory_vecs(s))
        }
        "assistant_store.AssistantStore_memory_vec_count" => {
            finish(handle_assistantstore_memory_vec_count(s))
        }
        _ => Err(unknown(name)),
    }
}

fn handle_next_due(s: Scope) -> Body {
    s.set(
        "local",
        s.get("datetime")?.m(
            "fromtimestamp",
            vec![s.get("due")?, s.get("ZoneInfo")?.call(vec![s.get("tz")?])?],
        )?,
    )?;

    s.set(
        "days",
        s.get("recurrence")?.m(
            "get",
            vec![
                v("days"),
                s.get("list")?
                    .call(vec![s.get("range")?.call(vec![v(7i64)])?])?,
            ],
        )?,
    )?;

    // Календарное прибавление дней сохраняет местный час, в том числе при DST.
    for item in s.get("range")?.call(vec![v(370i64)])?.items()? {
        s.set("_", item?)?;
        s.set(
            "local",
            op(
                "iadd",
                vec![
                    s.get("local")?,
                    s.get("timedelta")?.kw(vec![], vec![("days", v(1i64))])?,
                ],
            )?,
        )?;

        if (s.get("days")?.has(s.get("local")?.m("weekday", vec![])?)?
            && op(
                "gt",
                vec![s.get("local")?.m("timestamp", vec![])?, s.get("now")?],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(s.get("local")?.m("timestamp", vec![])?));
        }
    }
    return Err(error(
        s.get("ValueError")?.call(vec![v("invalid recurrence")])?,
    ));
    Ok(Flow::Next)
}

fn handle_assistantstore_init(s: Scope) -> Body {
    let _ = s
        .get("path")?
        .attr("parent")?
        .attr("mkdir")?
        .kw(vec![], vec![("parents", v(true)), ("exist_ok", v(true))])?;
    {
        let value = s.get("path")?;
        s.get("self")?.field("path", value)?;
    }
    {
        let value = s.get("sqlite3")?.m("connect", vec![s.get("path")?])?;
        s.get("self")?.field("db", value)?;
    }
    let _ = s.get("path")?.m("chmod", vec![v(384i64)])?;
    {
        let value = s.get("sqlite3")?.attr("Row")?;
        s.get("self")?.attr("db")?.field("row_factory", value)?;
    }
    let _ = s
        .get("self")?
        .attr("db")?
        .m("execute", vec![v("PRAGMA journal_mode=WAL")])?;
    let _ = s.get("self")?.attr("db")?.m("executescript",vec![v("\n            CREATE TABLE IF NOT EXISTS jobs (\n                id INTEGER PRIMARY KEY, device TEXT NOT NULL, kind TEXT NOT NULL,\n                label TEXT NOT NULL, due REAL NOT NULL, status TEXT NOT NULL DEFAULT 'active',\n                remaining REAL NOT NULL DEFAULT 0, recurrence TEXT NOT NULL DEFAULT '{}',\n                payload TEXT NOT NULL DEFAULT '{}', created REAL NOT NULL);\n            CREATE INDEX IF NOT EXISTS due_jobs ON jobs(status,due);\n            CREATE TABLE IF NOT EXISTS outbox (\n                token TEXT PRIMARY KEY, job_id INTEGER, device TEXT NOT NULL, text TEXT NOT NULL,\n                status TEXT NOT NULL DEFAULT 'pending', attempts INTEGER NOT NULL DEFAULT 0,\n                created REAL NOT NULL, next_try REAL NOT NULL, spoken REAL,\n                FOREIGN KEY(job_id) REFERENCES jobs(id));\n            CREATE TABLE IF NOT EXISTS items (\n                id INTEGER PRIMARY KEY, device TEXT NOT NULL, kind TEXT NOT NULL,\n                title TEXT NOT NULL, value TEXT NOT NULL DEFAULT '', done INTEGER NOT NULL DEFAULT 0,\n                created REAL NOT NULL);\n            CREATE TABLE IF NOT EXISTS settings (device TEXT, name TEXT, value TEXT,\n                PRIMARY KEY(device,name));\n            CREATE TABLE IF NOT EXISTS context (device TEXT PRIMARY KEY, value TEXT, updated REAL);\n            CREATE TABLE IF NOT EXISTS history (id INTEGER PRIMARY KEY, device TEXT,\n                role TEXT, content TEXT, created REAL);\n            CREATE TABLE IF NOT EXISTS panel_sessions (token TEXT PRIMARY KEY, expires REAL);\n            CREATE TABLE IF NOT EXISTS accounts (\n                username TEXT PRIMARY KEY, pass_hash TEXT NOT NULL, role TEXT NOT NULL,\n                email TEXT NOT NULL DEFAULT '', created REAL NOT NULL);\n            CREATE TABLE IF NOT EXISTS recovery (\n                token_hash TEXT PRIMARY KEY, username TEXT NOT NULL, expires REAL NOT NULL);\n            CREATE TABLE IF NOT EXISTS plans (\n                id INTEGER PRIMARY KEY, device TEXT NOT NULL, label TEXT NOT NULL,\n                status TEXT NOT NULL DEFAULT 'planned', due REAL NOT NULL DEFAULT 0,\n                created REAL NOT NULL, updated REAL NOT NULL, source TEXT NOT NULL DEFAULT 'voice');\n            CREATE INDEX IF NOT EXISTS due_plans ON plans(status,due);\n            CREATE TABLE IF NOT EXISTS plan_steps (\n                id INTEGER PRIMARY KEY, plan_id INTEGER NOT NULL, ord INTEGER NOT NULL,\n                kind TEXT NOT NULL, params TEXT NOT NULL DEFAULT '{}',\n                status TEXT NOT NULL DEFAULT 'pending', due REAL NOT NULL DEFAULT 0,\n                wait_after INTEGER NOT NULL DEFAULT 0, deps TEXT NOT NULL DEFAULT '[]',\n                started REAL, finished REAL, result TEXT, attempts INTEGER NOT NULL DEFAULT 0,\n                FOREIGN KEY(plan_id) REFERENCES plans(id));\n            CREATE INDEX IF NOT EXISTS plan_steps_status ON plan_steps(plan_id,status);\n            CREATE TABLE IF NOT EXISTS memory (\n                id INTEGER PRIMARY KEY, device TEXT NOT NULL, kind TEXT NOT NULL,\n                title TEXT NOT NULL, body TEXT NOT NULL DEFAULT '',\n                source TEXT NOT NULL DEFAULT 'explicit', provenance TEXT NOT NULL DEFAULT 'explicit',\n                status TEXT NOT NULL DEFAULT 'active', superseded_by INTEGER,\n                created REAL NOT NULL, updated REAL NOT NULL, meta TEXT NOT NULL DEFAULT '{}');\n            CREATE INDEX IF NOT EXISTS memory_device ON memory(device,status,kind);\n            CREATE TABLE IF NOT EXISTS memory_vec (\n                id INTEGER PRIMARY KEY, model TEXT NOT NULL, dim INTEGER NOT NULL, vec BLOB NOT NULL);\n            CREATE TABLE IF NOT EXISTS events (\n                id INTEGER PRIMARY KEY, device TEXT NOT NULL, kind TEXT NOT NULL,\n                title TEXT NOT NULL DEFAULT '', ts REAL NOT NULL);\n            CREATE INDEX IF NOT EXISTS events_device_ts ON events(device, ts);\n            CREATE TABLE IF NOT EXISTS pet_log (\n                device TEXT NOT NULL, day TEXT NOT NULL, visits INTEGER NOT NULL DEFAULT 0,\n                cleanings INTEGER NOT NULL DEFAULT 0, cat TEXT NOT NULL DEFAULT '', updated REAL NOT NULL,\n                PRIMARY KEY (device, day));\n        ")])?;
    s.set("schema", s.import("chat", 1, "schema")?)?;
    let _ = s.get("schema")?.call(vec![s.get("self")?.attr("db")?])?;
    s.set("task_schema", s.import("taskboard", 1, "schema")?)?;
    let _ = s
        .get("task_schema")?
        .call(vec![s.get("self")?.attr("db")?])?;
    let _ = s.get("self")?.attr("db")?.m("commit", vec![])?;
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE jobs SET status='notifying' WHERE kind='reminder' AND status='done'\n                AND EXISTS (SELECT 1 FROM outbox o WHERE o.job_id=jobs.id AND o.status IN ('pending','sent'))")])?;
            // Явная память переехала из items в отдельную таблицу с поиском; списки и заметки на месте.
            for item in s
                .get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![v(
                        "SELECT id,device,title,value,created FROM items WHERE kind='fact'",
                    )],
                )?
                .m("fetchall", vec![])?
                .items()?
            {
                s.set("row", item?)?;
                if !(s
                    .get("self")?
                    .attr("db")?
                    .m(
                        "execute",
                        vec![
                            v("SELECT 1 FROM memory WHERE device=? AND title=? AND created=?"),
                            tuple(vec![
                                s.get("row")?.at(v("device"))?,
                                s.get("row")?.at(v("title"))?,
                                s.get("row")?.at(v("created"))?,
                            ])?,
                        ],
                    )?
                    .m("fetchone", vec![])?
                    .truth()?)
                {
                    let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO memory(device,kind,title,body,source,provenance,created,updated,meta) VALUES(?,?,?,?,?,?,?,?,?)"),tuple(vec![s.get("row")?.at(v("device"))?,v("fact"),s.get("row")?.at(v("title"))?,s.get("row")?.at(v("value"))?,v("explicit"),v("explicit"),s.get("row")?.at(v("created"))?,s.get("row")?.at(v("created"))?,s.get("json")?.attr("dumps")?.kw(vec![dict(vec![(v("migrated_from_item"),s.get("row")?.at(v("id"))?)])?],vec![("ensure_ascii",v(false))])?])?])?;
                }
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM items WHERE id=?"),
                        tuple(vec![s.get("row")?.at(v("id"))?])?,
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
    match (match (|| -> Body {
        {
            let manager = s.get("self")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                s.set(
                    "_cutoff",
                    op(
                        "sub",
                        vec![
                            s.get("time")?.m("time", vec![])?,
                            op("mul", vec![v(90i64), v(86400i64)])?,
                        ],
                    )?,
                )?;

                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("DELETE FROM outbox WHERE status IN ('spoken','dismissed','cancelled') AND created<?"),tuple(vec![s.get("_cutoff")?])?])?;
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("DELETE FROM jobs WHERE status IN ('done','cancelled') AND due<? AND NOT EXISTS (SELECT 1 FROM outbox WHERE outbox.job_id=jobs.id AND outbox.status IN ('pending','sent'))"),tuple(vec![s.get("_cutoff")?])?])?;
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
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("Exception")?) => (|| -> Body { Ok(Flow::Next) })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_assistantstore_setting(s: Scope) -> Body {
    if (op("eq", vec![s.get("name")?, v("private")])?.truth()?
        && s.get("device")?.m("startswith", vec![v("acc:")])?.truth()?)
    {
        s.set(
            "personal",
            s.get("self")?
                .m("setting", vec![s.get("device")?, v("chat_private")])?,
        )?;

        if !s.get("personal")?.is(none()) {
            return Ok(Flow::Return(s.get("personal")?));
        }
    }
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT value FROM settings WHERE device=? AND name=?"),
                    tuple(vec![s.get("device")?, s.get("name")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    return Ok(Flow::Return({
        if s.get("row")?.truth()? {
            s.get("json")?
                .m("loads", vec![s.get("row")?.at(v(0i64))?])?
        } else {
            s.get("default")?
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_set_setting(s: Scope) -> Body {
    let _ = s.get("self")?.m(
        "set_settings",
        vec![
            s.get("device")?,
            dict(vec![(s.get("name")?, s.get("value")?)])?,
        ],
    )?;
    Ok(Flow::Next)
}

fn handle_assistantstore_set_settings(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m(
                "executemany",
                vec![v("INSERT OR REPLACE INTO settings VALUES (?,?,?)"), {
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("values")?.m("items", vec![])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            {
                                let [part0, part1] = item?.unpack()?;
                                s.set("name", part0)?;
                                s.set("value", part1)?;
                            }
                            io.emit(tuple(vec![
                                s.get("device")?,
                                s.get("name")?,
                                s.get("json")?
                                    .attr("dumps")?
                                    .kw(vec![s.get("value")?], vec![("ensure_ascii", v(false))])?,
                            ])?)
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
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
    Ok(Flow::Next)
}

fn handle_assistantstore_context(s: Scope) -> Body {
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT * FROM context WHERE device=?"),
                    tuple(vec![s.get("device")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    return Ok(Flow::Return({
        if (s.get("row")?.truth()?
            && op(
                "gt",
                vec![
                    s.get("row")?.at(v("updated"))?,
                    op(
                        "sub",
                        vec![s.get("time")?.m("time", vec![])?, s.get("ttl")?],
                    )?,
                ],
            )?
            .truth()?)
        {
            s.get("json")?
                .m("loads", vec![s.get("row")?.at(v("value"))?])?
        } else {
            dict(vec![])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_set_context(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("INSERT OR REPLACE INTO context VALUES (?,?,?)"),
                    tuple(vec![
                        s.get("device")?,
                        s.get("json")?
                            .attr("dumps")?
                            .kw(vec![s.get("value")?], vec![("ensure_ascii", v(false))])?,
                        s.get("time")?.m("time", vec![])?,
                    ])?,
                ],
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
    Ok(Flow::Next)
}

fn handle_assistantstore_remember_station(s: Scope) -> Body {
    // The scheduler observes connections, not panel navigation. Keep the
    // last single station available while the bridge is reconnecting.
    s.set(
        "live",
        s.get("set")?
            .call(vec![s.get("self")?.m("connected", vec![])?])?,
    )?;

    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("live")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    s.set("station", s.get("live")?.m("pop", vec![])?)?;

    if (!(s.get("station")?.truth()?)
        || op("eq", vec![s.get("station")?, v("unknown")])?.truth()?
        || s.get("station")?
            .m("startswith", vec![v("acc:")])?
            .truth()?
        || op(
            "eq",
            vec![s.get("station")?, s.get("self")?.attr("_last_station")?],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(none()));
    }
    if op(
        "ne",
        vec![
            s.get("self")?
                .m("setting", vec![v("household"), v("station")])?,
            s.get("station")?,
        ],
    )?
    .truth()?
    {
        let _ = s.get("self")?.m(
            "set_setting",
            vec![v("household"), v("station"), s.get("station")?],
        )?;
    }
    {
        let value = s.get("station")?;
        s.get("self")?.field("_last_station", value)?;
    }
    Ok(Flow::Next)
}

// One station and its registered accounts. Never guess between stations.
//
// The second value enables reading pre-existing rows in place. New records
// use the station ID so removing a login cannot remove shared new records.
// Authentication, pending dialogue, history and undo remain session scoped.
fn handle_assistantstore_household(s: Scope) -> Body {
    s.set(
        "account",
        s.get("device")?.m("startswith", vec![v("acc:")])?,
    )?;

    if (s.get("account")?.truth()?
        && !(s
            .get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT 1 FROM accounts WHERE username=?"),
                    tuple(vec![s.get("device")?.at(slice(
                        v(4i64),
                        none(),
                        none(),
                    )?)?])?,
                ],
            )?
            .m("fetchone", vec![])?
            .truth()?))
    {
        return Ok(Flow::Return(tuple(vec![s.get("device")?, v(false)])?));
    }
    s.set("stations", {
        let source = s.get("self")?.m("connected", vec![])?;
        let s = s.child()?;
        let out = set(vec![])?;
        for item in source.items()? {
            s.set("key", item?)?;
            if !(s.get("key")?.truth()?
                && !(s.get("key")?.m("startswith", vec![v("acc:")])?.truth()?))
            {
                continue;
            }
            out.m("add", vec![s.get("key")?])?;
        }
        out
    })?;

    if !(s.get("stations")?.truth()?) {
        s.set("saved", {
            let value = s.get("self")?.attr("_last_station")?;
            if value.truth()? {
                value
            } else {
                s.get("self")?
                    .m("setting", vec![v("household"), v("station")])?
            }
        })?;

        if s.get("saved")?.truth()? {
            let _ = s.get("stations")?.m("add", vec![s.get("saved")?])?;
        }
    }
    if !(s.get("stations")?.truth()?) {
        s.set("stations", {
            let source = s.get("self")?.attr("db")?.m(
                "execute",
                vec![v(
                    "SELECT DISTINCT device FROM jobs WHERE device NOT LIKE 'acc:%' LIMIT 2",
                )],
            )?;
            let s = s.child()?;
            let out = set(vec![])?;
            for item in source.items()? {
                s.set("r", item?)?;
                out.m("add", vec![s.get("r")?.at(v(0i64))?])?;
            }
            out
        })?;
    }
    if (op(
        "eq",
        vec![s.get("len")?.call(vec![s.get("stations")?])?, v(1i64)],
    )?
    .truth()?
        && !s.get("stations")?.has(v("unknown"))?
        && (s.get("account")?.truth()? || s.get("stations")?.has(s.get("device")?)?))
    {
        return Ok(Flow::Return(tuple(vec![
            s.get("next")?
                .call(vec![s.get("iter")?.call(vec![s.get("stations")?])?])?,
            v(true),
        ])?));
    }
    Ok(Flow::Return(tuple(vec![s.get("device")?, v(false)])?))
}

fn handle_assistantstore_add_job(s: Scope) -> Body {
    {
        let [part0, part1] = s
            .get("self")?
            .m("household", vec![s.get("device")?])?
            .unpack()?;
        s.set("device", part0)?;
        s.set("_", part1)?;
    }
    if (!(s
        .get("isinstance")?
        .call(vec![
            s.get("due")?,
            tuple(vec![s.get("int")?, s.get("float")?])?,
        ])?
        .truth()?)
        || !(s.get("math")?.m("isfinite", vec![s.get("due")?])?.truth()?))
    {
        return Err(error(
            s.get("ValueError")?.call(vec![v("invalid deadline")])?,
        ));
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("cur", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO jobs(device,kind,label,due,recurrence,payload,created) VALUES(?,?,?,?,?,?,?)"),tuple(vec![s.get("device")?,s.get("kind")?,s.get("label")?.at(slice(none(),v(500i64),none())?)?,s.get("due")?,s.get("json")?.m("dumps",vec![{
let value=s.get("recurrence")?;if value.truth()? {value} else { dict(vec![])? }
}])?,s.get("json")?.attr("dumps")?.kw(vec![{
let value=s.get("payload")?;if value.truth()? {value} else { dict(vec![])? }
}],vec![("ensure_ascii",v(false))])?,s.get("time")?.m("time",vec![])?])?])?)?;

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
    Ok(Flow::Return(s.get("cur")?.attr("lastrowid")?))
}

fn handle_assistantstore_recover_inflight(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            for item in s
                .get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![v(
                        "SELECT id,device,label FROM jobs WHERE status='executing'",
                    )],
                )?
                .m("fetchall", vec![])?
                .items()?
            {
                s.set("row", item?)?;
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE jobs SET status='failed' WHERE id=?"),
                        tuple(vec![s.get("row")?.at(v("id"))?])?,
                    ],
                )?;
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO outbox(token,device,text,created,next_try) VALUES(?,?,?,?,?)"),tuple(vec![s.get("secrets")?.m("token_urlsafe",vec![v(24i64)])?,s.get("row")?.at(v("device"))?,op("add",vec![op("add",vec![v("Сервер перезапустился во время задания: "),s.get("row")?.at(v("label"))?])?,v(". Результат неизвестен, проверь устройство.")])?,s.get("time")?.m("time",vec![])?,s.get("time")?.m("time",vec![])?])?])?;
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
    Ok(Flow::Next)
}

// Отложенные шаги, чей срок наступил до старта планировщика: не выполняются задним
// числом, помечаются как пропущенные с причиной (одна запись в журнале).
fn handle_assistantstore_mark_missed(s: Scope) -> Body {
    s.set("count", v(0i64))?;

    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("rows", s.get("self")?.attr("db")?.m("execute",vec![v("SELECT * FROM jobs WHERE kind='action' AND status IN ('active','paused') AND due<?"),tuple(vec![s.get("now")?])?])?.m("fetchall",vec![])?)?;

            for item in s.get("rows")?.items()? {
                s.set("row", item?)?;
                match (match (|| -> Body {
                    s.set(
                        "payload",
                        s.get("json")?
                            .m("loads", vec![s.get("row")?.at(v("payload"))?])?,
                    )?;

                    Ok(Flow::Next)
                })() {
                    Err(failure)
                        if matches(
                            &failure,
                            tuple(vec![s.get("TypeError")?, s.get("ValueError")?])?,
                        ) =>
                    {
                        (|| -> Body {
                            return Ok(Flow::Continue);
                            Ok(Flow::Next)
                        })()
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
                if !(s.get("payload")?.m("get", vec![v("delayed")])?.truth()?) {
                    continue;
                }
                {
                    let value = v(true);
                    s.get("payload")?.put(v("missed_downtime"), value)?;
                }
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE jobs SET status='failed', payload=? WHERE id=?"),
                        tuple(vec![
                            s.get("json")?
                                .attr("dumps")?
                                .kw(vec![s.get("payload")?], vec![("ensure_ascii", v(false))])?,
                            s.get("row")?.at(v("id"))?,
                        ])?,
                    ],
                )?;
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO outbox(token,job_id,device,text,created,next_try) VALUES(?,?,?,?,?,?)"),tuple(vec![s.get("secrets")?.m("token_urlsafe",vec![v(24i64)])?,s.get("row")?.at(v("id"))?,s.get("row")?.at(v("device"))?,op("add",vec![op("add",vec![v("Отложенное действие «"),s.get("row")?.at(v("label"))?])?,v("» пропущено во время простоя и не выполнялось — команда на устройство не отправлялась. Запусти сценарий заново, если оно всё ещё нужно.")])?,s.get("now")?,s.get("now")?])?])?;
                s.set("count", op("iadd", vec![s.get("count")?, v(1i64)])?)?;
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
    Ok(Flow::Return(s.get("count")?))
}

// Завершить сигнал, который звенит дольше max_age: пользователь его давно не сбросил.
fn handle_assistantstore_retire_stale_ringing(s: Scope) -> Body {
    s.set("count", v(0i64))?;

    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            for item in s
                .get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT id FROM jobs WHERE status='ringing' AND due<=?"),
                        tuple(vec![op("sub", vec![s.get("now")?, s.get("max_age")?])?])?,
                    ],
                )?
                .m("fetchall", vec![])?
                .items()?
            {
                s.set("row", item?)?;
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE jobs SET status='done' WHERE id=?"),
                        tuple(vec![s.get("row")?.at(v("id"))?])?,
                    ],
                )?;
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE outbox SET status='dismissed' WHERE job_id=? AND status IN ('pending','sent')"),tuple(vec![s.get("row")?.at(v("id"))?])?])?;
                s.set("count", op("iadd", vec![s.get("count")?, v(1i64)])?)?;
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
    Ok(Flow::Return(s.get("count")?))
}

fn handle_assistantstore_job(s: Scope) -> Body {
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    op(
                        "add",
                        vec![
                            v("SELECT * FROM jobs WHERE id=? AND "),
                            s.get("self")?.attr("_HOUSE")?,
                        ],
                    )?,
                    tuple({
                        let mut args = Vec::new();
                        args.push(s.get("job_id")?);
                        for item in s
                            .get("self")?
                            .m("household", vec![s.get("device")?])?
                            .items()?
                        {
                            args.push(item?);
                        }
                        args
                    })?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    return Ok(Flow::Return({
        if s.get("row")?.truth()? {
            s.get("dict")?.call(vec![s.get("row")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_jobs(s: Scope) -> Body {
    s.set(
        "rows",
        s.get("self")?.attr("db")?.m(
            "execute",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("SELECT * FROM jobs WHERE "),
                                s.get("self")?.attr("_HOUSE")?,
                            ],
                        )?,
                        v(" ORDER BY due,id"),
                    ],
                )?,
                s.get("self")?.m("household", vec![s.get("device")?])?,
            ],
        )?,
    )?;

    return Ok(Flow::Return({
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            if !(s.get("statuses")?.has(s.get("r")?.at(v("status"))?)?
                && (!(s.get("kinds")?.truth()?)
                    || s.get("kinds")?.has(s.get("r")?.at(v("kind"))?)?))
            {
                continue;
            }
            out.m("append", vec![s.get("dict")?.call(vec![s.get("r")?])?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_update_job(s: Scope) -> Body {
    if (!(s.get("values")?.truth()?)
        || op(
            "sub",
            vec![
                s.get("set")?.call(vec![s.get("values")?])?,
                set(vec![
                    v("status"),
                    v("remaining"),
                    v("due"),
                    v("payload"),
                    v("label"),
                ])?,
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("ValueError")?.call(vec![v("invalid job update")])?,
        ));
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "current",
                s.get("self")?
                    .m("job", vec![s.get("job_id")?, s.get("device")?])?,
            )?;

            if !(s.get("current")?.truth()?) {
                return Ok(Flow::Return(none()));
            }
            s.set("device", s.get("current")?.at(v("device"))?)?;

            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![
                                    v("UPDATE jobs SET "),
                                    v(",").m(
                                        "join",
                                        vec![{
                                            let s_gen = s.get("_rust_iter")?;
                                            let source = s.get("values")?;
                                            let s = s.child()?;
                                            let io = Events::default();
                                            let job = task(io.clone(), async move {
                                                for item in source.items()? {
                                                    s.set("k", item?)?;
                                                    io.emit(op("add", vec![s.get("k")?, v("=?")])?)
                                                        .await?;
                                                }
                                                Ok(Flow::Next)
                                            })?;
                                            s_gen.call(vec![job])?
                                        }],
                                    )?,
                                ],
                            )?,
                            v(" WHERE id=? AND device=?"),
                        ],
                    )?,
                    tuple({
                        let mut args = Vec::new();
                        for item in s.get("values")?.m("values", vec![])?.items()? {
                            args.push(item?);
                        }
                        args.push(s.get("job_id")?);
                        args.push(s.get("device")?);
                        args
                    })?,
                ],
            )?;
            if tuple(vec![v("cancelled"), v("done"), v("paused"), v("active")])?
                .has(s.get("values")?.m("get", vec![v("status")])?)?
            {
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE outbox SET status='cancelled' WHERE job_id=? AND status IN ('pending','sent')"),tuple(vec![s.get("job_id")?])?])?;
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
    Ok(Flow::Next)
}

// Apply one choice only if the entire advertised timer list is still current.
fn handle_assistantstore_change_timers(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("self")?.m(
        "_apply_timer_changes",
        vec![s.get("device")?, s.get("expected")?, {
            let source = s.get("selected")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("job", item?)?;
                out.m(
                    "append",
                    vec![tuple(vec![s.get("job")?, s.get("values")?])?],
                )?;
            }
            out
        }],
    )?));
    Ok(Flow::Next)
}

// Freeze each countdown independently, or restore its own saved interval.
fn handle_assistantstore_set_timers_paused(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        s.set(
            "changes",
            s.get("core")?.attr("timer_changes")?.kw(
                vec![s.get("expected")?, s.get("now")?, {
                    if s.get("paused")?.truth()? {
                        v("pause")
                    } else {
                        v("resume")
                    }
                }],
                vec![("exclude_id", s.get("exclude_id")?)],
            )?,
        )?;

        return Ok(Flow::Return(s.get("self")?.m(
            "_commit_timers",
            vec![s.get("device")?, s.get("expected")?, s.get("changes")?],
        )?));
    }
    s.set("changes", list(vec![])?)?;

    for item in s.get("expected")?.items()? {
        s.set("job", item?)?;
        if op("eq", vec![s.get("job")?.at(v("id"))?, s.get("exclude_id")?])?.truth()? {
            continue;
        }
        if (s.get("paused")?.truth()?
            && op("eq", vec![s.get("job")?.at(v("status"))?, v("active")])?.truth()?
            && op("gt", vec![s.get("job")?.at(v("due"))?, s.get("now")?])?.truth()?)
        {
            let _ = s.get("changes")?.m(
                "append",
                vec![tuple(vec![
                    s.get("job")?,
                    s.get("dict")?.kw(
                        vec![],
                        vec![
                            ("status", v("paused")),
                            (
                                "remaining",
                                op("sub", vec![s.get("job")?.at(v("due"))?, s.get("now")?])?,
                            ),
                        ],
                    )?,
                ])?],
            )?;
        } else {
            if (!(s.get("paused")?.truth()?)
                && op("eq", vec![s.get("job")?.at(v("status"))?, v("paused")])?.truth()?
                && op("gt", vec![s.get("job")?.at(v("remaining"))?, v(0i64)])?.truth()?)
            {
                let _ = s.get("changes")?.m(
                    "append",
                    vec![tuple(vec![
                        s.get("job")?,
                        s.get("dict")?.kw(
                            vec![],
                            vec![
                                ("status", v("active")),
                                (
                                    "due",
                                    op(
                                        "add",
                                        vec![s.get("now")?, s.get("job")?.at(v("remaining"))?],
                                    )?,
                                ),
                            ],
                        )?,
                    ])?],
                )?;
            }
        }
    }
    return Ok(Flow::Return(s.get("self")?.m(
        "_commit_timers",
        vec![s.get("device")?, s.get("expected")?, s.get("changes")?],
    )?));
    Ok(Flow::Next)
}

// One relative adjustment. Reject the whole request if any timer would expire.
fn handle_assistantstore_shift_timers(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        s.set(
            "changes",
            s.get("core")?.m(
                "timer_changes",
                vec![
                    s.get("expected")?,
                    s.get("now")?,
                    v("shift"),
                    s.get("delta")?,
                    s.get("status")?,
                    s.get("exclude_id")?,
                ],
            )?,
        )?;

        return Ok(Flow::Return(s.get("self")?.m(
            "_commit_timers",
            vec![s.get("device")?, s.get("expected")?, s.get("changes")?],
        )?));
    }
    s.set("changes", list(vec![])?)?;

    for item in s.get("expected")?.items()? {
        s.set("job", item?)?;
        // Filter the writes, never the snapshot checked under BEGIN IMMEDIATE.
        if (op("eq", vec![s.get("job")?.at(v("id"))?, s.get("exclude_id")?])?.truth()?
            || (s.get("status")?.truth()?
                && op("ne", vec![s.get("job")?.at(v("status"))?, s.get("status")?])?.truth()?))
        {
            continue;
        }
        if op("eq", vec![s.get("job")?.at(v("status"))?, v("paused")])?.truth()? {
            s.set("before", s.get("job")?.at(v("remaining"))?)?;
        } else {
            if (op("eq", vec![s.get("job")?.at(v("status"))?, v("active")])?.truth()?
                && op("gt", vec![s.get("job")?.at(v("due"))?, s.get("now")?])?.truth()?)
            {
                s.set(
                    "before",
                    op("sub", vec![s.get("job")?.at(v("due"))?, s.get("now")?])?,
                )?;
            } else {
                continue;
            }
        }
        if (op("le", vec![s.get("before")?, v(0i64)])?.truth()?
            || !({
                let left = v(0i64);
                let right = op("add", vec![s.get("before")?, s.get("delta")?])?;
                if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                    let left = right;
                    let right = op("mul", vec![v(366i64), v(86400i64)])?;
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
            return Err(error(
                s.get("ValueError")?
                    .call(vec![v("invalid timer duration")])?,
            ));
        }
        s.set(
            "values",
            s.get("dict")?.kw(
                vec![],
                vec![(
                    "remaining",
                    op("add", vec![s.get("before")?, s.get("delta")?])?,
                )],
            )?,
        )?;

        if op("eq", vec![s.get("job")?.at(v("status"))?, v("active")])?.truth()? {
            {
                let value = op("add", vec![s.get("job")?.at(v("due"))?, s.get("delta")?])?;
                s.get("values")?.put(v("due"), value)?;
            }
        }
        let _ = s.get("changes")?.m(
            "append",
            vec![tuple(vec![s.get("job")?, s.get("values")?])?],
        )?;
    }
    return Ok(Flow::Return(s.get("self")?.m(
        "_commit_timers",
        vec![s.get("device")?, s.get("expected")?, s.get("changes")?],
    )?));
    Ok(Flow::Next)
}

fn handle_assistantstore_commit_timers(s: Scope) -> Body {
    if !(s.get("changes")?.truth()?) {
        return Ok(Flow::Return(v(0i64)));
    }
    return Ok(Flow::Return({
        if s.get("self")?
            .m(
                "_apply_timer_changes",
                vec![s.get("device")?, s.get("expected")?, s.get("changes")?],
            )?
            .truth()?
        {
            s.get("len")?.call(vec![s.get("changes")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_apply_timer_changes(s: Scope) -> Body {
    s.set("allowed", set(vec![v("status"), v("due"), v("remaining")])?)?;

    if (op(
        "eq",
        vec![s.get("len")?.call(vec![s.get("changes")?])?, v(1i64)],
    )?
    .truth()?
        && op(
            "eq",
            vec![
                s.get("set")?
                    .call(vec![s.get("changes")?.at(v(0i64))?.at(v(1i64))?])?,
                set(vec![v("label")])?,
            ],
        )?
        .truth()?)
    {
        s.set("allowed", set(vec![v("label")])?)?;
    }
    if (!(s.get("changes")?.truth()?)
        || s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("changes")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        {
                            let [part0, part1] = item?.unpack()?;
                            s.set("job", part0)?;
                            s.set("values", part1)?;
                        }
                        io.emit({
                            let value = v(!s.get("expected")?.has(s.get("job")?)?);
                            if value.truth()? {
                                value
                            } else {
                                {
                                    let value = v(!(s.get("values")?.truth()?));
                                    if value.truth()? {
                                        value
                                    } else {
                                        op(
                                            "sub",
                                            vec![
                                                s.get("set")?.call(vec![s.get("values")?])?,
                                                s.get("allowed")?,
                                            ],
                                        )?
                                    }
                                }
                            }
                        })
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
    {
        return Err(error(
            s.get("ValueError")?.call(vec![v("invalid timer change")])?,
        ));
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s
                .get("self")?
                .attr("db")?
                .m("execute", vec![v("BEGIN IMMEDIATE")])?;
            if op(
                "ne",
                vec![
                    s.get("self")?.m(
                        "jobs",
                        vec![s.get("device")?, tuple(vec![v("timer"), v("pomodoro")])?],
                    )?,
                    s.get("expected")?,
                ],
            )?
            .truth()?
            {
                return Ok(Flow::Return(v(false)));
            }
            for item in s.get("changes")?.items()? {
                {
                    let [part0, part1] = item?.unpack()?;
                    s.set("job", part0)?;
                    s.set("values", part1)?;
                } // The equality check above validated the entire snapshot including ownership.
                s.set("owner", s.get("job")?.at(v("device"))?)?;

                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        op(
                            "add",
                            vec![
                                op(
                                    "add",
                                    vec![
                                        v("UPDATE jobs SET "),
                                        v(",").m(
                                            "join",
                                            vec![{
                                                let s_gen = s.get("_rust_iter")?;
                                                let source = s.get("values")?;
                                                let s = s.child()?;
                                                let io = Events::default();
                                                let job = task(io.clone(), async move {
                                                    for item in source.items()? {
                                                        s.set("k", item?)?;
                                                        io.emit(op(
                                                            "add",
                                                            vec![s.get("k")?, v("=?")],
                                                        )?)
                                                        .await?;
                                                    }
                                                    Ok(Flow::Next)
                                                })?;
                                                s_gen.call(vec![job])?
                                            }],
                                        )?,
                                    ],
                                )?,
                                v(" WHERE id=? AND device=?"),
                            ],
                        )?,
                        tuple({
                            let mut args = Vec::new();
                            for item in s.get("values")?.m("values", vec![])?.items()? {
                                args.push(item?);
                            }
                            args.push(s.get("job")?.at(v("id"))?);
                            args.push(s.get("owner")?);
                            args
                        })?,
                    ],
                )?;
                if s.get("values")?.has(v("status"))? {
                    let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE outbox SET status='cancelled' WHERE device=? AND job_id=? AND status IN ('pending','sent')"),tuple(vec![s.get("owner")?,s.get("job")?.at(v("id"))?])?])?;
                }
            }
            Ok(Flow::Return(v(true)))
        })();
        let suppress = manager.m("__exit__", exit_args(&pending))?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    Ok(Flow::Next)
}

// Apply a correction only to the same unchanged, unclaimed job.
fn handle_assistantstore_retime(s: Scope) -> Body {
    if (!(s.get("math")?.m("isfinite", vec![s.get("due")?])?.truth()?)
        || !(s
            .get("math")?
            .m("isfinite", vec![s.get("remaining")?])?
            .truth()?)
        || op("le", vec![s.get("remaining")?, v(0i64)])?.truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("row", s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE jobs SET due=?, remaining=? WHERE id=? AND device=? AND kind=? AND label=? AND status=? AND status IN ('active','paused') AND due=? AND remaining=? AND recurrence=? AND payload=?"),tuple(vec![s.get("due")?,s.get("remaining")?,s.get("job")?.at(v("id"))?,s.get("job")?.at(v("device"))?,s.get("job")?.at(v("kind"))?,s.get("job")?.at(v("label"))?,s.get("job")?.at(v("status"))?,s.get("job")?.at(v("due"))?,s.get("job")?.at(v("remaining"))?,s.get("job")?.at(v("recurrence"))?,s.get("job")?.at(v("payload"))?])?])?)?;

            return Ok(Flow::Return(op(
                "eq",
                vec![s.get("row")?.attr("rowcount")?, v(1i64)],
            )?));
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
    Ok(Flow::Next)
}

// Атомарно перевести ожидающее задание в executing; False — его уже отменили или изменили.
fn handle_assistantstore_claim_job(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("cur", s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE jobs SET status='executing' WHERE id=? AND device=? AND status='active'"),tuple(vec![s.get("job_id")?,s.get("device")?])?])?)?;

            return Ok(Flow::Return(op(
                "eq",
                vec![s.get("cur")?.attr("rowcount")?, v(1i64)],
            )?));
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
    Ok(Flow::Next)
}

fn handle_assistantstore_enqueue(s: Scope) -> Body {
    s.set("now", {
        if s.get("now")?.is(none()) {
            s.get("time")?.m("time", vec![])?
        } else {
            s.get("now")?
        }
    })?;

    s.set(
        "token",
        s.get("secrets")?.m("token_urlsafe", vec![v(24i64)])?,
    )?;

    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO outbox(token,job_id,device,text,created,next_try) VALUES(?,?,?,?,?,?)"),tuple(vec![s.get("token")?,s.get("job_id")?,s.get("device")?,s.get("text")?,s.get("now")?,s.get("now")?])?])?;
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
    Ok(Flow::Return(s.get("token")?))
}

// При рестарте одно оповещение о пропущенном сроке, без пачки старых повторов.
fn handle_assistantstore_fire_due(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            if s.get("core")?.truth()? {
                return Ok(Flow::Return(s.get("core")?.m(
                    "fire_due",
                    vec![
                        s.get("self")?,
                        s.get("now")?,
                        s.get("tz")?,
                        s.get("render")?,
                        s.get("next_due")?,
                        s.get("secrets")?.attr("token_urlsafe")?,
                    ],
                )?));
            }
            for item in s
                .get("self")?
                .attr("db")?
                .m(
                    "execute",
                    vec![
                        v("SELECT * FROM jobs WHERE status='active' AND due<=?"),
                        tuple(vec![s.get("now")?])?,
                    ],
                )?
                .m("fetchall", vec![])?
                .items()?
            {
                s.set("row", item?)?;
                s.set("job", s.get("dict")?.call(vec![s.get("row")?])?)?;

                if tuple(vec![
                    v("action"),
                    v("condition"),
                    v("briefing"),
                    v("evening"),
                    v("weekly"),
                ])?
                .has(s.get("job")?.at(v("kind"))?)?
                {
                    continue;
                }
                // Old panel alarms may still use the login as their owner. Route a
                // newly due alert atomically; never replay an old outbox entry.
                {
                    let [part0, part1] = s
                        .get("self")?
                        .m("household", vec![s.get("job")?.at(v("device"))?])?
                        .unpack()?;
                    s.set("station", part0)?;
                    s.set("shared", part1)?;
                }
                if (s.get("shared")?.truth()?
                    && op(
                        "ne",
                        vec![s.get("station")?, s.get("job")?.at(v("device"))?],
                    )?
                    .truth()?)
                {
                    let _ = s.get("self")?.attr("db")?.m(
                        "execute",
                        vec![
                            v("UPDATE jobs SET device=? WHERE id=?"),
                            tuple(vec![s.get("station")?, s.get("job")?.at(v("id"))?])?,
                        ],
                    )?;
                    {
                        let value = s.get("station")?;
                        s.get("job")?.put(v("device"), value)?;
                    }
                }
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO outbox(token,job_id,device,text,created,next_try) VALUES(?,?,?,?,?,?)"),tuple(vec![s.get("secrets")?.m("token_urlsafe",vec![v(24i64)])?,s.get("job")?.at(v("id"))?,s.get("job")?.at(v("device"))?,s.get("render")?.call(vec![s.get("job")?,s.get("now")?])?,s.get("now")?,s.get("now")?])?])?;
                s.set(
                    "recurrence",
                    s.get("json")?
                        .m("loads", vec![s.get("job")?.at(v("recurrence"))?])?,
                )?;

                if s.get("recurrence")?.truth()? {
                    match (match (|| -> Body {
                        s.set(
                            "nxt",
                            s.get("next_due")?.call(vec![
                                s.get("job")?.at(v("due"))?,
                                s.get("recurrence")?,
                                s.get("now")?,
                                s.get("tz")?,
                            ])?,
                        )?;

                        Ok(Flow::Next)
                    })() {
                        Err(failure) if matches(&failure, s.get("ValueError")?) => {
                            (|| -> Body {
                                // Некорректное расписание (пустые дни и т.п.) не должно ронять тик.
                                let _ = s.get("log")?.m(
                                    "warning",
                                    vec![
                                        v("Некорректное расписание у задачи #%s, завершаю"),
                                        s.get("job")?.at(v("id"))?,
                                    ],
                                )?;
                                let _ = s.get("self")?.attr("db")?.m(
                                    "execute",
                                    vec![
                                        v("UPDATE jobs SET status='done' WHERE id=?"),
                                        tuple(vec![s.get("job")?.at(v("id"))?])?,
                                    ],
                                )?;
                                return Ok(Flow::Continue);
                                Ok(Flow::Next)
                            })()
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
                    let _ = s.get("self")?.attr("db")?.m(
                        "execute",
                        vec![
                            v("UPDATE jobs SET due=? WHERE id=?"),
                            tuple(vec![s.get("nxt")?, s.get("job")?.at(v("id"))?])?,
                        ],
                    )?;
                } else {
                    s.set("status", {
                        if tuple(vec![v("timer"), v("alarm"), v("pomodoro")])?
                            .has(s.get("job")?.at(v("kind"))?)?
                        {
                            v("ringing")
                        } else {
                            v("notifying")
                        }
                    })?;

                    let _ = s.get("self")?.attr("db")?.m(
                        "execute",
                        vec![
                            v("UPDATE jobs SET status=? WHERE id=?"),
                            tuple(vec![s.get("status")?, s.get("job")?.at(v("id"))?])?,
                        ],
                    )?;
                }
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
    Ok(Flow::Next)
}

fn handle_assistantstore_pending(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        return Ok(Flow::Return(
            s.get("core")?
                .m("pending", vec![s.get("self")?.attr("db")?, s.get("now")?])?,
        ));
    }
    return Ok(Flow::Return({
        let source=s.get("self")?.attr("db")?.m("execute",vec![v("SELECT o.* FROM outbox o LEFT JOIN jobs j ON j.id=o.job_id\n            WHERE o.status IN ('pending','sent') AND o.next_try<=?\n            ORDER BY CASE WHEN j.kind IN ('timer','alarm','pomodoro') THEN 0 ELSE 1 END,o.created LIMIT 20"),tuple(vec![s.get("now")?])?])?;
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

fn handle_assistantstore_defer(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE outbox SET status='pending',next_try=? WHERE token=? AND status IN ('pending','sent')"),tuple(vec![s.get("until")?,s.get("token")?])?])?;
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
    Ok(Flow::Next)
}

fn handle_assistantstore_delivery(s: Scope) -> Body {
    s.set("row", s.get("self")?.attr("db")?.m("execute",vec![v("SELECT * FROM outbox WHERE token=? AND device=? AND status IN ('pending','sent')"),tuple(vec![s.get("token")?,s.get("device")?])?])?.m("fetchone",vec![])?)?;

    return Ok(Flow::Return({
        if s.get("row")?.truth()? {
            s.get("dict")?.call(vec![s.get("row")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_attempted(s: Scope) -> Body {
    if s.get("core")?.truth()? {
        {
            let manager = s.get("self")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                return Ok(Flow::Return(s.get("core")?.m(
                    "mark_attempt",
                    vec![s.get("self")?.attr("db")?, s.get("token")?, s.get("now")?],
                )?));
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
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT length(text) FROM outbox WHERE token=?"),
                    tuple(vec![s.get("token")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    s.set(
        "delay",
        s.get("max")?.call(vec![
            v(30i64),
            s.get("min")?.call(vec![
                v(180i64),
                op(
                    "add",
                    vec![v(20i64), {
                        if s.get("row")?.truth()? {
                            op("truediv", vec![s.get("row")?.at(v(0i64))?, v(10i64)])?
                        } else {
                            v(0i64)
                        }
                    }],
                )?,
            ])?,
        ])?,
    )?;

    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE outbox SET status='sent',attempts=attempts+1,next_try=? WHERE token=? AND status IN ('pending','sent')"),tuple(vec![op("add",vec![s.get("now")?,s.get("delay")?])?,s.get("token")?])?])?;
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
    Ok(Flow::Next)
}

// Commit the playback receipt and any reminder completion together.
fn handle_assistantstore_confirm_delivery(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            if s.get("core")?.truth()? {
                return Ok(Flow::Return(s.get("core")?.m(
                    "confirm_delivery",
                    vec![
                        s.get("self")?,
                        s.get("token")?,
                        s.get("device")?,
                        s.get("now")?,
                    ],
                )?));
            }
            s.set("changed", s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE outbox SET status='spoken',spoken=? WHERE token=? AND device=? AND status IN ('pending','sent')"),tuple(vec![s.get("now")?,s.get("token")?,s.get("device")?])?])?)?;

            if !(s.get("changed")?.attr("rowcount")?.truth()?) {
                return Ok(Flow::Return(none()));
            }
            s.set(
                "delivery",
                s.get("dict")?.call(vec![
                    s.get("self")?
                        .attr("db")?
                        .m(
                            "execute",
                            vec![
                                v("SELECT * FROM outbox WHERE token=? AND device=?"),
                                tuple(vec![s.get("token")?, s.get("device")?])?,
                            ],
                        )?
                        .m("fetchone", vec![])?,
                ])?,
            )?;

            if s.get("delivery")?.at(v("job_id"))?.truth()? {
                s.set(
                    "job",
                    s.get("self")?.m(
                        "job",
                        vec![s.get("delivery")?.at(v("job_id"))?, s.get("device")?],
                    )?,
                )?;

                if (s.get("job")?.truth()?
                    && op("eq", vec![s.get("job")?.at(v("kind"))?, v("reminder")])?.truth()?
                    && op("eq", vec![s.get("job")?.at(v("status"))?, v("notifying")])?.truth()?)
                {
                    let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE jobs SET status='done' WHERE id=? AND device=? AND status='notifying'"),tuple(vec![s.get("job")?.at(v("id"))?,s.get("job")?.at(v("device"))?])?])?;
                    let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE outbox SET status='cancelled' WHERE job_id=? AND status IN ('pending','sent')"),tuple(vec![s.get("job")?.at(v("id"))?])?])?;
                }
            }
            Ok(Flow::Return(s.get("delivery")?))
        })();
        let suppress = manager.m("__exit__", exit_args(&pending))?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    Ok(Flow::Next)
}

fn handle_assistantstore_spoken(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE outbox SET status='spoken',spoken=? WHERE token=? AND status IN ('pending','sent')"),tuple(vec![s.get("now")?,s.get("token")?])?])?;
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
    Ok(Flow::Next)
}

fn handle_assistantstore_dismiss(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "alert_ids",
                op(
                    "or_",
                    vec![s.get("set")?.call(vec![s.get("alert_ids")?])?, {
                        let source = s.get("self")?.attr("db")?.m(
                            "execute",
                            vec![
                                v("SELECT id FROM jobs WHERE device=? AND status='ringing'"),
                                tuple(vec![s.get("device")?])?,
                            ],
                        )?;
                        let s = s.child()?;
                        let out = set(vec![])?;
                        for item in source.items()? {
                            s.set("r", item?)?;
                            out.m("add", vec![s.get("r")?.at(v(0i64))?])?;
                        }
                        out
                    }],
                )?,
            )?;

            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("UPDATE jobs SET status='done' WHERE device=? AND status='ringing'"),
                    tuple(vec![s.get("device")?])?,
                ],
            )?;
            for item in s.get("alert_ids")?.items()? {
                s.set("job_id", item?)?;
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE outbox SET status='dismissed' WHERE device=? AND job_id=? AND status IN ('pending','sent','spoken')"),tuple(vec![s.get("device")?,s.get("job_id")?])?])?;
            }
            if s.get("active_token")?.truth()? {
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE outbox SET status='dismissed' WHERE device=? AND token=?"),
                        tuple(vec![s.get("device")?, s.get("active_token")?])?,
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
    Ok(Flow::Next)
}

fn handle_assistantstore_recent_alerts(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source=s.get("self")?.attr("db")?.m("execute",vec![v("SELECT j.id,j.device,o.text,min(o.spoken) AS started,count(*) AS count\n            FROM jobs j JOIN outbox o ON j.id=o.job_id\n            WHERE j.kind IN ('timer','alarm','pomodoro','reminder') AND j.status IN ('active','ringing','done')\n              AND o.status='spoken' AND o.created>? GROUP BY j.id,j.device\n            HAVING min(o.spoken)>? ORDER BY started"),tuple(vec![op("sub",vec![s.get("time")?.m("time",vec![])?,v(120i64)])?,op("sub",vec![s.get("time")?.m("time",vec![])?,v(60i64)])?])?])?;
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

// Прочитанные вслух объявления за период, свежие первыми.
fn handle_assistantstore_spoken_alerts(s: Scope) -> Body {
    s.set("q", v("SELECT o.text, min(o.spoken) AS started FROM outbox o JOIN jobs j ON j.id=o.job_id\n               WHERE o.status='spoken' AND o.spoken>? AND j.kind IN ('timer','alarm','pomodoro','reminder')\n               GROUP BY o.job_id ORDER BY started DESC LIMIT ?"))?;

    s.set(
        "args",
        list(vec![
            op(
                "sub",
                vec![s.get("time")?.m("time", vec![])?, s.get("seconds")?],
            )?,
            s.get("limit")?,
        ])?,
    )?;

    if s.get("device")?.truth()? {
        s.set(
            "q",
            s.get("q")?.m(
                "replace",
                vec![v("WHERE o.status"), v("WHERE j.device=? AND o.status")],
            )?,
        )?;

        let _ = s
            .get("args")?
            .m("insert", vec![v(0i64), s.get("device")?])?;
    }
    return Ok(Flow::Return({
        let source = s
            .get("self")?
            .attr("db")?
            .m("execute", vec![s.get("q")?, s.get("args")?])?;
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

fn handle_assistantstore_add_event(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("INSERT INTO events(device,kind,title,ts) VALUES(?,?,?,?)"),
                    tuple(vec![
                        s.get("device")?,
                        s.get("kind")?,
                        s.get("str")?.call(vec![s.get("title")?])?.at(slice(
                            none(),
                            v(500i64),
                            none(),
                        )?)?,
                        s.get("time")?.m("time", vec![])?,
                    ])?,
                ],
            )?;
            s.set(
                "kept",
                s.get("self")?
                    .attr("db")?
                    .m(
                        "execute",
                        vec![
                            v("SELECT COUNT(*) FROM events WHERE device=?"),
                            tuple(vec![s.get("device")?])?,
                        ],
                    )?
                    .m("fetchone", vec![])?
                    .at(v(0i64))?,
            )?;

            if op(
                "gt",
                vec![s.get("kept")?, s.get("self")?.attr("EVENT_KEEP")?],
            )?
            .truth()?
            {
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("DELETE FROM events WHERE device=? AND id NOT IN (SELECT id FROM events WHERE device=? ORDER BY id DESC LIMIT ?)"),tuple(vec![s.get("device")?,s.get("device")?,s.get("self")?.attr("EVENT_KEEP")?])?])?;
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
    Ok(Flow::Next)
}

fn handle_assistantstore_events(s: Scope) -> Body {
    {
        let [part0, part1] = tuple(vec![
            v("SELECT id,kind,title,ts FROM events WHERE device=? AND ts>=?"),
            list(vec![s.get("device")?, s.get("since")?])?,
        ])?
        .unpack()?;
        s.set("sql", part0)?;
        s.set("args", part1)?;
    }
    if s.get("kinds")?.truth()? {
        s.set(
            "sql",
            op(
                "iadd",
                vec![
                    s.get("sql")?,
                    op(
                        "mod",
                        vec![
                            v(" AND kind IN (%s)"),
                            v(",").m(
                                "join",
                                vec![op(
                                    "mul",
                                    vec![v("?"), s.get("len")?.call(vec![s.get("kinds")?])?],
                                )?],
                            )?,
                        ],
                    )?,
                ],
            )?,
        )?;

        let _ = s.get("args")?.m("extend", vec![s.get("kinds")?])?;
    }
    s.set(
        "sql",
        op("iadd", vec![s.get("sql")?, v(" ORDER BY ts DESC LIMIT ?")])?,
    )?;

    let _ = s.get("args")?.m("append", vec![s.get("limit")?])?;
    return Ok(Flow::Return({
        let source = s
            .get("self")?
            .attr("db")?
            .m("execute", vec![s.get("sql")?, s.get("args")?])?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("row", item?)?;
            out.m("append", vec![s.get("dict")?.call(vec![s.get("row")?])?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_count_events(s: Scope) -> Body {
    {
        let [part0, part1] = tuple(vec![
            v("SELECT COUNT(*) FROM events WHERE device=? AND ts>=?"),
            list(vec![s.get("device")?, s.get("since")?])?,
        ])?
        .unpack()?;
        s.set("sql", part0)?;
        s.set("args", part1)?;
    }
    if s.get("kind")?.truth()? {
        s.set("sql", op("iadd", vec![s.get("sql")?, v(" AND kind=?")])?)?;

        let _ = s.get("args")?.m("append", vec![s.get("kind")?])?;
    }
    return Ok(Flow::Return(
        s.get("self")?
            .attr("db")?
            .m("execute", vec![s.get("sql")?, s.get("args")?])?
            .m("fetchone", vec![])?
            .at(v(0i64))?,
    ));
    Ok(Flow::Next)
}

// Счётчики лотка за день: устройства сбрасывают их в полночь, поэтому берём максимум.
fn handle_assistantstore_record_pet_day(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO pet_log(device,day,visits,cleanings,cat,updated) VALUES(?,?,?,?,?,?)\n                ON CONFLICT(device,day) DO UPDATE SET\n                  visits=MAX(visits,excluded.visits),\n                  cleanings=MAX(cleanings,excluded.cleanings),\n                  cat=CASE WHEN excluded.cat<>'' THEN excluded.cat ELSE pet_log.cat END,\n                  updated=excluded.updated"),tuple(vec![s.get("device")?,s.get("day")?,s.get("int")?.call(vec![s.get("visits")?])?,s.get("int")?.call(vec![s.get("cleanings")?])?,{
let value=s.get("cat")?;if value.truth()? {value} else { v("") }
},s.get("time")?.m("time",vec![])?])?])?;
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
    Ok(Flow::Next)
}

fn handle_assistantstore_pet_days(s: Scope) -> Body {
    s.set("rows", s.get("self")?.attr("db")?.m("execute",vec![v("SELECT day,visits,cleanings,cat FROM pet_log WHERE device=? ORDER BY day DESC LIMIT ?"),tuple(vec![s.get("device")?,s.get("max")?.call(vec![v(1i64),s.get("int")?.call(vec![s.get("days")?])?])?])?])?.m("fetchall",vec![])?)?;

    return Ok(Flow::Return({
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("row", item?)?;
            out.m("append", vec![s.get("dict")?.call(vec![s.get("row")?])?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_add_item(s: Scope) -> Body {
    {
        let [part0, part1] = s
            .get("self")?
            .m("household", vec![s.get("device")?])?
            .unpack()?;
        s.set("device", part0)?;
        s.set("_", part1)?;
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "cur",
                s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("INSERT INTO items(device,kind,title,value,created) VALUES(?,?,?,?,?)"),
                        tuple(vec![
                            s.get("device")?,
                            s.get("kind")?,
                            s.get("title")?.at(slice(none(), v(1000i64), none())?)?,
                            s.get("value")?.at(slice(none(), v(4000i64), none())?)?,
                            s.get("time")?.m("time", vec![])?,
                        ])?,
                    ],
                )?,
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
    Ok(Flow::Return(s.get("cur")?.attr("lastrowid")?))
}

fn handle_assistantstore_items(s: Scope) -> Body {
    s.set(
        "rows",
        s.get("self")?.attr("db")?.m(
            "execute",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("SELECT * FROM items WHERE "),
                                s.get("self")?.attr("_HOUSE")?,
                            ],
                        )?,
                        v(" AND (? OR done=0) AND (? IS NULL OR kind=?) ORDER BY id"),
                    ],
                )?,
                tuple({
                    let mut args = Vec::new();
                    for item in s
                        .get("self")?
                        .m("household", vec![s.get("device")?])?
                        .items()?
                    {
                        args.push(item?);
                    }
                    args.push(s.get("include_done")?);
                    args.push(s.get("kind")?);
                    args.push(s.get("kind")?);
                    args
                })?,
            ],
        )?,
    )?;

    return Ok(Flow::Return({
        let source = s.get("rows")?;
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

fn handle_assistantstore_item_owner(s: Scope) -> Body {
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    op(
                        "add",
                        vec![
                            v("SELECT device FROM items WHERE id=? AND "),
                            s.get("self")?.attr("_HOUSE")?,
                        ],
                    )?,
                    tuple({
                        let mut args = Vec::new();
                        args.push(s.get("item_id")?);
                        for item in s
                            .get("self")?
                            .m("household", vec![s.get("device")?])?
                            .items()?
                        {
                            args.push(item?);
                        }
                        args
                    })?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    return Ok(Flow::Return({
        if s.get("row")?.truth()? {
            s.get("row")?.at(v(0i64))?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

// Validate all sources together under one SQLite write lock.
fn handle_assistantstore_update_shopping(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s
                .get("self")?
                .attr("db")?
                .m("execute", vec![v("BEGIN IMMEDIATE")])?;
            if op(
                "ne",
                vec![
                    s.get("self")?.attr("items")?.kw(
                        vec![s.get("device")?, v("shopping")],
                        vec![("include_done", s.get("clear")?)],
                    )?,
                    s.get("expected")?,
                ],
            )?
            .truth()?
            {
                return Ok(Flow::Return(none()));
            }
            s.set(
                "scope",
                s.get("self")?.m("household", vec![s.get("device")?])?,
            )?;

            if s.get("clear")?.truth()? {
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        op(
                            "add",
                            vec![
                                v("DELETE FROM items WHERE kind='shopping' AND "),
                                s.get("self")?.attr("_HOUSE")?,
                            ],
                        )?,
                        s.get("scope")?,
                    ],
                )?;
            } else {
                if s.get("rename")?.truth()? {
                    {
                        let [part0, part1] = s.get("rename")?.unpack()?;
                        s.set("item_id", part0)?;
                        s.set("title", part1)?;
                    }
                    let _ = s.get("self")?.attr("db")?.m("execute",vec![op("add",vec![v("UPDATE items SET title=? WHERE kind='shopping' AND done=0 AND id=? AND "),s.get("self")?.attr("_HOUSE")?])?,tuple({
let mut args=Vec::new();args.push(s.get("title")?);args.push(s.get("item_id")?);for item in s.get("scope")?.items()?{args.push(item?);}args
})?])?;
                } else {
                    if s.get("complete")?.truth()? {
                        let _ = s.get("self")?.attr("db")?.m("executemany",vec![op("add",vec![v("UPDATE items SET done=1 WHERE kind='shopping' AND done=0 AND id=? AND "),s.get("self")?.attr("_HOUSE")?])?,{
let s_gen=s.get("_rust_iter")?;let source=s.get("complete")?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("item_id", item?)?;
io.emit(tuple({
let mut args=Vec::new();args.push(s.get("item_id")?);for item in s.get("scope")?.items()?{args.push(item?);}args
})?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}])?;
                    } else {
                        let _ = s.get("self")?.attr("db")?.m("executemany",vec![v("INSERT INTO items(device,kind,title,created) VALUES(?,'shopping',?,?)"),{
let s_gen=s.get("_rust_iter")?;let source=s.get("add")?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("title", item?)?;
io.emit(tuple(vec![s.get("scope")?.at(v(0i64))?,s.get("title")?,s.get("time")?.m("time",vec![])?])?).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}])?;
                    }
                }
            }
            return Ok(Flow::Return(
                s.get("self")?
                    .m("items", vec![s.get("device")?, v("shopping")])?,
            ));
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
    Ok(Flow::Next)
}

fn handle_assistantstore_change_item(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "owner",
                s.get("self")?
                    .m("item_owner", vec![s.get("device")?, s.get("item_id")?])?,
            )?;

            if s.get("delete")?.truth()? {
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM items WHERE id=? AND device=?"),
                        tuple(vec![s.get("item_id")?, s.get("owner")?])?,
                    ],
                )?;
            } else {
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE items SET done=? WHERE id=? AND device=?"),
                        tuple(vec![
                            s.get("bool")?.call(vec![s.get("done")?])?,
                            s.get("item_id")?,
                            s.get("owner")?,
                        ])?,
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
    Ok(Flow::Next)
}

fn handle_assistantstore_remember_turn(s: Scope) -> Body {
    if s.get("self")?
        .m("setting", vec![s.get("device")?, v("private"), v(false)])?
        .truth()?
    {
        return Ok(Flow::Return(none()));
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m(
                "executemany",
                vec![
                    v("INSERT INTO history(device,role,content,created) VALUES(?,?,?,?)"),
                    list(vec![
                        tuple(vec![
                            s.get("device")?,
                            v("user"),
                            s.get("user")?,
                            s.get("time")?.m("time", vec![])?,
                        ])?,
                        tuple(vec![
                            s.get("device")?,
                            v("assistant"),
                            s.get("answer")?,
                            s.get("time")?.m("time", vec![])?,
                        ])?,
                    ])?,
                ],
            )?;
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("DELETE FROM history WHERE device=? AND id NOT IN (SELECT id FROM history WHERE device=? ORDER BY id DESC LIMIT ?)"),tuple(vec![s.get("device")?,s.get("device")?,s.get("keep")?])?])?;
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
    Ok(Flow::Next)
}

fn handle_assistantstore_history(s: Scope) -> Body {
    s.set(
        "rows",
        s.get("self")?.attr("db")?.m(
            "execute",
            vec![
                v("SELECT * FROM history WHERE device=? AND created>? ORDER BY id"),
                tuple(vec![
                    s.get("device")?,
                    op(
                        "sub",
                        vec![s.get("time")?.m("time", vec![])?, s.get("ttl")?],
                    )?,
                ])?,
            ],
        )?,
    )?;

    s.set("result", list(vec![])?)?;

    for item in s.get("rows")?.items()? {
        s.set("row", item?)?;
        s.set("text", s.get("row")?.at(v("content"))?)?;

        // Для кэша движка старый вопрос должен иметь тот же формат, что новый.
        // Метки времени не пишем в текст истории и не показываем на панели.
        if (s.get("local_tz")?.truth()?
            && op("eq", vec![s.get("row")?.at(v("role"))?, v("user")])?.truth()?)
        {
            s.set(
                "stamp",
                s.get("datetime")?.m(
                    "fromtimestamp",
                    vec![
                        s.get("row")?.at(v("created"))?,
                        s.get("ZoneInfo")?.call(vec![s.get("local_tz")?])?,
                    ],
                )?,
            )?;

            s.set(
                "text",
                combine(vec![
                    v("["),
                    format_field(s.get("stamp")?, "", combine(vec![v("%H:%M")])?)?,
                    v("] "),
                    format_field(s.get("text")?, "", v(""))?,
                ])?,
            )?;
        }
        let _ = s.get("result")?.m(
            "append",
            vec![dict(vec![
                (v("role"), s.get("row")?.at(v("role"))?),
                (v("content"), s.get("text")?),
            ])?],
        )?;
    }
    Ok(Flow::Return(s.get("result")?))
}

fn handle_assistantstore_forget_history(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM history WHERE device=?"),
                    tuple(vec![s.get("device")?])?,
                ],
            )?;
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM context WHERE device=?"),
                    tuple(vec![s.get("device")?])?,
                ],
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
    Ok(Flow::Next)
}

fn handle_assistantstore_add_plan(s: Scope) -> Body {
    {
        let [part0, part1] = s
            .get("self")?
            .m("household", vec![s.get("device")?])?
            .unpack()?;
        s.set("device", part0)?;
        s.set("_", part1)?;
    }
    s.set("now", s.get("time")?.m("time", vec![])?)?;

    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("cur", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO plans(device,label,due,created,updated,source) VALUES(?,?,?,?,?,?)"),tuple(vec![s.get("device")?,s.get("label")?.at(slice(none(),v(500i64),none())?)?,s.get("due")?,s.get("now")?,s.get("now")?,s.get("source")?])?])?)?;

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
    Ok(Flow::Return(s.get("cur")?.attr("lastrowid")?))
}

fn handle_assistantstore_plan(s: Scope) -> Body {
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    op(
                        "add",
                        vec![
                            v("SELECT * FROM plans WHERE id=? AND "),
                            s.get("self")?.attr("_HOUSE")?,
                        ],
                    )?,
                    tuple({
                        let mut args = Vec::new();
                        args.push(s.get("plan_id")?);
                        for item in s
                            .get("self")?
                            .m("household", vec![s.get("device")?])?
                            .items()?
                        {
                            args.push(item?);
                        }
                        args
                    })?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    return Ok(Flow::Return({
        if s.get("row")?.truth()? {
            s.get("dict")?.call(vec![s.get("row")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_plans(s: Scope) -> Body {
    s.set("rows", {
        let source = s.get("self")?.attr("db")?.m(
            "execute",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("SELECT * FROM plans WHERE "),
                                s.get("self")?.attr("_HOUSE")?,
                            ],
                        )?,
                        v(" ORDER BY id"),
                    ],
                )?,
                s.get("self")?.m("household", vec![s.get("device")?])?,
            ],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            out.m("append", vec![s.get("dict")?.call(vec![s.get("r")?])?])?;
        }
        out
    })?;

    return Ok(Flow::Return({
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            if !(s.get("statuses")?.has(s.get("r")?.at(v("status"))?)?) {
                continue;
            }
            out.m("append", vec![s.get("r")?])?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_plans_active(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source=s.get("self")?.attr("db")?.m("execute",vec![v("SELECT * FROM plans WHERE status IN ('planned','running') OR (source='workspace' AND status='paused') ORDER BY due,id")])?;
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

fn handle_assistantstore_update_plan(s: Scope) -> Body {
    if (!(s.get("values")?.truth()?)
        || op(
            "sub",
            vec![
                s.get("set")?.call(vec![s.get("values")?])?,
                set(vec![v("status"), v("due"), v("label")])?,
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("ValueError")?.call(vec![v("invalid plan update")])?,
        ));
    }
    {
        let value = s.get("time")?.m("time", vec![])?;
        s.get("values")?.put(v("updated"), value)?;
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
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
                                            v("UPDATE plans SET "),
                                            v(",").m(
                                                "join",
                                                vec![{
                                                    let s_gen = s.get("_rust_iter")?;
                                                    let source = s.get("values")?;
                                                    let s = s.child()?;
                                                    let io = Events::default();
                                                    let job = task(io.clone(), async move {
                                                        for item in source.items()? {
                                                            s.set("k", item?)?;
                                                            io.emit(op(
                                                                "add",
                                                                vec![s.get("k")?, v("=?")],
                                                            )?)
                                                            .await?;
                                                        }
                                                        Ok(Flow::Next)
                                                    })?;
                                                    s_gen.call(vec![job])?
                                                }],
                                            )?,
                                        ],
                                    )?,
                                    v(" WHERE id=? AND "),
                                ],
                            )?,
                            s.get("self")?.attr("_HOUSE")?,
                        ],
                    )?,
                    tuple({
                        let mut args = Vec::new();
                        for item in s.get("values")?.m("values", vec![])?.items()? {
                            args.push(item?);
                        }
                        args.push(s.get("plan_id")?);
                        for item in s
                            .get("self")?
                            .m("household", vec![s.get("device")?])?
                            .items()?
                        {
                            args.push(item?);
                        }
                        args
                    })?,
                ],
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
    Ok(Flow::Next)
}

fn handle_assistantstore_add_step(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("cur", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO plan_steps(plan_id,ord,kind,params,due,wait_after,deps) VALUES(?,?,?,?,?,?,?)"),tuple(vec![s.get("plan_id")?,s.get("order")?,s.get("kind")?,s.get("json")?.attr("dumps")?.kw(vec![{
let value=s.get("params")?;if value.truth()? {value} else { dict(vec![])? }
}],vec![("ensure_ascii",v(false))])?,s.get("due")?,s.get("int")?.call(vec![s.get("bool")?.call(vec![s.get("wait_after")?])?])?,s.get("json")?.m("dumps",vec![{
let value=s.get("deps")?;if value.truth()? {value} else { list(vec![])? }
}])?])?])?)?;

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
    Ok(Flow::Return(s.get("cur")?.attr("lastrowid")?))
}

fn handle_assistantstore_step(s: Scope) -> Body {
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT * FROM plan_steps WHERE id=?"),
                    tuple(vec![s.get("step_id")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    return Ok(Flow::Return({
        if s.get("row")?.truth()? {
            s.get("dict")?.call(vec![s.get("row")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_steps(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source = s.get("self")?.attr("db")?.m(
            "execute",
            vec![
                v("SELECT * FROM plan_steps WHERE plan_id=? ORDER BY ord,id"),
                tuple(vec![s.get("plan_id")?])?,
            ],
        )?;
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

fn handle_assistantstore_update_step(s: Scope) -> Body {
    s.set(
        "allowed",
        set(vec![
            v("status"),
            v("due"),
            v("params"),
            v("started"),
            v("finished"),
            v("result"),
            v("attempts"),
            v("wait_after"),
            v("deps"),
        ])?,
    )?;

    if (!(s.get("values")?.truth()?)
        || op(
            "sub",
            vec![
                s.get("set")?.call(vec![s.get("values")?])?,
                s.get("allowed")?,
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("ValueError")?.call(vec![v("invalid step update")])?,
        ));
    }
    if s.get("values")?.has(v("params"))? {
        s.set(
            "values",
            s.get("dict")?.kw(
                vec![s.get("values")?],
                vec![(
                    "params",
                    s.get("json")?.attr("dumps")?.kw(
                        vec![s.get("values")?.at(v("params"))?],
                        vec![("ensure_ascii", v(false))],
                    )?,
                )],
            )?,
        )?;
    }
    if s.get("values")?.has(v("deps"))? {
        s.set(
            "values",
            s.get("dict")?.kw(
                vec![s.get("values")?],
                vec![(
                    "deps",
                    s.get("json")?
                        .m("dumps", vec![s.get("values")?.at(v("deps"))?])?,
                )],
            )?,
        )?;
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![
                                    v("UPDATE plan_steps SET "),
                                    v(",").m(
                                        "join",
                                        vec![{
                                            let s_gen = s.get("_rust_iter")?;
                                            let source = s.get("values")?;
                                            let s = s.child()?;
                                            let io = Events::default();
                                            let job = task(io.clone(), async move {
                                                for item in source.items()? {
                                                    s.set("k", item?)?;
                                                    io.emit(op("add", vec![s.get("k")?, v("=?")])?)
                                                        .await?;
                                                }
                                                Ok(Flow::Next)
                                            })?;
                                            s_gen.call(vec![job])?
                                        }],
                                    )?,
                                ],
                            )?,
                            v(" WHERE id=?"),
                        ],
                    )?,
                    tuple({
                        let mut args = Vec::new();
                        for item in s.get("values")?.m("values", vec![])?.items()? {
                            args.push(item?);
                        }
                        args.push(s.get("step_id")?);
                        args
                    })?,
                ],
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
    Ok(Flow::Next)
}

// Шаг, отправленный устройствам до перезапуска, не повторяется вслепую: результат неизвестен.
fn handle_assistantstore_recover_plans(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("rows", s.get("self")?.attr("db")?.m("execute",vec![v("SELECT ps.*, p.device FROM plan_steps ps JOIN plans p ON p.id = ps.plan_id\n                WHERE ps.status IN ('running','waiting')")])?.m("fetchall",vec![])?)?;

            for item in s.get("rows")?.items()? {
                s.set("row", item?)?;
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE plan_steps SET status='unknown', finished=? WHERE id=?"),
                        tuple(vec![
                            s.get("time")?.m("time", vec![])?,
                            s.get("row")?.at(v("id"))?,
                        ])?,
                    ],
                )?;
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE plans SET status='failed', updated=? WHERE id=? AND status IN ('planned','running')"),tuple(vec![s.get("time")?.m("time",vec![])?,s.get("row")?.at(v("plan_id"))?])?])?;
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
    return Ok(Flow::Return({
        let source = s.get("rows")?;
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

fn handle_assistantstore_add_memory(s: Scope) -> Body {
    s.set(
        "home",
        s.get("self")?.m("household", vec![s.get("device")?])?,
    )?;

    s.set(
        "values",
        tuple(vec![
            s.get("kind")?,
            s.get("title")?.at(slice(none(), v(300i64), none())?)?,
            s.get("body")?.at(slice(none(), v(4000i64), none())?)?,
            s.get("source")?,
            s.get("provenance")?,
        ])?,
    )?;

    s.set(
        "encoded",
        s.get("json")?.attr("dumps")?.kw(
            vec![{
                let value = s.get("meta")?;
                if value.truth()? { value } else { dict(vec![])? }
            }],
            vec![("ensure_ascii", v(false)), ("sort_keys", v(true))],
        )?,
    )?;

    s.set("now", s.get("time")?.m("time", vec![])?)?;

    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            if !(s.get("self")?.attr("db")?.attr("in_transaction")?.truth()?) {
                let _ = s
                    .get("self")?
                    .attr("db")?
                    .m("execute", vec![v("BEGIN IMMEDIATE")])?;
            }
            s.set("row", s.get("self")?.attr("db")?.m("execute",vec![op("add",vec![op("add",vec![v("SELECT id FROM memory WHERE "),s.get("self")?.attr("_HOUSE")?])?,v(" AND status='active' AND kind=? AND title=? AND body=? AND source=? AND provenance=? AND meta=? LIMIT 1")])?,tuple({
let mut args=Vec::new();for item in s.get("home")?.items()?{args.push(item?);}for item in s.get("values")?.items()?{args.push(item?);}args.push(s.get("encoded")?);args
})?])?.m("fetchone",vec![])?)?;

            if s.get("row")?.truth()? {
                return Ok(Flow::Return(s.get("row")?.at(v("id"))?));
            }
            s.set("cur", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO memory(device,kind,title,body,source,provenance,created,updated,meta) VALUES(?,?,?,?,?,?,?,?,?)"),tuple({
let mut args=Vec::new();args.push(s.get("home")?.at(v(0i64))?);for item in s.get("values")?.items()?{args.push(item?);}args.push(s.get("now")?);args.push(s.get("now")?);args.push(s.get("encoded")?);args
})?])?)?;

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
    Ok(Flow::Return(s.get("cur")?.attr("lastrowid")?))
}

fn handle_assistantstore_memories(s: Scope) -> Body {
    s.set("rows", {
        let source = s.get("self")?.attr("db")?.m(
            "execute",
            vec![
                op(
                    "add",
                    vec![
                        op(
                            "add",
                            vec![
                                v("SELECT * FROM memory WHERE "),
                                s.get("self")?.attr("_HOUSE")?,
                            ],
                        )?,
                        v(" ORDER BY id"),
                    ],
                )?,
                s.get("self")?.m("household", vec![s.get("device")?])?,
            ],
        )?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            out.m("append", vec![s.get("dict")?.call(vec![s.get("r")?])?])?;
        }
        out
    })?;

    s.set("out", {
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            if !(s.get("statuses")?.has(s.get("r")?.at(v("status"))?)?
                && (!(s.get("kinds")?.truth()?)
                    || s.get("kinds")?.has(s.get("r")?.at(v("kind"))?)?))
            {
                continue;
            }
            out.m("append", vec![s.get("r")?])?;
        }
        out
    })?;

    return Ok(Flow::Return({
        if s.get("limit")?.truth()? {
            s.get("out")?
                .at(slice(op("neg", vec![s.get("limit")?])?, none(), none())?)?
        } else {
            s.get("out")?
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_memory(s: Scope) -> Body {
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    op(
                        "add",
                        vec![
                            v("SELECT * FROM memory WHERE id=? AND "),
                            s.get("self")?.attr("_HOUSE")?,
                        ],
                    )?,
                    tuple({
                        let mut args = Vec::new();
                        args.push(s.get("mem_id")?);
                        for item in s
                            .get("self")?
                            .m("household", vec![s.get("device")?])?
                            .items()?
                        {
                            args.push(item?);
                        }
                        args
                    })?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    return Ok(Flow::Return({
        if s.get("row")?.truth()? {
            s.get("dict")?.call(vec![s.get("row")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_memory_row(s: Scope) -> Body {
    s.set(
        "row",
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT * FROM memory WHERE id=?"),
                    tuple(vec![s.get("mem_id")?])?,
                ],
            )?
            .m("fetchone", vec![])?,
    )?;

    return Ok(Flow::Return({
        if s.get("row")?.truth()? {
            s.get("dict")?.call(vec![s.get("row")?])?
        } else {
            none()
        }
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_update_memory(s: Scope) -> Body {
    s.set(
        "allowed",
        set(vec![
            v("status"),
            v("superseded_by"),
            v("title"),
            v("body"),
            v("kind"),
            v("meta"),
        ])?,
    )?;

    if (!(s.get("values")?.truth()?)
        || op(
            "sub",
            vec![
                s.get("set")?.call(vec![s.get("values")?])?,
                s.get("allowed")?,
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("ValueError")?
                .call(vec![v("invalid memory update")])?,
        ));
    }
    if s.get("values")?.has(v("meta"))? {
        s.set(
            "values",
            s.get("dict")?.kw(
                vec![s.get("values")?],
                vec![(
                    "meta",
                    s.get("json")?.attr("dumps")?.kw(
                        vec![s.get("values")?.at(v("meta"))?],
                        vec![("ensure_ascii", v(false))],
                    )?,
                )],
            )?,
        )?;
    }
    {
        let value = s.get("time")?.m("time", vec![])?;
        s.get("values")?.put(v("updated"), value)?;
    }
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set(
                "changed",
                s.get("self")?.attr("db")?.m(
                    "execute",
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
                                                v("UPDATE memory SET "),
                                                v(",").m(
                                                    "join",
                                                    vec![{
                                                        let s_gen = s.get("_rust_iter")?;
                                                        let source = s.get("values")?;
                                                        let s = s.child()?;
                                                        let io = Events::default();
                                                        let job = task(io.clone(), async move {
                                                            for item in source.items()? {
                                                                s.set("k", item?)?;
                                                                io.emit(op(
                                                                    "add",
                                                                    vec![s.get("k")?, v("=?")],
                                                                )?)
                                                                .await?;
                                                            }
                                                            Ok(Flow::Next)
                                                        })?;
                                                        s_gen.call(vec![job])?
                                                    }],
                                                )?,
                                            ],
                                        )?,
                                        v(" WHERE id=? AND "),
                                    ],
                                )?,
                                s.get("self")?.attr("_HOUSE")?,
                            ],
                        )?,
                        tuple({
                            let mut args = Vec::new();
                            for item in s.get("values")?.m("values", vec![])?.items()? {
                                args.push(item?);
                            }
                            args.push(s.get("mem_id")?);
                            for item in s
                                .get("self")?
                                .m("household", vec![s.get("device")?])?
                                .items()?
                            {
                                args.push(item?);
                            }
                            args
                        })?,
                    ],
                )?,
            )?;

            if (s.get("changed")?.attr("rowcount")?.truth()?
                && op(
                    "and_",
                    vec![
                        set(vec![v("title"), v("body"), v("status")])?,
                        s.get("values")?.m("keys", vec![])?,
                    ],
                )?
                .truth()?)
            {
                let _ = s.get("self")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("DELETE FROM memory_vec WHERE id=?"),
                        tuple(vec![s.get("mem_id")?])?,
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
    Ok(Flow::Next)
}

// Create one successor of a still-visible, unchanged active row, or do nothing.
fn handle_assistantstore_replace_memory(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            if !(s.get("self")?.attr("db")?.attr("in_transaction")?.truth()?) {
                let _ = s
                    .get("self")?
                    .attr("db")?
                    .m("execute", vec![v("BEGIN IMMEDIATE")])?;
            }
            s.set(
                "current",
                s.get("self")?
                    .m("memory", vec![s.get("old")?.at(v("id"))?, s.get("device")?])?,
            )?;

            if (!(s.get("current")?.truth()?)
                || op("ne", vec![s.get("current")?.at(v("status"))?, v("active")])?.truth()?
                || op("ne", vec![s.get("current")?, s.get("old")?])?.truth()?)
            {
                return Ok(Flow::Return(none()));
            }
            s.set(
                "attrs",
                s.get("json")?
                    .m("loads", vec![s.get("current")?.at(v("meta"))?])?,
            )?;

            let _ = s.get("attrs")?.m(
                "update",
                vec![{
                    let value = s.get("meta")?;
                    if value.truth()? { value } else { dict(vec![])? }
                }],
            )?;
            s.set("now", s.get("time")?.m("time", vec![])?)?;

            s.set("result", s.get("self")?.attr("db")?.m("execute",vec![v("UPDATE memory SET status='superseded', updated=?\n                   WHERE id=? AND device=? AND status='active' AND created=? AND updated=?"),tuple(vec![s.get("now")?,s.get("old")?.at(v("id"))?,s.get("current")?.at(v("device"))?,s.get("current")?.at(v("created"))?,s.get("current")?.at(v("updated"))?])?])?)?;

            if !(s.get("result")?.attr("rowcount")?.truth()?) {
                return Ok(Flow::Return(none()));
            }
            s.set("successor", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT INTO memory(device,kind,title,body,source,provenance,created,updated,meta)\n                   VALUES(?,?,?,?,?,?,?,?,?)"),tuple(vec![s.get("current")?.at(v("device"))?,s.get("kind")?,s.get("title")?.at(slice(none(),v(300i64),none())?)?,s.get("body")?.at(slice(none(),v(4000i64),none())?)?,{
let value=s.get("source")?;if value.truth()? {value} else { s.get("current")?.at(v("source"))? }
},s.get("current")?.at(v("provenance"))?,s.get("now")?,s.get("now")?,s.get("json")?.attr("dumps")?.kw(vec![s.get("attrs")?],vec![("ensure_ascii",v(false))])?])?])?.attr("lastrowid")?)?;

            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("UPDATE memory SET superseded_by=? WHERE id=?"),
                    tuple(vec![s.get("successor")?, s.get("old")?.at(v("id"))?])?,
                ],
            )?;
            let _ = s.get("self")?.attr("db")?.m(
                "execute",
                vec![
                    v("DELETE FROM memory_vec WHERE id=?"),
                    tuple(vec![s.get("old")?.at(v("id"))?])?,
                ],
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
    Ok(Flow::Return(s.get("successor")?))
}

fn handle_assistantstore_delete_memory(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            if !(s.get("self")?.attr("db")?.attr("in_transaction")?.truth()?) {
                let _ = s
                    .get("self")?
                    .attr("db")?
                    .m("execute", vec![v("BEGIN IMMEDIATE")])?;
            }
            s.set(
                "row",
                s.get("self")?
                    .m("memory", vec![s.get("mem_id")?, s.get("device")?])?,
            )?;

            if (!(s.get("row")?.truth()?)
                || (!s.get("expected")?.is(none())
                    && op("ne", vec![s.get("row")?, s.get("expected")?])?.truth()?))
            {
                return Ok(Flow::Return(v(false)));
            }
            // Forgetting a record must not leave earlier versions readable in the panel.
            s.set("ids", s.get("self")?.attr("db")?.m("execute",vec![v("WITH RECURSIVE versions(id) AS (\n                       SELECT id FROM memory WHERE id=? AND device=?\n                       UNION SELECT m.id FROM memory m JOIN versions v ON m.superseded_by=v.id\n                       WHERE m.status='superseded' AND m.device=?\n                   ) SELECT id FROM versions"),tuple(vec![s.get("mem_id")?,s.get("row")?.at(v("device"))?,s.get("row")?.at(v("device"))?])?])?.m("fetchall",vec![])?)?;

            let _ = s.get("self")?.attr("db")?.m(
                "executemany",
                vec![v("DELETE FROM memory_vec WHERE id=?"), s.get("ids")?],
            )?;
            let _ = s.get("self")?.attr("db")?.m(
                "executemany",
                vec![v("DELETE FROM memory WHERE id=?"), s.get("ids")?],
            )?;
            Ok(Flow::Return(v(true)))
        })();
        let suppress = manager.m("__exit__", exit_args(&pending))?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    Ok(Flow::Next)
}

// Clear the exact household snapshot reviewed by the user, including old versions.
fn handle_assistantstore_clear_memory(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            // Take the writer lock before comparing. No other writer can add rows between check and delete.
            if !(s.get("self")?.attr("db")?.attr("in_transaction")?.truth()?) {
                let _ = s
                    .get("self")?
                    .attr("db")?
                    .m("execute", vec![v("BEGIN IMMEDIATE")])?;
            }
            if op(
                "ne",
                vec![
                    s.get("self")?.attr("memories")?.kw(
                        vec![s.get("device")?],
                        vec![("statuses", tuple(vec![v("active"), v("superseded")])?)],
                    )?,
                    s.get("rows")?,
                ],
            )?
            .truth()?
            {
                return Ok(Flow::Return(v(false)));
            }
            s.set("ids", {
                let source = s.get("rows")?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    s.set("r", item?)?;
                    out.m("append", vec![tuple(vec![s.get("r")?.at(v("id"))?])?])?;
                }
                out
            })?;

            let _ = s.get("self")?.attr("db")?.m(
                "executemany",
                vec![v("DELETE FROM memory_vec WHERE id=?"), s.get("ids")?],
            )?;
            let _ = s.get("self")?.attr("db")?.m(
                "executemany",
                vec![v("DELETE FROM memory WHERE id=?"), s.get("ids")?],
            )?;
            Ok(Flow::Return(v(true)))
        })();
        let suppress = manager.m("__exit__", exit_args(&pending))?;
        if pending.is_ok() || !suppress.truth()? {
            match pending? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
    }
    Ok(Flow::Next)
}

fn handle_assistantstore_set_memory_vec(s: Scope) -> Body {
    {
        let manager = s.get("self")?.attr("db")?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("self")?.attr("db")?.m("execute",vec![v("INSERT OR REPLACE INTO memory_vec(id,model,dim,vec)\n                               SELECT id,?,?,? FROM memory WHERE id=? AND status='active'"),tuple(vec![s.get("model")?,s.get("dim")?,s.get("vec")?,s.get("mem_id")?])?])?;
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
    Ok(Flow::Next)
}

fn handle_assistantstore_memory_vecs(s: Scope) -> Body {
    return Ok(Flow::Return({
        let source = s.get("self")?.attr("db")?.m(
            "execute",
            vec![
                v("SELECT id,vec FROM memory_vec WHERE model=?"),
                tuple(vec![s.get("model")?])?,
            ],
        )?;
        let s = s.child()?;
        let out = dict(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            out.put(s.get("r")?.at(v("id"))?, s.get("r")?.at(v("vec"))?)?;
        }
        out
    }));
    Ok(Flow::Next)
}

fn handle_assistantstore_memory_vec_count(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("self")?
            .attr("db")?
            .m(
                "execute",
                vec![
                    v("SELECT COUNT(*) FROM memory_vec WHERE model=?"),
                    tuple(vec![s.get("model")?])?,
                ],
            )?
            .m("fetchone", vec![])?
            .at(v(0i64))?,
    ));
    Ok(Flow::Next)
}
