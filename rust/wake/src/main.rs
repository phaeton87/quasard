//! Continuous 16 kHz microphone tap. This listener can only cancel speech.
//! The station handles activation. No partial hypothesis can cause a command.
mod vosk;

use anyhow::{Result, ensure};
use regex::Regex;
use reqwest::{Url, blocking::Client};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use socket2::{Domain, Socket, Type};
use std::{
    env, fs, io,
    net::{Ipv4Addr, SocketAddrV4, UdpSocket},
    path::Path,
    sync::{
        LazyLock,
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};

const SECOND: Duration = Duration::from_secs(1);
const TRIM_INTERVAL: Duration = Duration::from_secs(300);
const DEFAULT_WORDS: &str = "говно,гавно,говна,говне,гoвно";
fn setting(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.into())
}
fn should_cancel(text: &str, mini: &[String]) -> bool {
    static END: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"^(?:(?:ну|эй|пожалуйста|алиса) )*",
            r"(?:(?:(?:да|но|ты|уже) ){0,2}заткнись(?: заткнись){0,2}(?: уже| ты| алиса)?|",
            r"завали ебало|ебало завали|не пизд[ие]|(?:иди|пошла) на ?хуй|",
            r"замолчи|выключись|стоп|stop)(?: пожалуйста)?$"
        ))
        .unwrap()
    });
    let mut words = Vec::new();
    for token in text.to_lowercase().split_whitespace() {
        let fixed = if token.trim_matches(['.', ',', '!', '?']) == "stop" {
            token.to_string()
        } else {
            token
                .chars()
                .map(|c| match c {
                    'a' => 'а',
                    'c' => 'с',
                    'e' => 'е',
                    'o' => 'о',
                    'x' => 'х',
                    'p' => 'р',
                    'k' => 'к',
                    'm' => 'м',
                    't' => 'т',
                    'h' => 'н',
                    'y' => 'у',
                    _ => c,
                })
                .collect::<String>()
        };
        if fixed.trim_matches(['.', ',', '!', '?', ';', ':', '—', '-']) == "заткнись" {
            return true;
        }
        words.extend(
            fixed
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .filter(|s| !s.is_empty())
                .map(|w| w.replace('ё', "е")),
        );
    }
    let mut rest = words.as_slice();
    let skip = usize::from(matches!(
        rest.first().map(String::as_str),
        Some("эй" | "ну" | "слушай" | "да")
    ));
    if rest.get(skip).is_some_and(|s| mini.contains(s)) {
        rest = &rest[skip + 1..];
    }
    for _ in 0..2 {
        let skip = usize::from(matches!(
            rest.first().map(String::as_str),
            Some("эй" | "слушай")
        ));
        if rest.get(skip).is_some_and(|s| wake_name(s)) {
            rest = &rest[skip + 1..];
        } else {
            break;
        }
    }
    let phrase = rest
        .iter()
        .enumerate()
        .filter(|(i, w)| i + 1 == rest.len() || !wake_name(w))
        .map(|(_, s)| s.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    END.is_match(&phrase)
}
fn wake_name(s: &str) -> bool {
    matches!(s, "алиса" | "алис" | "олиса" | "малиса" | "яндекс")
}

struct Bridge {
    http: Client,
    url: Url,
    device: String,
}
impl Bridge {
    fn cancel(&mut self) -> Result<()> {
        if self.device.is_empty() {
            let status = self
                .http
                .get(self.url.join("/_status")?)
                .timeout(SECOND * 5)
                .send()?
                .error_for_status()?
                .json::<Value>()?;
            self.device = status["devices"][0]["id"].as_str().unwrap_or("").to_owned();
        }
        ensure!(!self.device.is_empty(), "missing device");
        let mut url = self.url.join("/_cancel/")?;
        url.path_segments_mut()
            .unwrap()
            .pop_if_empty()
            .push(&self.device);
        let result = self
            .http
            .post(url)
            .json(&json!({}))
            .send()?
            .error_for_status()?
            .json::<Value>()?;
        ensure!(result["status"] == "ok", "bridge refused cancellation");
        Ok(())
    }
    fn run(mut self, jobs: Receiver<Instant>) {
        let mut next = None;
        let mut wait = SECOND;
        for event in jobs {
            if next.is_some_and(|t| event < t) {
                continue;
            }
            if self.cancel().is_ok() {
                eprintln!("Диалог прерван");
                next = Some(Instant::now() + SECOND);
                wait = SECOND;
            } else {
                eprintln!("Не удалось прервать диалог");
                next = Some(Instant::now() + wait);
                wait = (wait * 2).min(SECOND * 30);
            }
        }
    }
}

fn trim() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: glibc returns free pages without changing any live allocation.
    unsafe {
        libc::malloc_trim(0);
    }
}

