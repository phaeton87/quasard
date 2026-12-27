use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "auto_store._station" => finish(handle_station(s)),
        "auto_store._batch" => finish(handle_batch(s)),
        "auto_store.AutoStore___init__" => finish(handle_autostore_init(s)),
        "auto_store.AutoStore_enabled" => finish(handle_autostore_enabled(s)),
        "auto_store.AutoStore_set_enabled" => finish(handle_autostore_set_enabled(s)),
        "auto_store.AutoStore_rows" => finish(handle_autostore_rows(s)),
        "auto_store.AutoStore__write" => task(io.clone(), handle_autostore_write(s, io)),
        "auto_store.AutoStore_save" => finish(handle_autostore_save(s)),
        "auto_store.AutoStore_forget" => finish(handle_autostore_forget(s)),
        "auto_store.AutoStore_clear" => finish(handle_autostore_clear(s)),
        "auto_store.AutoStore__delete" => finish(handle_autostore_delete(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_station(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = s
            .get("isinstance")?
            .call(vec![s.get("device")?, s.get("str")?])?;
        if !value.truth()? {
            value
        } else {
            {
                let value = s.get("bool")?.call(vec![s.get("device")?])?;
                if !value.truth()? {
                    value
                } else {
                    {
                        let value = op(
                            "eq",
                            vec![s.get("device")?, s.get("device")?.m("strip", vec![])?],
                        )?;
                        if !value.truth()? {
                            value
                        } else {
                            {
                                let value =
                                    v(!tuple(vec![v("unknown"), v("panel"), v("household")])?
                                        .has(s.get("device")?.m("casefold", vec![])?)?);
                                if !value.truth()? {
                                    value
                                } else {
                                    v(!(s
                                        .get("device")?
                                        .m("casefold", vec![])?
                                        .m(
                                            "startswith",
                                            vec![tuple(vec![v("acc:"), v("panel:"), v("panel-")])?],
                                        )?
                                        .truth()?))
                                }
                            }
                        }
                    }
                }
            }
        }
    }));
    Ok(Flow::Next)
}

