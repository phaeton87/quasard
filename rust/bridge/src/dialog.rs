use super::*;
use axum::body::Body;
use futures_util::StreamExt;
use kolonka_station::session::ChatFrames;
use panel::{User, conflict, invalid};
use rusqlite::params;
use std::time::Instant;
use tokio::sync::watch;
use workspace::{bounded, short};
pub fn flash(app: &Bridge) -> bool {
    let cfg = &app.cfg["llm"];
    cfg["model"] == "deepseek-v4.1-flash"
        && s(&cfg["base_url"]).trim_end_matches('/') == "https://opencode.ai/inference/go/openai/v1"
}
fn timeout(v: &Value) -> Duration {
    Duration::from_secs_f64(v.as_f64().unwrap_or(60.).clamp(0.1, 400.))
}
struct Completion<'a> {
    app: &'a Bridge,
    messages: &'a [Value],
    effort: &'a str,
    secondary: bool,
    warmup: Option<bool>,
}
impl Completion<'_> {
    async fn stream(
        &self,
        mut emit: impl FnMut(&str, &str) -> Result<()>,
    ) -> Result<(String, String)> {
        let cfg = &self.app.cfg["llm"];
        let get = |k: &str| {
            s(&cfg[if self.secondary {
                format!("fallback_{k}")
            } else {
                k.to_string()
            }])
        };
        let source = get("model");
        let base = get("base_url").trim_end_matches('/');
        ensure!(!base.is_empty() && !source.is_empty(), "unconfigured model");
        let mut body = if self.secondary || flash(self.app) {
            json!({})
        } else {
            cfg["extra_body"].clone()
        };
        body["model"] = json!(source);
        body["temperature"] = cfg["temperature"].clone();
        body["max_tokens"] = cfg["max_tokens"].clone();
        body["messages"] = json!(self.messages);
        body["stream"] = json!(true);
        let reasoning = flash(self.app) && !self.secondary && self.effort != "none";
        if flash(self.app) && !self.secondary {
            ensure!(!get("api_key").is_empty(), "missing credential");
            body["thinking"] = json!({"type":if reasoning{"enabled"}else{"disabled"}});
            if reasoning {
                body["reasoning_effort"] = json!(self.effort);
                body.as_object_mut().unwrap().remove("temperature");
            }
            if reasoning {
                body["max_tokens"] = json!(match self.effort {
                    "low" => 4096,
                    "high" => 8192,
                    _ => 16384,
                });
            }
        }
        if self.secondary {
            body["think"] = json!(false);
            body["chat_template_kwargs"] = json!({"enable_thinking":false});
        }
        if let Some(structured) = self.warmup {
            body["max_tokens"] = if structured { json!(24) } else { json!(1) };
            if structured {
                body["response_format"] = json!({"type":"json_object"});
            }
        }
        let first = if reasoning {
            Duration::from_secs(300)
        } else {
            timeout(
                &cfg[if self.secondary {
                    "fallback_first_token_timeout"
                } else {
                    "first_token_timeout"
                }],
            )
        };
        let total = if reasoning {
            Duration::from_secs(340)
        } else {
            timeout(&cfg["timeout_s"])
        };
        let mut req = self
            .app
            .web
            .post(format!("{base}/chat/completions"))
            .timeout(total)
            .json(&body);
        if !get("api_key").is_empty() {
            req = req.bearer_auth(get("api_key"));
        }
        if flash(self.app) && !self.secondary {
            req = req
                .header("x-opencode-session", format!("ses_{}", hex(&random(16)?)))
                .header("user-agent", "Kolonka-Mini/1");
        } else if self.secondary && get("api_key").is_empty() && warm::enabled(cfg) {
            req = req.bearer_auth("none");
        }
        let until = tokio::time::Instant::now() + first;
        let res = tokio::time::timeout_at(until, req.send())
            .await??
            .error_for_status()?;
        let mut chunks = res.bytes_stream();
        let mut buffer = Vec::new();
        let mut answer = String::new();
        let mut complete = false;
        let mut received = 0;
        'read: loop {
            let next = if answer.is_empty() {
                tokio::time::timeout_at(until, chunks.next()).await?
            } else {
                chunks.next().await
            };
            let eof = next.is_none();
            if let Some(bytes) = next {
                let bytes = bytes?;
                received += bytes.len();
                ensure!(received < 8 * 1024 * 1024, "model response too large");
                buffer.extend_from_slice(&bytes);
            } else {
                buffer.push(b'\n');
            }
            let mut start = 0;
            while let Some(i) = buffer[start..].iter().position(|b| *b == b'\n') {
                let line = std::str::from_utf8(&buffer[start..start + i])?.trim();
                start += i + 1;
                if line.is_empty() || line.starts_with(':') || line.starts_with("event:") {
                    continue;
                }
                let data = line.strip_prefix("data:").unwrap_or(line).trim();
                if data == "[DONE]" {
                    complete = true;
                    break 'read;
                }
                let event: Value = serde_json::from_str(data)?;
                ensure!(event.get("error").is_none(), "model failed");
                let choice = &event["choices"][0];
                let text = choice["delta"]["content"]
                    .as_str()
                    .or_else(|| choice["message"]["content"].as_str())
                    .unwrap_or("");
                if !text.is_empty() {
                    ensure!(answer.len() + text.len() <= 512 * 1024, "answer too large");
                    emit(text, source)?;
                    answer.push_str(text);
                }
                complete |=
                    choice["finish_reason"].is_string() || choice["message"]["content"].is_string();
            }
            buffer.drain(..start);
            if eof {
                break;
            }
        }
        ensure!(complete && !answer.trim().is_empty(), "incomplete reply");
        Ok((answer.trim().to_owned(), source.to_owned()))
    }
}
pub async fn prepare(app: &Bridge, messages: &[Value], structured: bool) -> Result<String> {
    let request = Completion {
        app,
        messages,
        secondary: true,
        warmup: Some(structured),
        effort: "none",
    };
    let result = tokio::time::timeout(
        timeout(&app.cfg["llm"]["fallback_first_token_timeout"]),
        request.stream(|_, _| Ok(())),
    )
    .await??;
    Ok(result.0)
}
#[path = "race.rs"]
mod race;
pub async fn complete(
    app: &App,
    history: Vec<Value>,
    question: &str,
    voice: bool,
    effort: &str,
    mut emit: impl FnMut(&str, &str) -> Result<()>,
) -> Result<(String, String)> {
    let cfg = &app.cfg["llm"];
    let prompt = warm::system(app, false).await;
    let mut messages = vec![json!({"role":"system","content":prompt})];
    for m in history {
        if matches!(s(&m["role"]), "user" | "assistant") {
            messages.push(json!({"role":m["role"],"content":short(s(&m["content"]),4000)}));
        }
    }
    if let Some(info) = web::evidence(app, question).await {
        messages.push(json!({"role":"user","content":info}));
    }
    messages.push(json!({"role":"user","content":question}));
    let wait = int(&cfg["local_race_ms"]).clamp(0, 30000);
    if voice && wait > 0 && warm::enabled(cfg) {
        return race::answer(app, messages, Duration::from_millis(wait as u64), emit).await;
    }
    let mut started = false;
    for secondary in [false, true] {
        if secondary && warm::enabled(cfg) {
            messages[0]["content"] = json!(warm::system(app, true).await);
        }
        let turn = Completion {
            warmup: None,
            app,
            messages: &messages,
            effort,
            secondary,
        };
        let result = turn
            .stream(|t, model| {
                started = true;
                emit(t, model)
            })
            .await;
        if result.is_ok() || started || secondary || s(&cfg["fallback_base_url"]).is_empty() {
            return result;
        }
    }
    unreachable!()
}

