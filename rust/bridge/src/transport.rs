use super::*;
use axum::{
    Extension, Router,
    body::to_bytes,
    extract::{FromRequestParts, Request, State, ws::WebSocketUpgrade},
};
use hyper_util::{
    rt::{TokioExecutor, TokioIo},
    server::conn::auto::Builder,
    service::TowerToHyperService,
};
use std::{io::BufReader, net::SocketAddr};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::TcpListener,
    task::JoinSet,
};
use tokio_rustls::{TlsAcceptor, rustls::ServerConfig};

fn tls(app: &App) -> Result<TlsAcceptor> {
    let open =
        |k: &str| fs::File::open(app.cfg.root.join(s(&app.cfg["server"][k]))).map(BufReader::new);
    let certs = rustls_pemfile::certs(&mut open("certfile")?).collect::<std::io::Result<_>>()?;
    let key = rustls_pemfile::private_key(&mut open("keyfile")?)?.context("missing server key")?;
    let provider = tokio_rustls::rustls::crypto::aws_lc_rs::default_provider();
    let mut config = ServerConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(certs, key)?;
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(TlsAcceptor::from(Arc::new(config)))
}
pub async fn serve(app: App) -> Result<()> {
    let server = &app.cfg["server"];
    let mut sockets = vec![];
    for (name, secure) in [("http_port", false), ("https_port", true)] {
        let port = u16::try_from(int(&server[name]))?;
        if port == 0 {
            continue;
        }
        let listener = TcpListener::bind((s(&server["host"]), port)).await?;
        sockets.push((listener, if secure { Some(tls(&app)?) } else { None }));
    }
    ensure!(!sockets.is_empty(), "no active listener");
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    let mut tasks = JoinSet::new();
    for (listener, acceptor) in sockets {
        tasks.spawn(listen(app.clone(), listener, acceptor));
    }
    let plans = tokio::spawn(plans::run(app.clone()));
    let jobs = tokio::spawn(jobs::run(app.clone()));
    let warm = tokio::spawn(warm::run(app.clone()));
    let voice = tokio::spawn(audio::preload(app.clone()));
    eprintln!("kolonka-bridge listeners ready");
    tokio::select! {
        _=term.recv()=>{},
        _=tokio::signal::ctrl_c()=>{},
        reason=tasks.join_next()=>{app.stop.cancel();anyhow::bail!("listener stopped: {reason:?}");},
    }
    app.stop.cancel();
    let _ = tokio::time::timeout(Duration::from_secs(5), async {
        while tasks.join_next().await.is_some() {}
        while !app.peers.ids().is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let _ = jobs.await;
        let _ = plans.await;
        let _ = voice.await;
        let _ = warm.await;
    })
    .await;
    Ok(())
}
#[derive(Clone, Copy)]
pub struct Peer {
    pub addr: SocketAddr,
    pub secure: bool,
}
async fn listen(app: App, listener: TcpListener, tls: Option<TlsAcceptor>) -> Result<()> {
    let mut connections = JoinSet::new();
    let router = Router::new().fallback(route).with_state(app.clone());
    loop {
        tokio::select! {
            _=app.stop.cancelled()=>break,
            Some(_)=connections.join_next()=>{},
            result=listener.accept()=>{
                let (socket,addr)=result?;
                if connections.len()>=512{continue;}
                let _=socket.set_nodelay(true);
                let acceptor=tls.clone();
                let router=router.clone().layer(Extension(Peer{addr,secure:acceptor.is_some()}));
                let stop=app.stop.clone();
                connections.spawn(async move{
                    if let Some(tls)=acceptor{
                        if let Ok(Ok(io))=tokio::time::timeout(Duration::from_secs(10),tls.accept(socket)).await{
                            handle(io,router,stop).await;
                        }
                    }else{handle(socket,router,stop).await;}
                });
            }
        }
    }
    while connections.join_next().await.is_some() {}
    Ok(())
}
async fn handle<T: AsyncRead + AsyncWrite + Send + Unpin + 'static>(
    socket: T,
    router: Router,
    stop: CancellationToken,
) {
    let mut builder = Builder::new(TokioExecutor::new()).http1_only();
    builder
        .http1()
        .timer(hyper_util::rt::TokioTimer::new())
        .header_read_timeout(Duration::from_secs(12));
    let conn = builder
        .serve_connection_with_upgrades(TokioIo::new(socket), TowerToHyperService::new(router));
    tokio::pin!(conn);
    tokio::select! {
        _=&mut conn=>{},
        _=stop.cancelled()=>{conn.as_mut().graceful_shutdown();let _=conn.await;}
    }
}
fn internal(path: &str) -> bool {
    [
        "/_status",
        "/_say",
        "/_directive",
        "/_listen",
        "/_cancel",
        "/_music",
    ]
    .iter()
    .any(|prefix| path.starts_with(prefix))
}
async fn route(State(app): State<App>, Extension(peer): Extension<Peer>, req: Request) -> Reply {
    let (mut parts, body) = req.into_parts();
    let path = parts.uri.path();
    let (_, normalized) = kolonka_station::session::host_path(header(&parts.headers, "host"), path);
    let path = normalized.as_deref().unwrap_or(path);
    if internal(path)
        && (!matches!(peer.addr.ip(),std::net::IpAddr::V4(v) if v==std::net::Ipv4Addr::LOCALHOST)
            && peer.addr.ip() != std::net::Ipv6Addr::LOCALHOST
            || parts.headers.contains_key("x-real-ip")
            || parts.headers.contains_key("x-forwarded-for"))
    {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({"status":"error","error":"эндпоинт только локальный"})),
        )
            .into_response());
    }
    // The public reverse proxy serves the panel. Station protocols are LAN-only.
    if path != "/assistant" && !path.starts_with("/assistant/") {
        let lan = match peer.addr.ip() {
            std::net::IpAddr::V4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
            std::net::IpAddr::V6(ip) => {
                ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
            }
        };
        if !lan
            || ["forwarded", "x-real-ip", "x-forwarded-for"]
                .iter()
                .any(|h| parts.headers.contains_key(*h))
        {
            return Err(reject(403, "Доступ только из локальной сети"));
        }
    }
    if path == "/uni.ws" {
        let id = header(&parts.headers, "x-uprx-device-id");
        if id.is_empty() || id == "unknown" || id.len() > 200 || id.starts_with("acc:") {
            return Err(reject(400, "Нужен идентификатор станции"));
        }
        let upgrade = WebSocketUpgrade::from_request_parts(&mut parts, &())
            .await
            .map_err(|_| reject(400, "Нужен WebSocket"))?;
        return Ok(upgrade
            .max_message_size(16 * 1024 * 1024)
            .on_upgrade(move |socket| station::session(app, socket, parts.headers)));
    }
    if !header(&parts.headers, "upgrade").is_empty() {
        return Err(reject(403, "WebSocket недоступен"));
    }
    let params: Params = url::form_urlencoded::parse(parts.uri.query().unwrap_or("").as_bytes())
        .into_owned()
        .collect();
    let data = tokio::time::timeout(Duration::from_secs(15), to_bytes(body, 4 * 1024 * 1024))
        .await
        .map_err(|_| reject(408, "Истекло время чтения"))?
        .map_err(|_| reject(413, "Превышен размер запроса"))?;
    let method = parts.method.as_str();
    if path == "/assistant" || path.starts_with("/assistant/") {
        return panel::route(
            app,
            peer,
            method,
            &path[10..],
            &parts.headers,
            &data,
            params,
        )
        .await;
    }
    if internal(path) {
        return station::control(app, method, path, &data).await;
    }
    let path = path.to_owned();
    tokio::task::spawn_blocking(move || {
        quasar::handle(&app, parts.method.as_str(), &path, params, &data)
    })
    .await?
}