fn listen(model: &vosk::Model) -> Result<()> {
    let mut decoder = model.decoder()?;
    let port = setting("WAKE_PORT", "5999")
        .trim()
        .parse::<i64>()
        .unwrap_or(5999)
        .clamp(1, 65535) as u16;
    let allowed = setting("WAKE_SENDER_PREFIX", "");
    let words = setting("WAKE_WORDS", DEFAULT_WORDS)
        .split(',')
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, None)?;
    socket.set_reuse_address(true)?;
    socket.set_recv_buffer_size(512 * 1024)?;
    socket.set_read_timeout(Some(Duration::from_millis(250)))?;
    socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port).into())?;
    let socket: UdpSocket = socket.into();
    let bridge = Bridge {
        http: Client::builder()
            .no_proxy()
            .timeout(SECOND * 15)
            .redirect(reqwest::redirect::Policy::none())
            .build()?,
        url: setting("BRIDGE_URL", "http://127.0.0.1:9080").parse()?,
        device: setting("DEVICE_ID", ""),
    };
    // No queue of stale stop commands if the bridge is slow.
    let (tx, rx) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("cancel".into())
        .spawn(move || bridge.run(rx))?;
    let trimming = setting("VOSK_TRIM_IDLE", "") == "1";
    let mut next_trim = Instant::now() + TRIM_INTERVAL;
    let mut buf = [0u8; 4097];
    let mut last = Instant::now();
    let (mut reported, mut active, mut failures, mut drops) = (false, false, 0, 0u64);
    eprintln!("Слушаю UDP :{port} только для прерывания ответа");
    loop {
        let report = match socket.recv_from(&mut buf) {
            Ok((n, addr)) => {
                failures = 0;
                if !(1..=4096).contains(&n) || !addr.ip().to_string().starts_with(&allowed) {
                    drops += 1;
                    if drops % 1000 == 1 {
                        eprintln!("Отброшено пакетов с микрофона: {drops}");
                    }
                    continue;
                }
                reported = false;
                last = Instant::now();
                active = true;
                decoder.push(&buf[..n])
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                if !reported && last.elapsed() > SECOND * 30 {
                    eprintln!("Нет аудио с колонки более 30 с");
                    reported = true;
                }
                // A stopped tap has no trailing silence. Finish that stream
                // exactly once. Never reset the decoder on a continuous tap.
                if !active || last.elapsed() <= Duration::from_millis(800) {
                    continue;
                }
                active = false;
                let result = decoder.finish();
                decoder.reset();
                result.map(Some)
            }
            Err(e) => {
                failures += 1;
                if failures >= 100 {
                    return Err(e.into());
                }
                thread::sleep(Duration::from_millis(50));
                continue;
            }
        };
        let json = match report {
            Ok(Some(s)) => s,
            Ok(None) => continue,
            Err(e) => {
                decoder.reset();
                active = false;
                eprintln!("{e}");
                continue;
            }
        };
        if let Ok(v) = serde_json::from_str::<Value>(&json)
            && v["text"].as_str().is_some_and(|t| should_cancel(t, &words))
            && let Err(mpsc::TrySendError::Disconnected(_)) = tx.try_send(Instant::now())
        {
            anyhow::bail!("cancel worker disconnected");
        }
        if trimming && Instant::now() >= next_trim {
            trim();
            next_trim = Instant::now() + TRIM_INTERVAL;
        }
    }
}

fn replay(model: &vosk::Model, folder: &Path) -> Result<()> {
    let mut decoder = model.decoder()?;
    let mut stream = Vec::new();
    for i in 0..10 {
        stream.extend(fs::read(folder.join(format!("{i}.raw")))?);
    }
    let size = stream.len();
    stream.resize(size + 32000, 0);
    let mut hash = Sha256::new();
    let (mut count, mut bytes, mut next) = (0, 0, 300 * 32000);
    let start = Instant::now();
    let mut first = None;
    for i in 0..105 {
        let n = if i % 3 == 0 { size } else { stream.len() };
        for block in stream[..n].chunks(1024) {
            bytes += block.len();
            if let Some(report) = decoder.push(block)? {
                first.get_or_insert(start.elapsed());
                hash.update(report);
                count += 1;
                if bytes >= next && setting("VOSK_TRIM_IDLE", "") == "1" {
                    trim();
                    next = bytes + 300 * 32000;
                }
            }
        }
    }
    hash.update(decoder.finish()?);
    println!(
        "results={count} seconds={} transcript_sha256={:x} first={first:?} total={:?}",
        bytes as f64 / 32000.0,
        hash.finalize(),
        start.elapsed()
    );
    for line in fs::read_to_string("/proc/self/smaps_rollup")?
        .lines()
        .filter(|line| {
            line.starts_with("Pss:")
                || line.starts_with("SwapPss:")
                || line.starts_with("Pss_Anon:")
        })
    {
        println!("{line}");
    }
    Ok(())
}

fn main() -> Result<()> {
    let model = vosk::Model::load(
        Path::new(&setting("VOSK_LIBRARY", "/opt/kolonka/lib/libvosk.so")),
        Path::new(&setting(
            "VOSK_MODEL",
            "/opt/kolonka/models/vosk-model-small-ru-0.22",
        )),
    )?;
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => listen(&model),
        [opt, dir] if opt == "--replay" => replay(&model, Path::new(dir)),
        _ => anyhow::bail!("usage: kolonka-wake [--replay FIXTURES]"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn final_commands() {
        let words = DEFAULT_WORDS
            .split(',')
            .map(String::from)
            .collect::<Vec<_>>();
        for phrase in [
            "эй гoвно выключись",
            "заткнись и гавно",
            "STOP!",
            "Алиса, замолчи пожалуйста",
            "привет заткнись!",
            "пожалуйста, стоп",
            "cтoп",
            "завали ебало",
            "не пизде",
            "пошла на хуй",
        ] {
            assert!(should_cancel(phrase, &words), "{phrase}");
        }
        for phrase in [
            "переключись",
            "выключи свет",
            "заткниська",
            "включи песню стоп",
            "выключи музыку",
            "стоп музыка",
            "эй говно",
            "какая погода",
            "",
            "заткниська",
        ] {
            assert!(!should_cancel(phrase, &words), "{phrase}");
        }
    }
}
