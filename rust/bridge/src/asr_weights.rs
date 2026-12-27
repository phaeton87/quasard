use kolonka_interop::*;

pub fn run(name: &str, s: Scope) -> PyResult<Value> {
    let io = Events::default();
    match name {
        "asr_weights._ExactWeights_right_inverse" => finish(handle_exactweights_right_inverse(s)),
        "asr_weights._ExactWeights_forward" => finish(handle_exactweights_forward(s)),
        "asr_weights.compact_encoder" => finish(handle_compact_encoder(s)),
        "asr_weights._DeferMatrixInit___init__" => finish(handle_defermatrixinit_init(s)),
        "asr_weights._DeferMatrixInit___torch_function__" => {
            finish(handle_defermatrixinit_torch_function(s))
        }
        "asr_weights._LoadedWeights___init__" => finish(handle_loadedweights_init(s)),
        "asr_weights._LoadedWeights_right_inverse" => finish(handle_loadedweights_right_inverse(s)),
        "asr_weights._install_weights" => finish(handle_install_weights(s)),
        "asr_weights.load_direct" => finish(handle_load_direct(s)),
        _ => Err(unknown(name)),
    }
}

fn handle_exactweights_right_inverse(s: Scope) -> Body {
    // Один элемент в кортеже позволяет PyTorch хранить параметр другого типа.
    return Ok(Flow::Return(tuple(vec![
        s.get("weight")?.m("half", vec![])?,
    ])?));
    Ok(Flow::Next)
}

fn handle_exactweights_forward(s: Scope) -> Body {
    Ok(Flow::Return(s.get("stored")?.m("float", vec![])?))
}

// Только для готовой модели в режиме eval. Возвращает экономию в байтах.
fn handle_compact_encoder(s: Scope) -> Body {
    if (s.get("model")?.attr("training")?.truth()?
        || op(
            "ne",
            vec![s.get("model")?.attr("_device")?.attr("type")?, v("cpu")],
        )?
        .truth()?
        || op(
            "ne",
            vec![
                s.get("model")?.attr("_dtype")?,
                s.get("torch")?.attr("float32")?,
            ],
        )?
        .truth()?)
    {
        return Ok(Flow::Return(v(0i64)));
    }
    s.set("saved", v(0i64))?;

    // Не меняем состав итератора, пока регистрируем модули параметризации.
    for item in s
        .get("list")?
        .call(vec![s.get("model")?.attr("encoder")?.m("modules", vec![])?])?
        .items()?
    {
        s.set("layer", item?)?;
        if !tuple(vec![
            s.get("nn")?.attr("Linear")?,
            s.get("nn")?.attr("Conv1d")?,
        ])?
        .has(s.get("type")?.call(vec![s.get("layer")?])?)?
        {
            continue;
        }
        s.set(
            "weight",
            s.get("layer")?.attr("weight")?.m("detach", vec![])?,
        )?;

        if (op(
            "ne",
            vec![s.get("weight")?.attr("device")?.attr("type")?, v("cpu")],
        )?
        .truth()?
            || op(
                "ne",
                vec![
                    s.get("weight")?.attr("dtype")?,
                    s.get("torch")?.attr("float32")?,
                ],
            )?
            .truth()?
            || op(
                "lt",
                vec![s.get("weight")?.m("numel", vec![])?, v(65536i64)],
            )?
            .truth()?
            || !(s.get("weight")?.m("is_contiguous", vec![])?.truth()?))
        {
            continue;
        }
        // Проверяем исходные биты, включая знак нуля. Вычисления остаются FP32.
        s.set(
            "bits",
            s.get("weight")?
                .m("view", vec![s.get("torch")?.attr("int32")?])?,
        )?;

        if !(s
            .get("torch")?
            .m(
                "equal",
                vec![
                    s.get("bits")?,
                    s.get("weight")?
                        .m("half", vec![])?
                        .m("float", vec![])?
                        .m("view", vec![s.get("torch")?.attr("int32")?])?,
                ],
            )?
            .truth()?)
        {
            continue;
        }
        let _ = s.get("nn")?.attr("utils")?.attr("parametrize")?.m(
            "register_parametrization",
            vec![
                s.get("layer")?,
                v("weight"),
                s.get("_ExactWeights")?.call(vec![])?,
            ],
        )?;
        if !(s
            .get("torch")?
            .m(
                "equal",
                vec![
                    s.get("bits")?,
                    s.get("layer")?
                        .attr("weight")?
                        .m("detach", vec![])?
                        .m("view", vec![s.get("torch")?.attr("int32")?])?,
                ],
            )?
            .truth()?)
        {
            return Err(error(
                s.get("ValueError")?
                    .call(vec![v("GigaAM: веса слоя изменились при упаковке")])?,
            ));
        }
        s.set(
            "saved",
            op(
                "iadd",
                vec![
                    s.get("saved")?,
                    op("mul", vec![v(2i64), s.get("weight")?.m("numel", vec![])?])?,
                ],
            )?,
        )?;
    }
    if op(
        "ne",
        vec![
            s.get("model")?.attr("_dtype")?,
            s.get("torch")?.attr("float32")?,
        ],
    )?
    .truth()?
    {
        return Err(error(
            s.get("ValueError")?
                .call(vec![v("GigaAM: изменился тип входных данных")])?,
        ));
    }
    Ok(Flow::Return(s.get("saved")?))
}

