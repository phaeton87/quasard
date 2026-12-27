//! Black-box checks with a fresh SQLite store, a local SSE producer and two station connections.
use anyhow::{Context, Result};
use axum::{Json, Router, body::Body, routing::post};
use futures_util::{SinkExt, StreamExt};
use kolonka_station::wire;
use reqwest::Client;
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    sync::Arc,
    time::Duration,
};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::{TcpListener, TcpStream},
    sync::Notify,
    time::sleep,
};
use tokio_rustls::{
    TlsConnector,
    rustls::{ClientConfig, RootCertStore, pki_types::ServerName},
};
use tokio_tungstenite::{
    WebSocketStream, client_async,
    tungstenite::{Message, client::IntoClientRequest},
};
#[derive(Default)]
struct Signals {
    release: Notify,
    dropped: Notify,
    race_cancelled: Notify,
}
struct Slow(Arc<Signals>);
impl Drop for Slow {
    fn drop(&mut self) {
        self.0.race_cancelled.notify_one();
    }
}
struct Watch(Arc<Signals>);
impl Drop for Watch {
    fn drop(&mut self) {
        self.0.dropped.notify_one();
    }
}
async fn fake(Json(d): Json<Value>, sig: Arc<Signals>) -> Body {
    assert_eq!(d["stream"], true);
    let text = d["messages"].as_array().unwrap().last().unwrap()["content"].clone();
    Body::from_stream(async_stream::stream! {
        let slow=text=="Добрый вечер."&&d["model"]=="isolated";
        let _slow=slow.then(||Slow(sig.clone()));
        let _watch=(text=="обрыв").then(||Watch(sig.clone()));
        let line=|v:&str|format!("data: {}\n\n",json!({"choices":[{"delta":{"content":v}}]}));
        if slow{yield Ok::<_,std::io::Error>(b": alive\n\n".to_vec());std::future::pending::<()>().await;}
        let local=d["model"]=="isolated-local";
        let mut first=line(if local{"Местная модель. "}else{"Проверка "}).into_bytes();
        let tail=first.split_off(first.iter().position(|b|*b>127).unwrap()+1);
        yield Ok::<_,std::io::Error>(first);
        yield Ok(tail);
        if text=="обрыв"||text=="проверка"{sig.release.notified().await;}
        yield Ok(format!("{}data: [DONE]\n\n",line(if local{"Второе предложение."}else{"связи"})).into_bytes());
    })
}
async fn websocket<T: AsyncRead + AsyncWrite + Unpin>(
    url: &str,
    socket: T,
) -> Result<WebSocketStream<T>> {
    let mut request = url.into_client_request()?;
    request
        .headers_mut()
        .insert("x-uprx-device-id", "test".parse()?);
    request
        .headers_mut()
        .insert("x-uprx-ssid", "trial".parse()?);
    Ok(client_async(request, socket).await?.0)
}
async fn frame<T: AsyncRead + AsyncWrite + Unpin>(ws: &mut WebSocketStream<T>) -> Result<Value> {
    let data = ws.next().await.context("socket closed")??;
    if data.is_binary() {
        return wire::read(&data.into_data(), false).map_err(anyhow::Error::msg);
    }
    Ok(serde_json::from_str(data.to_text()?)?)
}
fn certs(root: &Path) -> Result<()> {
    let status = Command::new("openssl")
        .args([
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-days",
            "1",
            "-subj",
            "/CN=localhost",
            "-addext",
            "subjectAltName=IP:127.0.0.1",
            "-addext",
            "basicConstraints=critical,CA:FALSE",
            "-keyout",
            "tls.key",
            "-out",
            "tls.crt",
        ])
        .current_dir(root)
        .stderr(Stdio::null())
        .status()?;
    anyhow::ensure!(status.success());
    Ok(())
}
async fn exercise(voice: bool) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    certs(root)?;
    let signal = Arc::new(Signals::default());
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let mock = listener.local_addr()?;
    let signals = signal.clone();
    let router = Router::new().route(
        "/v1/chat/completions",
        post(move |input| fake(input, signals.clone())),
    );
    let router = router.route(
        "/v1/audio/speech",
        post(|Json(body): Json<Value>| async move {
            assert_eq!(body["response_format"], "wav");
            assert!(!body["input"].as_str().unwrap().is_empty());
            wav()
        }),
    );
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let a = TcpListener::bind("127.0.0.1:0").await?;
    let b = TcpListener::bind("127.0.0.1:0").await?;
    let (plain, tls) = (a.local_addr()?, b.local_addr()?);
    fs::write(
        root.join("config.toml"),
        format!(
            r#"
[server]
host="127.0.0.1"
http_port={}
https_port={}
certfile="tls.crt"
keyfile="tls.key"
[llm]
model="isolated"
base_url="http://{mock}/v1"
fallback_base_url="http://{mock}/v1"
fallback_model="isolated-local"
preload_fallback=true
local_race_ms=50
hold_response_ms=500
[tts]
engine="openai"
base_url="http://{mock}/v1"
"#,
            plain.port(),
            tls.port()
        ),
    )?;
    let pem = fs::read(root.join("tls.crt"))?;
    let client = Client::builder()
        .no_proxy()
        .add_root_certificate(reqwest::Certificate::from_pem(&pem)?)
        .build()?;
    drop((a, b));
    let mut process = tokio::process::Command::new(env!("CARGO_BIN_EXE_kolonka-bridge"));
    process.env_clear();
    let mut tts = None;
    if voice && let Some(bin) = std::env::var_os("KOLONKA_TEST_TTS_BIN") {
        let bind = TcpListener::bind("127.0.0.1:0").await?;
        let addr = bind.local_addr()?;
        drop(bind);
        let mut synth = tokio::process::Command::new(bin)
            .current_dir(root)
            .env_clear()
            .env("PATH", "")
            .env("LD_LIBRARY_PATH", std::env::var("KOLONKA_ASR_LIB")?)
            .env(
                "SILERO_PACKAGE",
                std::env::var("KOLONKA_TEST_SILERO_PACKAGE")?,
            )
            .env("SILERO_PORT", addr.port().to_string())
            .env("SILERO_CPU_SIMPLE_JIT", "1")
            .env("OMP_NUM_THREADS", "2")
            .env("MKL_NUM_THREADS", "2")
            .kill_on_drop(true)
            .spawn()?;
        tokio::time::timeout(Duration::from_secs(100), async {
            loop {
                if client
                    .get(format!("http://{addr}/health"))
                    .send()
                    .await
                    .is_ok_and(|r| r.status() == 200)
                {
                    return Ok::<_, anyhow::Error>(());
                }
                ensure!(synth.try_wait()?.is_none(), "TTS startup failed");
                sleep(Duration::from_millis(100)).await;
            }
        })
        .await
        .context("TTS readiness timeout")??;
        let maps = fs::read_to_string(format!("/proc/{}/maps", synth.id().unwrap()))?;
        assert!(maps.contains("libtorch_cpu.so") && !maps.contains("libpython"));
        process
            .env("ALICE_TTS_BASE_URL", format!("http://{addr}/v1"))
            .env("ALICE_TTS_VOICE", "kseniya")
            .env("ALICE_TTS_ENGINE", "openai")
            .env("ALICE_TTS_PRELOAD_LOCAL", "true");
        tts = Some(synth);
    }
    if voice {
        let dst = root.join("alice_server/assets");
        fs::create_dir_all(&dst)?;
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../alice_server/assets/silero_vad.onnx"),
            dst.join("silero_vad.onnx"),
        )?;
        for key in [
            "KOLONKA_ASR_BIN",
            "KOLONKA_ASR_MODELS",
            "KOLONKA_ASR_LIB",
            "KOLONKA_ORT_LIBRARY",
        ] {
            process.env(key, std::env::var(key)?);
        }
        process
            .env("ALICE_ASR_PRELOAD_LOCAL", "true")
            .env("ALICE_ASR_PREVIEW_QUESTIONS", "true");
    }
    let mut child = process
        .current_dir(root)
        .env("PATH", "")
        .kill_on_drop(true)
        .spawn()?;
    let addr = format!("http://{plain}");
    let https = format!("https://{tls}");
    let base = format!("{https}/assistant");
    for _ in 0..200 {
        if client.get(format!("{addr}/_status")).send().await.is_ok() {
            break;
        }
        anyhow::ensure!(child.try_wait()?.is_none(), "bridge startup failed");
        sleep(Duration::from_millis(25)).await;
    }
    let maps = fs::read_to_string(format!("/proc/{}/maps", child.id().unwrap()))?;
    assert!(!maps.contains("libpython") && !maps.contains("kolonka_native.so"));
    for host in [&addr, &https] {
        for path in ["/_status", "/host.net/_status"] {
            assert_eq!(
                client
                    .get(format!("{host}{path}"))
                    .header("x-forwarded-for", "127.0.0.1")
                    .send()
                    .await?
                    .status(),
                403
            );
        }
        assert_eq!(
            client
                .post(format!("{host}/assistant/ask"))
                .send()
                .await?
                .status(),
            401
        );
    }
    let password = fs::read_to_string(root.join("data/admin_password.txt"))?;
    let auth = client
        .post(format!("{base}/login"))
        .header("origin", &https)
        .json(&json!({"username":"admin","password":password.trim()}))
        .send()
        .await?
        .error_for_status()?;
    let cookie = auth.headers()["set-cookie"].to_str()?;
    assert!(cookie.contains("HttpOnly") && cookie.contains("Secure"));
    let cookie = cookie.split(';').next().unwrap();
    let get = |path: &str| {
        client
            .get(format!("{base}/{path}"))
            .header("cookie", cookie)
    };
    let post = |path: &str, v: Value| {
        client
            .post(format!("{base}/{path}"))
            .header("cookie", cookie)
            .json(&v)
    };
    assert_eq!(
        post("settings", json!({}))
            .header("origin", "https://wrong.example")
            .send()
            .await?
            .status(),
        403
    );
    assert_eq!(
        get("data")
            .header("x-panel-session", "wrong")
            .send()
            .await?
            .status(),
        401
    );
    assert_eq!(
        get("profile").send().await?.json::<Value>().await?["role"],
        "admin"
    );
    post("item", json!({"title":"тест","kind":"note"}))
        .send()
        .await?
        .error_for_status()?;
    let data = get("data")
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    let note = &data["items"][0];
    assert_eq!(note["title"], "тест");
    let edit =
        json!({"id":note["id"],"revision":note["revision"],"title":"изменено","value":"описание"});
    post("note/edit", edit.clone())
        .send()
        .await?
        .error_for_status()?;
    assert_eq!(post("note/edit", edit).send().await?.status(), 409);
    let mut stream = post(
        "ask",
        json!({"text":"проверка","request_id":"test_session_001","temporary":true,"stream":true}),
    )
    .send()
    .await?
    .error_for_status()?;
    assert_eq!(stream.headers()["content-type"], "application/x-ndjson");
    let first: Value =
        serde_json::from_slice(&stream.chunk().await?.context("missing first frame")?)?;
    assert_eq!(first["seq"], 1);
    assert_eq!(first["text"], "Проверка ");
    signal.release.notify_one();
    let tail: Vec<Value> = stream
        .text()
        .await?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    assert_eq!(tail.len(), 2);
    assert_eq!(tail[0]["seq"], 2);
    assert_eq!(tail[1]["seq"], 3);
    assert_eq!(tail[1]["answer"], "Проверка связи");
    let mut stream = post(
        "ask",
        json!({"text":"обрыв","request_id":"test_session_002","temporary":true,"stream":true}),
    )
    .send()
    .await?
    .error_for_status()?;
    assert!(stream.chunk().await?.is_some());
    drop(stream);
    tokio::time::timeout(Duration::from_secs(4), signal.dropped.notified())
        .await
        .context("upstream not stopped")?;
    assert_eq!(
        get("data").send().await?.json::<Value>().await?["history"],
        json!([])
    );
    let result = post("ask", json!({"text":"запомнить ответ"}))
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    assert_eq!(result["answer"], "Проверка связи");
    assert_eq!(
        get("data").send().await?.json::<Value>().await?["history"][0]["content"],
        result["answer"]
    );
    let mut pending = post(
        "ask",
        json!({"text":"обрыв","request_id":"test_session_003","stream":true}),
    )
    .send()
    .await?
    .error_for_status()?;
    assert!(pending.chunk().await?.is_some());
    post("logout", json!({})).send().await?.error_for_status()?;
    tokio::time::timeout(Duration::from_secs(3), signal.dropped.notified())
        .await
        .context("model was still running after logout")?;
    assert!(pending.text().await?.trim().is_empty());
    assert_eq!(get("profile").send().await?.status(), 401);
    let mut ws = websocket(
        &format!("ws://{plain}/uni.ws"),
        TcpStream::connect(plain).await?,
    )
    .await?;
    let event = |ns: &str, kind: &str| {
        Message::Text(
            json!({"event":{"header":{"namespace":ns,"name":kind,"messageId":"m"},"payload":{}}})
                .to_string()
                .into(),
        )
    };
    ws.send(event("System", "SynchronizeState")).await?;
    assert_eq!(
        frame(&mut ws).await?["directive"]["payload"]["SessionId"],
        "trial"
    );
    assert_eq!(frame(&mut ws).await?["directive"]["header"]["name"], "Push");
    let mut roots = RootCertStore::empty();
    roots.add(rustls_pemfile::certs(&mut &pem[..]).next().unwrap()?)?;
    let cfg = ClientConfig::builder_with_provider(Arc::new(
        tokio_rustls::rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_protocol_versions(&[&tokio_rustls::rustls::version::TLS12])?
    .with_root_certificates(roots)
    .with_no_client_auth();
    let socket = TlsConnector::from(Arc::new(cfg))
        .connect(
            ServerName::IpAddress(tls.ip().into()),
            TcpStream::connect(tls).await?,
        )
        .await?;
    let mut wss = websocket(&format!("wss://{tls}/host.net/uni.ws"), socket).await?;
    wss.send(Message::Binary(
        wire::to_wire(
            json!({"Event":{"Header":{"MessageId":"m"},"SynchronizeStateRequest":{}}}),
            true,
        )
        .map_err(anyhow::Error::msg)?
        .into(),
    ))
    .await?;
    assert_eq!(
        frame(&mut wss).await?["Event"]["SynchronizeStateResponse"]["SessionId"],
        "trial"
    );
    assert!(frame(&mut wss).await?["Event"].get("Push").is_some());
    assert_eq!(
        client
            .get(format!("{addr}/_status"))
            .send()
            .await?
            .json::<Value>()
            .await?["connections"],
        json!({"test":2})
    );
    ws.send(event("Vins", "VoiceInput")).await?;
    assert_eq!(
        frame(&mut ws).await?["directive"]["header"]["name"],
        "InputStartAck"
    );
    let state = client
        .get(format!("{addr}/_status"))
        .send()
        .await?
        .json::<Value>()
        .await?;
    assert_eq!(state["busy"], true);
    assert_eq!(state["playing"], false);
    ws.send(Message::Text(
        json!({"streamcontrol":{"streamId":1,"action":0,"reason":8}})
            .to_string()
            .into(),
    ))
    .await?;
    loop {
        let d = frame(&mut ws).await?;
        if d["directive"]["payload"]["endOfUtt"] == true {
            assert_eq!(
                d["directive"]["payload"]["recognition"][0]["normalized"],
                "Тишина"
            );
            break;
        }
    }
    assert_eq!(frame(&mut ws).await?["streamcontrol"]["streamId"], 1);
    assert_eq!(
        frame(&mut ws).await?["directive"]["payload"]["voice_response"]["has_voice_response"],
        false
    );
    if voice {
        speech(&mut ws, false).await?;
        tokio::time::timeout(Duration::from_secs(4), signal.race_cancelled.notified())
            .await
            .context("loser not cancelled")?;
        speech(&mut ws, true).await?;
        let state = client
            .get(format!("{addr}/_status"))
            .send()
            .await?
            .json::<Value>()
            .await?;
        assert!(state["speech_until"].as_f64().unwrap() > 0.);
    }
    assert!(
        Command::new("kill")
            .args(["-TERM", &child.id().unwrap().to_string()])
            .status()?
            .success()
    );
    for reply in [ws.next().await, wss.next().await] {
        assert!(reply.unwrap()?.is_close());
    }
    assert!(child.wait().await?.success());
    if let Some(mut synth) = tts {
        synth.kill().await?;
    }
    server.abort();
    Ok(())
}
#[tokio::test]
async fn standalone_transport() -> Result<()> {
    tokio::time::timeout(Duration::from_secs(40), exercise(false)).await?
}

#[path = "../src/opus.rs"]
mod opus;
use anyhow::ensure;
fn wav() -> Vec<u8> {
    let mut bytes = b"RIFF".to_vec();
    bytes.extend(3236u32.to_le_bytes());
    bytes.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    bytes.extend(16000u32.to_le_bytes());
    bytes.extend(32000u32.to_le_bytes());
    bytes.extend(b"\x02\0\x10\0data");
    bytes.extend(3200u32.to_le_bytes());
    for i in 0..1600 {
        bytes.extend((((i as f32 * 0.12).sin() * 4000.) as i16).to_le_bytes());
    }
    bytes
}
async fn speech<T: AsyncRead + AsyncWrite + Unpin>(
    ws: &mut WebSocketStream<T>,
    late: bool,
) -> Result<()> {
    use kolonka_station::audio::{frame_stream, parse_stream_frame};
    let pcm = fs::read(
        Path::new(&std::env::var("KOLONKA_BRIDGE_FIXTURES")?).join(if late {
            "8.f32"
        } else {
            "1.f32"
        }),
    )?;
    let mut raw = kolonka_vad::samples(&pcm)?;
    if late {
        raw.extend([0.; 5440]);
        let addition =
            fs::read(Path::new(&std::env::var("KOLONKA_BRIDGE_FIXTURES")?).join("2.f32"))?;
        raw.extend(kolonka_vad::samples(&addition)?);
    }
    raw.extend([0.; 16000]);
    assert!(!opus::wav(&wav())?.is_empty());
    let audio = opus::encode(&raw, 16000)?;
    ws.send(Message::Text(json!({"event":{"header":{"namespace":"Vins","name":"VoiceInput","messageId":"request-test","streamId":3},"payload":{"enable_spotter_validation":true}}}).to_string().into())).await?;
    assert_eq!(
        frame(ws).await?["directive"]["header"]["name"],
        "InputStartAck"
    );
    ws.send(Message::Text(
        json!({"streamcontrol":{"streamId":3,"action":2}})
            .to_string()
            .into(),
    ))
    .await?;
    for part in audio.chunks(256) {
        ws.send(Message::Binary(frame_stream(3, part).into()))
            .await?;
    }
    ws.send(Message::Text(
        json!({"streamcontrol":{"streamId":3,"action":0,"reason":0}})
            .to_string()
            .into(),
    ))
    .await?;
    loop {
        let data = frame(ws).await?;
        let d = &data["directive"]["payload"];
        if d["endOfUtt"] == true {
            let heard = d["recognition"][0]["normalized"]
                .as_str()
                .context("no transcript")?;
            if late {
                assert!(
                    heard.to_lowercase().contains("птиц"),
                    "final phrase dropped: {heard}"
                );
            } else {
                assert_eq!(heard, "Добрый вечер.");
            }
            break;
        }
    }
    assert_eq!(frame(ws).await?["streamcontrol"]["streamId"], 3);
    assert_eq!(frame(ws).await?["directive"]["payload"]["valid"], 1);
    let result = frame(ws).await?;
    assert_eq!(
        result["directive"]["payload"]["voice_response"]["has_voice_response"],
        true
    );
    if !late {
        assert!(
            result["directive"]["payload"]["response"]["card"]["text"]
                .as_str()
                .unwrap()
                .starts_with("Местная модель.")
        );
    }
    let speak = frame(ws).await?;
    assert_eq!(speak["directive"]["header"]["name"], "Speak");
    let sid = speak["directive"]["header"]["streamId"]
        .as_u64()
        .context("no TTS stream")? as u32;
    let mut opus = vec![];
    loop {
        let msg = ws.next().await.context("no audio")??;
        if msg.is_text() {
            let close: Value = serde_json::from_str(msg.to_text()?)?;
            assert_eq!(close["streamcontrol"]["streamId"], sid);
            break;
        }
        let data = msg.into_data();
        let (id, buf) = parse_stream_frame(&data).map_err(anyhow::Error::msg)?;
        assert_eq!(id, sid);
        opus.extend_from_slice(buf);
    }
    assert_eq!(opus.windows(8).filter(|s| *s == b"OpusHead").count(), 1);
    let mut decoded = vec![];
    opus::Decoder::new()?.feed(&opus, &mut decoded)?;
    if !late {
        assert!(decoded.len() >= 3200);
    }
    assert!(decoded.len() >= 1600 && decoded.iter().any(|x| *x > 0.08));
    Ok(())
}
#[tokio::test]
#[ignore = "requires synthetic fixtures and local GigaAM worker"]
async fn offline_voice_websocket() -> Result<()> {
    tokio::time::timeout(Duration::from_secs(300), exercise(true)).await?
}
