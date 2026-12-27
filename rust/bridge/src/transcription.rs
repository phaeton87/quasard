//! Normalize quiet Station audio once. The optional remote path is restricted to
//! final audio when explicitly configured. Speculative recognition stays local.
use super::*;
use regex::Regex;
use std::sync::LazyLock;

pub fn normalize(pcm: &mut [f32]) {
    let peak = pcm.iter().map(|x| x.abs()).fold(0f32, f32::max);
    if peak > 1e-5 {
        let gain = (0.5 / peak).min(300.);
        for sample in pcm {
            *sample *= gain;
        }
    }
}
pub fn clean(text: &str, lang: &str) -> String {
    let text = text.trim();
    let lowercase = text.to_lowercase();
    let t = lowercase.trim_matches([' ', '.', '!', '…']);
    if !text.chars().any(char::is_alphanumeric)
        || matches!(
            t,
            "[тишина]"
                | "(тишина)"
                | "[шум]"
                | "[музыка]"
                | "[silence]"
                | "[no speech]"
                | "речь не обнаружена"
                | "нет распознанной речи"
                | "вас не слышно"
        )
        || [
            "продолжение следует",
            "редактор субтитров",
            "спасибо за просмотр",
            "подписывайтесь на канал",
            "субтитры сделал",
            "субтитры создал",
        ]
        .iter()
        .any(|lead| t.starts_with(lead))
    {
        return String::new();
    }
    if lang
        .split(['-', '_'])
        .next()
        .is_some_and(|v| v.eq_ignore_ascii_case("ru"))
    {
        static KNOWN: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"[\p{Cyrillic}\p{Latin}]").unwrap());
        let letters = text.chars().filter(|c| c.is_alphabetic()).count();
        if letters > 0 && KNOWN.find_iter(text).count() * 2 <= letters {
            return String::new();
        }
    }
    text.to_owned()
}
fn wav(pcm: &[f32]) -> Vec<u8> {
    let size = (pcm.len() * 2) as u32;
    let mut data = Vec::with_capacity(44 + size as usize);
    data.extend(b"RIFF");
    data.extend((size + 36).to_le_bytes());
    data.extend(b"WAVEfmt ");
    for n in [16u32, 0x10001, 16000, 32000, 0x100002] {
        data.extend(n.to_le_bytes());
    }
    data.extend(b"data");
    data.extend(size.to_le_bytes());
    for &x in pcm {
        data.extend(((x.clamp(-1., 1.) * 32767.) as i16).to_le_bytes());
    }
    data
}
#[derive(Default)]
pub struct Backoff {
    attempt: u64,
    slow: u64,
    limited: u64,
    until: f64,
}
impl Backoff {
    fn begin(&mut self, path: &Path) -> Option<u64> {
        if self.attempt == 0
            && let Ok(bytes) = fs::read(path)
            && let Ok(data) = serde_json::from_slice::<Value>(&bytes)
        {
            let t = now();
            self.until = data["until"].as_f64().unwrap_or(0.).min(t + 3600.);
            if self.until > t {
                self.limited = data["n429"].as_u64().unwrap_or(0).min(12);
                self.slow = data["nslow"].as_u64().unwrap_or(0).min(10);
            }
        }
        if self.until > now() {
            return None;
        }
        self.attempt += 1;
        Some(self.attempt)
    }
    fn finish(&mut self, path: &Path, attempt: u64, code: u16) {
        if self.attempt != attempt {
            return;
        }
        let until = if code == 429 {
            self.limited += 1;
            now() + (300 * self.limited).min(3600) as f64
        } else if code == 200 {
            self.slow = 0;
            self.limited = 0;
            0.
        } else {
            self.slow += 1;
            now() + (60 * self.slow).min(600) as f64
        };
        if self.until != until {
            self.until = until;
            let data = json!({"n429":self.limited,"nslow":self.slow,"until":until});
            let _ = private_file(path, data.to_string().as_bytes(), true);
        }
    }
}
pub async fn remote(app: &Bridge, backoff: &Mutex<Backoff>, pcm: &[f32]) -> Option<String> {
    let cfg = &app.cfg["asr"];
    if cfg["engine"] != "openai" {
        return None;
    }
    let path = app.cfg.dir.join("asr_cloud.json");
    let attempt = backoff.lock().unwrap().begin(&path)?;
    let request = async {
        use reqwest::multipart::{Form, Part};
        let part = Part::bytes(wav(pcm))
            .file_name("speech.wav")
            .mime_str("audio/wav")?;
        let body = Form::new()
            .part("file", part)
            .text("model", s(&cfg["model"]).to_owned())
            .text("language", s(&cfg["language"]).to_owned());
        let seconds = cfg["cloud_timeout_s"]
            .as_f64()
            .unwrap_or(10.)
            .clamp(0.1, 90.);
        let connect = cfg["cloud_connect_timeout_s"]
            .as_f64()
            .unwrap_or(2.)
            .clamp(0.1, seconds);
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs_f64(connect))
            .build()?;
        let mut res = client
            .post(format!(
                "{}/audio/transcriptions",
                s(&cfg["base_url"]).trim_end_matches('/')
            ))
            .bearer_auth(s(&cfg["api_key"]))
            .timeout(Duration::from_secs_f64(seconds))
            .multipart(body)
            .send()
            .await?
            .error_for_status()?;
        let mut buf = vec![];
        while let Some(bytes) = res.chunk().await? {
            ensure!(buf.len() + bytes.len() < 1024 * 1024, "transcript size");
            buf.extend_from_slice(&bytes);
        }
        let value: Value = serde_json::from_slice(&buf)?;
        Ok::<String, anyhow::Error>(clean(s(&value["text"]), s(&cfg["language"])))
    }
    .await;
    let code = match &request {
        Ok(_) => 200,
        Err(e) => e
            .downcast_ref::<reqwest::Error>()
            .and_then(|e| e.status())
            .map_or(0, |s| s.as_u16()),
    };
    backoff.lock().unwrap().finish(&path, attempt, code);
    request.ok().filter(|t| !t.is_empty())
}

#[test]
fn speech_filter_and_waveform() -> Result<()> {
    assert_eq!(clean(" [тишина]… ", "ru"), "");
    assert_eq!(clean("запиши [тишина]", "ru"), "запиши [тишина]");
    assert_eq!(clean("你好", "ru-RU"), "");
    assert_eq!(clean("Beatles 1", "ru"), "Beatles 1");
    let mut data = [-0.004, 0., 0.002];
    normalize(&mut data);
    let (samples, rate) = opus::samples(&wav(&data))?;
    assert_eq!(rate, 16000);
    assert!((samples[0] + 0.5).abs() < 0.0001);
    assert!((samples[2] - 0.25).abs() < 0.0001);
    Ok(())
}
#[test]
fn late_transcript_cannot_clear_new_backoff() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("cooldown");
    let mut state = Backoff::default();
    let first = state.begin(&path).unwrap();
    let second = state.begin(&path).unwrap();
    state.finish(&path, second, 429);
    state.finish(&path, first, 200);
    assert!(state.begin(&path).is_none());
    assert!(Backoff::default().begin(&path).is_none());
    Ok(())
}