fn handle_defermatrixinit_init(s: Scope) -> Body {
    let _ = builtin("super")?
        .call(vec![s.get("_DeferMatrixInit")?, s.get("self")?])?
        .m("__init__", vec![])?;
    {
        let value = s.get("set")?.call(vec![])?;
        s.get("self")?.field("deferred", value)?;
    }
    Ok(Flow::Next)
}

fn handle_defermatrixinit_torch_function(s: Scope) -> Body {
    s.set("kwargs", {
        let value = s.get("kwargs")?;
        if value.truth()? { value } else { dict(vec![])? }
    })?;

    if s.get("func")?
        .is(s.get("nn")?.attr("init")?.attr("kaiming_uniform_")?)
    {
        s.set("tensor", {
            if s.get("args")?.truth()? {
                s.get("args")?.at(v(0i64))?
            } else {
                s.get("kwargs")?.at(v("tensor"))?
            }
        })?;

        if (s
            .get("isinstance")?
            .call(vec![s.get("tensor")?, s.get("nn")?.attr("Parameter")?])?
            .truth()?
            && op(
                "ge",
                vec![s.get("tensor")?.m("numel", vec![])?, v(65536i64)],
            )?
            .truth()?)
        {
            let _ = s
                .get("self")?
                .attr("deferred")?
                .m("add", vec![s.get("id")?.call(vec![s.get("tensor")?])?])?;
            return Ok(Flow::Return(s.get("tensor")?));
        }
    }
    return Ok(Flow::Return(s.get("func")?.kw(
        {
            let mut args = Vec::new();
            for item in s.get("args")?.items()? {
                args.push(item?);
            }
            args
        },
        vec![("", s.get("kwargs")?)],
    )?));
    Ok(Flow::Next)
}

fn handle_loadedweights_init(s: Scope) -> Body {
    let _ = builtin("super")?
        .call(vec![s.get("_LoadedWeights")?, s.get("self")?])?
        .m("__init__", vec![])?;
    {
        let value = s.get("initial")?;
        s.get("self")?.field("initial", value)?;
    }
    Ok(Flow::Next)
}

fn handle_loadedweights_right_inverse(s: Scope) -> Body {
    if s.get("self")?.attr("initial")?.is(none()) {
        return Ok(Flow::Return(
            builtin("super")?
                .call(vec![s.get("_LoadedWeights")?, s.get("self")?])?
                .m("right_inverse", vec![s.get("weight")?])?,
        ));
    }
    {
        let [part0, part1] = tuple(vec![s.get("self")?.attr("initial")?, none()])?.unpack()?;
        s.set("initial", part0)?;
        {
            let value = part1;
            s.get("self")?.field("initial", value)?;
        }
    }
    Ok(Flow::Return(tuple(vec![s.get("initial")?])?))
}

