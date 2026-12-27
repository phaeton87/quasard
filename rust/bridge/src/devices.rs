//! Household services. Targets and credentials only come from the local installation.
use super::*;
use base64::engine::general_purpose::STANDARD;
use futures_util::{SinkExt, StreamExt};
use reqwest::Method;
use std::{env, net::Ipv4Addr};
use tokio::{
    sync::Mutex as AsyncMutex,
    time::{sleep, timeout},
};
use tokio_tungstenite::{client_async, tungstenite::Message};
static LOTOK: AsyncMutex<()> = AsyncMutex::const_new(());
static TV: AsyncMutex<()> = AsyncMutex::const_new(());
pub fn room(t: &str) -> Option<&'static str> {
    Some(match t {
        "коридор" | "коридоре" => "коридор",
        "кабинет" | "кабинете" => "кабинет",
        "прихожая" | "прихожую" | "прихожей" => "прихожая",
        "кухня" | "кухню" | "кухне" => "кухня",
        "спальня" | "спальню" | "спальне" => "спальня",
        "гостиная" | "гостиную" | "гостиной" => "гостиная",
        "все" | "всю квартиру" | "все комнаты" | "везде" => "все",
        _ => return None,
    })
}
pub async fn account(kind: &str) -> Result<(PathBuf, Value)> {
    let key = format!("{}_ACCOUNT", kind.to_uppercase());
    let path = env::var_os(key)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("/opt/kolonka/home/{kind}-account.json")));
    let d: Value = serde_json::from_slice(&tokio::fs::read(&path).await?)?;
    ensure!(d.is_object(), "invalid account");
    Ok((path, d))
}
async fn lotok(app: &Bridge, route: &str, body: Option<Value>) -> Result<Value> {
    let _lock = LOTOK.lock().await;
    let (path, mut cfg) = account("lotok").await?;
    let base = s(&cfg["base_url"]).trim_end_matches('/').to_owned();
    for attempt in 0..2 {
        let url = format!("{base}{route}");
        let req = if let Some(data) = &body {
            app.web.post(url).json(data)
        } else {
            app.web.get(url)
        };
        let res = req
            .timeout(Duration::from_secs(20))
            .bearer_auth(s(&cfg["token"]))
            .send()
            .await?;
        if res.status() != 401 || attempt > 0 {
            return Ok(res.error_for_status()?.json().await?);
        }
        let token: Value = app
            .web
            .post(format!("{base}/auth/login"))
            .timeout(Duration::from_secs(10))
            .json(&json!({"username":cfg["username"],"password":cfg["password"]}))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        ensure!(!s(&token["token"]).is_empty(), "lotok login");
        cfg["token"] = token["token"].clone();
        private_file(&path, &serde_json::to_vec(&cfg)?, true)?;
    }
    anyhow::bail!("login failed")
}
async fn clean(app: &Bridge, key: &str) -> Result<String> {
    let state = lotok(app, "/device", None).await?;
    if state["state"] == "cleaning" && key == "start_clean_up" {
        return Ok("Лоток уже очищается.".into());
    }
    let available = state["actions"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["id"] == key));
    ensure!(
        available.is_some_and(|a| a["enabled"] == true),
        "action unavailable"
    );
    let serial = component(s(&state["serial"]))?;
    let route = format!("/devices/{serial}/actions");
    let mut result = lotok(app, &route, Some(json!({"action":key}))).await?["action"].take();
    let start = std::time::Instant::now();
    while result["phase"] == "sending" && start.elapsed() < Duration::from_secs(10) {
        sleep(Duration::from_millis(250)).await;
        let id = component(s(&result["id"]))?;
        result = lotok(app, &format!("{route}/{id}"), None).await?;
    }
    ensure!(
        matches!(s(&result["phase"]), "accepted" | "running" | "completed")
            && result["confirmed"] == true,
        "lotok did not confirm"
    );
    Ok(if key == "start_clean_up" {
        "Начинаю очистку лотка."
    } else {
        "Разравниваю наполнитель."
    }
    .into())
}
pub fn component(t: &str) -> Result<&str> {
    ensure!(
        !t.is_empty()
            && t.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
        "invalid device identifier"
    );
    Ok(t)
}
pub async fn vacuum(app: &Bridge, action: &str, data: &Value) -> Result<Value> {
    let base = env::var("VACUUM_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:9086".into());
    let url = format!("{}/{action}", base.trim_end_matches('/'));
    let req = match action {
        "status" => app.web.get(url),
        "clean" => app.web.post(url).json(data),
        "dock" | "pause" | "stop" | "resume" => app.web.post(url),
        _ => anyhow::bail!("unsupported vacuum action"),
    };
    let answer: Value = req
        .timeout(Duration::from_secs(30))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(
        action == "status" || answer["status"] == "ok",
        "vacuum rejected action"
    );
    Ok(answer)
}
pub async fn emby(
    app: &Bridge,
    method: Method,
    route: &str,
    query: &[(&str, &str)],
    body: Option<&Value>,
) -> Result<Value> {
    let (_, config) = account("emby").await?;
    let base = s(&config["base_url"]).trim_end_matches('/');
    let mut req = app
        .web
        .request(method, format!("{base}{route}"))
        .header("x-emby-token", s(&config["api_key"]))
        .query(query)
        .timeout(Duration::from_secs(15));
    if let Some(b) = body {
        req = req.json(b);
    }
    let response = req.send().await?.error_for_status()?.bytes().await?;
    if response.is_empty() {
        return Ok(json!({}));
    }
    Ok(serde_json::from_slice(&response)?)
}
fn ip(cfg: &Value) -> Result<Ipv4Addr> {
    let addr = s(&cfg["tv_ip"]).parse::<Ipv4Addr>()?;
    ensure!(addr.is_private() || addr.is_loopback(), "TV outside LAN");
    Ok(addr)
}
async fn power(app: &Bridge, cfg: &Value) -> Result<String> {
    let state: Value = app
        .web
        .get(format!("http://{}:8001/api/v2/", ip(cfg)?))
        .timeout(Duration::from_millis(1500))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(s(&state["device"]["PowerState"]).to_owned())
}
async fn remote(cfg: &Value, command: Value) -> Result<()> {
    let addr = ip(cfg)?;
    let mut url = url::Url::parse(&format!(
        "wss://{addr}:8002/api/v2/channels/samsung.remote.control"
    ))?;
    url.query_pairs_mut()
        .append_pair("name", &STANDARD.encode("Kolonka"));
    if let Some(token) = cfg["tv_token"].as_str() {
        url.query_pairs_mut().append_pair("token", token);
    }
    let (path, mut stored) = account("emby").await?;
    let tls = tv::connect(addr, cfg, &path).await?;
    let (mut ws, _) = client_async(url.as_str(), tls).await?;
    for _ in 0..8 {
        let msg = ws.next().await.context("remote ended")??;
        if !msg.is_text() {
            continue;
        }
        let event: Value = serde_json::from_str(msg.to_text()?)?;
        if event["event"] == "ms.channel.connect" {
            if let Some(token) = event["data"]["token"].as_str().filter(|v| !v.is_empty()) {
                stored["tv_token"] = json!(token);
                private_file(&path, &serde_json::to_vec(&stored)?, true)?;
            }
            ws.send(Message::Text(command.to_string().into())).await?;
            return Ok(());
        }
    }
    anyhow::bail!("remote not ready")
}
async fn television(app: &Bridge, on: bool) -> Result<String> {
    let _lock = TV.lock().await;
    let (_, cfg) = account("emby").await?;
    let addr = ip(&cfg)?;
    let state = power(app, &cfg).await.unwrap_or_default();
    if !on {
        if state == "standby" {
            return Ok("Телевизор в режиме ожидания.".into());
        }
        ensure!(state == "on", "unknown TV state");
        let cmd = json!({"method":"ms.remote.control","params":{"Cmd":"Click","DataOfCmd":"KEY_POWER","Option":"false","TypeOfRemote":"SendRemoteKey"}});
        timeout(Duration::from_secs(12), remote(&cfg, cmd)).await??;
        for _ in 0..8 {
            sleep(Duration::from_millis(500)).await;
            if power(app, &cfg).await.is_ok_and(|s| s == "standby") {
                return Ok("Телевизор выключен.".into());
            }
        }
        anyhow::bail!("power state unconfirmed")
    }
    if state != "on" {
        let mac = s(&cfg["tv_mac"]).replace(':', "");
        ensure!(
            mac.len() == 12 && mac.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid MAC"
        );
        let bytes = (0..12)
            .step_by(2)
            .map(|i| u8::from_str_radix(&mac[i..i + 2], 16))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut packet = vec![255u8; 6];
        packet.extend(bytes.repeat(16));
        let sock = tokio::net::UdpSocket::bind(("0.0.0.0", 0)).await?;
        sock.set_broadcast(true)?;
        let [a, b, c, _] = addr.octets();
        for attempt in 0..8 {
            if attempt % 3 == 0 {
                for port in [7, 9] {
                    sock.send_to(&packet, (Ipv4Addr::new(a, b, c, 255), port))
                        .await?;
                }
            }
            sleep(Duration::from_secs(1)).await;
            if power(app, &cfg).await.is_ok_and(|s| s == "on") {
                break;
            }
        }
        ensure!(power(app, &cfg).await? == "on", "TV did not wake");
    }
    let id = component(cfg["tv_app_id"].as_str().unwrap_or("3201606009872"))?;
    let url = format!("http://{addr}:8001/api/v2/applications/{id}");
    for attempt in 0..5 {
        if let Ok(state) = app
            .web
            .get(&url)
            .timeout(Duration::from_secs(2))
            .send()
            .await
            && let Ok(v) = state.json::<Value>().await
            && v["visible"] == true
        {
            return Ok("Телевизор включён, Emby открыт.".into());
        }
        if attempt == 0 {
            let _ = app
                .web
                .post(&url)
                .timeout(Duration::from_secs(2))
                .send()
                .await;
        }
        sleep(Duration::from_secs(1)).await;
    }
    anyhow::bail!("app launch not confirmed")
}
pub async fn execute(app: &Bridge, home: &str, action: &str, p: &Value) -> Result<String> {
    match action {
        "vacuum_all" | "vacuum_mop_all" | "vacuum_room" => {
            let room = if action == "vacuum_room" {
                room(s(&p["room"])).context("unknown room")?
            } else {
                "все"
            };
            let mode = if action == "vacuum_mop_all" || p["mode"] == "mop" {
                "mop"
            } else {
                "vacuum"
            };
            vacuum(app, "clean", &json!({"mode":mode,"room":room})).await?;
            Ok("Пылесос принял команду уборки.".into())
        }
        "vacuum_dock" | "vacuum_pause" | "vacuum_stop" | "vacuum_resume" => {
            vacuum(app, &action[7..], &Value::Null).await?;
            Ok("Пылесос принял команду.".into())
        }
        "lotok_clean" => clean(app, "start_clean_up").await,
        "lotok_flatten" => clean(app, "start_flatten").await,
        "tv_on" | "tv_off" => television(app, action == "tv_on").await,
        "music_off" | "music_on" => {
            ensure!(app.peers.ids() == [home], "station unavailable");
            let playing = app.player.current(home)["PlayerState"] == "Playing";
            if (action == "music_off" && app.player.current(home)["PlayerState"] != "Paused")
                || (action == "music_on" && !playing)
            {
                let (items, _) = app
                    .player
                    .command(
                        app,
                        home,
                        &uuid::Uuid::new_v4().to_string(),
                        if action == "music_on" {
                            "play"
                        } else {
                            "pause"
                        },
                        "",
                    )
                    .await?;
                ensure!(app.peers.push(home, items), "station busy");
            }
            for _ in 0..20 {
                if app.player.current(home)["PlayerState"]
                    == if action == "music_on" {
                        "Playing"
                    } else {
                        "Paused"
                    }
                {
                    return Ok(if action == "music_on" {
                        "Музыка играет."
                    } else {
                        "Музыка на паузе."
                    }
                    .into());
                }
                sleep(Duration::from_millis(100)).await;
            }
            anyhow::bail!("player did not confirm")
        }
        _ => anyhow::bail!("unsupported action"),
    }
}
async fn capture(cmd: &str, args: &[&str]) -> String {
    let output = tokio::process::Command::new(cmd)
        .args(args)
        .kill_on_drop(true)
        .output();
    if let Ok(Ok(out)) = timeout(Duration::from_secs(3), output).await {
        return String::from_utf8_lossy(&out.stdout).into_owned();
    }
    String::new()
}
async fn service_state() -> Value {
    let listing = capture(
        "systemctl",
        &[
            "list-units",
            "--type=service",
            "--all",
            "--no-legend",
            "kolonka-*",
        ],
    )
    .await;
    let mut result = json!({});
    for line in listing.lines() {
        let mut words = line.trim_start_matches(['●', ' ']).split_whitespace();
        if let (Some(name), Some(active)) = (words.next(), words.nth(1))
            && name.starts_with("kolonka-")
            && name.ends_with(".service")
            && !(name == "kolonka-liveness.service" && matches!(active, "inactive" | "activating"))
        {
            result[name] = json!(active);
        }
    }
    result
}
pub async fn diagnostics(app: &App, user: panel::User) -> Reply {
    let tv = async { power(app, &account("emby").await?.1).await };
    let (services, vac, cat, media, state) = tokio::join!(
        service_state(),
        timeout(Duration::from_secs(3), vacuum(app, "status", &Value::Null)),
        timeout(Duration::from_secs(3), lotok(app, "/device", None)),
        timeout(
            Duration::from_secs(3),
            emby(app, Method::GET, "/System/Info", &[], None)
        ),
        tv
    );
    let station = if app.peers.ids().contains(&user.home) {
        "online"
    } else {
        "offline"
    };
    let vacuum = match vac {
        Ok(Ok(v)) => json!({"state":workspace::short(s(&v["state"]),40),"battery":v["battery"]}),
        _ => json!("offline"),
    };
    let lotok = match cat {
        Ok(Ok(v)) => json!({"state":workspace::short(s(&v["state"]),40)}),
        _ => json!("offline"),
    };
    app.db.run(move |db| user.require(db)).await?;
    Ok(response(
        json!({"services":services,"station":station,"connections":app.peers.count(),"vacuum":vacuum,"lotok":lotok,"emby":matches!(media,Ok(Ok(_))),"tv":state.unwrap_or_else(|_|"неизвестно".into()),"asr":{"engine":app.cfg["asr"]["engine"],"model":app.cfg["asr"]["model"]}}),
    ))
}
static VACUUM: std::sync::LazyLock<kolonka_station::devices::Vacuum> = std::sync::LazyLock::new(
    || {
        kolonka_station::devices::Vacuum::new(
HashMap::from([
("коридор".into(),r"коридор".into()),
("коридоре".into(),r"коридор".into()),
("кабинет".into(),r"кабинет".into()),
("кабинете".into(),r"кабинет".into()),
("прихожая".into(),r"прихожая".into()),
("прихожую".into(),r"прихожая".into()),
("прихожей".into(),r"прихожая".into()),
("кухня".into(),r"кухня".into()),
("кухню".into(),r"кухня".into()),
("кухне".into(),r"кухня".into()),
("спальня".into(),r"спальня".into()),
("спальню".into(),r"спальня".into()),
("спальне".into(),r"спальня".into()),
("гостиная".into(),r"гостиная".into()),
("гостиную".into(),r"гостиная".into()),
("гостиной".into(),r"гостиная".into()),
]),
vec![
("pause".into(),r"(?:останови|приостанови|поставь на паузу|выключи) (?:робот )?пылесос|(?:останови|приостанови|прекрати) уборку|(?:пылесос стоп|стоп пылесос)".into()),
("stop".into(),r"(?:отмени|заверши) (?:уборку|задание пылесоса|задание пылесосу)".into()),
("resume".into(),r"(?:продолжи|продолжай|возобнови) уборку|(?:продолжи|возобнови) работу пылесоса".into()),
("dock".into(),r"(?:отправь|верни) (?:робот )?(?:пылесос|его) (?:на базу|на зарядку)|пылесос (?:на базу|домой)|(?:вернись|езжай) на базу".into()),
],
).unwrap()
    },
);

