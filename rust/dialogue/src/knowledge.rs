use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "knowledge.lookup" => finish(handle_lookup(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_lookup(s: Scope) -> Body {
    s.set(
        "text",
        s.get("re")?.m(
            "sub",
            vec![
                v("[,.!?]"),
                v(" "),
                s.get("text")?
                    .m("lower", vec![])?
                    .m("replace", vec![v("ё"), v("е")])?,
            ],
        )?,
    )?;

    s.set("text", s.get("re")?.m("sub",vec![v("^(?:расскажи |скажи |объясни пожалуйста )|(?: простыми словами| кратко| попроще| пожалуйста)$"),v(""),v(" ").m("join",vec![s.get("text")?.m("split",vec![])?])?])?)?;

    return Ok(Flow::Return(s.get("next")?.call(vec![
        {
            let s_gen = s.get("_rust_iter")?;
            let source = s.get("FACTS")?;
            let s = s.child()?;
            let io = Events::default();
            let job = task(io.clone(), async move {
                for item in source.items()? {
                    s.set("row", item?)?;
                    if !(s
                        .get("re")?
                        .m(
                            "fullmatch",
                            vec![s.get("row")?.at(v(0i64))?, s.get("text")?],
                        )?
                        .truth()?)
                    {
                        continue;
                    }
                    io.emit(s.get("row")?).await?;
                }
                Ok(Flow::Next)
            })?;
            s_gen.call(vec![job])?
        },
        none(),
    ])?));
    Ok(Flow::Next)
}