fn handle_install_weights(s: Scope) -> Body {
    s.set(
        "parameters",
        s.get("dict")?
            .call(vec![s.get("model")?.m("named_parameters", vec![])?])?,
    )?;

    if !(op(
        "le",
        vec![s.get("deferred")?, {
            let source = s.get("parameters")?.m("values", vec![])?;
            let s = s.child()?;
            let out = set(vec![])?;
            for item in source.items()? {
                s.set("p", item?)?;
                out.m("add", vec![s.get("id")?.call(vec![s.get("p")?])?])?;
            }
            out
        }],
    )?
    .truth()?)
    {
        return Err(error(
            s.get("ValueError")?
                .call(vec![v("Untracked GigaAM parameter")])?,
        ));
    }
    s.set("initial", s.get("model")?.m("state_dict", vec![])?)?;

    if op(
        "ne",
        vec![
            s.get("initial")?.m("keys", vec![])?,
            s.get("state")?.m("keys", vec![])?,
        ],
    )?
    .truth()?
    {
        return Err(error(
            s.get("ValueError")?
                .call(vec![v("GigaAM state keys changed")])?,
        ));
    }
    for item in s.get("initial")?.m("items", vec![])?.items()? {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("key", part0)?;
            s.set("dst", part1)?;
        }
        s.set("src", s.get("state")?.at(s.get("key")?)?)?;

        if (op(
            "ne",
            vec![s.get("src")?.attr("device")?.attr("type")?, v("cpu")],
        )?
        .truth()?
            || op(
                "ne",
                vec![s.get("src")?.attr("shape")?, s.get("dst")?.attr("shape")?],
            )?
            .truth()?
            || !(s.get("src")?.m("is_contiguous", vec![])?.truth()?)
            || op(
                "ne",
                vec![
                    s.get("dst")?.attr("dtype")?,
                    s.get("torch")?.attr("float32")?,
                ],
            )?
            .truth()?
            || !tuple(vec![
                s.get("torch")?.attr("float16")?,
                s.get("torch")?.attr("float32")?,
            ])?
            .has(s.get("src")?.attr("dtype")?)?)
        {
            return Err(error(
                s.get("ValueError")?
                    .call(vec![v("Unexpected GigaAM tensor")])?,
            ));
        }
    }
    s.set("saved", v(0i64))?;

    for item in s
        .get("list")?
        .call(vec![
            s.get("model")?
                .attr("encoder")?
                .m("named_modules", vec![])?,
        ])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("name", part0)?;
            s.set("layer", part1)?;
        }
        if (!tuple(vec![
            s.get("nn")?.attr("Linear")?,
            s.get("nn")?.attr("Conv1d")?,
        ])?
        .has(s.get("type")?.call(vec![s.get("layer")?])?)?
            || op(
                "lt",
                vec![
                    s.get("layer")?.attr("weight")?.m("numel", vec![])?,
                    v(65536i64),
                ],
            )?
            .truth()?)
        {
            continue;
        }
        s.set(
            "key",
            combine(vec![
                v("encoder."),
                format_field(s.get("name")?, "", v(""))?,
                v(".weight"),
            ])?,
        )?;

        s.set("src", s.get("state")?.at(s.get("key")?)?)?;

        if op(
            "ne",
            vec![
                s.get("src")?.attr("dtype")?,
                s.get("torch")?.attr("float16")?,
            ],
        )?
        .truth()?
        {
            continue;
        }
        // Exactly the same half values that the ordinary loader widens before
        // compact_encoder packs them back. Check all bits, including -0.
        if !(s
            .get("torch")?
            .m(
                "equal",
                vec![
                    s.get("src")?
                        .m("view", vec![s.get("torch")?.attr("int16")?])?,
                    s.get("src")?
                        .m("float", vec![])?
                        .m("half", vec![])?
                        .m("view", vec![s.get("torch")?.attr("int16")?])?,
                ],
            )?
            .truth()?)
        {
            return Err(error(
                s.get("ValueError")?
                    .call(vec![v("Inexact GigaAM weight")])?,
            ));
        }
        let _ = s.get("nn")?.attr("utils")?.attr("parametrize")?.m(
            "register_parametrization",
            vec![
                s.get("layer")?,
                v("weight"),
                s.get("_LoadedWeights")?.call(vec![s.get("src")?])?,
            ],
        )?;
        {
            let value = s.get("state")?.m("pop", vec![s.get("key")?])?;
            s.get("state")?.put(
                combine(vec![
                    v("encoder."),
                    format_field(s.get("name")?, "", v(""))?,
                    v(".parametrizations.weight.original0"),
                ])?,
                value,
            )?;
        }
        s.set(
            "saved",
            op(
                "iadd",
                vec![
                    s.get("saved")?,
                    op("mul", vec![v(2i64), s.get("src")?.m("numel", vec![])?])?,
                ],
            )?,
        )?;
    }
    for item in s
        .get("model")?
        .m("state_dict", vec![])?
        .m("items", vec![])?
        .items()?
    {
        {
            let [part0, part1] = item?.unpack()?;
            s.set("key", part0)?;
            s.set("dst", part1)?;
        }
        {
            let value = s
                .get("state")?
                .at(s.get("key")?)?
                .attr("to")?
                .kw(vec![], vec![("dtype", s.get("dst")?.attr("dtype")?)])?;
            s.get("state")?.put(s.get("key")?, value)?;
        }
    }
    let _ = s.get("model")?.attr("load_state_dict")?.kw(
        vec![s.get("state")?],
        vec![("strict", v(true)), ("assign", v(true))],
    )?;
    if (!(s.get("saved")?.truth()?)
        || op(
            "ne",
            vec![
                s.get("model")?.attr("_dtype")?,
                s.get("torch")?.attr("float32")?,
            ],
        )?
        .truth()?
        || op(
            "ne",
            vec![s.get("model")?.attr("_device")?.attr("type")?, v("cpu")],
        )?
        .truth()?
        || s.get("any")?
            .call(vec![{
                let s_gen = s.get("_rust_iter")?;
                let source = s.get("model")?.m("parameters", vec![])?;
                let s = s.child()?;
                let io = Events::default();
                let job = task(io.clone(), async move {
                    for item in source.items()? {
                        s.set("p", item?)?;
                        io.emit(v(s
                            .get("deferred")?
                            .has(s.get("id")?.call(vec![s.get("p")?])?)?))
                            .await?;
                    }
                    Ok(Flow::Next)
                })?;
                s_gen.call(vec![job])?
            }])?
            .truth()?)
    {
        return Err(error(
            s.get("ValueError")?
                .call(vec![v("GigaAM direct assignment incomplete")])?,
        ));
    }
    Ok(Flow::Return(s.get("saved")?))
}

