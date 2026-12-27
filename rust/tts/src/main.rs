//! CPU Silero v5_6_ru inference, with a single bounded worker and no interpreter.
mod stress;
mod text;
use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, thread, time::Instant};
use tch::{CModule, Device, IValue, Kind, Tensor};
use tokio::sync::{mpsc, oneshot};

const SPEAKERS: [&str; 5] = ["aidar", "baya", "kseniya", "eugene", "xenia"];
const EXAMPLES: [&str; 10] = [
    "Да.",
    "Который час?",
    "Подожди минутку.",
    "Выключи свет.",
    "Всё.",
    "Добрый день.",
    "Сколько сейчас времени?",
    "Заткнись.",
    "До свидания.",
    "Быстрая коричневая лиса перепрыгивает через ленивую собаку.",
];

struct Synth {
    stress: stress::Stress,
    voice: CModule,
}

impl Synth {
    fn load(path: &Path) -> Result<Self> {
        ensure!(
            env::var("SILERO_MODEL").ok().is_none_or(|s| s == "v5_6_ru"),
            "unsupported Silero package"
        );
        Ok(Self {
            stress: stress::Stress::new(path)?,
            voice: CModule::load(path.join("voice.pt"))?,
        })
    }
    fn init_thread() -> Result<()> {
        tch::jit::f_set_profiling_mode(false)?;
        tch::jit::f_set_graph_executor_optimize(!matches!(
            env::var("SILERO_CPU_SIMPLE_JIT").as_deref(),
            Ok("1")
        ))?;
        Ok(())
    }
    fn render(&self, input: &str, speaker: i64) -> Result<Vec<u8>> {
        let _guard = tch::no_grad_guard();
        let cleaned = text::normalize(input)?;
        let marked = self.stress.apply(&cleaned)?;
        let (seq, types, focus) = text::encode(input, &marked)?;
        let n = seq.len() as i64;
        let matrix = |v: &[i64]| IValue::Tensor(Tensor::from_slice(v).view([1, n]));
        let ones = || IValue::Tensor(Tensor::ones([1, n], (Kind::Float, Device::Cpu)));
        let (out, _): (Tensor, Tensor) = self
            .voice
            .forward_is(&[
                matrix(&seq),
                IValue::Tensor(Tensor::from_slice(&[speaker])),
                IValue::Int(48000),
                IValue::None,
                ones(),
                ones(),
                IValue::None,
                IValue::None,
                IValue::String("cpu".into()),
                IValue::Int(-1),
                IValue::Bool(false),
                matrix(&types),
                matrix(&focus),
            ])?
            .try_into()?;
        let samples = Vec::<f32>::try_from(out.get(0).view([-1]))?;
        ensure!(!samples.is_empty(), "empty speech");
        Ok(wav(&samples))
    }
}

fn wav(samples: &[f32]) -> Vec<u8> {
    let size = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((size + 36).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1, 0, 1, 0]);
    out.extend(48000u32.to_le_bytes());
    out.extend(96000u32.to_le_bytes());
    out.extend([2, 0, 16, 0]);
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for x in samples {
        // libsndfile converts through a rounded, saturated signed PCM32 sample.
        let pcm32 = (*x * 2147483648.0).round_ties_even() as i32;
        out.extend(((pcm32 >> 16) as i16).to_le_bytes());
    }
    out
}

fn benchmark(model: Synth) -> Result<()> {
    Synth::init_thread()?;
    let mut hash = Sha256::new();
    let mut times = Vec::new();
    for (i, name) in SPEAKERS.iter().enumerate() {
        for text in EXAMPLES {
            let start = Instant::now();
            let audio = model.render(text, i as i64)?;
            times.push(start.elapsed());
            hash.update(&audio);
        }
        println!("{name} cumulative_sha256={:x}", hash.clone().finalize());
    }
    let cold = times.remove(0);
    times.sort();
    println!(
        "count={} cold={cold:?} median={:?} wav_sha256={:x}",
        times.len() + 1,
        times[times.len() / 2],
        hash.finalize()
    );
    for line in fs::read_to_string("/proc/self/smaps_rollup")?
        .lines()
        .filter(|l| {
            l.starts_with("Pss:") || l.starts_with("SwapPss:") || l.starts_with("Pss_Anon:")
        })
    {
        println!("{line}");
    }
    Ok(())
}

