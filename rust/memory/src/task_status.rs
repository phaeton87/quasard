use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "task_status._query" => finish(handle_query(s)),
        "task_status._tasks_callback" => finish(handle_tasks_callback(s)),
        "task_status._tasks" => task(io.clone(), handle_tasks(s, io)),
        "task_status._name" => finish(handle_name(s)),
        "task_status._state" => finish(handle_state(s)),
        "task_status._remaining" => finish(handle_remaining(s)),
        "task_status._summary" => finish(handle_summary(s)),
        "task_status._active_robot" => finish(handle_active_robot(s)),
        "task_status.report" => finish(handle_report(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_query(s: Scope) -> Body {
    s.set(
        "phrase",
        v(" ")
            .m(
                "join",
                vec![
                    s.get("text")?
                        .m("lower", vec![])?
                        .m("replace", vec![v("ё"), v("е")])?
                        .m("split", vec![])?,
                ],
            )?
            .m("rstrip", vec![v(" .?!")])?,
    )?;

    s.set(
        "phrase",
        s.get("re")?.m(
            "sub",
            vec![
                v("^(?:скажи|подскажи|пожалуйста),? "),
                v(""),
                s.get("phrase")?,
            ],
        )?,
    )?;

    s.set(
        "phrase",
        s.get("re")?.m(
            "sub",
            vec![v("^покажи мне "), v("покажи "), s.get("phrase")?],
        )?,
    )?;

    s.set(
        "phrase",
        s.get("re")?
            .m("sub", vec![v(",? пожалуйста$"), v(""), s.get("phrase")?])?,
    )?;

    for item in s.get("_QUESTIONS")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("query", part0)?;
            s.set("pattern", part1)?;
        }
        if s.bind(
            "match",
            s.get("pattern")?.m("fullmatch", vec![s.get("phrase")?])?,
        )?
        .truth()?
        {
            return Ok(Flow::Return({
                if op("eq", vec![s.get("query")?, v("day")])?.truth()? {
                    s.get("match")?.at(v(1i64))?
                } else {
                    s.get("query")?
                }
            }));
        }
    }
    Ok(Flow::Return(none()))
}

fn handle_tasks_callback(s: Scope) -> Body {
    Ok(Flow::Return(s.get("row")?.at(v("pid"))?))
}

async fn handle_tasks(s: Scope, io: Events) -> Body {
    // store.plans() also includes legacy, account-owned records. Select the
    // station's committed rows explicitly. Drafts and device responses stay out.
    s.set("rows", s.get("store")?.attr("db")?.m("execute",vec![v("SELECT p.id AS pid, p.label, p.due, p.status AS state,\n                  s.kind, s.params, s.status, m.detail, m.changed,\n                  CASE s.result\n                      WHEN 'Пылесос сообщил об ошибке. Проверь приложение Roborock.' THEN 'пылесос сообщил об ошибке'\n                      WHEN 'Пылесос так и не начал уборку.' THEN 'начало уборки не подтверждено'\n                      WHEN 'Уборка слишком долго стоит на паузе.' THEN 'затянулась пауза в уборке'\n                  END AS failure\n             FROM plans p JOIN plan_steps s ON s.plan_id=p.id\n             LEFT JOIN task_marks m ON m.plan=p.id AND m.step=s.id\n            WHERE p.device=? AND p.source='workspace'\n              AND p.status IN ('planned','running','paused','failed')\n            ORDER BY p.due,p.id,s.ord,s.id"),tuple(vec![s.get("home")?])?])?)?;

    for item in s
        .get("groupby")?
        .kw(
            vec![s.get("rows")?],
            vec![(
                "key",
                s.get("_make__tasks_callback")?.call(vec![s.captures()?])?,
            )],
        )?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("_", part0)?;
            s.set("group", part1)?;
        }
        s.set("steps", s.get("list")?.call(vec![s.get("group")?])?)?;

        s.set("pending", {
            let source = s.get("steps")?;
            let s = s.child()?;
            let out = list(vec![])?;
            for item in source.items()? {
                s.set("s", item?)?;
                if !(!s.get("_DONE")?.has(s.get("s")?.at(v("status"))?)?) {
                    continue;
                }
                out.m("append", vec![s.get("s")?])?;
            }
            out
        })?;

        if s.get("pending")?.truth()? {
            let _ = io
                .emit(tuple(vec![s.get("steps")?, s.get("pending")?])?)
                .await?;
        }
    }
    Ok(Flow::Next)
}

