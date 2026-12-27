//! Native station server. Both listeners share the same DB, dialog state and WS peers.
mod agenda;
mod audio;
mod board;
mod calc;
mod chat;
mod config;
mod db;
mod defaults;
mod devices;
mod dialog;
mod emby;
mod follow;
mod jobs;
mod local;
mod memory;
mod observations;
mod opus;
mod panel;
mod plans;
mod player;
mod prompt;
mod quasar;
mod recovery;
mod scenario;
mod schema;
mod semantic;
mod spoken;
mod station;
mod torrmon;
mod transcription;
mod transport;
mod tv;
mod warm;
mod web;
mod workspace;

use anyhow::{Context, Result, ensure};
use axum::{
    Json,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use config::Config;
use db::Db;
use openssl::{rand::rand_bytes, sha::sha256};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

type App = Arc<Bridge>;
type Params = HashMap<String, String>;

struct Bridge {
    cfg: Config,
    db: Db,
    web: reqwest::Client,
    devices: quasar::Devices,
    peers: station::Registry,
    chats: dialog::Hub,
    pending: follow::Questions,
    offers: torrmon::Offers,
    brief: Mutex<HashMap<String, (f64, Value)>>,
    login: Mutex<HashMap<String, Vec<f64>>>,
    voice: audio::Audio,
    player: player::Player,
    stop: CancellationToken,
}
fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}
fn int(t: &Value) -> i64 {
    t.as_i64().or_else(|| s(t).parse().ok()).unwrap_or_default()
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn hex(data: &[u8]) -> String {
    data.iter().map(|x| format!("{x:02x}")).collect()
}
fn random(n: usize) -> Result<Vec<u8>> {
    let mut data = vec![0; n];
    rand_bytes(&mut data)?;
    Ok(data)
}
fn token(n: usize) -> Result<String> {
    Ok(URL_SAFE_NO_PAD.encode(random(n)?))
}
fn private_file(path: &Path, bytes: &[u8], replace: bool) -> Result<()> {
    use std::{io::Write, os::unix::fs::OpenOptionsExt};
    let tmp = path.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = (|| -> Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        if replace {
            fs::rename(&tmp, path)?;
        } else {
            fs::hard_link(&tmp, path)?;
        }
        Ok(())
    })();
    let _ = fs::remove_file(tmp);
    result
}
fn header<'a>(h: &'a HeaderMap, name: &str) -> &'a str {
    h.get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
}
#[derive(Debug)]
struct Failure(StatusCode, String);
type Reply<T = Response> = std::result::Result<T, Failure>;
fn reject(code: u16, reason: &str) -> Failure {
    Failure(StatusCode::from_u16(code).unwrap(), reason.to_owned())
}
impl<E: Into<anyhow::Error>> From<E> for Failure {
    fn from(e: E) -> Self {
        let err = e.into();
        // Do not expose credentials, paths, model requests or database entries.
        if let Some(e) = err.downcast_ref::<rusqlite::Error>() {
            eprintln!("sqlite: {:?}", e.sqlite_error_code());
        } else if let Some(e) = err.downcast_ref::<std::io::Error>() {
            eprintln!("io: {:?}", e.kind());
        } else {
            eprintln!("request failed");
        }
        reject(500, "Внутренняя ошибка")
    }
}
impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"detail":self.1}))).into_response()
    }
}
fn response(v: Value) -> Response {
    Json(v).into_response()
}
#[tokio::main(worker_threads = 3)]
async fn main() -> Result<()> {
    let cfg = Config::load()?;
    fs::create_dir_all(&cfg.dir)?;
    let devices = quasar::Devices::new(&cfg.dir)?;
    let db = Db::open(&cfg.dir)?;
    let web = reqwest::Client::builder()
        .no_proxy()
        .connect_timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let app = Arc::new(Bridge {
        chats: Default::default(),
        pending: Default::default(),
        offers: Default::default(),
        cfg,
        devices,
        db,
        web,
        peers: Default::default(),
        voice: Default::default(),
        player: Default::default(),
        brief: Default::default(),
        login: Default::default(),
        stop: CancellationToken::new(),
    });
    transport::serve(app).await
}
