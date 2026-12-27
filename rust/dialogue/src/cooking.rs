use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "cooking.handle" => task(io.clone(), handle_handle(s, io)),
        _ => Err(unknown(name)),
    }
}

async fn handle_handle(s: Scope, io: Events) -> Body {
    s.set("Reply", s.import("assistant", 1, "Reply")?)?;
    s.set(
        "state",
        s.get("assistant")?
            .attr("store")?
            .m("setting", vec![s.get("device")?, v("recipe"), none()])?,
    )?;

    if tuple(vec![v("закончи готовку"), v("выйди из режима готовки")])?.has(s.get("text")?)?
    {
        let _ = s
            .get("assistant")?
            .attr("store")?
            .m("set_setting", vec![s.get("device")?, v("recipe"), none()])?;
        return Ok(Flow::Return(s.get("Reply")?.call(vec![v(
            "Режим готовки завершён. Поставленные таймеры продолжают работать.",
        )])?));
    }
    if s.get("state")?.truth()? {
        if tuple(vec![
            v("следующий шаг"),
            v("дальше по рецепту"),
            v("предыдущий шаг"),
            v("повтори шаг"),
            v("какой сейчас шаг"),
        ])?
        .has(s.get("text")?)?
        {
            s.set("delta", {
                if tuple(vec![v("следующий шаг"), v("дальше по рецепту")])?.has(s.get("text")?)?
                {
                    v(1i64)
                } else {
                    {
                        if op("eq", vec![s.get("text")?, v("предыдущий шаг")])?.truth()?
                        {
                            op("neg", vec![v(1i64)])?
                        } else {
                            v(0i64)
                        }
                    }
                }
            })?;

            s.set(
                "step",
                s.get("max")?.call(vec![
                    v(0i64),
                    op("add", vec![s.get("state")?.at(v("step"))?, s.get("delta")?])?,
                ])?,
            )?;

            if op(
                "ge",
                vec![
                    s.get("step")?,
                    s.get("len")?.call(vec![s.get("state")?.at(v("steps"))?])?,
                ],
            )?
            .truth()?
            {
                return Ok(Flow::Return(
                    s.get("Reply")?
                        .call(vec![v("Это был последний шаг. Приятного аппетита!")])?,
                ));
            }
            {
                let value = s.get("step")?;
                s.get("state")?.put(v("step"), value)?;
            }
            let _ = s.get("assistant")?.attr("store")?.m(
                "set_setting",
                vec![s.get("device")?, v("recipe"), s.get("state")?],
            )?;
            return Ok(Flow::Return(s.get("Reply")?.call(vec![
                op(
                    "add",
                    vec![
                        combine(vec![
                            v("Шаг "),
                            format_field(op("add", vec![s.get("step")?, v(1i64)])?, "", v(""))?,
                            v(". "),
                        ])?,
                        s.get("state")?.at(v("steps"))?.at(s.get("step")?)?,
                    ],
                )?,
                v(true),
            ])?));
        }
        if tuple(vec![
            v("какие ингредиенты"),
            v("что нужно для рецепта"),
            v("прочитай ингредиенты"),
        ])?
        .has(s.get("text")?)?
        {
            return Ok(Flow::Return(
                s.get("Reply")?
                    .call(vec![s.get("state")?.at(v("ingredients"))?, v(true)])?,
            ));
        }
    }
    s.set(
        "m",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:давай приготовим|помоги приготовить|как приготовить|рецепт|готовим) (.+)"),
                s.get("text")?,
            ],
        )?,
    )?;

    if !(s.get("m")?.truth()?) {
        return Ok(Flow::Return(none()));
    }
    s.set(
        "n",
        s.get("spoken_numbers")?
            .call(vec![s.get("m")?.at(v(1i64))?])?,
    )?;

    s.set(
        "servings",
        s.get("re")?
            .m("search", vec![v("на (\\d+) порци\\w*"), s.get("n")?])?,
    )?;

    s.set("count", {
        if s.get("servings")?.truth()? {
            s.get("int")?.call(vec![s.get("servings")?.at(v(1i64))?])?
        } else {
            none()
        }
    })?;

    if (!s.get("count")?.is(none())
        && !({
            let left = v(1i64);
            let right = s.get("count")?;
            if op("le", vec![left.clone(), right.clone()])?.truth()? {
                let left = right;
                let right = v(30i64);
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
        return Ok(Flow::Return(
            s.get("Reply")?
                .call(vec![v("Укажи от одной до тридцати порций.")])?,
        ));
    }
    s.set(
        "title",
        s.get("re")?
            .m("sub", vec![v("на \\d+ порци\\w*"), v(""), s.get("n")?])?
            .m("strip", vec![])?,
    )?;

    s.set(
        "title",
        dict(vec![
            (v("гречку"), v("гречка")),
            (v("овсянку"), v("овсянка")),
            (v("омлета"), v("омлет")),
            (v("гречки"), v("гречка")),
            (v("риса"), v("рис")),
            (v("блинов"), v("блины")),
            (v("овсянки"), v("овсянка")),
            (v("макарон"), v("макароны")),
        ])?
        .m("get", vec![s.get("title")?, s.get("title")?])?,
    )?;

    s.set("recipe", s.get("RECIPES")?.m("get", vec![s.get("title")?])?)?;

    if !(s.get("recipe")?.truth()?) {
        match (match async{s.set("messages", list(vec![dict(vec![(v("role"),v("system")),(v("content"),v("Дай простой домашний рецепт. Верни только JSON: {\"servings\":2,\"ingredients\":[[100,\"граммов продукта\"]],\"steps\":[\"шаг\"]}. Не более 10 ингредиентов и 7 коротких шагов. Каждое количество числовое. Никаких действий с устройствами. Указывай приготовление до готовности."))])?,dict(vec![(v("role"),v("user")),(v("content"),s.get("title")?.at(slice(none(),v(200i64),none())?)?)])?])?)?;

s.set("chunks", list(vec![])?)?;

s.set("tokens", s.get("assistant")?.attr("svc")?.attr("dialog")?.attr("_tokens")?.kw(vec![s.get("messages")?],vec![("fallback",s.get("bool")?.call(vec![{
let value=s.get("assistant")?.attr("svc")?.attr("cfg")?.attr("llm")?.attr("fallback_base_url")?;if !value.truth()? {value} else { op("lt",vec![s.get("time")?.m("monotonic",vec![])?,s.get("assistant")?.attr("svc")?.attr("dialog")?.attr("_primary_retry_at")?])? }
}])?),("max_tokens",v(900i64)),("json_mode",v(true))])?)?;

match ({
let pending:Body=async{{
let manager=s.get("asyncio")?.m("timeout",vec![v(25i64)])?;let entered=io.wait(manager.m("__aenter__",vec![])?).await?;let pending:Body=async{let stream=builtin("aiter")?.call(vec![s.get("tokens")?])?;while let Some(item)=stream.next_async(&io).await?{
s.set("chunk", item)?;
let _ = s.get("chunks")?.m("append",vec![s.get("chunk")?])?;
if op("gt",vec![s.get("sum")?.call(vec![s.get("map")?.call(vec![s.get("len")?,s.get("chunks")?])?])?,v(6000i64)])?.truth()?{
return Err(error(s.get("ValueError")?.call(vec![v("recipe too long")])?));

}

}
Ok::<Flow,PyErr>(Flow::Next)}.await;let suppress=io.wait(manager.m("__aexit__",exit_args(&pending))?).await?;if pending.is_ok() || !suppress.truth()?{match pending? {Flow::Next=>{},other=>return Ok(other),}}
}
Ok::<Flow,PyErr>(Flow::Next)}.await;match async{let _ = io.wait(s.get("tokens")?.m("aclose",vec![])?).await?;
Ok::<Flow,PyErr>(Flow::Next)}.await? {Flow::Next=>{},other=>return Ok(other),}pending
})? {Flow::Next=>{},other=>return Ok(other),}
s.set("raw", s.get("re")?.attr("sub")?.kw(vec![v("<think>.*?</think>"),v(""),v("").m("join",vec![s.get("chunks")?])?],vec![("flags",s.get("re")?.attr("S")?)])?)?;

s.set("recipe", s.get("json")?.m("loads",vec![s.get("raw")?.at(slice(s.get("raw")?.m("index",vec![v("{")])?,op("add",vec![s.get("raw")?.m("rindex",vec![v("}")])?,v(1i64)])?,none())?)?])?)?;

if !(({
let left=v(1i64);let right=s.get("recipe")?.at(v("servings"))?;if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=v(30i64);if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
}.truth()? && {
let left=v(1i64);let right=s.get("len")?.call(vec![s.get("recipe")?.at(v("ingredients"))?])?;if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=v(10i64);if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
}.truth()? && {
let left=v(1i64);let right=s.get("len")?.call(vec![s.get("recipe")?.at(v("steps"))?])?;if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=v(7i64);if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
}.truth()? && s.get("all")?.call(vec![{
let s_gen=s.get("_rust_iter")?;let source=s.get("recipe")?.at(v("ingredients"))?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("x", item?)?;
io.emit({
let value=s.get("isinstance")?.call(vec![s.get("x")?,s.get("list")?])?;if !value.truth()? {value} else { {
let value=op("eq",vec![s.get("len")?.call(vec![s.get("x")?])?,v(2i64)])?;if !value.truth()? {value} else { {
let value=v(tuple(vec![s.get("float")?,s.get("int")?])?.has(s.get("type")?.call(vec![s.get("x")?.at(v(0i64))?])?)?);if !value.truth()? {value} else { {
let value={
let left=v(0i64);let right=s.get("x")?.at(v(0i64))?;if op("lt",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=v(100000i64);if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
};if !value.truth()? {value} else { {
let value=s.get("isinstance")?.call(vec![s.get("x")?.at(v(1i64))?,s.get("str")?])?;if !value.truth()? {value} else { op("lt",vec![s.get("len")?.call(vec![s.get("x")?.at(v(1i64))?])?,v(100i64)])? }
} }
} }
} }
} }
}).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}])?.truth()? && s.get("all")?.call(vec![{
let s_gen=s.get("_rust_iter")?;let source=s.get("recipe")?.at(v("steps"))?;let s=s.child()?;let io=Events::default(); let job=task(io.clone(),async move{for item in source.items()?{
s.set("s", item?)?;
io.emit({
let value=s.get("isinstance")?.call(vec![s.get("s")?,s.get("str")?])?;if !value.truth()? {value} else { {
let left=v(1i64);let right=s.get("len")?.call(vec![s.get("s")?])?;if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;let right=v(500i64);if op("le",vec![left.clone(),right.clone()])?.truth()? {let left=right;v(true)}else{v(false)}}else{v(false)}
} }
}).await?;
}Ok(Flow::Next)})?;s_gen.call(vec![job])?
}])?.truth()?)){
return Err(error(s.get("ValueError")?.call(vec![v("invalid recipe")])?));

}
Ok::<Flow,PyErr>(Flow::Next)}.await{Err(failure) if matches(&failure,s.get("Exception")?)=>{(||->Body{return Ok(Flow::Return(s.get("Reply")?.call(vec![v("Не удалось подготовить пошаговый рецепт. Могу надёжно провести по омлету, гречке, рису, блинам, овсянке и макаронам.")])?));
Ok(Flow::Next)})()},value=>value,})? {Flow::Next=>{},other=>return Ok(other),}
    }
    s.set("count", {
        let value = s.get("count")?;
        if value.truth()? {
            value
        } else {
            s.get("recipe")?.at(v("servings"))?
        }
    })?;

    s.set(
        "ingredients",
        v("; ").m(
            "join",
            vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("recipe")?.at(v("ingredients"))?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        {
                            let [part0, part1] = item?.unpack()?;
                            s.set("amount", part0)?;
                            s.set("unit", part1)?;
                        }
                        io.emit(combine(vec![
                            format_field(
                                op(
                                    "truediv",
                                    vec![
                                        op("mul", vec![s.get("amount")?, s.get("count")?])?,
                                        s.get("recipe")?.at(v("servings"))?,
                                    ],
                                )?,
                                "",
                                combine(vec![v("g")])?,
                            )?,
                            v(" "),
                            format_field(s.get("unit")?, "", v(""))?,
                        ])?)
                        .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }],
        )?,
    )?;

    s.set(
        "state",
        dict(vec![
            (v("name"), s.get("title")?),
            (v("servings"), s.get("count")?),
            (v("ingredients"), s.get("ingredients")?),
            (v("steps"), s.get("recipe")?.at(v("steps"))?),
            (v("step"), v(0i64)),
        ])?,
    )?;

    let _ = s.get("assistant")?.attr("store")?.m(
        "set_setting",
        vec![s.get("device")?, v("recipe"), s.get("state")?],
    )?;
    return Ok(Flow::Return(s.get("Reply")?.call(vec![
        combine(vec![
            v("Готовим "),
            format_field(s.get("title")?, "", v(""))?,
            v(", порций: "),
            format_field(s.get("count")?, "", v(""))?,
            v(". Нужно: "),
            format_field(s.get("ingredients")?, "", v(""))?,
            v(". Шаг первый. "),
            format_field(s.get("recipe")?.at(v("steps"))?.at(v(0i64))?, "", v(""))?,
            v(" Скажи следующий шаг, когда будешь готов."),
        ])?,
        v(true),
    ])?));
    Ok(Flow::Next)
}