fn handle_name(s: Scope) -> Body {
    s.set("kind", s.get("step")?.at(v("kind"))?)?;

    if s.get("spoken")?.truth()? {
        // No long quoted reminders or titles in an unsolicited spoken summary.
        s.set(
            "short",
            dict(vec![
                (v("remind"), v("Напоминание")),
                (v("notify"), v("Сообщение")),
                (v("cinema"), v("Просмотр на телевизоре")),
            ])?,
        )?;

        if s.get("short")?.has(s.get("kind")?)? {
            return Ok(Flow::Return(s.get("short")?.at(s.get("kind")?)?));
        }
    }
    s.set(
        "params",
        s.get("json")?
            .m("loads", vec![s.get("step")?.at(v("params"))?])?,
    )?;

    if op("eq", vec![s.get("kind")?, v("vacuum")])?.truth()? {
        return Ok(Flow::Return(
            s.get("spoken_room")?.call(vec![s.get("params")?])?,
        ));
    }
    if op("eq", vec![s.get("kind")?, v("tv")])?.truth()? {
        return Ok(Flow::Return({
            if s.get("params")?.m("get", vec![v("on")])?.truth()? {
                v("Включить телевизор")
            } else {
                v("Выключить телевизор")
            }
        }));
    }
    return Ok(Flow::Return(v(" ").m(
        "join",
        vec![
                s.get("description")?
                    .call(vec![s.get("dict")?.call(vec![s.get("step")?])?])?
                    .m("split", vec![])?,
            ],
    )?));
    Ok(Flow::Next)
}

fn handle_state(s: Scope) -> Body {
    {
        let [part0, part1, part2] = tuple(vec![
            s.get("step")?.at(v("status"))?,
            s.get("step")?.at(v("kind"))?,
            s.get("step")?.at(v("detail"))?,
        ])?
        .unpack()?;
        s.set("state", part0)?;
        s.set("kind", part1)?;
        s.set("mark", part2)?;
    }
    // A restart can leave an old 'started' mark on an unknown step. Never
    // treat it as a current reading, or quote arbitrary diagnostic strings.
    if op("eq", vec![s.get("state")?, v("unknown")])?.truth()? {
        if op("eq", vec![s.get("kind")?, v("cinema")])?.truth()? {
            return Ok(Flow::Return(v("окончание просмотра не подтверждено")));
        }
        if op(
            "eq",
            vec![
                s.get("mark")?,
                v("Нет связи. Проверь, чем закончилась уборка"),
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(v(
                "связь с пылесосом потеряна, результат неизвестен",
            )));
        }
        if op(
            "eq",
            vec![
                s.get("mark")?,
                v("Нет подтверждения отправки. Проверь состояние робота перед повтором."),
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(v("отправка команды пылесосу не подтверждена")));
        }
        return Ok(Flow::Return(v("результат неизвестен")));
    }
    if op("eq", vec![s.get("state")?, v("failed")])?.truth()? {
        if op(
            "eq",
            vec![
                s.get("mark")?,
                v("Робот занят или недоступен. Запуск отложен"),
            ],
        )?
        .truth()?
        {
            return Ok(Flow::Return(v("робот занят или недоступен")));
        }
        return Ok(Flow::Return({
            let value = s.get("step")?.at(v("failure"))?;
            if value.truth()? {
                value
            } else {
                v("ошибка выполнения")
            }
        }));
    }
    if op("eq", vec![s.get("state")?, v("waiting")])?.truth()? {
        if op("eq", vec![s.get("kind")?, v("vacuum")])?.truth()? {
            if op(
                "eq",
                vec![s.get("mark")?, v("Отправлено. Жду начала уборки")],
            )?
            .truth()?
            {
                return Ok(Flow::Return(v(
                    "команда отправлена, жду подтверждения начала уборки",
                )));
            }
            if op("eq", vec![s.get("mark")?, v("Робот начал уборку")])?.truth()? {
                return Ok(Flow::Return(v("пылесос начал уборку, жду завершения")));
            }
        }
        if op("eq", vec![s.get("kind")?, v("cinema")])?.truth()? {
            if op("eq", vec![s.get("mark")?, v("Воспроизведение на паузе")])?.truth()?
            {
                return Ok(Flow::Return(v(
                    "при последней проверке просмотр был на паузе",
                )));
            }
            return Ok(Flow::Return(v("жду подтверждения окончания просмотра")));
        }
        return Ok(Flow::Return(v("жду подтверждения от устройства")));
    }
    if op("eq", vec![s.get("state")?, v("done")])?.truth()? {
        if tuple(vec![v("tv"), v("lotok"), v("vacuum_dock")])?.has(s.get("kind")?)? {
            return Ok(Flow::Return(v("команда принята")));
        }
        return Ok(Flow::Return(
            dict(vec![
                (v("remind"), v("напоминание создано")),
                (v("notify"), v("передано на озвучку")),
            ])?
            .m("get", vec![s.get("kind")?, v("готово")])?,
        ));
    }
    return Ok(Flow::Return(
        dict(vec![
            (v("running"), v("запускается")),
            (v("pending"), v("в очереди")),
            (v("cancelled"), v("пропущено")),
        ])?
        .m("get", vec![s.get("state")?, v("нет данных")])?,
    ));
    Ok(Flow::Next)
}

