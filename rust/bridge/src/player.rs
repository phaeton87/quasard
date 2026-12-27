//! Queue metadata and directives for the existing authenticated local library.
//! Audio is served by the separate local proxy, never downloaded by the bridge.
use super::*;
use kolonka_station::devices::music_score;
use std::env;
use tokio::sync::Mutex as AsyncMutex;
const NEXT: &str = "@@mm_stack_engine_get_next";
#[derive(Default)]
pub struct Player {
    sessions: Mutex<HashMap<String, Queue>>,
    state: Mutex<HashMap<String, (f64, Value)>>,
    lock: AsyncMutex<()>,
}
#[derive(Default)]
struct Queue {
    query: String,
    tracks: Vec<Value>,
    index: usize,
    failures: u8,
    last_request: String,
}
fn identifier(track: &Value) -> Option<String> {
    let id = track["id"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| track["id"].as_u64().map(|v| v.to_string()))?;
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return None;
    }
    Some(id)
}
fn artist(track: &Value) -> String {
    if let Some(artist) = track["artist_name"].as_str() {
        return artist.to_owned();
    }
    track["artists"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| s(&x["name"]))
        .collect::<Vec<_>>()
        .join(", ")
}
fn label(t: &Value) -> String {
    [artist(t), s(&t["title"]).to_owned()]
        .into_iter()
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(" — ")
}
async fn library(app: &Bridge, query: &str) -> Result<Vec<Value>> {
    let file = env::var_os("ZGPD_TOKEN_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| app.cfg.dir.join("zgpd_token.txt"));
    let token = match env::var("ZGPD_TOKEN") {
        Ok(t) if !t.trim().is_empty() => t,
        _ => tokio::fs::read_to_string(file).await?,
    };
    ensure!(
        app.cfg["music"]["enabled"] == true && !token.trim().is_empty(),
        "library not connected"
    );
    let base = env::var("ZGPD_BASE").unwrap_or_else(|_| "http://127.0.0.1:8001".into());
    let base = base.trim_end_matches('/');
    let req = if query.is_empty() {
        app.web.get(format!("{base}/api/recommend/wave"))
    } else {
        app.web
            .get(format!("{base}/api/search"))
            .query(&[("q", query)])
    };
    let data: Value = req
        .bearer_auth(token.trim())
        .header("user-agent", "yandex-station-mini")
        .timeout(Duration::from_secs(15))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let mut tracks: Vec<Value> = data["tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|v| identifier(v).is_some())
        .take(300)
        .cloned()
        .collect();
    if !query.is_empty() {
        tracks.sort_by_key(|track| std::cmp::Reverse(music_score(query, s(&track["title"]))));
    }
    ensure!(!tracks.is_empty(), "empty result");
    Ok(tracks)
}
fn play(queue: &mut Queue, device: &str, request: &str, offset: i64) -> Result<Vec<Value>> {
    let track = queue.tracks.get(queue.index).context("queue exhausted")?;
    let id = identifier(track).context("invalid track id")?;
    let base = env::var("ZGPD_PUBLIC_BASE").unwrap_or_else(|_| "http://192.168.200.2:8085".into());
    let url = format!("{}/t/{id}?bitrate=320", base.trim_end_matches('/'));
    let cb = |name: &str| json!({"name":format!("aqw_music_{name}"),"payload":{"track_id":id,"@request_id":request},"ignore_answer":name!="on_failed","type":"server_action","is_led_silent":true});
    let mut info = json!({"type":if queue.query.is_empty(){"Radio"}else{"Playlist"},"id":queue.query,"description":"","repeat_mode":"None"});
    if let Some(next) = queue.tracks.get(queue.index + 1).and_then(identifier) {
        info["next_track_info"] = json!({"type":"Track","id":next});
    }
    let duration = (track["duration"].as_f64().unwrap_or_default() * 1000.) as i64;
    let audio = json!({"name":"audio_play","sub_name":"music","type":"client_action","is_led_silent":true,
        "payload":{"stream":{"id":id,"type":"Track","url":url,"format":"MP3","codec":"Mp3","bitrate":320,"offset_ms":offset.max(0),"duration_ms":duration},
        "metadata":{"title":track["title"],"subtitle":artist(track),"art_image_url":s(&track["cover_path"]),"hide_progress_bar":false,"glagol_metadata":{"music_metadata":info}},
        "callbacks":{"on_started":cb("on_started"),"on_stopped":cb("on_stopped"),"on_finished":cb("on_finished"),"on_failed":cb("on_failed")},
        "scenario_meta":{"owner":"music"},"background_mode":"Ducking","screen_type":"Music","provider_name":"ЗГПД","set_pause":false,"playback_speed":1,"karaoke_mode":"Undefined"}});
    let next = json!({"name":NEXT,"type":"server_action","is_led_silent":true,"payload":{"@request_id":request,"stack_session_id":request,"@scenario_name":"HollywoodMusic","stack_product_scenario_name":"music","@recovery_params":{},"aqw_device":device}});
    queue.last_request = request.into();
    Ok(vec![audio, next])
}
impl Player {
    pub fn observe(&self, id: &str, state: &Value) {
        self.state
            .lock()
            .unwrap()
            .insert(id.into(), (now(), state.clone()));
    }
    pub fn current(&self, id: &str) -> Value {
        self.state
            .lock()
            .unwrap()
            .get(id)
            .filter(|(time, _)| now() - time < 25.)
            .map_or_else(|| json!({}), |(_, v)| v.clone())
    }
    pub async fn command(
        &self,
        app: &Bridge,
        device: &str,
        request: &str,
        action: &str,
        q: &str,
    ) -> Result<(Vec<Value>, Value)> {
        let _lock = self.lock.lock().await;
        let state = self.current(device);
        let status = json!({"status":"ok","action":action});
        let query = if matches!(q, "волна" | "мою волну" | "музыку" | "музыку на колонке")
        {
            ""
        } else {
            q
        };
        if action == "status" {
            return Ok((vec![], json!({"status":"ok","player":state})));
        }
        if action == "pause" {
            return Ok((
                vec![
                    json!({"name":"playback_pause","type":"client_action","is_led_silent":true,"payload":{}}),
                ],
                status,
            ));
        }
        let mut offset = 0;
        let replacement = match action {
            "play" | "" => Some(Queue {
                query: query.into(),
                tracks: library(app, query).await?,
                ..Queue::default()
            }),
            "next" => {
                let refill = self
                    .sessions
                    .lock()
                    .unwrap()
                    .get(device)
                    .is_some_and(|q| q.query.is_empty() && q.index + 1 >= q.tracks.len());
                if refill {
                    Some(Queue {
                        tracks: library(app, "").await?,
                        ..Queue::default()
                    })
                } else {
                    None
                }
            }
            "resume" => {
                if state["PlayerState"] == "Playing" {
                    return Ok((vec![], status));
                }
                let current = &state["CurrentlyPlaying"];
                let id = s(&current["StreamId"]);
                ensure!(
                    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
                    "no active track"
                );
                offset = int(&state["OffsetMs"]);
                let same = self
                    .sessions
                    .lock()
                    .unwrap()
                    .get(device)
                    .and_then(|q| q.tracks.get(q.index))
                    .and_then(identifier)
                    .is_some_and(|v| v == id);
                if same {
                    None
                } else {
                    Some(Queue {
                        query: "Продолжение".into(),
                        tracks: vec![
                            json!({"id":id,"title":current["Title"],"artist_name":current["SubTitle"],"duration":int(&state["DurationMs"])/1000}),
                        ],
                        ..Queue::default()
                    })
                }
            }
            "prev" | "what" => None,
            _ => anyhow::bail!("unknown action"),
        };
        let mut sessions = self.sessions.lock().unwrap();
        if let Some(queue) = replacement {
            sessions.insert(device.to_owned(), queue);
        } else if let Some(queue) = sessions.get_mut(device) {
            if action == "next" {
                ensure!(queue.index + 1 < queue.tracks.len(), "queue exhausted");
                queue.index += 1;
            } else if action == "prev" {
                queue.index = queue.index.saturating_sub(1);
            }
        }
        let queue = sessions.get_mut(device).context("missing session")?;
        let meta = json!({"status":"ok","track":label(&queue.tracks[queue.index]),"queue":queue.tracks.len(),"action":action});
        if action == "what" {
            return Ok((vec![], meta));
        }
        Ok((play(queue, device, request, offset)?, meta))
    }
    pub async fn callback(
        &self,
        app: &Bridge,
        id: &str,
        request: &str,
        event: &Value,
    ) -> Vec<Value> {
        let name = s(&event["name"]);
        let src = s(&event["payload"]["@request_id"]);
        {
            let mut sessions = self.sessions.lock().unwrap();
            let Some(queue) = sessions.get_mut(id) else {
                return vec![];
            };
            if !src.is_empty() && src != queue.last_request {
                return vec![];
            }
            match name {
                "aqw_music_on_started" => {
                    queue.failures = 0;
                    return vec![];
                }
                "aqw_music_on_failed" => {
                    queue.failures += 1;
                    if queue.failures >= 3 {
                        sessions.remove(id);
                        return vec![];
                    }
                }
                NEXT | "music_thin_client_recovery" => {}
                _ => return vec![],
            }
        }
        self.command(app, id, request, "next", "")
            .await
            .map(|x| x.0)
            .unwrap_or_default()
    }
}
pub async fn route(app: &App, device: &str, t: &str) -> Option<String> {
    let (action, query) = match spoken::play_command(t) {
        Some("queue") => {
            let list = app.player.sessions.lock().unwrap();
            let next = list.get(device).and_then(|q| q.tracks.get(q.index + 1));
            return Some(
                next.map(label)
                    .unwrap_or_else(|| "Следующего трека в очереди нет.".into()),
            );
        }
        Some("wave") => ("play", ""),
        Some(action) => (action, ""),
        None => {
            let query = [
                "включи песню ",
                "включи трек ",
                "поставь песню ",
                "включи музыку ",
            ]
            .iter()
            .find_map(|k| t.strip_prefix(k))?;
            ("play", query)
        }
    };
    let req = uuid::Uuid::new_v4().to_string();
    let Ok((items, meta)) = app.player.command(app, device, &req, action, query).await else {
        return Some("Не получилось выполнить команду плеера.".into());
    };
    if action == "what" {
        return Some(s(&meta["track"]).to_owned());
    }
    if !items.is_empty() && !app.peers.push(device, items) {
        return Some("Колонка не подключена.".into());
    }
    Some(String::new())
}
#[test]
fn local_queue_preserves_callback_identity() -> Result<()> {
    let mut queue = Queue {
        tracks: vec![json!({"id":12,"title":"A"}), json!({"id":"13","title":"B"})],
        ..Queue::default()
    };
    let items = play(&mut queue, "test", "req", 1500)?;
    assert_eq!(items[0]["payload"]["stream"]["offset_ms"], 1500);
    assert_eq!(
        items[0]["payload"]["callbacks"]["on_started"]["payload"]["@request_id"],
        "req"
    );
    assert_eq!(items[1]["payload"]["aqw_device"], "test");
    Ok(())
}
