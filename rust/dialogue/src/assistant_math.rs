use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "assistant_math.unit_callback" => finish(handle_unit_callback(s)),
        "assistant_math.unit" => finish(handle_unit(s)),
        "assistant_math.show" => finish(handle_show(s)),
        "assistant_math.numeric" => finish(handle_numeric(s)),
        "assistant_math._calculate" => finish(handle_calculate(s)),
        "assistant_math.calculate" => finish(handle_calculate_inner(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_unit_callback(s: Scope) -> Body {
    return Ok(Flow::Return(op(
        "neg",
        vec![s.get("len")?.call(vec![s.get("p")?.at(v(0i64))?])?],
    )?));
    Ok(Flow::Next)
}

fn handle_unit(s: Scope) -> Body {
    if s.get("UNITS")?.has(s.get("s")?)? {
        return Ok(Flow::Return(s.get("UNITS")?.at(s.get("s")?)?));
    }
    return Ok(Flow::Return(s.get("next")?.call(vec![
        {
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("sorted")?.kw(
                vec![s.get("UNITS")?.m("items", vec![])?],
                vec![(
                    "key",
                    s.get("_make_unit_callback")?.call(vec![s.captures()?])?,
                )],
            )?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    {
                        let [part0, part1] = item?.unpack()?;
                        s.set("k", part0)?;
                        s.set("v", part1)?;
                    }
                    if !(op("gt", vec![s.get("len")?.call(vec![s.get("k")?])?, v(2i64)])?
                        .truth()?
                        && s.get("s")?.m("startswith", vec![s.get("k")?])?.truth()?)
                    {
                        continue;
                    }
                    io.emit(s.get("v")?).await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        },
        none(),
    ])?));
    Ok(Flow::Next)
}

fn handle_show(s: Scope) -> Body {
    if (!(s
        .get("math")?
        .m("isfinite", vec![s.get("value")?])?
        .truth()?)
        || op(
            "gt",
            vec![
                s.get("abs")?.call(vec![s.get("value")?])?,
                v(1000000000000000.0f64),
            ],
        )?
        .truth()?)
    {
        return Err(error(
            s.get("ValueError")?.call(vec![v("number out of range")])?,
        ));
    }
    return Ok(Flow::Return(
        {
            if op("ne", vec![s.get("value")?, v(0i64)])?.truth()? {
                combine(vec![format_field(
                    s.get("value")?,
                    "",
                    combine(vec![v(".8f")])?,
                )?])?
                .m("rstrip", vec![v("0")])?
                .m("rstrip", vec![v(".")])?
            } else {
                v("0")
            }
        }
        .m("replace", vec![v("."), v(",")])?,
    ));
    Ok(Flow::Next)
}

fn handle_numeric(s: Scope) -> Body {
    if (s
        .get("isinstance")?
        .call(vec![s.get("node")?, s.get("ast")?.attr("Constant")?])?
        .truth()?
        && tuple(vec![s.get("float")?, s.get("int")?])?
            .has(s.get("type")?.call(vec![s.get("node")?.attr("value")?])?)?)
    {
        if op(
            "gt",
            vec![
                s.get("abs")?.call(vec![s.get("node")?.attr("value")?])?,
                v(1000000000000.0f64),
            ],
        )?
        .truth()?
        {
            return Err(error(s.get("ValueError")?.call(vec![v("large number")])?));
        }
        return Ok(Flow::Return(s.get("node")?.attr("value")?));
    }
    if (s
        .get("isinstance")?
        .call(vec![s.get("node")?, s.get("ast")?.attr("UnaryOp")?])?
        .truth()?
        && s.get("isinstance")?
            .call(vec![
                s.get("node")?.attr("op")?,
                tuple(vec![
                    s.get("ast")?.attr("UAdd")?,
                    s.get("ast")?.attr("USub")?,
                ])?,
            ])?
            .truth()?)
    {
        return Ok(Flow::Return(op(
            "mul",
            vec![
                {
                    if s.get("isinstance")?
                        .call(vec![
                            s.get("node")?.attr("op")?,
                            s.get("ast")?.attr("USub")?,
                        ])?
                        .truth()?
                    {
                        op("neg", vec![v(1i64)])?
                    } else {
                        v(1i64)
                    }
                },
                s.get("numeric")?
                    .call(vec![s.get("node")?.attr("operand")?])?,
            ],
        )?));
    }
    if (s
        .get("isinstance")?
        .call(vec![s.get("node")?, s.get("ast")?.attr("BinOp")?])?
        .truth()?
        && s.get("OPS")?
            .has(s.get("type")?.call(vec![s.get("node")?.attr("op")?])?)?)
    {
        {
            let [part0, part1] = tuple(vec![
                s.get("numeric")?.call(vec![s.get("node")?.attr("left")?])?,
                s.get("numeric")?
                    .call(vec![s.get("node")?.attr("right")?])?,
            ])?
            .unpack()?;
            s.set("left", part0)?;
            s.set("right", part1)?;
        }
        if (s
            .get("isinstance")?
            .call(vec![s.get("node")?.attr("op")?, s.get("ast")?.attr("Pow")?])?
            .truth()?
            && (op(
                "gt",
                vec![s.get("abs")?.call(vec![s.get("right")?])?, v(12i64)],
            )?
            .truth()?
                || op(
                    "gt",
                    vec![s.get("abs")?.call(vec![s.get("left")?])?, v(1000000.0f64)],
                )?
                .truth()?))
        {
            return Err(error(s.get("ValueError")?.call(vec![v("large exponent")])?));
        }
        s.set(
            "value",
            s.get("OPS")?
                .at(s.get("type")?.call(vec![s.get("node")?.attr("op")?])?)?
                .call(vec![s.get("left")?, s.get("right")?])?,
        )?;

        if (!(s
            .get("isinstance")?
            .call(vec![
                s.get("value")?,
                tuple(vec![s.get("int")?, s.get("float")?])?,
            ])?
            .truth()?)
            || op(
                "gt",
                vec![
                    s.get("abs")?.call(vec![s.get("value")?])?,
                    v(1000000000000000.0f64),
                ],
            )?
            .truth()?)
        {
            return Err(error(s.get("ValueError")?.call(vec![v("large result")])?));
        }
        return Ok(Flow::Return(s.get("value")?));
    }
    return Err(error(
        s.get("ValueError")?
            .call(vec![v("unsupported expression")])?,
    ));
    Ok(Flow::Next)
}

fn handle_calculate(s: Scope) -> Body {
    for item in tuple(vec![
        tuple(vec![v("двухсот"), v("двести")])?,
        tuple(vec![v("трехсот"), v("триста")])?,
        tuple(vec![v("четырехсот"), v("четыреста")])?,
        tuple(vec![v("пятисот"), v("пятьсот")])?,
        tuple(vec![v("ста"), v("сто")])?,
        tuple(vec![v("десяти"), v("десять")])?,
        tuple(vec![v("двадцати"), v("двадцать")])?,
        tuple(vec![v("пяти"), v("пять")])?,
    ])?
    .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("form", part0)?;
            s.set("number", part1)?;
        }
        s.set(
            "text",
            s.get("re")?.m(
                "sub",
                vec![
                    op(
                        "add",
                        vec![op("add", vec![v("\\b"), s.get("form")?])?, v("\\b")],
                    )?,
                    s.get("number")?,
                    s.get("text")?,
                ],
            )?,
        )?;
    }
    s.set(
        "t",
        s.get("spoken_numbers")?
            .call(vec![s.get("text")?])?
            .m("replace", vec![v(","), v(".")])?,
    )?;

    s.set("root", s.get("re")?.m("fullmatch",vec![v("(?:сколько будет |чему равен |посчитай |вычисли )?(?:квадратный )?корень из (минус )?(\\d+(?:\\.\\d+)?)"),s.get("t")?])?)?;

    if s.get("root")?.truth()? {
        s.set(
            "value",
            op(
                "mul",
                vec![s.get("float")?.call(vec![s.get("root")?.at(v(2i64))?])?, {
                    if s.get("root")?.at(v(1i64))?.truth()? {
                        op("neg", vec![v(1i64)])?
                    } else {
                        v(1i64)
                    }
                }],
            )?,
        )?;

        if op("lt", vec![s.get("value")?, v(0i64)])?.truth()? {
            return Ok(Flow::Return(v(
                "Корень из отрицательного числа не извлекается.",
            )));
        }
        return Ok(Flow::Return(op(
            "add",
            vec![
                s.get("show")?
                    .call(vec![s.get("math")?.m("sqrt", vec![s.get("value")?])?])?,
                v("."),
            ],
        )?));
    }
    s.set("percent", s.get("re")?.m("fullmatch",vec![v("(?:сколько (?:будет|составляет) |посчитай |вычисли )?(\\d+(?:\\.\\d+)?) процент\\w* от (\\d+(?:\\.\\d+)?)"),s.get("t")?])?)?;

    if s.get("percent")?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                s.get("show")?.call(vec![op(
                    "truediv",
                    vec![
                        op(
                            "mul",
                            vec![
                                s.get("float")?.call(vec![s.get("percent")?.at(v(1i64))?])?,
                                s.get("float")?.call(vec![s.get("percent")?.at(v(2i64))?])?,
                            ],
                        )?,
                        v(100i64),
                    ],
                )?])?,
                v("."),
            ],
        )?));
    }
    s.set("discount", s.get("re")?.m("fullmatch",vec![v("(?:сколько будет |посчитай )?(\\d+(?:\\.\\d+)?) (плюс|минус) (\\d+(?:\\.\\d+)?) процент\\w*"),s.get("t")?])?)?;

    if s.get("discount")?.truth()? {
        return Ok(Flow::Return(op(
            "add",
            vec![
                s.get("show")?.call(vec![op(
                    "mul",
                    vec![
                        s.get("float")?
                            .call(vec![s.get("discount")?.at(v(1i64))?])?,
                        op(
                            "add",
                            vec![
                                v(1i64),
                                op(
                                    "truediv",
                                    vec![
                                        op(
                                            "mul",
                                            vec![
                                                {
                                                    if op(
                                                        "eq",
                                                        vec![
                                                            s.get("discount")?.at(v(2i64))?,
                                                            v("плюс"),
                                                        ],
                                                    )?
                                                    .truth()?
                                                    {
                                                        v(1i64)
                                                    } else {
                                                        op("neg", vec![v(1i64)])?
                                                    }
                                                },
                                                s.get("float")?
                                                    .call(vec![s.get("discount")?.at(v(3i64))?])?,
                                            ],
                                        )?,
                                        v(100i64),
                                    ],
                                )?,
                            ],
                        )?,
                    ],
                )?])?,
                v("."),
            ],
        )?));
    }
    s.set(
        "conversion",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("(?:переведи |сколько (?:будет )?)?(\\d+(?:\\.\\d+)?) ([а-яa-z]+) в ([а-яa-z]+)"),
                s.get("t")?,
            ],
        )?,
    )?;

    if s.get("conversion")?.truth()? {
        {
            let [part0, part1] = tuple(vec![
                s.get("unit")?
                    .call(vec![s.get("conversion")?.at(v(2i64))?])?,
                s.get("unit")?
                    .call(vec![s.get("conversion")?.at(v(3i64))?])?,
            ])?
            .unpack()?;
            s.set("a", part0)?;
            s.set("b", part1)?;
        }
        if (s.get("a")?.truth()? && s.get("b")?.truth()?) {
            if op(
                "ne",
                vec![s.get("a")?.at(v(0i64))?, s.get("b")?.at(v(0i64))?],
            )?
            .truth()?
            {
                return Ok(Flow::Return(v("Эти единицы измеряют разные величины.")));
            }
            s.set(
                "value",
                op(
                    "truediv",
                    vec![
                        op(
                            "mul",
                            vec![
                                s.get("float")?
                                    .call(vec![s.get("conversion")?.at(v(1i64))?])?,
                                s.get("a")?.at(v(1i64))?,
                            ],
                        )?,
                        s.get("b")?.at(v(1i64))?,
                    ],
                )?,
            )?;

            s.set("forms", s.get("_FORMS")?.m("get", vec![s.get("b")?])?)?;

            s.set("label", {
                if (s.get("forms")?.truth()? && s.get("value")?.m("is_integer", vec![])?.truth()?) {
                    s.get("_plural")?.call({
                        let mut args = Vec::new();
                        args.push(
                            s.get("abs")?
                                .call(vec![s.get("int")?.call(vec![s.get("value")?])?])?,
                        );
                        for item in s.get("forms")?.items()? {
                            args.push(item?);
                        }
                        args
                    })?
                } else {
                    {
                        if s.get("forms")?.truth()? {
                            s.get("forms")?.at(v(1i64))?
                        } else {
                            s.get("conversion")?.at(v(3i64))?
                        }
                    }
                }
            })?;

            return Ok(Flow::Return(op(
                "add",
                vec![
                    op(
                        "add",
                        vec![
                            op(
                                "add",
                                vec![s.get("show")?.call(vec![s.get("value")?])?, v(" ")],
                            )?,
                            s.get("label")?,
                        ],
                    )?,
                    v("."),
                ],
            )?));
        }
    }
    // Не перехватываем «включи ...» и вопросы географии.
    s.set(
        "per_unit",
        s.get("re")?.m(
            "fullmatch",
            vec![
                v("сколько (?:же )?([а-яa-z]+) (?:в|во) (?:одном |одной |1 )?([а-яa-z]+)"),
                s.get("t")?,
            ],
        )?,
    )?;

    if s.get("per_unit")?.truth()? {
        {
            let [part0, part1] = tuple(vec![
                s.get("unit")?.call(vec![s.get("per_unit")?.at(v(1i64))?])?,
                s.get("unit")?.call(vec![s.get("per_unit")?.at(v(2i64))?])?,
            ])?
            .unpack()?;
            s.set("a", part0)?;
            s.set("b", part1)?;
        }
        if (s.get("a")?.truth()?
            && s.get("b")?.truth()?
            && op(
                "eq",
                vec![s.get("a")?.at(v(0i64))?, s.get("b")?.at(v(0i64))?],
            )?
            .truth()?
            && op("gt", vec![s.get("a")?.at(v(1i64))?, v(0i64)])?.truth()?)
        {
            s.set(
                "value",
                op(
                    "truediv",
                    vec![s.get("b")?.at(v(1i64))?, s.get("a")?.at(v(1i64))?],
                )?,
            )?;

            s.set("forms", s.get("_FORMS")?.m("get", vec![s.get("a")?])?)?;

            if op(
                "lt",
                vec![
                    s.get("abs")?.call(vec![op(
                        "sub",
                        vec![
                            s.get("value")?,
                            s.get("round")?.call(vec![s.get("value")?])?,
                        ],
                    )?])?,
                    v(1e-09f64),
                ],
            )?
            .truth()?
            {
                s.set("label", {
                    if s.get("forms")?.truth()? {
                        s.get("_plural")?.call({
                            let mut args = Vec::new();
                            args.push(
                                s.get("int")?
                                    .call(vec![s.get("round")?.call(vec![s.get("value")?])?])?,
                            );
                            for item in s.get("forms")?.items()? {
                                args.push(item?);
                            }
                            args
                        })?
                    } else {
                        s.get("per_unit")?.at(v(1i64))?
                    }
                })?;

                return Ok(Flow::Return(combine(vec![
                    v("В "),
                    format_field(s.get("per_unit")?.at(v(2i64))?, "", v(""))?,
                    v(" — "),
                    format_field(
                        s.get("show")?
                            .call(vec![s.get("round")?.call(vec![s.get("value")?])?])?,
                        "",
                        v(""),
                    )?,
                    v(" "),
                    format_field(s.get("label")?, "", v(""))?,
                    v("."),
                ])?));
            }
            return Ok(Flow::Return(combine(vec![
                v("В "),
                format_field(s.get("per_unit")?.at(v(2i64))?, "", v(""))?,
                v(" — "),
                format_field(
                    s.get("show")?
                        .call(vec![s.get("round")?.call(vec![s.get("value")?, v(4i64)])?])?,
                    "",
                    v(""),
                )?,
                v(" "),
                format_field(
                    {
                        if s.get("forms")?.truth()? {
                            s.get("forms")?.at(v(1i64))?
                        } else {
                            s.get("per_unit")?.at(v(1i64))?
                        }
                    },
                    "",
                    v(""),
                )?,
                v("."),
            ])?));
        }
    }
    s.set(
        "explicit",
        s.get("re")?.m(
            "match",
            vec![
                v("(?:посчитай|вычисли|сколько будет|чему равно)\\s+"),
                s.get("t")?,
            ],
        )?,
    )?;

    s.set("expression", {
        if s.get("explicit")?.truth()? {
            s.get("t")?
                .at(slice(s.get("explicit")?.m("end", vec![])?, none(), none())?)?
        } else {
            s.get("t")?
        }
    })?;

    s.set(
        "expression",
        s.get("expression")?
            .m("replace", vec![v("в квадрате"), v("**2")])?
            .m("replace", vec![v("в кубе"), v("**3")])?,
    )?;

    s.set(
        "expression",
        s.get("re")?.m(
            "sub",
            vec![
                v("\\bв (\\d+(?:\\.\\d+)?) степени\\b"),
                v("** \\1"),
                s.get("expression")?,
            ],
        )?,
    )?;

    for item in tuple(vec![
        tuple(vec![
            v("умножить на|умножь на|умножить|помножить на"),
            v("*"),
        ])?,
        tuple(vec![
            v("разделить на|поделить на|раздели на|делить на"),
            v("/"),
        ])?,
        tuple(vec![v("в степени"), v("**")])?,
        tuple(vec![v("плюс"), v("+")])?,
        tuple(vec![v("минус"), v("-")])?,
    ])?
    .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("words", part0)?;
            s.set("symbol", part1)?;
        }
        s.set(
            "expression",
            s.get("re")?.m(
                "sub",
                vec![
                    op(
                        "add",
                        vec![op("add", vec![v("\\b(?:"), s.get("words")?])?, v(")\\b")],
                    )?,
                    s.get("symbol")?,
                    s.get("expression")?,
                ],
            )?,
        )?;
    }
    if (!(s
        .get("re")?
        .m(
            "fullmatch",
            vec![v("[\\d.\\s()+*/%\\-]+"), s.get("expression")?],
        )?
        .truth()?)
        || !(s
            .get("re")?
            .m("search", vec![v("[+*/%\\-]"), s.get("expression")?])?
            .truth()?))
    {
        return Ok(Flow::Return(none()));
    }
    if op(
        "gt",
        vec![s.get("len")?.call(vec![s.get("expression")?])?, v(250i64)],
    )?
    .truth()?
    {
        return Ok(Flow::Return(v("Слишком длинное выражение.")));
    }
    match (match (|| -> Body {
        s.set(
            "tree",
            s.get("ast")?.attr("parse")?.kw(
                vec![s.get("expression")?.m("strip", vec![])?],
                vec![("mode", v("eval"))],
            )?,
        )?;

        if op(
            "gt",
            vec![
                s.get("len")?.call(vec![
                    s.get("list")?
                        .call(vec![s.get("ast")?.m("walk", vec![s.get("tree")?])?])?,
                ])?,
                v(80i64),
            ],
        )?
        .truth()?
        {
            return Err(error(
                s.get("ValueError")?.call(vec![v("complex expression")])?,
            ));
        }
        return Ok(Flow::Return(op(
            "add",
            vec![
                s.get("show")?.call(vec![
                    s.get("numeric")?.call(vec![s.get("tree")?.attr("body")?])?,
                ])?,
                v("."),
            ],
        )?));
        Ok(Flow::Next)
    })() {
        Err(failure) if matches(&failure, s.get("ZeroDivisionError")?) => {
            (|| -> Body { Ok(Flow::Return(v("На ноль делить нельзя."))) })()
        }
        Err(failure)
            if matches(
                &failure,
                tuple(vec![
                    s.get("ValueError")?,
                    s.get("SyntaxError")?,
                    s.get("OverflowError")?,
                ])?,
            ) =>
        {
            (|| -> Body {
                return Ok(Flow::Return(v(
                    "Не удалось безопасно посчитать это выражение. Уточни числа и действие.",
                )));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}

fn handle_calculate_inner(s: Scope) -> Body {
    match (match (|| -> Body {
        return Ok(Flow::Return(
            s.get("_calculate")?.call(vec![s.get("text")?])?,
        ));
        Ok(Flow::Next)
    })() {
        Err(failure)
            if matches(
                &failure,
                tuple(vec![s.get("ValueError")?, s.get("OverflowError")?])?,
            ) =>
        {
            (|| -> Body {
                return Ok(Flow::Return(v(
                    "Число слишком большое для этого вычисления.",
                )));
                Ok(Flow::Next)
            })()
        }
        value => value,
    })? {
        Flow::Next => {}
        other => return Ok(other),
    }
    Ok(Flow::Next)
}