fn handle_remaining(s: Scope) -> Body {
    s.set("value", {
        if (s.get("spoken")?.truth()? && op("lt", vec![s.get("n")?, v(100i64)])?.truth()?) {
            s.get("_number")?.call(vec![s.get("n")?])?
        } else {
            s.get("str")?.call(vec![s.get("n")?])?
        }
    })?;

    return Ok(Flow::Return(combine(vec![
        format_field(
            s.get("_plural")?.call(vec![
                s.get("n")?,
                v("Остался"),
                v("Осталось"),
                v("Осталось"),
            ])?,
            "",
            v(""),
        )?,
        v(" "),
        format_field(s.get("value")?, "", v(""))?,
        v(" "),
        format_field(
            s.get("_plural")?
                .call(vec![s.get("n")?, v("шаг"), v("шага"), v("шагов")])?,
            "",
            v(""),
        )?,
        v("."),
    ])?));
    Ok(Flow::Next)
}

fn handle_summary(s: Scope) -> Body {
    s.set("plan", s.get("steps")?.at(v(0i64))?)?;

    s.set(
        "problem",
        s.get("next")?.call(vec![
            {
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("pending")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("s", item?)?;
                        if !(s.get("_ERROR")?.has(s.get("s")?.at(v("status"))?)?) {
                            continue;
                        }
                        io.emit(s.get("s")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            },
            none(),
        ])?,
    )?;

    s.set("focus", {
        let value = s.get("problem")?;
        if value.truth()? {
            value
        } else {
            s.get("next")?.call(vec![
                {
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("pending")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("s", item?)?;
                            if !(tuple(vec![v("running"), v("waiting")])?
                                .has(s.get("s")?.at(v("status"))?)?)
                            {
                                continue;
                            }
                            io.emit(s.get("s")?).await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                },
                s.get("pending")?.at(v(0i64))?,
            ])?
        }
    })?;

    if op("eq", vec![s.get("query")?, v("vacuum")])?.truth()? {
        s.set(
            "focus",
            s.get("next")?.call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("pending")?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("s", item?)?;
                        if !(s.get("_active_robot")?.call(vec![s.get("s")?])?.truth()?) {
                            continue;
                        }
                        io.emit(s.get("s")?).await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?,
        )?;
    }
    s.set(
        "paused",
        op("eq", vec![s.get("plan")?.at(v("state"))?, v("paused")])?,
    )?;

    s.set(
        "status",
        dict(vec![
            (v("paused"), v("Следующие шаги на паузе")),
            (v("running"), v("В работе")),
            (v("planned"), v("В очереди")),
            (v("failed"), v("Требует внимания")),
        ])?,
    )?;

    s.set(
        "headline",
        s.get("status")?.at(s.get("plan")?.at(v("state"))?)?,
    )?;

    if (s.get("problem")?.truth()? && !(s.get("paused")?.truth()?)) {
        s.set("headline", v("Требует внимания"))?;
    }
    s.set(
        "remaining",
        s.get("_remaining")?.call(vec![
            s.get("len")?.call(vec![s.get("pending")?])?,
            s.get("spoken")?,
        ])?,
    )?;

    if s.get("spoken")?.truth()? {
        if op("eq", vec![s.get("query")?, v("count")])?.truth()? {
            return Ok(Flow::Return(s.get("remaining")?));
        }
        if (op("eq", vec![s.get("plan")?.at(v("state"))?, v("planned")])?.truth()?
            && s.get("plan")?.at(v("due"))?.truth()?
            && op("eq", vec![s.get("focus")?.at(v("status"))?, v("pending")])?.truth()?
            && !(s.get("problem")?.truth()?))
        {
            s.set(
                "start",
                s.get("spoken_due")?
                    .call(vec![s.get("plan")?.at(v("due"))?, s.get("tz")?])?,
            )?;

            return Ok(Flow::Return(combine(vec![
                format_field(
                    s.get("_name")?.call(vec![s.get("focus")?, v(true)])?,
                    "",
                    v(""),
                )?,
                v(". Начало запланировано на "),
                format_field(s.get("start")?, "", v(""))?,
                v(". "),
                format_field(s.get("remaining")?, "", v(""))?,
            ])?));
        }
        s.set(
            "detail",
            combine(vec![
                format_field(
                    s.get("_name")?.call(vec![s.get("focus")?, v(true)])?,
                    "",
                    v(""),
                )?,
                v(" — "),
                format_field(s.get("_state")?.call(vec![s.get("focus")?])?, "", v(""))?,
                v("."),
            ])?,
        )?;

        if s.get("_ERROR")?.has(s.get("focus")?.at(v("status"))?)? {
            return Ok(Flow::Return(combine(vec![
                format_field(s.get("headline")?, "", v(""))?,
                v(". "),
                format_field(s.get("detail")?, "", v(""))?,
                v(" Проверь этот шаг в разделе «Поручения» перед повтором."),
            ])?));
        }
        if s.get("paused")?.truth()? {
            return Ok(Flow::Return(combine(vec![
                format_field(s.get("headline")?, "", v(""))?,
                v(". "),
                format_field(s.get("detail")?, "", v(""))?,
                v(" "),
                format_field(s.get("remaining")?, "", v(""))?,
            ])?));
        }
        return Ok(Flow::Return(combine(vec![
            format_field(s.get("detail")?, "", v(""))?,
            v(" "),
            format_field(s.get("remaining")?, "", v(""))?,
        ])?));
    }
    s.set(
        "lines",
        list(vec![
            combine(vec![
                v("№"),
                format_field(s.get("plan")?.at(v("pid"))?, "", v(""))?,
                v(" · "),
                format_field(s.get("plan")?.at(v("label"))?, "", v(""))?,
                v(" — "),
                format_field(s.get("headline")?.m("lower", vec![])?, "", v(""))?,
                v(". "),
                format_field(s.get("remaining")?, "", v(""))?,
            ])?,
            combine(vec![
                v("Начало по плану · "),
                format_field(
                    s.get("stamp")?
                        .call(vec![s.get("plan")?.at(v("due"))?, s.get("tz")?])?,
                    "",
                    v(""),
                )?,
                v(" ("),
                format_field(s.get("tz")?, "", v(""))?,
                v(")"),
            ])?,
        ])?,
    )?;

    for item in s
        .get("enumerate")?
        .call(vec![s.get("steps")?, v(1i64)])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("i", part0)?;
            s.set("step", part1)?;
        }
        s.set("updated", v(""))?;

        if (s.get("step")?.at(v("changed"))?.truth()?
            && tuple(vec![v("waiting"), v("unknown"), v("failed")])?
                .has(s.get("step")?.at(v("status"))?)?)
        {
            s.set(
                "updated",
                op(
                    "add",
                    vec![
                        v(" · последняя отметка "),
                        s.get("stamp")?
                            .call(vec![s.get("step")?.at(v("changed"))?, s.get("tz")?])?,
                    ],
                )?,
            )?;
        }
        let _ = s.get("lines")?.m(
            "append",
            vec![combine(vec![
                format_field(s.get("i")?, "", v(""))?,
                v(". "),
                format_field(s.get("_name")?.call(vec![s.get("step")?])?, "", v(""))?,
                v(" — "),
                format_field(s.get("_state")?.call(vec![s.get("step")?])?, "", v(""))?,
                format_field(s.get("updated")?, "", v(""))?,
            ])?],
        )?;
        if s.get("_ERROR")?.has(s.get("step")?.at(v("status"))?)? {
            s.set("how", {
                if tuple(vec![v("vacuum"), v("cinema")])?.has(s.get("step")?.at(v("kind"))?)? {
                    combine(vec![
                        v("В «Поручениях» выбери «Проверить шаг "),
                        format_field(s.get("i")?, "", v(""))?,
                        v("»"),
                    ])?
                } else {
                    v("Проверь устройство")
                }
            })?;

            let _ = s.get("lines")?.m(
                "append",
                vec![combine(vec![
                    format_field(s.get("how")?, "", v(""))?,
                    v(". Подтверди завершение только после проверки результата."),
                ])?],
            )?;
        }
    }
    if s.get("paused")?.truth()? {
        let _ = s.get("lines")?.m(
            "append",
            vec![v(
                "Чтобы запустить следующие шаги, выбери «Возобновить» в карточке поручения.",
            )],
        )?;
    }
    Ok(Flow::Return(v("\n").m("join", vec![s.get("lines")?])?))
}