fn handle_batch(s: Scope) -> Body {
    // Only the final observation for a slot in this utterance can be current.
    s.set("latest", dict(vec![])?)?;

    for item in s.get("entries")?.items()? {
        s.set("entry", item?)?;
        if (!(s
            .get("isinstance")?
            .call(vec![s.get("entry")?, s.get("dict")?])?
            .truth()?)
            || !s
                .get("_KINDS")?
                .has(s.get("entry")?.m("get", vec![v("kind")])?)?)
        {
            continue;
        }
        {
            let [part0, part1] = tuple(vec![
                s.get("entry")?.m("get", vec![v("slot")])?,
                s.get("entry")?.m("get", vec![v("text")])?,
            ])?
            .unpack()?;
            s.set("slot", part0)?;
            s.set("text", part1)?;
        }
        if (!(s
            .get("isinstance")?
            .call(vec![s.get("slot")?, s.get("str")?])?
            .truth()?)
            || !(s
                .get("isinstance")?
                .call(vec![s.get("text")?, s.get("str")?])?
                .truth()?))
        {
            continue;
        }
        {
            let [part0, part1] = tuple(vec![
                s.get("slot")?.m("strip", vec![])?,
                s.get("text")?.m("strip", vec![])?,
            ])?
            .unpack()?;
            s.set("slot", part0)?;
            s.set("text", part1)?;
        }
        if (!({
            let left = v(1i64);
            let right = s.get("len")?.call(vec![s.get("slot")?])?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(80i64);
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
            || !({
                let left = v(1i64);
                let right = s.get("len")?.call(vec![s.get("text")?])?;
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
            || s.get("slot")?.has(v("\u{0000}"))?
            || s.get("text")?.has(v("\u{0000}"))?)
        {
            continue;
        }
        let _ = s.get("latest")?.m("pop", vec![s.get("slot")?, none()])?;
        {
            let value = tuple(vec![s.get("entry")?.at(v("kind"))?, s.get("text")?])?;
            s.get("latest")?.put(s.get("slot")?, value)?;
        }
    }
    Ok(Flow::Return(s.get("latest")?))
}

fn handle_autostore_init(s: Scope) -> Body {
    {
        let value = s.get("store")?;
        s.get("self")?.field("store", value)?;
    }
    {
        let value = s.get("store")?.attr("db")?;
        s.get("self")?.field("db", value)?;
    }
    let _ = s.get("self")?.attr("db")?.m("execute",vec![v("\n            CREATE TABLE IF NOT EXISTS auto_memory (\n                id INTEGER PRIMARY KEY AUTOINCREMENT,\n                device TEXT NOT NULL, kind TEXT NOT NULL, text TEXT NOT NULL,\n                slot TEXT NOT NULL, created REAL NOT NULL,\n                UNIQUE(device, slot)\n            )\n        ")])?;
    Ok(Flow::Next)
}

fn handle_autostore_enabled(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = s.get("_station")?.call(vec![s.get("device")?])?;
        if !value.truth()? {
            value
        } else {
            v(s.get("self")?
                .attr("store")?
                .m(
                    "setting",
                    vec![s.get("device")?, s.get("_SETTING")?, v(true)],
                )?
                .is(v(true)))
        }
    }));
    Ok(Flow::Next)
}

fn handle_autostore_set_enabled(s: Scope) -> Body {
    if (s.get("_station")?.call(vec![s.get("device")?])?.truth()?
        && s.get("isinstance")?
            .call(vec![s.get("value")?, s.get("bool")?])?
            .truth()?)
    {
        let _ = s.get("self")?.attr("store")?.m(
            "set_setting",
            vec![s.get("device")?, s.get("_SETTING")?, s.get("value")?],
        )?;
    }
    Ok(Flow::Next)
}

fn handle_autostore_rows(s: Scope) -> Body {
    if !(s.get("_station")?.call(vec![s.get("device")?])?.truth()?) {
        return Ok(Flow::Return(list(vec![])?));
    }
    return Ok(Flow::Return({
        let source = s.get("self")?.attr("db")?.m(
            "execute",
            vec![
                v("SELECT * FROM auto_memory WHERE device=? ORDER BY id DESC"),
                tuple(vec![s.get("device")?])?,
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

async fn handle_autostore_write(s: Scope, io: Events) -> Body {
    // Take the SQLite writer lock before checking settings and snapshots.
    // Preserve an enclosing transaction on the shared connection, if any.
    if !(s.get("self")?.attr("db")?.attr("in_transaction")?.truth()?) {
        {
            let manager = s.get("self")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = async {
                let _ = s
                    .get("self")?
                    .attr("db")?
                    .m("execute", vec![v("BEGIN IMMEDIATE")])?;
                let _ = io.emit(none()).await?;
                Ok::<Flow, PyErr>(Flow::Next)
            }
            .await;
            let suppress = manager.m("__exit__", exit_args(&pending))?;
            if pending.is_ok() || !suppress.truth()? {
                match pending? {
                    Flow::Next => {}
                    other => return Ok(other),
                }
            }
        }
        return Ok(Flow::Return(none()));
    }
    let _ = s
        .get("self")?
        .attr("db")?
        .m("execute", vec![v("SAVEPOINT auto_memory_write")])?;
    match ({
        let pending: Body = match async {
            let _ = io.emit(none()).await?;
            Ok::<Flow, PyErr>(Flow::Next)
        }
        .await
        {
            Err(failure) if matches(&failure, s.get("BaseException")?) => (|| -> Body {
                let _ = s
                    .get("self")?
                    .attr("db")?
                    .m("execute", vec![v("ROLLBACK TO auto_memory_write")])?;
                return Err(failure);
                Ok(Flow::Next)
            })(),
            value => value,
        };
        match (|| -> Body {
            let _ = s
                .get("self")?
                .attr("db")?
                .m("execute", vec![v("RELEASE auto_memory_write")])?;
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

fn handle_autostore_save(s: Scope) -> Body {
    if (!(s.get("_station")?.call(vec![s.get("device")?])?.truth()?)
        || !(s
            .bind("latest", s.get("_batch")?.call(vec![s.get("entries")?])?)?
            .truth()?))
    {
        return Ok(Flow::Return(list(vec![])?));
    }
    {
        let manager = s.get("self")?.m("_write", vec![])?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            if (!(s
                .get("self")?
                .m("enabled", vec![s.get("device")?])?
                .truth()?)
                || s.get("self")?
                    .attr("store")?
                    .m("setting", vec![s.get("device")?, v("private"), v(false)])?
                    .truth()?)
            {
                return Ok(Flow::Return(list(vec![])?));
            }
            s.set("current", s.get("self")?.m("rows", vec![s.get("device")?])?)?;

            s.set("known", {
                let source = s.get("current")?;
                let s = s.child()?;
                let out = dict(vec![])?;
                for item in source.items()? {
                    s.set("r", item?)?;
                    out.put(
                        s.get("r")?.at(v("slot"))?,
                        tuple(vec![s.get("r")?.at(v("kind"))?, s.get("r")?.at(v("text"))?])?,
                    )?;
                }
                out
            })?;

            s.set("changes", {
                let source = s.get("latest")?.m("items", vec![])?;
                let s = s.child()?;
                let out = list(vec![])?;
                for item in source.items()? {
                    {
                        let [part0, part1] = item?.unpack()?;
                        s.set("slot", part0)?;
                        {
                            let [part0, part1] = part1.unpack()?;
                            s.set("kind", part0)?;
                            s.set("text", part1)?;
                        }
                    }
                    if !(op(
                        "ne",
                        vec![
                            s.get("known")?.m("get", vec![s.get("slot")?])?,
                            tuple(vec![s.get("kind")?, s.get("text")?])?,
                        ],
                    )?
                    .truth()?)
                    {
                        continue;
                    }
                    out.m(
                        "append",
                        vec![tuple(vec![s.get("slot")?, s.get("kind")?, s.get("text")?])?],
                    )?;
                }
                out
            })?;

            s.set("saved", list(vec![])?)?;

            for item in s
                .get("changes")?
                .at(slice(op("neg", vec![s.get("LIMIT")?])?, none(), none())?)?
                .items()?
            {
                {
                    let [part0, part1, part2] = item?.unpack()?;
                    s.set("slot", part0)?;
                    s.set("kind", part1)?;
                    s.set("text", part2)?;
                }
                s.set("created", s.get("time")?.m("time", vec![])?)?;

                // A new id is the revision token. REPLACE removes the prior row,
                // including on a return to the same value after a correction.
                s.set("cur", s.get("self")?.attr("db")?.m("execute",vec![v("INSERT OR REPLACE INTO auto_memory(device, kind, text, slot, created) VALUES (?,?,?,?,?)"),tuple(vec![s.get("device")?,s.get("kind")?,s.get("text")?,s.get("slot")?,s.get("created")?])?])?)?;

                let _ = s.get("saved")?.m(
                    "append",
                    vec![s.get("dict")?.kw(
                        vec![],
                        vec![
                            ("id", s.get("cur")?.attr("lastrowid")?),
                            ("device", s.get("device")?),
                            ("kind", s.get("kind")?),
                            ("text", s.get("text")?),
                            ("slot", s.get("slot")?),
                            ("created", s.get("created")?),
                        ],
                    )?],
                )?;
            }
            if op(
                "gt",
                vec![
                    op(
                        "add",
                        vec![
                            s.get("len")?.call(vec![s.get("current")?])?,
                            s.get("len")?.call(vec![s.get("saved")?])?,
                        ],
                    )?,
                    s.get("LIMIT")?,
                ],
            )?
            .truth()?
            {
                let _ = s.get("self")?.attr("db")?.m("execute",vec![v("DELETE FROM auto_memory WHERE device=? AND id IN\n                       (SELECT id FROM auto_memory WHERE device=? ORDER BY id DESC LIMIT -1 OFFSET ?)"),tuple(vec![s.get("device")?,s.get("device")?,s.get("LIMIT")?])?])?;
            }
            Ok(Flow::Return(s.get("saved")?))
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

fn handle_autostore_forget(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("self")?.attr("_delete")?.kw(
        vec![s.get("device")?, s.get("rows")?],
        vec![("everything", v(false))],
    )?));
    Ok(Flow::Next)
}

fn handle_autostore_clear(s: Scope) -> Body {
    return Ok(Flow::Return(s.get("self")?.attr("_delete")?.kw(
        vec![s.get("device")?, s.get("rows")?],
        vec![("everything", v(true))],
    )?));
    Ok(Flow::Next)
}

fn handle_autostore_delete(s: Scope) -> Body {
    if (!(s.get("_station")?.call(vec![s.get("device")?])?.truth()?)
        || !(s.get("rows")?.truth()?))
    {
        return Ok(Flow::Return(v(false)));
    }
    {
        let manager = s.get("self")?.m("_write", vec![])?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("current", {
                let source = s.get("self")?.m("rows", vec![s.get("device")?])?;
                let s = s.child()?;
                let out = dict(vec![])?;
                for item in source.items()? {
                    s.set("r", item?)?;
                    out.put(s.get("r")?.at(v("id"))?, s.get("r")?)?;
                }
                out
            })?;

            for item in s.get("rows")?.items()? {
                s.set("row", item?)?;
                if (!(s
                    .get("isinstance")?
                    .call(vec![s.get("row")?, s.get("dict")?])?
                    .truth()?)
                    || !s
                        .get("type")?
                        .call(vec![s.get("row")?.m("get", vec![v("id")])?])?
                        .is(s.get("int")?)
                    || op(
                        "ne",
                        vec![
                            s.get("current")?
                                .m("pop", vec![s.get("row")?.at(v("id"))?, none()])?,
                            s.get("row")?,
                        ],
                    )?
                    .truth()?)
                {
                    return Ok(Flow::Return(v(false)));
                }
            }
            if (s.get("everything")?.truth()? && s.get("current")?.truth()?) {
                return Ok(Flow::Return(v(false)));
            }
            let _ = s.get("self")?.attr("db")?.m(
                "executemany",
                vec![v("DELETE FROM auto_memory WHERE device=? AND id=?"), {
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("rows")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("row", item?)?;
                            io.emit(tuple(vec![s.get("device")?, s.get("row")?.at(v("id"))?])?)
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }],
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
