//! Localhost interface to one Saros 10R. No generated or cached segment IDs.
mod device;
mod frame;
use anyhow::{Context, Result};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use device::Device;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap},
    env,
    path::PathBuf,
    sync::Arc,
};
use tokio::sync::Mutex;

const MODEL: &str = "roborock.vacuum.a144";
trait Rpc {
    async fn call(&mut self, method: &'static str, params: Value) -> Result<Value>;
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Vacuum,
    Mop,
}
#[derive(Deserialize)]
struct Request {
    room: String,
    mode: Mode,
}
enum Action {
    Status,
    Clean(Request),
    Pause,
    Stop,
    Resume,
    Dock,
}
#[derive(Debug)]
enum Failure {
    Conflict(String),
    Offline,
}
impl From<anyhow::Error> for Failure {
    fn from(_: anyhow::Error) -> Self {
        Self::Offline
    }
}
impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let (code, message) = match self {
            Self::Offline => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Пылесос не ответил. Повтори запрос позже.".to_owned(),
            ),
            Self::Conflict(message) => (StatusCode::CONFLICT, message),
        };
        (code, Json(json!({"detail":message}))).into_response()
    }
}
type Answer = Result<Value, Failure>;
fn canonical(s: &str) -> Option<&'static str> {
    Some(
        match s
            .trim()
            .to_lowercase()
            .replace('ё', "е")
            .trim_end_matches(char::is_numeric)
            .trim()
        {
            "коридор" => "коридор",
            "кабинет" => "кабинет",
            "прихожая" | "прихожую" => "прихожая",
            "кухня" | "кухню" => "кухня",
            "спальня" | "спальню" => "спальня",
            "гостиная" | "гостиную" => "гостиная",
            _ => return None,
        },
    )
}
fn mapping(
    data: &Value,
    names: &HashMap<String, String>,
) -> Result<BTreeMap<&'static str, i64>, Failure> {
    let items = data.as_array().ok_or(Failure::Offline)?;
    let rows = if items.first().is_some_and(Value::is_array) {
        items.as_slice()
    } else {
        std::slice::from_ref(data)
    };
    let mut rooms = BTreeMap::new();
    for row in rows {
        let segment = row[0]
            .as_i64()
            .filter(|&s| (1..=255).contains(&s))
            .ok_or(Failure::Offline)?;
        let room = match &row[1] {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => return Err(Failure::Offline),
        };
        let Some(name) = names.get(&room).and_then(|s| canonical(s)) else {
            continue;
        };
        if rooms.values().any(|&n| n == segment) || rooms.insert(name, segment).is_some() {
            return Err(Failure::Conflict(format!(
                "На карте несколько комнат с именем «{name}»."
            )));
        }
    }
    if rooms.is_empty() {
        return Err(Failure::Conflict(
            "Пылесос пока не отдал карту комнат. Повтори команду после завершения подготовки."
                .into(),
        ));
    }
    Ok(rooms)
}