// Load the verified, already packed CPU checkpoint without building a second copy.
fn handle_load_direct(s: Scope) -> Body {
    s.set("collections", s.import("collections", 0, "")?)?;
    s.set("hashlib", s.import("hashlib", 0, "")?)?;
    s.set("os", s.import("os", 0, "")?)?;
    s.set("Path", s.import("pathlib", 0, "Path")?)?;
    s.set("typing", s.import("typing", 0, "")?)?;
    s.set("gigaam", s.import("gigaam", 0, "")?)?;
    s.set("omegaconf", s.import("omegaconf", 0, "")?)?;
    s.set("name", v("v3_e2e_rnnt"))?;

    s.set(
        "root",
        s.get("Path")?
            .call(vec![s.get("gigaam")?.attr("_CACHE_DIR")?])?,
    )?;

    s.set(
        "tokenizer",
        op(
            "truediv",
            vec![
                s.get("root")?,
                combine(vec![
                    format_field(s.get("name")?, "", v(""))?,
                    v("_tokenizer.model"),
                ])?,
            ],
        )?,
    )?;

    {
        let manager = s.get("tokenizer")?.m("open", vec![v("rb")])?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("stream", entered)?;
            if op(
                "ne",
                vec![
                    s.get("hashlib")?
                        .m("file_digest", vec![s.get("stream")?, v("sha256")])?
                        .m("hexdigest", vec![])?,
                    s.get("_TOKENIZER")?,
                ],
            )?
            .truth()?
            {
                return Err(error(
                    s.get("ValueError")?
                        .call(vec![v("Different GigaAM tokenizer")])?,
                ));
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
    {
        let manager = op(
            "truediv",
            vec![
                s.get("root")?,
                combine(vec![format_field(s.get("name")?, "", v(""))?, v(".ckpt")])?,
            ],
        )?
        .m("open", vec![v("rb")])?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("stream", entered)?;
            s.set(
                "before",
                s.get("os")?
                    .m("fstat", vec![s.get("stream")?.m("fileno", vec![])?])?,
            )?;

            if op(
                "ne",
                vec![
                    s.get("hashlib")?
                        .m("file_digest", vec![s.get("stream")?, v("sha256")])?
                        .m("hexdigest", vec![])?,
                    s.get("_CHECKPOINT")?,
                ],
            )?
            .truth()?
            {
                return Err(error(
                    s.get("ValueError")?
                        .call(vec![v("Different GigaAM checkpoint")])?,
                ));
            }
            {
                let manager = s.get("torch")?.attr("serialization")?.m(
                    "safe_globals",
                    vec![list(vec![
                        s.get("omegaconf")?.attr("DictConfig")?,
                        s.get("dict")?,
                        s.get("typing")?.attr("Any")?,
                        s.get("collections")?.attr("defaultdict")?,
                        s.get("omegaconf")?.attr("nodes")?.attr("AnyNode")?,
                        s.get("omegaconf")?.attr("base")?.attr("Metadata")?,
                        s.get("omegaconf")?
                            .attr("base")?
                            .attr("ContainerMetadata")?,
                    ])?],
                )?;
                let entered = manager.m("__enter__", vec![])?;
                let pending: Body = (|| -> Body {
                    s.set(
                        "checkpoint",
                        s.get("torch")?.attr("load")?.kw(
                            vec![combine(vec![
                                v("/proc/self/fd/"),
                                format_field(s.get("stream")?.m("fileno", vec![])?, "", v(""))?,
                            ])?],
                            vec![
                                ("map_location", v("cpu")),
                                ("mmap", v(true)),
                                ("weights_only", v(true)),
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
            if op(
                "ne",
                vec![
                    s.get("os")?
                        .m("fstat", vec![s.get("stream")?.m("fileno", vec![])?])?
                        .attr("st_ctime_ns")?,
                    s.get("before")?.attr("st_ctime_ns")?,
                ],
            )?
            .truth()?
            {
                return Err(error(
                    s.get("ValueError")?
                        .call(vec![v("GigaAM checkpoint changed during loading")])?,
                ));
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
    s.set(
        "cfg",
        s.get("omegaconf")?
            .attr("OmegaConf")?
            .m("create", vec![s.get("checkpoint")?.at(v("cfg"))?])?,
    )?;

    {
        let value = v(false);
        s.get("cfg")?.attr("encoder")?.field("flash_attn", value)?;
    }
    {
        let value = s.get("str")?.call(vec![s.get("tokenizer")?])?;
        s.get("cfg")?.attr("decoding")?.field("model_path", value)?;
    }
    {
        let manager = s.get("_DeferMatrixInit")?.call(vec![])?;
        let entered = manager.m("__enter__", vec![])?;
        let pending: Body = (|| -> Body {
            s.set("init", entered)?;
            s.set(
                "model",
                s.get("gigaam")?
                    .m("GigaAMASR", vec![s.get("cfg")?])?
                    .m("eval", vec![])?,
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
    {
        let value = s.get("name")?;
        s.get("cfg")?.field("model_name", value)?;
    }
    s.set(
        "saved",
        s.get("_install_weights")?.call(vec![
            s.get("model")?,
            s.get("checkpoint")?.at(v("state_dict"))?,
            s.get("init")?.attr("deferred")?,
        ])?,
    )?;

    return Ok(Flow::Return(tuple(vec![
        s.get("model")?.m("eval", vec![])?,
        s.get("saved")?,
    ])?));
    Ok(Flow::Next)
}
