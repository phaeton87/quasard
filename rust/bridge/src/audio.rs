use super::*;
use kolonka_speech::Worker;
use kolonka_station::endpoint::Endpoint;
use kolonka_vad::{State, Vad, WINDOW};
use std::env;

#[derive(Default)]
pub struct Audio {
    worker: Mutex<Option<Worker>>,
    vad: Mutex<Option<Vad>>,
    backoff: Mutex<transcription::Backoff>,
    clips: Mutex<std::collections::VecDeque<Clip>>,
}
struct Clip {
    key: [u8; 32],
    pcm: Vec<f32>,
    rate: usize,
}
fn path(name: &str, default: &str) -> PathBuf {
    env::var_os(name)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(default))
}
fn worker(slot: &mut Option<Worker>, pcm: Option<&[u8]>) -> Result<String> {
    Ok(Worker::exchange(slot, pcm, || {
        Worker::start(
            &path("KOLONKA_ASR_BIN", "/opt/kolonka/bin/kolonka-asr"),
            &path("KOLONKA_ASR_LIB", "/opt/kolonka/lib"),
            &path(
                "KOLONKA_ASR_MODELS",
                "/opt/kolonka/models/gigaam-v3_e2e_rnnt",
            ),
        )
    })?)
}
pub async fn preload(app: App) {
    if app.cfg["tts"]["preload_local"] == true
        && app.cfg["tts"]["engine"] == "openai"
        && url::Url::parse(s(&app.cfg["tts"]["base_url"]))
            .is_ok_and(|u| matches!(u.host_str(), Some("127.0.0.1" | "[::1]")))
    {
        let a = app.clone();
        tokio::spawn(async move {
            if synth_local(&a, "Привет.", true).await.is_ok() {
                eprintln!("local TTS ready");
            }
        });
    }
    let a = app.clone();
    let result = tokio::task::spawn_blocking(move || -> Result<()> {
        let model = a.cfg.root.join("alice_server/assets/silero_vad.onnx");
        if model.is_file() {
            let library = path(
                "KOLONKA_ORT_LIBRARY",
                "/opt/kolonka/lib/libonnxruntime.so.1.22.0",
            );
            *a.voice.vad.lock().unwrap() = Some(Vad::load(&library, &model)?);
            eprintln!("Silero VAD ready");
        }
        if a.cfg["asr"]["preload_local"] == true {
            worker(&mut a.voice.worker.lock().unwrap(), None)?;
            eprintln!("GigaAM ready");
        }
        Ok(())
    })
    .await;
    if !matches!(result, Ok(Ok(()))) {
        eprintln!("voice model preload failed");
    }
}
pub struct Input {
    decoder: opus::Decoder,
    detector: Endpoint,
    state: State,
    pcm: Vec<f32>,
    processed: usize,
    pub spotter: usize,
    pub last_spoken: usize,
    pub last_hint: usize,
}
impl Input {
    pub fn new() -> Result<Self> {
        Ok(Self {
            decoder: opus::Decoder::new()?,
            detector: Endpoint::new(),
            state: State::default(),
            pcm: vec![],
            processed: 0,
            spotter: 0,
            last_spoken: 0,
            last_hint: 0,
        })
    }
    pub fn ms(&self) -> usize {
        self.pcm.len() / 16
    }
    pub fn spotter_end(&mut self) {
        self.spotter = self.pcm.len();
        self.last_spoken = 0;
        self.last_hint = 0;
        self.state = State::default();
        self.detector = Endpoint::new();
    }
    pub fn preview(&self) -> Option<Vec<f32>> {
        (self.detector.started
            && self.spotter == 0
            && self.last_spoken > 8000
            && self.pcm.len() > self.last_hint + 3200)
            .then(|| self.finish())
    }
    pub fn finish(&self) -> Vec<f32> {
        if !self.detector.started {
            return vec![];
        }
        let start = self.spotter.saturating_sub(3200);
        let end = self.last_hint.saturating_add(4800).min(self.pcm.len());
        self.pcm.get(start..end).unwrap_or_default().to_vec()
    }
    pub fn feed(&mut self, app: &Bridge, data: &[u8]) -> Result<bool> {
        self.decoder.feed(data, &mut self.pcm)?;
        let cfg = &app.cfg["asr"];
        let end = self.pcm.len() / WINDOW * WINDOW;
        if end > self.processed {
            let batch = &self.pcm[self.processed..end];
            let threshold = cfg["vad_threshold"].as_f64().unwrap_or(0.5) as f32;
            let energy = 10f32.powf(cfg["vad_energy_db"].as_f64().unwrap_or(-68.) as f32 / 10.);
            let mut vad = app.voice.vad.lock().unwrap();
            let scores = vad
                .as_mut()
                .map(|v| v.probabilities(batch, &mut self.state))
                .transpose()?;
            let mut flags = vec![];
            for (i, part) in batch.as_chunks::<WINDOW>().0.iter().enumerate() {
                let level = part.iter().map(|x| x * x).sum::<f32>() / WINDOW as f32;
                let yes = level >= energy
                    && scores
                        .as_ref()
                        .map_or(level > 0.0001, |a| a[i] >= threshold);
                if yes
                    || (level >= energy
                        && scores.as_ref().is_some_and(|a| a[i] >= threshold * 0.30))
                {
                    self.last_hint = self.processed + (i + 1) * WINDOW;
                }
                if yes {
                    self.last_spoken = self.processed + (i + 1) * WINDOW;
                }
                flags.push(yes);
            }
            self.detector.feed(flags, 0);
            self.processed = end;
        }
        Ok(self.detector.finished(
            self.ms(),
            int(&cfg["max_utterance_ms"]).clamp(100, 23000) as usize,
            int(&cfg["no_speech_timeout_ms"]).max(100) as usize,
            int(&cfg["vad_silence_ms"]).max(32) as usize / 32,
        ))
    }
}
pub async fn recognize(app: App, mut pcm: Vec<f32>, preview: bool) -> Result<String> {
    if pcm.len() < 3200 {
        return Ok(String::new());
    }
    pcm.truncate(24 * 16000);
    transcription::normalize(&mut pcm);
    if !preview && let Some(text) = transcription::remote(&app, &app.voice.backoff, &pcm).await {
        return Ok(text);
    }
    tokio::task::spawn_blocking(move || {
        let bytes: Vec<u8> = pcm.into_iter().flat_map(f32::to_le_bytes).collect();
        let text = worker(&mut app.voice.worker.lock().unwrap(), Some(&bytes))?;
        Ok(transcription::clean(&text, s(&app.cfg["asr"]["language"])))
    })
    .await?
}
pub async fn synth(app: &Bridge, text: &str) -> Result<(Vec<f32>, usize)> {
    if app.cfg["tts"]["cache"] != true {
        return synth_local(app, text, false).await;
    }
    let key = sha256(text.as_bytes());
    if let Some(hit) = app
        .voice
        .clips
        .lock()
        .unwrap()
        .iter()
        .find(|c| c.key == key)
    {
        return Ok((hit.pcm.clone(), hit.rate));
    }
    let (pcm, rate) = synth_local(app, text, false).await?;
    // A small in-process cache of common short replies. No raw utterances on disk.
    if pcm.len() <= rate * 5 {
        let mut clips = app.voice.clips.lock().unwrap();
        while clips.len() >= 32
            || clips.iter().map(|c| c.pcm.len()).sum::<usize>() + pcm.len() > 1_500_000
        {
            clips.pop_front();
        }
        clips.push_back(Clip {
            key,
            pcm: pcm.clone(),
            rate,
        });
    }
    Ok((pcm, rate))
}
async fn synth_local(app: &Bridge, text: &str, primary_only: bool) -> Result<(Vec<f32>, usize)> {
    let cfg = &app.cfg["tts"];
    let body = json!({"model":cfg["openai_model"],"input":text,"voice":cfg["voice"],"response_format":"wav"});
    let fields: &[&str] = match s(&cfg["engine"]) {
        "f5" => &["f5_url"],
        "openai" => &["base_url", "fallback_base_url"],
        _ => anyhow::bail!("unsupported speech engine"),
    };
    for &field in fields {
        if primary_only && field != "base_url" {
            break;
        }
        let url = s(&cfg[field]).trim_end_matches('/');
        if url.is_empty() {
            continue;
        }
        let req = app
            .web
            .post(format!("{url}/audio/speech"))
            .json(&body)
            .timeout(Duration::from_secs(30))
            .bearer_auth(s(&cfg["api_key"]));
        if let Ok(mut res) = req.send().await
            && res.status().is_success()
        {
            let mut buf = vec![];
            loop {
                match res.chunk().await {
                    Ok(Some(b)) if buf.len() + b.len() <= 20 * 1024 * 1024 => {
                        buf.extend_from_slice(&b)
                    }
                    Ok(None) => break,
                    _ => {
                        buf.clear();
                        break;
                    }
                }
            }
            if buf.is_empty() {
                continue;
            }
            if let Ok(encoded) = tokio::task::spawn_blocking(move || opus::samples(&buf)).await? {
                return Ok(encoded);
            }
        }
    }
    anyhow::bail!("speech unavailable")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    #[test]
    #[ignore = "requires the local GigaAM weights, ASR worker and synthetic PCM fixtures"]
    fn offline_voice() -> Result<()> {
        let dir = PathBuf::from(
            env::var_os("KOLONKA_BRIDGE_FIXTURES").context("missing synthetic inputs")?,
        );
        let expected: Vec<Value> = serde_json::from_slice(&fs::read(dir.join("expected.json"))?)?;
        ensure!(!expected.is_empty(), "empty corpus");
        let mut slot = None;
        let start = Instant::now();
        worker(&mut slot, None)?;
        let load = start.elapsed();
        let mut times = vec![];
        let mut dst = vec![];
        let mut decoder = opus::Decoder::new()?;
        for (n, item) in expected.iter().enumerate() {
            let pcm = fs::read(dir.join(format!("{n}.f32")))?;
            let start = Instant::now();
            let result = worker(&mut slot, Some(&pcm))?;
            times.push(start.elapsed().as_millis());
            ensure!(result == item["text"], "fixture {n} mismatch");
            if n == 1 {
                let raw = kolonka_vad::samples(&pcm)?;
                for part in opus::encode(&raw, 16000)?.chunks(251) {
                    decoder.feed(part, &mut dst)?;
                }
                let vad_model = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../alice_server/assets/silero_vad.onnx");
                let mut vad = Vad::load(
                    &path(
                        "KOLONKA_ORT_LIBRARY",
                        "/opt/kolonka/lib/libonnxruntime.so.1.22.0",
                    ),
                    &vad_model,
                )?;
                let scores =
                    vad.probabilities(&dst[..dst.len() / WINDOW * WINDOW], &mut State::default())?;
                ensure!(
                    scores.iter().filter(|s| **s > 0.5).count() >= 3,
                    "VAD lost speech"
                );
                let bytes: Vec<u8> = dst.iter().flat_map(|f| f.to_le_bytes()).collect();
                ensure!(
                    worker(&mut slot, Some(&bytes))? == item["text"],
                    "Opus round trip changed text"
                );
            }
        }
        let first = times.remove(0);
        times.sort_unstable();
        eprintln!(
            "{} clips, warmup={load:?}, first={first} ms, median={} ms",
            expected.len(),
            times.get(times.len() / 2).copied().unwrap_or_default()
        );
        Ok(())
    }
}
