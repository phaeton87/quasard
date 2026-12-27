//! HTTP interface consumed by the station's legacy GStreamer player.
mod cache;
mod ranges;

use axum::{
    Json, Router,
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
    serve::ListenerExt,
};
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use std::{
    env,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{fs, net::TcpListener, signal, sync::Mutex};

struct Proxy {
    base: Url,
    jwt_file: PathBuf,
    client: Client,
    media: Mutex<Option<MediaToken>>,
    cache: cache::Cache,
}

struct MediaToken {
    token: String,
    jwt: String,
    issued: Instant,
}

struct Error(StatusCode, &'static str);

#[derive(Serialize)]
struct Detail {
    detail: &'static str,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (self.0, Json(Detail { detail: self.1 })).into_response()
    }
}

impl From<std::io::Error> for Error {
    fn from(_: std::io::Error) -> Self {
        Self(StatusCode::INTERNAL_SERVER_ERROR, "cache unavailable")
    }
}

// Never expose reqwest's error URL. The transcode query contains a media token.
impl From<reqwest::Error> for Error {
    fn from(_: reqwest::Error) -> Self {
        Self(StatusCode::BAD_GATEWAY, "upstream error")
    }
}

fn upstream(response: reqwest::Response) -> Result<reqwest::Response, Error> {
    if response.status().is_success() {
        Ok(response)
    } else {
        Err(Error(response.status(), "upstream refused"))
    }
}

impl Proxy {
    async fn jwt(&self) -> Result<String, Error> {
        fs::read_to_string(&self.jwt_file)
            .await
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .ok_or(Error(StatusCode::BAD_GATEWAY, "credential unavailable"))
    }

    fn url(&self, segments: &[&str]) -> Url {
        let mut url = self.base.clone();
        url.path_segments_mut()
            .expect("validated API base")
            .pop_if_empty()
            .extend(segments);
        url
    }

    async fn media_token(&self, jwt: &str) -> Result<String, Error> {
        #[derive(Deserialize)]
        struct Auth {
            token: String,
        }
        let mut cache = self.media.lock().await;
        if let Some(c) = cache.as_ref()
            && c.issued.elapsed() < Duration::from_secs(300)
            && c.jwt == jwt
        {
            return Ok(c.token.clone());
        }
        let auth: Auth = self
            .client
            .get(self.url(&["api", "auth", "media-token"]))
            .bearer_auth(jwt)
            .timeout(Duration::from_secs(15))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        if auth.token.is_empty() {
            return Err(Error(StatusCode::BAD_GATEWAY, "empty media token"));
        }
        *cache = Some(MediaToken {
            token: auth.token.clone(),
            jwt: jwt.to_owned(),
            issued: Instant::now(),
        });
        Ok(auth.token)
    }
}

#[derive(Deserialize)]
struct Params {
    bitrate: Option<String>,
}

async fn track(
    State(proxy): State<Arc<Proxy>>,
    Path(id): Path<String>,
    Query(params): Query<Params>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    let number = |raw: &str| {
        raw.trim()
            .parse::<i64>()
            .map_err(|_| Error(StatusCode::UNPROCESSABLE_ENTITY, "expected integer"))
    };
    let id = number(&id)?;
    let bitrate = number(params.bitrate.as_deref().unwrap_or("320"))?;
    if id < 1 || !(64..=320).contains(&bitrate) {
        return Err(Error(StatusCode::BAD_REQUEST, "invalid track or bitrate"));
    }
    let file = proxy.cache.open(&proxy, id, bitrate).await?;
    ranges::serve(file, &headers).await
}

async fn radio(State(proxy): State<Arc<Proxy>>, Path(id): Path<String>) -> Result<Response, Error> {
    if matches!(id.as_str(), "." | "..") || id.contains('/') {
        return Err(Error(StatusCode::NOT_FOUND, "Not Found"));
    }
    let url = proxy.url(&["api", "radio", "stream", &id]);
    let response = upstream(
        proxy
            .client
            .get(url)
            .bearer_auth(proxy.jwt().await?)
            .send()
            .await?,
    )?;
    // No total timeout on live radio. Dropping the downstream body drops the upstream.
    Ok((
        [(header::CONTENT_TYPE, "audio/mpeg")],
        Body::from_stream(response.bytes_stream()),
    )
        .into_response())
}

async fn shutdown() {
    let mut term = signal::unix::signal(signal::unix::SignalKind::terminate()).expect("SIGTERM");
    tokio::select! {
        _ = term.recv() => {},
        _ = signal::ctrl_c() => {},
    }
}

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let setting =
        |name: &str, fallback: &str| env::var(name).unwrap_or_else(|_| fallback.to_owned());
    let base = Url::parse(&setting("ZGPD_BASE", "http://127.0.0.1:8001"))?;
    if !matches!(base.scheme(), "http" | "https")
        || base.host().is_none()
        || base.query().is_some()
        || base.fragment().is_some()
    {
        return Err("invalid ZGPD_BASE".into());
    }
    let proxy = Arc::new(Proxy {
        base,
        jwt_file: setting("ZGPD_TOKEN_FILE", "/opt/kolonka/data/zgpd_token.txt").into(),
        client: Client::builder()
            .user_agent("kolonka-proxy")
            .no_proxy()
            .connect_timeout(Duration::from_secs(10))
            .build()?,
        media: Mutex::default(),
        cache: cache::Cache::new(
            setting("KOLONKA_MUSIC_CACHE", "/opt/kolonka/data/music-cache").into(),
        ),
    });
    let app = Router::new()
        .route(
            "/health",
            get(|| async { Json(std::collections::BTreeMap::from([("status", "ok")])) }),
        )
        .route("/t/{id}", get(track))
        .route("/r/{id}", get(radio))
        .with_state(proxy);
    let listener = TcpListener::bind(setting("KOLONKA_PROXY_BIND", "0.0.0.0:8085")).await?;
    eprintln!("kolonka-proxy listening on {}", listener.local_addr()?);
    // Headers and the first small range can be separate writes. Waiting for
    // the header ACK delays the start of playback on persistent connections.
    let listener = listener.tap_io(|socket| {
        if let Err(err) = socket.set_nodelay(true) {
            eprintln!("TCP_NODELAY failed: {err}");
        }
    });
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}