pub async fn route(app: &App, home: &str, text: &str) -> Option<String> {
    let mut params = json!({});
    let cmd = match text {
        "включи телевизор" | "включи телевизор и emby" | "запусти emby" => {
            "tv_on".to_owned()
        }
        "выключи телевизор" | "отключи телевизор" => {
            "tv_off".to_owned()
        }
        "разровняй наполнитель" | "разровняй наполнитель в лотке" => {
            "lotok_flatten".to_owned()
        }
        "что с пылесосом" | "статус пылесоса" => {
            return Some(match vacuum(app, "status", &Value::Null).await {
                Ok(v) => format!(
                    "Состояние пылесоса — {}. Заряд {} процентов.",
                    s(&v["state"]),
                    int(&v["battery"])
                ),
                Err(_) => "Пылесос не ответил.".into(),
            });
        }
        _ if kolonka_station::devices::lotok(text) => "lotok_clean".to_owned(),
        _ => {
            let (dest, mode, action, _) = VACUUM.resolve(text)?;
            if action == "clean" {
                let Some(room) = dest else {
                    return Some("Уточни комнату для уборки.".into());
                };
                params = json!({"room":room,"mode":mode});
                "vacuum_room".to_owned()
            } else {
                format!("vacuum_{action}")
            }
        }
    };
    Some(
        execute(app, home, &cmd, &params)
            .await
            .unwrap_or_else(|_| "Устройство не подтвердило команду. Проверь его состояние.".into()),
    )
}
#[test]
fn correction_and_missing_room() {
    let (room, _, _, _) = VACUUM.resolve("пропылесось не кухню а спальню").unwrap();
    assert_eq!(room.as_deref(), Some("спальня"));
    assert!(VACUUM.resolve("пропылесось балкон").unwrap().0.is_none());
}
