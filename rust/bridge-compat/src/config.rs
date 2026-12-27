use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    match name {
        "config.Config_data_path" => finish(handle_config_data_path(s)),
        "config.Config_resolve" => finish(handle_config_resolve(s)),
        "config._coerce" => finish(handle_coerce(s)),
        "config.load_config" => finish(handle_load_config(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_config_data_path(s: Scope) -> Body {
    s.set(
        "p",
        s.get("Path")?
            .call(vec![s.get("self")?.attr("server")?.attr("data_dir")?])?,
    )?;

    return Ok(Flow::Return({
        if s.get("p")?.m("is_absolute", vec![])?.truth()? {
            s.get("p")?
        } else {
            op("truediv", vec![s.get("ROOT")?, s.get("p")?])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_config_resolve(s: Scope) -> Body {
    s.set("p", s.get("Path")?.call(vec![s.get("path")?])?)?;

    return Ok(Flow::Return({
        if s.get("p")?.m("is_absolute", vec![])?.truth()? {
            s.get("p")?
        } else {
            op("truediv", vec![s.get("ROOT")?, s.get("p")?])?
        }
    }));
    Ok(Flow::Next)
}

fn handle_coerce(s: Scope) -> Body {
    if (s.get("typ")?.is(s.get("bool")?) || op("eq", vec![s.get("typ")?, v("bool")])?.truth()?) {
        return Ok(Flow::Return(v(tuple(vec![
            v("1"),
            v("true"),
            v("yes"),
            v("on"),
        ])?
        .has(s.get("value")?.m("strip", vec![])?.m("lower", vec![])?)?)));
    }
    if (s.get("typ")?.is(s.get("int")?) || op("eq", vec![s.get("typ")?, v("int")])?.truth()?) {
        return Ok(Flow::Return(s.get("int")?.call(vec![s.get("value")?])?));
    }
    if (s.get("typ")?.is(s.get("float")?) || op("eq", vec![s.get("typ")?, v("float")])?.truth()?) {
        return Ok(Flow::Return(s.get("float")?.call(vec![s.get("value")?])?));
    }
    if (s.get("typ")?.is(s.get("dict")?) || op("eq", vec![s.get("typ")?, v("dict")])?.truth()?) {
        s.set("json", s.import("json", 0, "")?)?;
        return Ok(Flow::Return(
            s.get("json")?.m("loads", vec![s.get("value")?])?,
        ));
    }
    Ok(Flow::Return(s.get("value")?))
}

fn handle_load_config(s: Scope) -> Body {
    s.set(
        "path",
        s.get("Path")?.call(vec![{
            let value = s.get("path")?;
            if value.truth()? {
                value
            } else {
                s.get("os")?.attr("environ")?.m(
                    "get",
                    vec![
                        v("ALICE_CONFIG"),
                        op("truediv", vec![s.get("ROOT")?, v("config.toml")])?,
                    ],
                )?
            }
        }])?,
    )?;

    s.set("raw", dict(vec![])?)?;

    if s.get("path")?.m("exists", vec![])?.truth()? {
        // utf-8-sig: Блокнот и PowerShell 5.1 пишут BOM, а tomllib его не принимает
        s.set(
            "raw",
            s.get("tomllib")?.m(
                "loads",
                vec![
                    s.get("path")?
                        .attr("read_text")?
                        .kw(vec![], vec![("encoding", v("utf-8-sig"))])?,
                ],
            )?,
        )?;
    }
    s.set("cfg", s.get("Config")?.call(vec![])?)?;

    for item in s.get("fields")?.call(vec![s.get("cfg")?])?.items()? {
        s.set("section", item?)?;
        s.set(
            "obj",
            s.get("getattr")?
                .call(vec![s.get("cfg")?, s.get("section")?.attr("name")?])?,
        )?;

        s.set(
            "values",
            s.get("raw")?
                .m("get", vec![s.get("section")?.attr("name")?, dict(vec![])?])?,
        )?;

        for item in s.get("fields")?.call(vec![s.get("obj")?])?.items()? {
            s.set("f_", item?)?;
            if s.get("values")?.has(s.get("f_")?.attr("name")?)? {
                let _ = s.get("setattr")?.call(vec![
                    s.get("obj")?,
                    s.get("f_")?.attr("name")?,
                    s.get("values")?.at(s.get("f_")?.attr("name")?)?,
                ])?;
            }
            s.set(
                "env",
                s.get("os")?.attr("environ")?.m(
                    "get",
                    vec![combine(vec![
                        v("ALICE_"),
                        format_field(
                            s.get("section")?.attr("name")?.m("upper", vec![])?,
                            "",
                            v(""),
                        )?,
                        v("_"),
                        format_field(s.get("f_")?.attr("name")?.m("upper", vec![])?, "", v(""))?,
                    ])?],
                )?,
            )?;

            if !s.get("env")?.is(none()) {
                let _ = s.get("setattr")?.call(vec![
                    s.get("obj")?,
                    s.get("f_")?.attr("name")?,
                    s.get("_coerce")?
                        .call(vec![s.get("env")?, s.get("f_")?.attr("type")?])?,
                ])?;
            }
        }
    }
    Ok(Flow::Return(s.get("cfg")?))
}
