//! Adapter for the existing recognizer. The worker owns its CPU runtime and
//! model, and is shared between previews and final utterances in this process.
use kolonka_interop::*;
use kolonka_speech::Worker;
use std::{env, io, path::PathBuf, sync::Mutex};

const MODEL: &str = "kolonka-asr/v3_e2e_rnnt";
static WORKER: Mutex<Option<Worker>> = Mutex::new(None);

fn path(name: &str, default: &str) -> PathBuf {
    env::var_os(name)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(default))
}

fn exchange(pcm: Option<&[u8]>) -> io::Result<String> {
    let mut slot = WORKER
        .lock()
        .map_err(|_| io::Error::other("GigaAM lock poisoned"))?;
    Worker::exchange(&mut slot, pcm, || {
        Worker::start(
            &path("KOLONKA_ASR_BIN", "/opt/kolonka/bin/kolonka-asr"),
            &path("KOLONKA_ASR_LIB", "/opt/kolonka/lib"),
            &path(
                "KOLONKA_ASR_MODELS",
                "/opt/kolonka/models/gigaam-v3_e2e_rnnt",
            ),
        )
    })
}

pub fn activate(s: &Scope) -> PyResult<bool> {
    if env::var("KOLONKA_NATIVE_ASR").as_deref() != Ok("1") {
        return Ok(false);
    }
    let rec = s.get("self")?;
    let cfg = rec.attr("cfg")?;
    let key = if cfg.attr("engine")?.string_value().as_deref() == Some("gigaam") {
        "model"
    } else {
        "local_model"
    };
    if cfg.attr(key)?.string_value().as_deref() != Some("v3_e2e_rnnt")
        || !matches!(
            cfg.attr("device")?.string_value().as_deref(),
            Some("cpu" | "auto")
        )
        || !cfg.attr("compact_weights")?.truth()?
        || !cfg.attr("direct_weights")?.truth()?
    {
        return Ok(false);
    }
    if let Err(err) = blocking(|| exchange(None)) {
        s.get("log")?.m(
            "warning",
            vec![
                v("Не удалось запустить kolonka-asr, штатная загрузка GigaAM: %s"),
                v(err.to_string()),
            ],
        )?;
        return Ok(false);
    }
    rec.field("_model", v(MODEL))?;
    rec.field("_local_ready", v(true))?;
    s.get("log")?
        .m("info", vec![v("GigaAM загружен, kolonka-asr (Rust CPU)")])?;
    Ok(true)
}

pub fn recognize(s: &Scope) -> PyResult<Option<String>> {
    if s.get("self")?.attr("_model")?.string_value().as_deref() != Some(MODEL) {
        return Ok(None);
    }
    let samples = s
        .get("np")?
        .m("ascontiguousarray", vec![s.get("pcm")?, v("<f4")])?
        .m("tobytes", vec![])?
        .byte_vec()?;
    blocking(move || exchange(Some(&samples))).map(Some)
}