type Key = (String, String);
#[derive(Default)]
pub struct Hub(Mutex<HashMap<Key, Arc<Transfer>>>);
impl Hub {
    // Called in the same serialized database operation as the revocation.
    pub fn invalidate(&self, db: &rusqlite::Connection) {
        self.0.lock().unwrap().retain(|(key, _), t| {
            let ok = db::authorized(db, key, &t.session).unwrap_or(false)
                && db::setting(db, key, "chat_epoch").is_ok_and(|e| int(&e) == t.epoch)
                && panel::private(db, key, &t.home).is_ok_and(|v| v == t.private);
            if !ok {
                t.stop.cancel();
            }
            ok
        });
    }
}
struct Transfer {
    home: String,
    streaming: bool,
    session: String,
    stamp: String,
    epoch: i64,
    private: bool,
    temporary: bool,
    stop: CancellationToken,
    frames: Mutex<ChatFrames>,
    signal: watch::Sender<usize>,
}
impl Transfer {
    fn emit(&self, v: Value) -> Result<()> {
        ensure!(!self.stop.is_cancelled(), "cancelled");
        let mut frames = self.frames.lock().unwrap();
        frames.append(&v.to_string()).map_err(anyhow::Error::msg)?;
        self.signal.send_replace(frames.len());
        Ok(())
    }
    fn subscribe(self: &Arc<Self>, mut at: usize) -> Reply {
        if at > self.frames.lock().unwrap().len() || self.stop.is_cancelled() {
            return Err(conflict());
        }
        let transfer = self.clone();
        let mut signal = self.signal.subscribe();
        let stream = async_stream::stream! {
            loop{
                if transfer.stop.is_cancelled(){break;}
                let frame=transfer.frames.lock().unwrap().read(at).map(|(delta,b)|(delta,b.to_vec()));
                if let Some((delta,bytes))=frame{
                    at+=1;
                    yield Ok::<_,std::io::Error>(bytes);
                    if !delta{break;}
                }else{
                    tokio::select!{
                        _=transfer.stop.cancelled()=>break,
                        _=signal.changed()=>{},
                        _=tokio::time::sleep(Duration::from_secs(12))=>yield Ok(vec![b'\n']),
                    }
                }
            }
        };
        Ok((
            [
                ("content-type", "application/x-ndjson"),
                ("cache-control", "no-store, no-transform"),
                ("x-accel-buffering", "no"),
            ],
            Body::from_stream(stream),
        )
            .into_response())
    }
    fn check(&self, db: &rusqlite::Connection, u: &User) -> Reply<()> {
        u.require(db)?;
        if self.stop.is_cancelled()
            || int(&db::setting(db, &u.owner, "chat_epoch")?) != self.epoch
            || u.private(db)? != self.private
        {
            return Err(conflict());
        }
        Ok(())
    }
}
pub async fn resume(app: App, u: User, data: Value) -> Reply {
    let rid = s(&data["request_id"]).to_owned();
    let transfer = app
        .chats
        .0
        .lock()
        .unwrap()
        .get(&(u.owner.clone(), rid.clone()))
        .cloned()
        .filter(|t| t.session == u.session);
    if data["action"] == "stop" {
        if let Some(t) = transfer {
            t.stop.cancel();
        }
        return Ok(response(json!({"ok":true})));
    }
    if let Some(t) = transfer {
        return app
            .db
            .run(move |db| {
                t.check(db, &u)?;
                t.subscribe(int(&data["after"]).try_into().map_err(|_| invalid())?)
            })
            .await;
    }
    app.db
        .run(move |db| {
            u.require(db)?;
            Ok(response(
                chat::receipt(db, &u, &rid, None)?.ok_or_else(conflict)?,
            ))
        })
        .await
}
async fn produce(
    app: &App,
    u: &User,
    t: &Arc<Transfer>,
    d: Value,
    history: Vec<Value>,
) -> Reply<Value> {
    let effort = d["reasoning_effort"].as_str().unwrap_or("none");
    let text = s(&d["text"]);
    let isolated = t.private || t.temporary || int(&d["topic"]) != 0;
    let mut local = local::respond(app, &u.owner, Some(u), text, isolated).await?;
    if !isolated
        && local.is_none()
        && let Some(plan) = semantic::propose(app, &u.owner, text).await
    {
        local = if plan.action || plan.voice_only {
            Some(format!("Можно сказать колонке «{}».", plan.command))
        } else {
            local::respond(app, &u.owner, Some(u), &plan.command, false).await?
        };
    }
    let answer = if let Some(answer) = local {
        Ok((answer, "Колонка".to_owned()))
    } else {
        complete(app, history, text, false, effort, |text, source| {
            t.emit(json!({"type":"delta","source":source,"reasoning_effort":effort,"text":text}))
        })
        .await
    };
    let Ok((answer, source)) = answer else {
        if !t.frames.lock().unwrap().is_empty() {
            return Ok(json!({"ok":false,"incomplete":true}));
        }
        return Ok(
            json!({"ok":true,"answer":"Модель сейчас молчит. Скажи ещё раз через минуту — я рядом.","spoken":false}),
        );
    };
    let mut result =
        json!({"ok":true,"answer":answer,"source":source,"reasoning_effort":effort,"spoken":false});
    let speak = d["say_out"] == true && int(&d["topic"]) == 0 && !t.temporary;
    let (transfer, user, ans, src) = (t.clone(), u.clone(), answer.clone(), source.clone());
    let mid = app
        .db
        .run(move |db| {
            let tx = db.transaction()?;
            transfer.check(&tx, &user)?;
            let mid = if transfer.temporary {
                0
            } else {
                chat::save(&tx, &user, &d, &ans, &src)?
            };
            tx.commit()?;
            Ok(mid)
        })
        .await?;
    if mid != 0 {
        result["message_id"] = json!(mid);
    }
    if speak && !t.stop.is_cancelled() && (!t.streaming || t.signal.receiver_count() > 0) {
        let speech = kolonka_station::dialog::clean_for_speech(&answer);
        if app.peers.say(&u.home, &speech, None) {
            result["spoken"] = json!(true);
        } else {
            result["speech"] = json!(speech);
        }
    }
    Ok(result)
}
async fn run(app: App, u: User, key: Key, t: Arc<Transfer>, d: Value, history: Vec<Value>) {
    let produce = produce(&app, &u, &t, d, history);
    tokio::pin!(produce);
    let mut done = false;
    let mut detached = None;
    let mut check = tokio::time::interval(Duration::from_millis(250));
    loop {
        tokio::select! {
            _=t.stop.cancelled()=>break,
            res=&mut produce,if !done=>{
                let mut result=res.unwrap_or_else(|_|json!({"ok":false,"incomplete":true}));
                result["type"]=json!("done");
                let _=t.emit(result);
                done=true;
            }
            _=check.tick()=>{
                if t.signal.receiver_count()==0{
                    if t.temporary||detached.get_or_insert_with(Instant::now).elapsed()>=Duration::from_secs(30){break;}
                }else{detached=None;}
                let (t,u)=(t.clone(),u.clone());
                if app.db.run(move|db|t.check(db,&u)).await.is_err(){break;}
            }
        }
    }
    t.stop.cancel();
    let mut active = app.chats.0.lock().unwrap();
    if active.get(&key).is_some_and(|e| Arc::ptr_eq(e, &t)) {
        active.remove(&key);
    }
}
pub async fn ask(app: App, u: User, mut d: Value) -> Reply {
    let text = bounded(&d["text"], 1000)?.to_owned();
    d["text"] = json!(text);
    if d.get("reasoning_effort").is_some()
        && (!flash(&app) || !matches!(s(&d["reasoning_effort"]), "none" | "low" | "high" | "max"))
    {
        return Err(invalid());
    }
    let tid = int(&d["topic"]);
    let rid = s(&d["request_id"]).to_owned();
    if d.get("request_id").is_some() && !regex::Regex::new(r"^[\w-]{12,80}$")?.is_match(&rid)
        || rid.is_empty() && (tid != 0 || d["temporary"] == true)
        || d.get("temporary").is_some_and(|x| !x.is_boolean())
    {
        return Err(invalid());
    }
    let streaming = !rid.is_empty() || d["stream"] == true;
    let key = (
        u.owner.clone(),
        if rid.is_empty() {
            token(16)?
        } else {
            rid.clone()
        },
    );
    let app2 = app.clone();
    let user = u.clone();
    let input = d.clone();
    let k = key;
    let prepared = app
        .db
        .run(move |db| {
            let tx = db.transaction()?;
            user.require(&tx)?;
            if tid != 0 && chat::topic(&tx, &user, tid)?["archived"] == 1 {
                return Err(conflict());
            }
            let private = user.private(&tx)?;
            let temporary = input["temporary"] == true || private;
            let epoch = int(&db::setting(&tx, &user.owner, "chat_epoch")?);
            let stamp = hex(&sha256(
                json!([input, private, epoch]).to_string().as_bytes(),
            ));
            let mut active = app2.chats.0.lock().unwrap();
            if let Some(t) = active.get(&k) {
                if t.session != user.session || t.stamp != stamp {
                    return Err(conflict());
                }
                t.check(&tx, &user)?;
                return Ok(Err(t.subscribe(0)?));
            }
            if active
                .iter()
                .filter(|((o, _), t)| o == &user.owner && t.signal.receiver_count() > 0)
                .count()
                >= 4
            {
                return Err(reject(429, "Дождись ответа в открытых темах"));
            }
            if !temporary && !rid.is_empty() {
                if let Some(r) = chat::receipt(&tx, &user, &rid, Some(&stamp))? {
                    return Ok(Err(response(r)));
                }
                tx.execute(
                    "DELETE FROM chat_receipts WHERE owner=? AND answer IS NULL AND created<?",
                    params![user.owner, now() - 86400.],
                )?;
                tx.execute(
                    "INSERT INTO chat_receipts(owner,rid,topic,stamp,created) VALUES(?,?,?,?,?)",
                    params![user.owner, rid, tid, stamp, now()],
                )?;
            }
            let history = if temporary {
                let mut recent = input["recent"].as_array().cloned().unwrap_or_default();
                recent.drain(..recent.len().saturating_sub(8));
                recent
            } else {
                chat::history(&tx, &user, tid, 0, 16)?
            };
            tx.commit()?;
            let t = Arc::new(Transfer {
                session: user.session.clone(),
                home: user.home.clone(),
                streaming,
                epoch,
                private,
                temporary,
                stamp,
                frames: Mutex::default(),
                signal: watch::channel(0).0,
                stop: app2.stop.child_token(),
            });
            if streaming {
                let reply = t.subscribe(0)?;
                active.insert(k.clone(), t.clone());
                drop(active);
                tokio::spawn(run(app2, user, k, t, input, history));
                return Ok(Err(reply));
            }
            Ok(Ok((t, history)))
        })
        .await?;
    let (transfer, history) = match prepared {
        Ok(pair) => pair,
        Err(reply) => return Ok(reply),
    };
    Ok(response(produce(&app, &u, &transfer, d, history).await?))
}