fn first(v: &Value) -> &Value {
    v.get(0).unwrap_or(v)
}
fn map_id(v: &Value) -> Option<i64> {
    v["map_status"]
        .as_i64()
        .map(|s| s >> 2)
        .filter(|&s| (0..63).contains(&s))
}
fn mode(v: &Value) -> Option<&'static str> {
    let fan = v["fan_power"].as_i64()?;
    let water = v["water_box_mode"].as_i64()?;
    Some(if fan == 110 || water == 209 {
        "smart_mode"
    } else if fan == 106 || water == 204 || v["mop_mode"] == 302 {
        "custom"
    } else if water == 200 {
        "vacuum"
    } else if fan == 105 {
        "mop"
    } else {
        "vac_and_mop"
    })
}
fn state(v: &Value) -> &'static str {
    match v["state"].as_u64().unwrap_or(0) {
        1 => "starting",
        2 => "charger_disconnected",
        3 => "idle",
        4 => "remote_control_active",
        5 => "cleaning",
        6 => "returning_home",
        7 => "manual_mode",
        8 => "charging",
        9 => "charging_problem",
        10 => "paused",
        11 => "spot_cleaning",
        12 => "error",
        13 => "shutting_down",
        14 => "updating",
        15 => "docking",
        16 => "going_to_target",
        17 => "zoned_cleaning",
        18 => "segment_cleaning",
        22 => "emptying_the_bin",
        23 | 25 => "washing_the_mop",
        26 => "going_to_wash_the_mop",
        28 => "in_call",
        29 => "mapping",
        32 => "patrol",
        33 => "attaching_the_mop",
        34 => "detaching_the_mop",
        100 => "charging_complete",
        101 => "device_offline",
        103 => "locked",
        6301 => "robot_status_mopping",
        6302 => "clean_mop_cleaning",
        6303 => "clean_mop_mopping",
        6304 => "segment_mopping",
        6305 => "segment_clean_mop_cleaning",
        6306 => "segment_clean_mop_mopping",
        6307 => "zoned_mopping",
        6308 => "zoned_clean_mop_cleaning",
        6309 => "zoned_clean_mop_mopping",
        6310 => "back_to_dock_washing_duster",
        _ => "unknown",
    }
}
async fn execute(rpc: &mut impl Rpc, names: &HashMap<String, String>, action: Action) -> Answer {
    let (name, method) = match action {
        Action::Pause => ("pause", "app_pause"),
        Action::Stop => ("stop", "app_stop"),
        Action::Dock => ("dock", "app_charge"),
        Action::Resume => {
            let data = rpc.call("get_status", json!([])).await?;
            if state(first(&data)) != "paused" {
                return Err(Failure::Conflict(
                    "У пылесоса нет приостановленной уборки. Назови комнату для новой уборки."
                        .into(),
                ));
            }
            ("resume", "app_start")
        }
        Action::Status | Action::Clean(_) => {
            let data = rpc.call("get_status", json!([])).await?;
            let info = first(&data);
            let map = map_id(info);
            let list = rpc.call("get_room_mapping", json!([])).await?;
            let rooms = mapping(&list, names)?;
            let Action::Clean(req) = action else {
                return Ok(
                    json!({"model":MODEL,"battery":info["battery"],"state":state(info),"mode":mode(info),"map":map,"rooms":rooms}),
                );
            };
            let segment = rooms.get(req.room.as_str()).copied();
            if segment.is_none() && req.room != "все" {
                return Err(Failure::Conflict(format!(
                    "Комната «{}» не найдена на текущей карте пылесоса.",
                    req.room
                )));
            }
            let (requested, fan, water) = match req.mode {
                Mode::Vacuum => ("vacuum", 102, 200),
                Mode::Mop => {
                    let init = rpc.call("app_get_init_status", json!([])).await?;
                    let info = first(&init);
                    let slide = info["new_feature_info_str"]
                        .as_str()
                        .or_else(|| info["newFeatureInfoStr"].as_str())
                        .and_then(|v| v.chars().rev().nth(26))
                        .and_then(|c| c.to_digit(16))
                        .is_some_and(|v| v & 4 != 0);
                    ("mop", 105, if slide { 235 } else { 202 })
                }
            };
            rpc.call(
                "set_clean_motor_mode",
                json!([{"fan_power":fan,"water_box_mode":water,"mop_mode":300}]),
            )
            .await?;
            let next = rpc.call("get_status", json!([])).await?;
            if mode(first(&next)) != Some(requested) || map_id(first(&next)) != map {
                return Err(Failure::Conflict(
                    "Пылесос не подтвердил карту или выбранный режим уборки. Уборка не запущена."
                        .into(),
                ));
            }
            if let Some(n) = segment {
                rpc.call("app_segment_clean", json!([{"segments":[n]}]))
                    .await?;
            } else {
                rpc.call("app_start", json!([])).await?;
            }
            return Ok(
                json!({"status":"ok","room":req.room,"segment_id":segment,"map":map,"mode":requested}),
            );
        }
    };
    rpc.call(method, json!([])).await?;
    Ok(json!({"status":"ok","action":name}))
}
type Shared = Arc<Mutex<Device>>;
async fn run(device: Shared, action: Action) -> Result<Json<Value>, Failure> {
    let mut device = device.lock().await;
    let names = device.rooms.clone();
    device.begin().await;
    let status = matches!(action, Action::Status);
    let result = execute(&mut *device, &names, action).await;
    let local = device.local();
    device.end();
    let mut value = result?;
    if status {
        value["name"] = json!(device.name);
        value["local"] = json!(local);
    }
    Ok(Json(value))
}
async fn clean(State(device): State<Shared>, Json(request): Json<Request>) -> Response {
    if request.room != "все" && canonical(&request.room) != Some(request.room.as_str()) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"detail":"Неизвестная комната."})),
        )
            .into_response();
    }
    run(device, Action::Clean(request)).await.into_response()
}
async fn control(State(device): State<Shared>, Path(key): Path<String>) -> Response {
    let action = match key.as_str() {
        "pause" => Action::Pause,
        "stop" => Action::Stop,
        "resume" => Action::Resume,
        "dock" => Action::Dock,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    run(device, action).await.into_response()
}
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let probe = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [s] if s == "--status" => true,
        _ => anyhow::bail!("usage: kolonka-vacuum [--status]"),
    };
    let account = env::var_os("ROBOROCK_ACCOUNT")
        .map(PathBuf::from)
        .unwrap_or_else(|| "/opt/kolonka/home/roborock-account.json".into());
    let device = Device::discover(&account)
        .await
        .ok()
        .context("Не удалось выбрать единственный Saros 10R")?;
    let device = Arc::new(Mutex::new(device));
    if probe {
        eprintln!("Saros 10R selected");
        return match run(device, Action::Status).await {
            Ok(Json(value)) => {
                println!(
                    "status=200 local={} rooms={}",
                    value["local"],
                    value["rooms"].as_object().map_or(0, |r| r.len())
                );
                Ok(())
            }
            Err(_) => anyhow::bail!("status=503: robot unavailable"),
        };
    }
    let app = Router::new()
        .route(
            "/status",
            get(|State(d): State<Shared>| run(d, Action::Status)),
        )
        .route("/clean", post(clean))
        .route("/{control}", post(control))
        .with_state(device);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 9086)).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
#[cfg(test)]
mod tests;