fn handle_active_robot(s: Scope) -> Body {
    return Ok(Flow::Return({
        let value = v(s.get("_ROBOT")?.has(s.get("step")?.at(v("kind"))?)?);
        if !value.truth()? {
            value
        } else {
            v(
                tuple(vec![v("running"), v("waiting"), v("failed"), v("unknown")])?
                    .has(s.get("step")?.at(v("status"))?)?,
            )
        }
    }));
    Ok(Flow::Next)
}

// Answer from the scheduler's stored evidence, or defer to the ordinary router.
fn handle_report(s: Scope) -> Body {
    s.set("query", s.get("_query")?.call(vec![s.get("text")?])?)?;

    // The existing voice handler also establishes focus for a follow-up
    // such as «коридор пропусти». Leave it in control of that conversation.
    if (s.get("query")?.is(none())
        || (s.get("spoken")?.truth()? && op("eq", vec![s.get("query")?, v("guests")])?.truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    s.set("store", s.get("assistant")?.attr("store")?)?;

    {
        let [part0, part1] = s
            .get("store")?
            .m("household", vec![s.get("device")?])?
            .unpack()?;
        s.set("home", part0)?;
        s.set("shared", part1)?;
    }
    if (!(s.get("shared")?.truth()?)
        || !(s.get("home")?.truth()?)
        || op("eq", vec![s.get("home")?, v("unknown")])?.truth()?
        || s.get("home")?.m("startswith", vec![v("acc:")])?.truth()?)
    {
        return Ok(Flow::Return({
            if op("eq", vec![s.get("query")?, v("vacuum")])?.truth()? {
                none()
            } else {
                v("Не могу однозначно определить колонку для общих поручений.")
            }
        }));
    }
    s.set("target", none())?;

    if tuple(vec![v("сегодня"), v("завтра")])?.has(s.get("query")?)? {
        s.set(
            "zone",
            s.get("ZoneInfo")?
                .call(vec![s.get("assistant")?.attr("tz")?])?,
        )?;

        s.set(
            "target",
            op(
                "add",
                vec![
                    s.get("datetime")?
                        .m(
                            "fromtimestamp",
                            vec![s.get("time")?.m("time", vec![])?, s.get("zone")?],
                        )?
                        .m("date", vec![])?,
                    s.get("timedelta")?.kw(
                        vec![],
                        vec![(
                            "days",
                            s.get("int")?
                                .call(vec![op("eq", vec![s.get("query")?, v("завтра")])?])?,
                        )],
                    )?,
                ],
            )?,
        )?;
    }
    s.set("selected", list(vec![])?)?;

    for item in s
        .get("_tasks")?
        .call(vec![s.get("store")?, s.get("home")?])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("steps", part0)?;
            s.set("pending", part1)?;
        }
        s.set("plan", s.get("steps")?.at(v(0i64))?)?;

        if (s.get("target")?.truth()?
            && op(
                "ne",
                vec![
                    s.get("datetime")?
                        .m(
                            "fromtimestamp",
                            vec![s.get("plan")?.at(v("due"))?, s.get("zone")?],
                        )?
                        .m("date", vec![])?,
                    s.get("target")?,
                ],
            )?
            .truth()?)
        {
            continue;
        }
        if (op("eq", vec![s.get("query")?, v("guests")])?.truth()?
            && op(
                "ne",
                vec![s.get("plan")?.at(v("label"))?, v("К приходу гостей")],
            )?
            .truth()?)
        {
            continue;
        }
        if (op("eq", vec![s.get("query")?, v("attention")])?.truth()?
            && op("ne", vec![s.get("plan")?.at(v("state"))?, v("failed")])?.truth()?
            && !(s
                .get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("pending")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("s", item?)?;
                            io.emit(v(s.get("_ERROR")?.has(s.get("s")?.at(v("status"))?)?))
                                .await?;
                        }
                        Ok(Flow::Next)
                    })?;
                    s_gen.call(vec![job])?
                }])?
                .truth()?))
        {
            continue;
        }
        if op("eq", vec![s.get("query")?, v("vacuum")])?.truth()? {
            // A future room or a reminder after a completed room is not a
            // report about what the robot is doing right now.
            if !(s
                .get("any")?
                .call(vec![{
                    let s_gen = s.get("_rust_iter")?;
                    let source = s.get("pending")?;
                    let s = s.child()?;
                    let io = Events::default();
                    let job = task(io.clone(), async move {
                        for item in source.items()? {
                            s.set("s", item?)?;
                            io.emit(s.get("_active_robot")?.call(vec![s.get("s")?])?)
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
        }
        let _ = s.get("selected")?.m(
            "append",
            vec![tuple(vec![s.get("steps")?, s.get("pending")?])?],
        )?;
    }
    if !(s.get("selected")?.truth()?) {
        if op("eq", vec![s.get("query")?, v("vacuum")])?.truth()? {
            return Ok(Flow::Return(none()));
        }
        if op("eq", vec![s.get("query")?, v("guests")])?.truth()? {
            return Ok(Flow::Return(v(
                "Активных общих поручений к приходу гостей нет.",
            )));
        }
        if op("eq", vec![s.get("query")?, v("attention")])?.truth()? {
            return Ok(Flow::Return(v(
                "Среди активных поручений нет шагов, требующих проверки.",
            )));
        }
        if s.get("target")?.truth()? {
            return Ok(Flow::Return(combine(vec![
                v("Активных общих поручений на "),
                format_field(s.get("query")?, "", v(""))?,
                v(" нет."),
            ])?));
        }
        return Ok(Flow::Return(v("Активных общих поручений нет.")));
    }
    if (op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("selected")?])?, v(1i64)],
    )?
    .truth()?
        && tuple(vec![v("count"), v("why"), v("vacuum")])?.has(s.get("query")?)?)
    {
        return Ok(Flow::Return(v(
            "Подходят несколько поручений. Выбери нужное в разделе «Поручения».",
        )));
    }
    if (s.get("spoken")?.truth()?
        && op(
            "gt",
            vec![s.get("len")?.call(vec![s.get("selected")?])?, v(1i64)],
        )?
        .truth()?)
    {
        s.set("n", s.get("len")?.call(vec![s.get("selected")?])?)?;

        if op("ge", vec![s.get("n")?, v(100i64)])?.truth()? {
            return Ok(Flow::Return(v(
                "Поручений много. Открой раздел «Поручения» для подробностей.",
            )));
        }
        s.set("count", s.get("_number")?.call(vec![s.get("n")?])?)?;

        if (op("eq", vec![op("mod", vec![s.get("n")?, v(10i64)])?, v(1i64)])?.truth()?
            && op(
                "ne",
                vec![op("mod", vec![s.get("n")?, v(100i64)])?, v(11i64)],
            )?
            .truth()?)
        {
            s.set(
                "count",
                op(
                    "add",
                    vec![
                        s.get("count")?.m("removesuffix", vec![v("один")])?,
                        v("одно"),
                    ],
                )?,
            )?;
        }
        s.set(
            "summary",
            combine(vec![
                format_field(s.get("count")?.m("capitalize", vec![])?, "", v(""))?,
                v(" "),
                format_field(
                    s.get("_plural")?.call(vec![
                        s.get("n")?,
                        v("поручение"),
                        v("поручения"),
                        v("поручений"),
                    ])?,
                    "",
                    v(""),
                )?,
                v("."),
            ])?,
        )?;

        if (op("eq", vec![s.get("n")?, v(2i64)])?.truth()?
            && op("ne", vec![s.get("query")?, v("attention")])?.truth()?)
        {
            return Ok(Flow::Return(op(
                "add",
                vec![
                    op("add", vec![s.get("summary")?, v(" ")])?,
                    v(" ").m(
                        "join",
                        vec![{
                            let s_gen = s.get("_rust_iter")?;
                            let source = s.get("selected")?;
                            let s = s.child()?;
                            let io = Events::default();
                            let job = task(io.clone(), async move {
                                for item in source.items()? {
                                    {
                                        let [part0, part1] = item?.unpack()?;
                                        s.set("_", part0)?;
                                        s.set("pending", part1)?;
                                    }
                                    io.emit(combine(vec![
                                        format_field(
                                            s.get("_name")?.call(vec![
                                                s.get("pending")?.at(v(0i64))?,
                                                v(true),
                                            ])?,
                                            "",
                                            v(""),
                                        )?,
                                        v(" — "),
                                        format_field(
                                            s.get("_state")?
                                                .call(vec![s.get("pending")?.at(v(0i64))?])?,
                                            "",
                                            v(""),
                                        )?,
                                        v("."),
                                    ])?)
                                    .await?;
                                }
                                Ok(Flow::Next)
                            })?;
                            s_gen.call(vec![job])?
                        }],
                    )?,
                ],
            )?));
        }
        return Ok(Flow::Return(op(
            "add",
            vec![s.get("summary")?, v(" Подробности в разделе «Поручения».")],
        )?));
    }
    return Ok(Flow::Return(v("\n\n").m(
        "join",
        vec![{
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("selected")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    {
                        let [part0, part1] = item?.unpack()?;
                        s.set("steps", part0)?;
                        s.set("pending", part1)?;
                    }
                    io.emit(s.get("_summary")?.call(vec![
                        s.get("steps")?,
                        s.get("pending")?,
                        s.get("query")?,
                        s.get("assistant")?.attr("tz")?,
                        s.get("spoken")?,
                    ])?)
                    .await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        }],
    )?));
    Ok(Flow::Next)
}
