use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "todos.respond" => finish(handle_respond(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_respond(s: Scope) -> Body {
    s.set(
        "t",
        s.get("re")?
            .m("sub", vec![v("[,;:— ]+"), v(" "), s.get("phrase")?])?
            .m("strip", vec![])?,
    )?;

    s.set(
        "query",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:а |ну )?(?:(?:скажи|расскажи|подскажи|напомни)(?: мне)? )?"),
                v(""),
                s.get("t")?,
            ],
        )?,
    )?;

    s.set(
        "query",
        s.get("re")?
            .m("sub", vec![v(" (?:на )?сегодня$"), v(""), s.get("query")?])?,
    )?;

    s.set(
        "query",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:покажи|назови|перечисли|скажи|расскажи)(?: мне)? (?=что |какие |про )"),
                v(""),
                s.get("query")?,
            ],
        )?,
    )?;

    s.set(
        "query",
        s.get("re")?.m(
            "sub",
            vec![
                v("^про (?=мои дела|мой список дел)"),
                v(""),
                s.get("query")?,
            ],
        )?,
    )?;

    s.set("store", s.get("assistant")?.attr("store")?)?;

    if s.get("_COUNT")?
        .m("fullmatch", vec![s.get("query")?])?
        .truth()?
    {
        s.set(
            "n",
            s.get("len")?.call(vec![
                s.get("store")?
                    .m("items", vec![s.get("device")?, v("todo")])?,
            ])?,
        )?;

        if !(s.get("n")?.truth()?) {
            return Ok(Flow::Return(v("Список дел пуст.")));
        }
        s.set("count", {
            if op("lt", vec![s.get("n")?, v(100i64)])?.truth()? {
                s.get("_number")?.call(vec![s.get("n")?])?
            } else {
                s.get("str")?.call(vec![s.get("n")?])?
            }
        })?;

        if (op("eq", vec![op("mod", vec![s.get("n")?, v(10i64)])?, v(1i64)])?.truth()?
            && op(
                "ne",
                vec![op("mod", vec![s.get("n")?, v(100i64)])?, v(11i64)],
            )?
            .truth()?)
        {
            s.set("count", {
                if op("lt", vec![s.get("n")?, v(100i64)])?.truth()? {
                    op(
                        "add",
                        vec![
                            s.get("count")?.m("removesuffix", vec![v("один")])?,
                            v("одно"),
                        ],
                    )?
                } else {
                    s.get("count")?
                }
            })?;
        }
        return Ok(Flow::Return(combine(vec![
            v("В списке "),
            format_field(s.get("count")?, "", v(""))?,
            v(" "),
            format_field(
                s.get("_plural")?
                    .call(vec![s.get("n")?, v("дело"), v("дела"), v("дел")])?,
                "",
                v(""),
            )?,
            v("."),
        ])?));
    }
    if s.get("_DONE_LIST")?
        .m("fullmatch", vec![s.get("query")?])?
        .truth()?
    {
        s.set("done", {
            let source = s
                .get("store")?
                .m("items", vec![s.get("device")?, v("todo"), v(true)])?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("r", item?)?;
                if !(s.get("r")?.at(v("done"))?.truth()?) {
                    continue;
                }
                out.m("append", vec![s.get("r")?.at(v("title"))?])?;
            }
            out
        })?;

        if !(s.get("done")?.truth()?) {
            return Ok(Flow::Return(v("Выполненных дел нет.")));
        }
        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![v("Выполнено: "), v("; ").m("join", vec![s.get("done")?])?],
                )?,
                v("."),
            ],
        )?));
    }
    if (s
        .get("_READ")?
        .m("fullmatch", vec![s.get("query")?])?
        .truth()?
        && !tuple(vec![
            v("что сделать"),
            v("что нужно сделать"),
            v("что надо сделать"),
        ])?
        .has(s.get("query")?)?)
    {
        s.set(
            "rows",
            s.get("store")?
                .m("items", vec![s.get("device")?, v("todo")])?,
        )?;

        if !(s.get("rows")?.truth()?) {
            return Ok(Flow::Return(v("Список дел пуст.")));
        }
        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![
                        v("Твои дела: "),
                        v("; ").m(
                            "join",
                            vec![{
                                let s_gen = s.get("_rust_iter")?;
                                let source =
                                    s.get("enumerate")?.call(vec![s.get("rows")?, v(1i64)])?;
                                let s = s.child()?;
                                let io = Events::default();
                                let job = task(io.clone(), async move {
                                    for item in source.items()? {
                                        {
                                            let [part0, part1] = item?.unpack()?;
                                            s.set("i", part0)?;
                                            s.set("r", part1)?;
                                        }
                                        io.emit(combine(vec![
                                            format_field(s.get("i")?, "", v(""))?,
                                            v(": "),
                                            format_field(s.get("r")?.at(v("title"))?, "", v(""))?,
                                        ])?)
                                        .await?;
                                    }
                                    Ok(Flow::Next)
                                })?;
                                s_gen.call(vec![job])?
                            }],
                        )?,
                    ],
                )?,
                v("."),
            ],
        )?));
    }
    if s.get("re")?.m("match",vec![combine(vec![v("не (?:добавляй|записывай|удаляй|завершай|трогай|показывай|читай) (?:мне )?(?:"),format_field(s.get("_DEST")?,"",v(""))?,v("|"),format_field(s.get("_LIST")?,"",v(""))?,v(")\\b")])?,s.get("t")?])?.truth()?{
return Ok(Flow::Return(v("Хорошо, список дел не меняю.")));

}
    s.set(
        "add",
        s.get("_ADD")?.m("fullmatch", vec![s.get("phrase")?])?,
    )?;

    if !(s.get("add")?.truth()?) {
        s.set("add", s.get("re")?.m("fullmatch",vec![v("(?:добавь|запиши|внеси) (.+?) в (?:мой )?(?:список (?:дел|задач)|дела|задачи)"),s.get("phrase")?])?)?;

        if (s.get("add")?.truth()?
            && s.get("re")?
                .m(
                    "match",
                    vec![
                        v("(?:в |к |заметк|идею|покупк|напоминание|таймер|будильник)"),
                        s.get("add")?.at(v(1i64))?,
                    ],
                )?
                .truth()?)
        {
            return Ok(Flow::Return(none()));
        }
    }
    s.set("done", {
        let value = s.get("_DONE")?.m("fullmatch", vec![s.get("phrase")?])?;
        if value.truth()? {
            value
        } else {
            s.get("re")?.m(
                "fullmatch",
                vec![
                    v("(отметь (?:дело|задачу)) (.+) (?:выполненным|выполненной)"),
                    s.get("phrase")?,
                ],
            )?
        }
    })?;

    s.set(
        "edit",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:исправь|замени|переименуй) (?:дело|задачу) (.+?) на (.+)"),
                s.get("phrase")?,
            ],
        )?,
    )?;

    if !(s.get("add")?.truth()? || s.get("done")?.truth()? || s.get("edit")?.truth()?) {
        if s.get("re")?
            .m(
                "match",
                vec![
                    v("(?:удали|очисти|заверши|закрой) (?:все )?(?:список дел|дела|задачи)\\b"),
                    s.get("t")?,
                ],
            )?
            .truth()?
        {
            return Ok(Flow::Return(s.get("_REFUSE")?));
        }
        if (s
            .get("re")?
            .m(
                "match",
                vec![
                    v("(?:какие|скажи|расскажи|что|покажи|прочитай|есть ли|сколько)\\b"),
                    s.get("t")?,
                ],
            )?
            .truth()?
            && s.get("re")?
                .m(
                    "search",
                    vec![
                        v("\\b(?:мои дела|список дел|списке дел|у меня дела|в делах|по делам)\\b"),
                        s.get("t")?,
                    ],
                )?
                .truth()?
            && !s.get("t")?.has(v("завтра"))?)
        {
            return Ok(Flow::Return(v(
                "Скажи «мои дела», чтобы услышать весь список, или «сколько у меня дел».",
            )));
        }
        return Ok(Flow::Return(none()));
    }
    if s.get("_UNCERTAIN")?
        .m("search", vec![s.get("text")?])?
        .truth()?
    {
        return Ok(Flow::Return(s.get("_REFUSE")?));
    }
    if s.get("add")?.truth()? {
        s.set(
            "title",
            {
                let value = s.get("add")?.at(v(1i64))?;
                if value.truth()? { value } else { v("") }
            }
            .m("strip", vec![v(" ,:—")])?,
        )?;

        if (!(s.get("title")?.truth()?)
            || op(
                "gt",
                vec![s.get("len")?.call(vec![s.get("title")?])?, v(1000i64)],
            )?
            .truth()?)
        {
            return Ok(Flow::Return(v(
                "Скажи «добавь дело» и название, например «добавь дело полить цветы».",
            )));
        }
        let _ = s.get("store")?.m(
            "add_item",
            vec![s.get("device")?, v("todo"), s.get("title")?],
        )?;
        return Ok(Flow::Return(op(
            "add",
            vec![
                op("add", vec![v("Добавила дело: "), s.get("title")?])?,
                v("."),
            ],
        )?));
    }
    s.set("target", {
        if s.get("edit")?.truth()? {
            s.get("edit")?.at(v(1i64))?
        } else {
            s.get("done")?.at(v(2i64))?
        }
    })?;

    s.set(
        "rows",
        s.get("store")?
            .m("items", vec![s.get("device")?, v("todo")])?,
    )?;

    s.set(
        "number",
        s.get("spoken_numbers")?
            .call(vec![s.get("target")?.m("removeprefix", vec![v("номер ")])?])?,
    )?;

    s.set("found", {
        let source = s.get("rows")?;
        let s = s.child()?;
        let out = list(vec![])?;
        for item in source.items()? {
            s.set("r", item?)?;
            if !(op(
                "eq",
                vec![
                    s.get("normal")?.call(vec![s.get("r")?.at(v("title"))?])?,
                    s.get("target")?,
                ],
            )?
            .truth()?)
            {
                continue;
            }
            out.m("append", vec![s.get("r")?])?;
        }
        out
    })?;

    if (s.get("number")?.m("isdecimal", vec![])?.truth()?
        && op(
            "lt",
            vec![s.get("len")?.call(vec![s.get("number")?])?, v(9i64)],
        )?
        .truth()?
        && {
            let left = v(0i64);
            let right = s.get("int")?.call(vec![s.get("number")?])?;
            if op("lt", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = s.get("len")?.call(vec![s.get("rows")?])?;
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
    {
        s.set(
            "candidate",
            s.get("rows")?.at(op(
                "sub",
                vec![s.get("int")?.call(vec![s.get("number")?])?, v(1i64)],
            )?)?,
        )?;

        if !s.get("found")?.has(s.get("candidate")?)? {
            let _ = s.get("found")?.m("append", vec![s.get("candidate")?])?;
        }
    }
    if op(
        "ne",
        vec![s.get("len")?.call(vec![s.get("found")?])?, v(1i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return({
            if s.get("found")?.truth()? {
                v("Есть несколько совпадений. Назови номер дела.")
            } else {
                v("Такого дела нет. Скажи название или номер из списка.")
            }
        }));
    }
    s.set("row", s.get("found")?.at(v(0i64))?)?;

    if s.get("edit")?.truth()? {
        if op(
            "gt",
            vec![
                s.get("len")?.call(vec![s.get("edit")?.at(v(2i64))?])?,
                v(1000i64),
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(s.get("_REFUSE")?));
        }
        {
            let manager = s.get("store")?.attr("db")?;
            let entered = manager.m("__enter__", vec![])?;
            let pending: Body = (|| -> Body {
                let _ = s.get("store")?.attr("db")?.m(
                    "execute",
                    vec![
                        v("UPDATE items SET title=? WHERE id=? AND device=? AND kind='todo'"),
                        tuple(vec![
                            s.get("edit")?.at(v(2i64))?,
                            s.get("row")?.at(v("id"))?,
                            s.get("row")?.at(v("device"))?,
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
        return Ok(Flow::Return(op(
            "add",
            vec![
                op(
                    "add",
                    vec![v("Исправила запись: "), s.get("edit")?.at(v(2i64))?],
                )?,
                v("."),
            ],
        )?));
    }
    let _ = s.get("store")?.attr("change_item")?.kw(
        vec![s.get("device")?, s.get("row")?.at(v("id"))?],
        vec![
            ("done", v(true)),
            (
                "delete",
                s.get("done")?
                    .at(v(1i64))?
                    .m("startswith", vec![tuple(vec![v("удали"), v("убери")])?])?,
            ),
        ],
    )?;
    let _ = s.get("assistant")?.m(
        "log_event",
        vec![
            s.get("device")?,
            v("todo_done"),
            s.get("row")?.at(v("title"))?,
        ],
    )?;
    Ok(Flow::Return(v("Готово.")))
}
