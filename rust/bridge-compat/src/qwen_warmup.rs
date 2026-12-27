use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "qwen_warmup.identity" => finish(handle_identity(s)),
        "qwen_warmup._metrics" => finish(handle_metrics(s)),
        "qwen_warmup.snapshot" => finish(handle_snapshot(s)),
        "qwen_warmup._digest" => finish(handle_digest(s)),
        "qwen_warmup._resident" => finish(handle_resident(s)),
        "qwen_warmup.matches" => finish(handle_matches(s)),
        "qwen_warmup.discard" => finish(handle_discard(s)),
        "qwen_warmup.save" => finish(handle_save(s)),
        _ => Err(unknown(name)),
    }
}

// Include the Linux start tick, since process IDs can be reused.
fn handle_identity(s: Scope) -> Body {
    match (match (|| -> Body {
        if (!(s.get("pids")?.truth()?)
            || !(s
                .get("all")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("pids")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("pid", item?)?;
                            io.emit(s.get("pid")?.m("isdecimal", vec![])?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?))
        {
            return Ok(Flow::Return(tuple(vec![])?));
        }
        s.set(
            "starts",
            s.get("tuple")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("pids")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("pid", item?)?;
                        io.emit(s.get("int")?.call(vec![
                                s.get("Path")?
                                    .call(vec![v("/proc"), s.get("pid")?, v("stat")])?
                                    .m("read_text", vec![])?
                                    .m("rsplit", vec![v(")"), v(1i64)])?
                                    .at(v(1i64))?
                                    .m("split", vec![])?
                                    .at(v(19i64))?,
                            ])?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?,
        )?;

        return Ok(Flow::Return(tuple(vec![
            s.get("Path")?
                .call(vec![v("/proc/sys/kernel/random/boot_id")])?
                .m("read_text", vec![])?
                .m("strip", vec![])?,
            s.get("starts")?,
        ])?));
        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("OSError")?,
                    s.get("ValueError")?,
                    s.get("IndexError")?,
                ])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(tuple(vec![])?)) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_metrics(s: Scope) -> Body {
    // Never follow redirects, attach credentials, or use HTTP_PROXY.
    s.set(
        "client",
        s.get("http")?.attr("client")?.attr("HTTPConnection")?.kw(
            vec![v("127.0.0.1"), v(19137i64)],
            vec![("timeout", v(0.5f64))],
        )?,
    )?;

    match ({
        let pending: Body = (|| -> Body {
            let _ = s
                .get("client")?
                .m("request", vec![v("GET"), v("/metrics")])?;
            s.set("response", s.get("client")?.m("getresponse", vec![])?)?;

            if op("ne", vec![s.get("response")?.attr("status")?, v(200i64)])?.truth()? {
                return Ok(Flow::Return(none()));
            }
            return Ok(Flow::Return(s.get("json")?.m(
                "loads",
                vec![s.get("response")?.m("read",vec![op("lshift",vec![v(1i64),v(20i64)])?])?],
            )?));
            Ok(Flow::Next)
        })();
        match (|| -> Body {
            let _ = s.get("client")?.m("close", vec![])?;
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

// Numeric counters only. An in-flight request, unknown slot or error invalidates reuse.
fn handle_snapshot(s: Scope) -> Body {
    match (match (|| -> Body {
        s.set("data", s.get("_metrics")?.call(vec![])?)?;

        {
            let [part0, part1, part2] = tuple(vec![
                s.get("data")?.at(v("live"))?,
                s.get("data")?.at(v("engine"))?,
                s.get("data")?.at(v("totals"))?,
            ])?
            .unpack()?;
            s.set("live", part0)?;
            s.set("engine", part1)?;
            s.set("totals", part2)?;
        }
        if (op(
            "ne",
            vec![s.get("engine")?.at(v("model"))?, s.get("model")?],
        )?
        .truth()?
            || op("ne", vec![s.get("live")?.at(v("state"))?, v("idle")])?.truth()?
            || !(s.get("engine")?.at(v("slot_cache"))?.truth()?)
            || s.get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = tuple(vec![
                        v("running"),
                        v("queued"),
                        v("waiting"),
                        v("admitting"),
                    ])?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("field", item?)?;
                            io.emit(op(
                                "ne",
                                vec![s.get("live")?.at(s.get("field")?)?, v(0i64)],
                            )?)
                            .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?
            || !(s.get("live")?.at(v("slots"))?.truth()?)
            || op(
                "ne",
                vec![
                    s.get("len")?.call(vec![s.get("live")?.at(v("slots"))?])?,
                    s.get("engine")?.at(v("batch_slots"))?,
                ],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        s.set("slots", list(vec![])?)?;

        for item in s
            .get("enumerate")?
            .call(vec![s.get("live")?.at(v("slots"))?])?
            .items()?
        {
            {
                let [part0, part1] = item?.unpack()?;
                s.set("i", part0)?;
                s.set("slot", part1)?;
            }
            if (op("ne", vec![s.get("slot")?.at(v("state"))?, v("idle")])?.truth()?
                || op("ne", vec![s.get("slot")?.at(v("slot"))?, s.get("i")?])?.truth()?)
            {
                return Ok(Flow::Return(none()));
            }
            let _ = s
                .get("slots")?
                .m("append", vec![s.get("slot")?.at(v("held_tokens"))?])?;
        }
        s.set("count", s.get("totals")?.at(v("requests"))?)?;

        s.set(
            "epoch",
            tuple(vec![
                s.get("engine")?.at(v("gen"))?,
                s.get("totals")?.at(v("since"))?,
            ])?,
        )?;

        if (!(s
            .get("all")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = list({
                    let mut args = Vec::new();
                    for item in s.get("slots")?.items()? {
                        args.push(item?);
                    }
                    args.push(s.get("count")?);
                    args.push(s.get("epoch")?.at(v(0i64))?);
                    args
                })?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("n", item?)?;
                        io.emit({
                            let value =
                                v(s.get("type")?.call(vec![s.get("n")?])?.is(s.get("int")?));
                            if !value.truth()? {
                                value
                            } else {
                                op("ge", vec![s.get("n")?, v(0i64)])?
                            }
                        })
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
            || !tuple(vec![s.get("float")?, s.get("int")?])?
                .has(s.get("type")?.call(vec![s.get("epoch")?.at(v(1i64))?])?)?
            || op("le", vec![s.get("epoch")?.at(v(1i64))?, v(0i64)])?.truth()?)
        {
            return Ok(Flow::Return(none()));
        }
        s.set("prompts", list(vec![])?)?;

        for item in s
            .get("data")?
            .at(v("requests"))?
            .at(slice(none(), v(2i64), none())?)?
            .items()?
        {
            s.set("req", item?)?;
            if (op(
                "ne",
                vec![s.get("req")?.at(v("gen"))?, s.get("epoch")?.at(v(0i64))?],
            )?
            .truth()?
                || !tuple(vec![v("length"), v("stop")])?.has(s.get("req")?.at(v("finish"))?)?
                || op("le", vec![s.get("req")?.at(v("output_tokens"))?, v(0i64)])?.truth()?
                || op("le", vec![s.get("req")?.at(v("prompt_tokens"))?, v(0i64)])?.truth()?)
            {
                break;
            }
            let _ = s
                .get("prompts")?
                .m("append", vec![s.get("req")?.at(v("prompt_tokens"))?])?;
        }
        return Ok(Flow::Return(tuple(vec![
            s.get("epoch")?,
            s.get("count")?,
            s.get("slots")?,
            s.get("prompts")?,
        ])?));
        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("OSError")?,
                    s.get("http")?.attr("client")?.attr("HTTPException")?,
                    s.get("ValueError")?,
                    s.get("KeyError")?,
                    s.get("TypeError")?,
                    s.get("IndexError")?,
                    s.get("RecursionError")?,
                ])?,
            ) =>
        {
            (|| -> Body { Ok(Flow::Return(none())) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_digest(s: Scope) -> Body {
    return Ok(Flow::Return(
        s.get("hashlib")?
            .m(
                "sha256",
                vec![
                    s.get("json")?
                        .attr("dumps")?
                        .kw(
                            vec![list(vec![s.get("key")?, s.get("snapshot")?])?],
                            vec![("ensure_ascii", v(false))],
                        )?
                        .m("encode", vec![])?,
                ],
            )?
            .m("hexdigest", vec![])?
            .m("encode", vec![])?,
    ));
    Ok(Flow::Next)
}

fn handle_resident(s: Scope) -> Body {
    if (!(s.get("state")?.truth()?) || op("lt", vec![s.get("count")?, v(1i64)])?.truth()?) {
        return Ok(Flow::Return(v(false)));
    }
    {
        let [part0, part1, part2, part3] = s.get("state")?.unpack()?;
        s.set("_", part0)?;
        s.set("_", part1)?;
        s.set("held", part2)?;
        s.set("prompts", part3)?;
    }
    s.set(
        "needs",
        s.get("sorted")?.kw(
            vec![
                s.get("prompts")?
                    .at(slice(none(), s.get("count")?, none())?)?,
            ],
            vec![("reverse", v(true))],
        )?,
    )?;

    s.set(
        "sizes",
        s.get("sorted")?
            .kw(vec![s.get("held")?], vec![("reverse", v(true))])?,
    )?;

    return Ok(Flow::Return({
        let value = {
            let left = s.get("len")?.call(vec![s.get("needs")?])?;
            let right = s.get("count")?;
            if op("eq", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("len")?.call(vec![s.get("sizes")?])?;
                if op("le", vec![left.clone(), right.clone()])?.truth()? {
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
            s.get("all")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("enumerate")?.call(vec![s.get("needs")?])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        {
                            let [part0, part1] = item?.unpack()?;
                            s.set("i", part0)?;
                            s.set("n", part1)?;
                        }
                        io.emit(op(
                            "ge",
                            vec![s.get("sizes")?.at(s.get("i")?)?, s.get("n")?],
                        )?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_matches(s: Scope) -> Body {
    match (match (|| -> Body {
        if s.get("_resident")?
            .call(vec![s.get("state")?, s.get("count")?])?
            .truth()?
        {
            {
                let manager = s.get("STAMP")?.m("open", vec![v("rb")])?;
                let entered = manager.m("__enter__", vec![])?;
                let pending: Body = (|| -> Body {
                    s.set("f", entered)?;
                    return Ok(Flow::Return(op(
                        "eq",
                        vec![
                            s.get("f")?.m("read", vec![v(65i64)])?,
                            s.get("_digest")?
                                .call(vec![s.get("key")?, s.get("state")?])?,
                        ],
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
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("OSError")?) => (|| -> Body { Ok(Flow::Next) })(),
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Return(v(false)))
}

fn handle_discard(s: Scope) -> Body {
    // Once a refresh is attempted no older stamp can certify its outcome.
    {
        let manager = s
            .get("contextlib")?
            .m("suppress", vec![s.get("OSError")?])?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            let _ = s.get("STAMP")?.m("unlink", vec![])?;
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

// Only after BOTH prompts succeeded, on the same engine without interleaved traffic.
fn handle_save(s: Scope) -> Body {
    if (!(s.get("before")?.truth()?)
        || !(s
            .get("_resident")?
            .call(vec![s.get("after")?, s.get("count")?])?
            .truth()?)
        || op(
            "ne",
            vec![s.get("before")?.at(v(0i64))?, s.get("after")?.at(v(0i64))?],
        )?
        .truth()?
        || op(
            "ne",
            vec![
                s.get("after")?.at(v(1i64))?,
                op("add", vec![s.get("before")?.at(v(1i64))?, s.get("count")?])?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(v(false)));
    }
    match (match (|| -> Body {
        {
            let manager = s.get("tempfile")?.attr("NamedTemporaryFile")?.kw(
                vec![],
                vec![
                    ("dir", s.get("STAMP")?.attr("parent")?),
                    ("delete", v(false)),
                ],
            )?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                s.set("tmp", entered)?;
                match ({
                    let pending: Body = (|| -> Body {
                        let _ = s.get("tmp")?.m(
                            "write",
                            vec![
                                s.get("_digest")?
                                    .call(vec![s.get("key")?, s.get("after")?])?,
                            ],
                        )?;
                        let _ = s.get("tmp")?.m("close", vec![])?;
                        let _ = s.get("os")?.m(
                            "replace",
                            vec![s.get("tmp")?.attr("name")?, s.get("STAMP")?],
                        )?;
                        Ok(Flow::Return(v(true)))
                    })();
                    match (|| -> Body {
                        {
                            let manager = s
                                .get("contextlib")?
                                .m("suppress", vec![s.get("OSError")?])?;
                            let entered = manager.m("__enter__", vec![])?;
                            let pending: Body = (|| -> Body {
                                let _ = s
                                    .get("os")?
                                    .m("unlink", vec![s.get("tmp")?.attr("name")?])?;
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
        Err(failure) if matches(&failure, s.get("OSError")?) => {
            (|| -> Body { Ok(Flow::Return(v(false))) })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}