#[derive(Deserialize)]
struct Request {
    #[serde(default)]
    input: String,
    #[serde(default)]
    voice: String,
}
struct Job {
    input: String,
    speaker: i64,
    send: oneshot::Sender<Result<Vec<u8>>>,
}
#[derive(Clone)]
struct App {
    speaker: usize,
    queue: mpsc::Sender<Job>,
}
async fn health(State(app): State<App>) -> impl IntoResponse {
    let code = if app.queue.is_closed() {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::OK
    };
    (
        code,
        Json(
            json!({"status":if code.is_success(){"ok"}else{"failed"},"speaker":SPEAKERS[app.speaker]}),
        ),
    )
}
async fn speech(
    State(app): State<App>,
    Json(body): Json<Request>,
) -> Result<impl IntoResponse, StatusCode> {
    let speaker = SPEAKERS
        .iter()
        .position(|&s| s == body.voice)
        .unwrap_or(app.speaker) as i64;
    if body.input.trim().is_empty() || body.input.chars().count() > 4096 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let (send, rx) = oneshot::channel();
    app.queue
        .try_send(Job {
            speaker,
            input: body.input,
            send,
        })
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let audio = rx
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok(([("content-type", "audio/wav")], audio))
}
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let probe = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--benchmark" => true,
        _ => anyhow::bail!("usage: kolonka-tts [--benchmark]"),
    };
    tch::set_num_threads(1);
    if probe {
        tch::manual_seed(123);
    }
    let dir =
        env::var("SILERO_PACKAGE").unwrap_or_else(|_| "/opt/kolonka/models/silero-v5_6_ru".into());
    let model = Synth::load(Path::new(&dir))?;
    if probe {
        return benchmark(model);
    }
    let default = env::var("SILERO_SPEAKER").unwrap_or_else(|_| "kseniya".into());
    let speaker = SPEAKERS
        .iter()
        .position(|&s| s == default)
        .context("unknown default voice")?;
    let (queue, mut rx) = mpsc::channel::<Job>(8);
    let (ready, start) = oneshot::channel();
    thread::Builder::new()
        .name("silero".into())
        .spawn(move || {
            let warm = Synth::init_thread()
                .and_then(|_| model.render("Да.", speaker as i64))
                .map(drop);
            if ready.send(warm).is_err() {
                return;
            }
            while let Some(job) = rx.blocking_recv() {
                if !job.send.is_closed() {
                    let _ = job.send.send(model.render(&job.input, job.speaker));
                }
            }
        })?;
    start.await??;
    let router = Router::new()
        .route("/health", get(health))
        .route("/v1/audio/speech", post(speech))
        .with_state(App { speaker, queue });
    let port = env::var("SILERO_PORT")
        .unwrap_or_else(|_| "8778".into())
        .parse::<u16>()?;
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    eprintln!("Silero v5_6_ru ready on 127.0.0.1:{port}");
    axum::serve(listener, router).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pcm16() {
        assert_eq!(
            &wav(&[-10.000007 / 32768., 83.99999 / 32768.])[44..],
            &[246, 255, 84, 0]
        );
        let wave = wav(&[1., -1., -0.000001, 0., 0.5]);
        assert_eq!(&wave[..4], b"RIFF");
        assert_eq!(&wave[8..16], b"WAVEfmt ");
        assert_eq!(&wave[24..28], &48000u32.to_le_bytes());
        assert_eq!(&wave[44..], &[255, 127, 0, 128, 255, 255, 0, 0, 0, 64]);
    }
}
