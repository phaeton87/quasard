use super::*;
use axum::extract::ws::{Message, WebSocket};
use kolonka_station::{
    audio::{frame_stream, parse_stream_frame, split_ogg_pages},
    events,
    session::stream_transition,
};
use rusqlite::params;
use std::{
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::Instant,
};
use tokio::{sync::mpsc, task::JoinHandle};

enum Command {
    Speak(String),
    Push(Vec<Value>),
    Cancel,
}
#[derive(Default)]
struct Status {
    busy: AtomicBool,
    playing: AtomicBool,
    speech_until: AtomicU64,
    request: Mutex<Option<String>>,
}
impl Status {
    fn buffered(&self, seconds: f64) {
        if seconds <= 0. {
            return;
        }
        let start = (now() * 1000.) as u64;
        let prev = self.speech_until.load(Ordering::Relaxed);
        self.speech_until.store(
            start.max(prev) + (seconds * 1000.).ceil() as u64,
            Ordering::Relaxed,
        );
    }
    fn speaking(&self) -> bool {
        self.speech_until.load(Ordering::Relaxed) as f64 + 500. > now() * 1000.
    }
}
#[test]
fn buffered_audio_stays_busy_after_transfer() {
    let status = Status::default();
    assert!(!status.speaking());
    status.buffered(15.);
    let first = status.speech_until.load(Ordering::Relaxed);
    status.buffered(3.);
    assert!(status.speaking());
    assert!(status.speech_until.load(Ordering::Relaxed) >= first + 3000);
}
#[derive(Clone)]
struct Peer {
    tx: mpsc::Sender<Command>,
    status: Arc<Status>,
}
#[derive(Default)]
pub struct Registry(Mutex<HashMap<String, Vec<Peer>>>);
impl Registry {
    pub fn count(&self) -> usize {
        self.0.lock().unwrap().values().map(Vec::len).sum()
    }
    pub fn ids(&self) -> Vec<String> {
        self.0.lock().unwrap().keys().cloned().collect()
    }
    fn connections(&self, id: &str) -> Vec<Peer> {
        self.0.lock().unwrap().get(id).cloned().unwrap_or_default()
    }
    pub fn state(&self, id: &str) -> (bool, bool) {
        self.connections(id)
            .iter()
            .fold((false, false), |(busy, playing), p| {
                (
                    busy || p.status.busy.load(Ordering::Relaxed) || p.status.speaking(),
                    playing || p.status.playing.load(Ordering::Relaxed),
                )
            })
    }
    fn activity(&self) -> (bool, bool, u64) {
        self.0.lock().unwrap().values().flatten().fold(
            (false, false, 0),
            |(busy, playing, until), p| {
                (
                    busy || p.status.busy.load(Ordering::Relaxed) || p.status.speaking(),
                    playing || p.status.playing.load(Ordering::Relaxed),
                    until.max(p.status.speech_until.load(Ordering::Relaxed)),
                )
            },
        )
    }
    pub async fn speaker_state(&self, dir: &Path, previous: &mut (u64, bool, f64)) {
        let (_, playing, until) = self.activity();
        let t = now();
        if previous.0 == until && previous.1 == playing && (!playing || previous.2 > t - 8.) {
            return;
        }
        let speech = until as f64 / 1000. + 0.5;
        let until_time = if playing { speech.max(t + 25.) } else { speech };
        let data =
            json!({"t":t,"reason":if speech>t{"tts"}else{"music"},"until":until_time}).to_string();
        let path = dir.join("speaker_state.json");
        if matches!(
            tokio::task::spawn_blocking(move || private_file(&path, data.as_bytes(), true)).await,
            Ok(Ok(()))
        ) {
            *previous = (until, playing, t);
        }
    }
    pub fn push(&self, id: &str, items: Vec<Value>) -> bool {
        self.connections(id)
            .iter()
            .any(|p| p.tx.try_send(Command::Push(items.clone())).is_ok())
    }
    pub fn say(&self, id: &str, text: &str, _code: Option<String>) -> bool {
        self.connections(id).iter().any(|p| {
            !p.status.busy.load(Ordering::Relaxed)
                && p.tx.try_send(Command::Speak(text.to_owned())).is_ok()
        })
    }
    fn requests(&self, id: &str) -> Vec<String> {
        self.connections(id)
            .iter()
            .filter_map(|p| p.status.request.lock().unwrap().clone())
            .collect()
    }
}
struct Registration(App, String, Peer);
impl Drop for Registration {
    fn drop(&mut self) {
        let mut map = self.0.peers.0.lock().unwrap();
        if let Some(peers) = map.get_mut(&self.1) {
            peers.retain(|p| !p.tx.same_channel(&self.2.tx));
            if peers.is_empty() {
                map.remove(&self.1);
            }
        }
    }
}
pub async fn cli(command: Value) -> bool {
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    let call = async {
        let mut stream = tokio::net::TcpStream::connect("127.0.0.1:9087").await?;
        stream.write_all(format!("{command}\n").as_bytes()).await?;
        let mut line = String::new();
        BufReader::new(stream.take(8192))
            .read_line(&mut line)
            .await?;
        let reply: Value = serde_json::from_str(&line)?;
        Ok::<_, anyhow::Error>(reply["status"] == "ok")
    };
    matches!(
        tokio::time::timeout(Duration::from_secs(3), call).await,
        Ok(Ok(true))
    )
}
pub async fn control(app: App, method: &str, path: &str, data: &[u8]) -> Reply {
    if path == "/_status" && method == "GET" {
        let a = app.clone();
        let mut devices = tokio::task::spawn_blocking(move || a.devices.list()).await??;
        for d in &mut devices {
            if let Some(obj) = d.as_object_mut() {
                obj.retain(|k, _| matches!(k.as_str(), "id" | "name" | "platform"));
            } else {
                *d = json!({});
            }
        }
        let count: HashMap<_, _> = app
            .peers
            .0
            .lock()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.len()))
            .collect();
        let (busy, playing, until) = app.peers.activity();
        return Ok(response(
            json!({"devices":devices,"connections":count,"busy":busy,"playing":playing,"speech_until":until as f64/1000.}),
        ));
    }
    let (op, id) = path
        .trim_start_matches('/')
        .split_once('/')
        .ok_or_else(panel::invalid)?;
    if method != "POST" {
        return Err(reject(405, "Недоступный метод"));
    }
    let error = |text: &str| Ok(response(json!({"status":"error","error":text})));
    let conns = app.peers.connections(id);
    let Some(first) = conns.first() else {
        return error("станция не подключена");
    };
    let body: Value = if data.is_empty() {
        json!({})
    } else {
        serde_json::from_slice(data).map_err(|_| panel::invalid())?
    };
    match op {
        "_say" => {
            let text = workspace::bounded(&body["text"], 2000)?.to_owned();
            let id = id.to_owned();
            let code = app
                .db
                .run(move |db| Ok(jobs::enqueue(db, &id, &text, None)?))
                .await?;
            return Ok(response(json!({"status":"queued","delivery_id":code})));
        }
        "_directive" => {
            let mut directive = json!({"name":body["name"],"type":"client_action","is_led_silent":true,"payload":body.get("payload").cloned().unwrap_or(json!({}))});
            if body["sub_name"].is_string() {
                directive["sub_name"] = body["sub_name"].clone();
            }
            if first
                .tx
                .try_send(Command::Push(vec![directive.clone()]))
                .is_err()
            {
                return error("станция занята");
            }
            return Ok(response(json!({"status":"ok","sent":directive})));
        }
        "_cancel" => {
            for peer in &conns {
                let _ = peer.tx.send(Command::Cancel).await;
            }
            if !cli(json!({"command":"c"})).await {
                return error("команда отмены CLI не выполнена");
            }
        }
        "_listen" => {
            let old = app.peers.requests(id);
            if !cli(json!({"command":"s"})).await {
                return error("команда CLI не выполнена");
            }
            for _ in 0..60 {
                if let Some(rid) = app
                    .peers
                    .requests(id)
                    .into_iter()
                    .find(|rid| !old.contains(rid))
                {
                    return Ok(response(json!({"status":"ok","request_id":rid})));
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            return error("станция не начала передачу аудио");
        }
        "_music" => {
            let req = uuid::Uuid::new_v4().to_string();
            let Ok((items, result)) = app
                .player
                .command(&app, id, &req, s(&body["action"]), s(&body["q"]))
                .await
            else {
                return error("команда плеера не выполнена");
            };
            if !items.is_empty() && !app.peers.push(id, items) {
                return error("станция занята");
            }
            return Ok(response(result));
        }
        _ => return Err(reject(404, "Нет такого действия")),
    }
    Ok(response(json!({"status":"ok"})))
}
fn mid() -> String {
    let uid = uuid::Uuid::new_v4().simple().to_string();
    [&uid[..8], &uid[8..16], &uid[16..24], &uid[24..]].join("-")
}
fn directive(ns: &str, name: &str, p: Value, reference: Option<&str>) -> Value {
    let mut h = json!({"namespace":ns,"name":name,"messageId":mid()});
    if let Some(r) = reference {
        h["refMessageId"] = json!(r);
    }
    json!({"directive":{"header":h,"payload":p}})
}
fn push(payload: Value) -> Value {
    let mut v = directive("System", "Push", payload, None);
    v["directive"]["header"]["ack"] = json!((now() * 1000.) as i64);
    v
}
fn close(sid: u32) -> Value {
    json!({"streamcontrol":{"messageId":mid(),"reason":0,"action":0,"streamId":sid}})
}
fn asr(r: &str, text: &str, ms: usize, n: usize, end: bool) -> Value {
    let words: Vec<_> = text
        .split_whitespace()
        .map(|v| json!({"value":v,"confidence":1}))
        .collect();
    let extra = if end {
        json!({"version":"aqw","topic":"gigaam","serverHostname":"local","serverVersion":"1"})
    } else {
        json!({})
    };
    let mut d = directive(
        "ASR",
        "Result",
        json!({"recognition":[{"normalized":text,"words":words,"parentModel":"","confidence":if text.is_empty(){-0.001}else{-0.5}}],
        "messagesCount":1,"metainfo":extra,"responseCode":"OK","doNotSendToClient":false,"asr_partial_number":n,
        "endOfUtt":end,"bioResult":[],"contextRef":[],"durationProcessedAudio":ms.to_string(),"whisperInfo":{"isWhisper":false}}),
        Some(r),
    );
    d["directive"]["header"]["eventId"] = json!(r);
    d
}
struct Turn {
    reference: String,
    request: String,
    seq: i64,
    session: String,
    device: String,
}
impl Turn {
    fn new(session: &str, device: &str, h: &Value, p: &Value) -> Self {
        let r = s(&p["header"]["request_id"]);
        Self {
            reference: s(&h["messageId"]).to_owned(),
            request: if r.is_empty() {
                uuid::Uuid::new_v4().to_string()
            } else {
                r.to_owned()
            },
            seq: int(&p["header"]["sequence_number"]),
            session: session.to_owned(),
            device: device.to_owned(),
        }
    }
    fn vins(&self, text: &str, spoken: bool, listen: bool) -> Value {
        let r = &self.reference;
        let mut response =
            json!({"experiments":{},"directives_execution_policy":"BeforeSpeech","directives":[]});
        if !text.is_empty() {
            let card = json!({"card_id":mid(),"type":"simple_text","text":text});
            response["card"] = card.clone();
            response["cards"] = json!([card]);
        }
        let mut voice = json!({"has_voice_response":spoken,"should_listen":listen,"tts_voice_settings":{"effective_language":"L_RUS","main_request_language":"L_RUS"}});
        if spoken {
            response["directives"] = json!([{"name":"tts_play_placeholder","sub_name":"tts_play_placeholder","payload":{"channel":"Dialog"},"type":"client_action","is_led_silent":true}]);
            voice["output_speech"] = json!({"type":"simple","text":text});
        }
        directive(
            "Vins",
            "VinsResponse",
            json!({"version":"aqw","header":{"response_id":mid(),"ref_message_id":r,"request_id":self.request,"sequence_number":self.seq,"parent_request_id":self.request,"session_id":self.session,"dialog_id":null},"response":response,"voice_response":voice}),
            Some(r),
        )
    }
}
// A speculative transcription can only answer stateless questions.
// Never infer an action from an early pause.
fn safe_preview(text: &str) -> bool {
    matches!(
        local::normal(text).as_str(),
        "который сейчас час"
            | "который час"
            | "сколько времени"
            | "какое сегодня число"
            | "какой сегодня день недели"
            | "сколько сейчас времени"
            | "какая сегодня дата"
    )
}
#[test]
fn no_speculative_action() {
    assert!(safe_preview("Который сейчас час?"));
    assert!(!safe_preview("Который сейчас час, нет, включи свет."));
    assert!(!safe_preview("Поставь таймер на минуту."));
}
struct Voice {
    turn: Turn,
    stream: u32,
    validate: bool,
    started: Instant,
    n: usize,
    input: audio::Input,
    preview: Option<(usize, JoinHandle<Result<String>>)>,
}
impl Drop for Voice {
    fn drop(&mut self) {
        if let Some((_, handle)) = self.preview.take() {
            handle.abort();
        }
    }
}
async fn send(ws: &mut WebSocket, proto: bool, v: Value) -> Result<()> {
    if proto {
        if let Some(bytes) = events::to_station(&v).map_err(anyhow::Error::msg)? {
            ws.send(Message::Binary(bytes.into())).await?;
        }
    } else {
        ws.send(Message::Text(v.to_string().into())).await?;
    }
    Ok(())
}
struct Output {
    turn: Turn,
    text: String,
    speech: Option<Speech>,
    tts_only: bool,
    code: Option<String>,
}
// The two producers belong to the turn. Dropping the turn on barge-in
// cancels the upstream HTTP request and any outstanding synthesis.
struct Speech {
    _tasks: tokio::task::JoinSet<()>,
    rx: mpsc::Receiver<(String, Vec<u8>, f64)>,
    seconds: f64,
    pages: std::collections::VecDeque<Vec<u8>>,
}
impl Speech {
    async fn next(&mut self) -> Option<(Vec<u8>, f64)> {
        if self.pages.is_empty() {
            let (_, chunk, seconds) = self.rx.recv().await?;
            self.seconds = seconds;
            self.pages.extend(
                split_ogg_pages(&chunk, 4096)
                    .into_iter()
                    .map(<[u8]>::to_vec),
            );
        }
        self.pages
            .pop_front()
            .map(|p| (p, std::mem::take(&mut self.seconds)))
    }
}
async fn synthesize(
    app: App,
    mut sentences: mpsc::UnboundedReceiver<String>,
    tx: mpsc::Sender<(String, Vec<u8>, f64)>,
) {
    let Ok(mut encoder) = opus::Stream::new() else {
        return;
    };
    let mut produced = false;
    while let Some(text) = sentences.recv().await {
        if text.trim().is_empty() {
            continue;
        }
        let Ok((pcm, rate)) = audio::synth(&app, &text).await else {
            continue;
        };
        let seconds = pcm.len() as f64 / rate as f64;
        let result = tokio::task::spawn_blocking(move || {
            let data = encoder.push(&pcm, rate)?;
            Ok::<_, anyhow::Error>((encoder, data))
        })
        .await;
        let Ok(Ok((returned, chunk))) = result else {
            return;
        };
        encoder = returned;
        if tx.send((text, chunk, seconds)).await.is_err() {
            return;
        }
        produced = true;
    }
    if produced && let Ok(last) = encoder.finish() {
        let _ = tx.send((String::new(), last, 0.)).await;
    }
}
async fn answer(
    app: App,
    turn: Turn,
    text: String,
    direct: bool,
    tts_only: bool,
) -> Result<Output> {
    let code = (!direct)
        .then(|| text.strip_prefix(jobs::MARKER))
        .flatten()
        .map(|v| v.trim().to_owned());
    let delay = int(&app.cfg["llm"]["hold_response_ms"]).clamp(0, 1200) as u64;
    let id = turn.device.clone();
    let session = turn.session.clone();
    let receipt = code.clone();
    let (sentences, clips) = mpsc::unbounded_channel();
    let (audio, mut rx) = mpsc::channel(2);
    let (done, mut finished) = tokio::sync::oneshot::channel();
    let mut tasks = tokio::task::JoinSet::new();
    tasks.spawn(synthesize(app.clone(), clips, audio));
    tasks.spawn(async move {
        let mut split = kolonka_station::dialog::SentenceSplitter::new(4, 180, true);
        let mut started = false;
        let mut feed = |fragment: &str| {
            started = true;
            for part in split.feed(fragment) {
                let _ = sentences.send(kolonka_station::dialog::clean_for_speech(&part));
            }
        };
        let answer = if direct || text.is_empty() {
            text
        } else if let Some(code) = receipt {
            jobs::delivery(&app, id, code).await.unwrap_or_default()
        } else {
            conversation(&app, &id, &session, &text, &mut feed).await
        };
        let answer = kolonka_station::dialog::clean_for_speech(&answer);
        if !started {
            let _ = sentences.send(answer.clone());
        } else {
            for part in split.flush() {
                let _ = sentences.send(kolonka_station::dialog::clean_for_speech(&part));
            }
        }
        let _ = done.send(answer);
    });
    let (text, speech) = if let Some((first, chunk, seconds)) = rx.recv().await {
        let response = tokio::time::timeout(Duration::from_millis(delay), &mut finished)
            .await
            .ok()
            .and_then(Result::ok)
            .unwrap_or(first);
        let pages = split_ogg_pages(&chunk, 4096)
            .into_iter()
            .map(<[u8]>::to_vec)
            .collect();
        (
            response,
            Some(Speech {
                _tasks: tasks,
                rx,
                pages,
                seconds,
            }),
        )
    } else {
        (finished.await.unwrap_or_default(), None)
    };
    Ok(Output {
        turn,
        text,
        speech,
        tts_only,
        code,
    })
}
async fn conversation(
    app: &App,
    id: &str,
    session: &str,
    text: &str,
    mut emit: impl FnMut(&str),
) -> String {
    let input = app.pending.take_on(id, session, text);
    let normalized = spoken::canonical(&input);
    if let Some(question) = app.pending.prompt(id, &normalized) {
        return question;
    }
    match local::respond(app, id, None, &normalized, false).await {
        Ok(Some(v)) => {
            app.pending.after(id, &normalized, &v);
            return v;
        }
        Err(_) => return "Сейчас не получилось выполнить просьбу.".into(),
        Ok(None) => {}
    }
    if input == local::normal(text)
        && let Some(plan) = semantic::propose(app, id, text).await
    {
        if plan.confirm {
            return app.pending.suggest(id, session, plan.command);
        }
        match local::respond(app, id, None, &plan.command, false).await {
            Ok(Some(reply)) => {
                app.pending.after(id, &plan.command, &reply);
                return reply;
            }
            Ok(None) if !plan.action => {}
            _ => return "Не получилось выполнить просьбу. Уточни, пожалуйста.".into(),
        }
    }
    let device = id.to_owned();
    let ttl = int(&app.cfg["llm"]["history_ttl_s"]);
    let limit = int(&app.cfg["llm"]["history_turns"]).clamp(0, 40) * 2;
    let history=app.db.run(move|db|{
        if db::setting(db,&device,"private")?==true{return Ok(vec![]);}
        let mut items=db::rows(db,"SELECT role,content FROM history WHERE device=? AND created>=? ORDER BY id DESC LIMIT ?",params![device,now()-ttl as f64,limit])?;
        items.reverse();Ok(items)
    }).await.unwrap_or_default();
    let Ok((answer, _)) = dialog::complete(app, history, text, true, "none", |fragment, _| {
        emit(fragment);
        Ok(())
    })
    .await
    else {
        return "Сейчас не получилось ответить.".to_owned();
    };
    let (device, question, reply) = (id.to_owned(), text.to_owned(), answer.clone());
    let _ = app
        .db
        .run(move |db| {
            let tx = db.transaction()?;
            if db::setting(&tx, &device, "private")? != true {
                observations::save(&tx, &device, &question)?;
                for (role, content) in [("user", question), ("assistant", reply)] {
                    tx.execute(
                        "INSERT INTO history(device,role,content,created) VALUES(?,?,?,?)",
                        params![device, role, content, now()],
                    )?;
                }
            }
            tx.commit()?;
            Ok(())
        })
        .await;
    answer
}

struct Playing {
    sid: u32,
    stream: Speech,
}
enum Completed {
    Heard(Box<Voice>, String),
    Ready(Output),
}
struct Session {
    app: App,
    ws: WebSocket,
    id: String,
    ssid: String,
    proto: bool,
    status: Arc<Status>,
    voice: Option<Voice>,
    pending: Option<JoinHandle<Result<Completed>>>,
    playing: Option<Playing>,
    stream: u32,
    receipts: HashMap<String, String>,
    last_player: Instant,
}
impl Drop for Session {
    fn drop(&mut self) {
        if let Some(p) = self.pending.take() {
            p.abort();
        }
    }
}
impl Session {
    async fn message(&mut self, value: Value) -> Result<()> {
        send(&mut self.ws, self.proto, value).await
    }
    async fn cancel(&mut self) -> Result<()> {
        self.status.speech_until.store(0, Ordering::Relaxed);
        if let Some(work) = self.pending.take() {
            work.abort();
        }
        if let Some(out) = self.playing.take() {
            self.message(close(out.sid)).await?;
        }
        if let Some(v) = self.voice.take() {
            self.message(close(v.stream)).await?;
        }
        *self.status.request.lock().unwrap() = None;
        Ok(())
    }
    fn respond(&mut self, turn: Turn, text: String, direct: bool, tts_only: bool) {
        let app = self.app.clone();
        self.pending = Some(tokio::spawn(async move {
            answer(app, turn, text, direct, tts_only)
                .await
                .map(Completed::Ready)
        }));
    }
    fn finalize(&mut self, silent: bool, endpoint: bool) {
        let Some(mut v) = self.voice.take() else {
            return;
        };
        *self.status.request.lock().unwrap() = None;
        let app = self.app.clone();
        self.pending = Some(tokio::spawn(async move {
            let text = if silent {
                String::new()
            } else {
                let preview = if let Some((at, handle)) = v.preview.take() {
                    if endpoint && at == v.input.last_hint {
                        handle
                            .await
                            .ok()
                            .and_then(Result::ok)
                            .filter(|x| safe_preview(x))
                    } else {
                        handle.abort();
                        None
                    }
                } else {
                    None
                };
                if let Some(t) = preview {
                    t
                } else {
                    audio::recognize(app, v.input.finish(), false)
                        .await
                        .unwrap_or_default()
                }
            };
            let text = regex::Regex::new(r"(?i)^\s*(?:алиса|яндекс)(?:[\s,.!?—-]+|$)")?
                .replace(&text, "")
                .trim()
                .to_owned();
            Ok(Completed::Heard(Box::new(v), text))
        }));
    }
    async fn complete(&mut self, result: Completed) -> Result<()> {
        match result {
            Completed::Heard(mut v, text) => {
                let r = &v.turn.reference;
                self.message(asr(
                    r,
                    if text.is_empty() {
                        "Тишина"
                    } else {
                        &text
                    },
                    v.input.ms(),
                    v.n,
                    true,
                ))
                .await?;
                self.message(close(v.stream)).await?;
                if v.validate {
                    self.message(directive("Spotter","Validation",json!({"allow_activation_by_unvalidated_spotter":0,"multiactivation_id":format!("{}{}",(now()*1000.)as u64,self.id),"valid":1,"result":1,"canceled_cause_of_multiactivation":0}),Some(r))).await?;
                }
                if text.is_empty() {
                    self.message(v.turn.vins("", false, false)).await?;
                } else {
                    let turn = std::mem::replace(
                        &mut v.turn,
                        Turn::new("", "", &Value::Null, &Value::Null),
                    );
                    self.respond(turn, text, false, false);
                }
            }
            Completed::Ready(out) => {
                let turn = out.turn;
                if let Some(code) = out.code {
                    if self.receipts.len() > 128 {
                        self.receipts.clear();
                    }
                    for r in [&turn.reference, &turn.request] {
                        if !r.is_empty() {
                            self.receipts.insert(r.clone(), code.clone());
                        }
                    }
                }
                if !out.tts_only {
                    let listen = self.app.cfg["llm"]["listen_after_question"] == true
                        && out.text.trim_end().ends_with('?');
                    self.message(turn.vins(&out.text, out.speech.is_some(), listen))
                        .await?;
                }
                if let Some(stream) = out.speech {
                    let sid = self.stream;
                    self.stream = self.stream.wrapping_add(2).max(2);
                    let mut tts = directive(
                        "TTS",
                        "Speak",
                        json!({"from_cache":false,"enable_bargin":false,"lazy_tts_streaming":false,"disableInterruptionSpotter":false,"format":"audio/opus"}),
                        Some(&turn.reference),
                    );
                    tts["directive"]["header"]["streamId"] = json!(sid);
                    self.message(tts).await?;
                    self.playing = Some(Playing { sid, stream });
                }
            }
        }
        Ok(())
    }
    async fn packet(&mut self, data: &[u8]) -> Result<()> {
        let Ok((sid, body)) = parse_stream_frame(data) else {
            return Ok(());
        };
        let Some(v) = &mut self.voice else {
            return Ok(());
        };
        if v.stream != sid {
            return Ok(());
        }
        let done = match v.input.feed(&self.app, body) {
            Ok(done) => done,
            Err(_) => {
                self.cancel().await?;
                return Ok(());
            }
        };
        if v.input.ms() > 0 {
            *self.status.request.lock().unwrap() = Some(v.turn.request.clone());
        }
        if done {
            self.finalize(false, true);
        } else if self.app.cfg["asr"]["preview_questions"] == true
            && !self.status.playing.load(Ordering::Relaxed)
            && v.preview.is_none()
            && let Some(pcm) = v.input.preview()
        {
            v.preview = Some((
                v.input.last_hint,
                tokio::spawn(audio::recognize(self.app.clone(), pcm, true)),
            ));
        }
        Ok(())
    }
    async fn event(&mut self, msg: Value) -> Result<()> {
        if let Some(c) = msg.get("streamcontrol") {
            if let Some(v) = &mut self.voice
                && int(&c["streamId"]) == i64::from(v.stream)
            {
                match stream_transition(
                    false,
                    c["action"].as_i64().map(|i| i as i32),
                    c["reason"].as_i64().map(|i| i as i32),
                ) {
                    "spotter" => v.input.spotter_end(),
                    "cancel" => self.cancel().await?,
                    "no_speech" => self.finalize(true, false),
                    "final" => self.finalize(false, false),
                    _ => {}
                }
            }
            return Ok(());
        }
        let (h, p) = (&msg["event"]["header"], &msg["event"]["payload"]);
        let r = s(&h["messageId"]);
        if let Some(state) = p["audio_player_state"]["PlayerState"].as_str() {
            self.app.player.observe(&self.id, &p["audio_player_state"]);
            self.last_player = Instant::now();
            self.status
                .playing
                .store(state == "Playing", Ordering::Relaxed);
        }
        let turn = Turn::new(&self.ssid, &self.id, h, p);
        let e = &p["request"]["event"];
        if h["namespace"] == "Vins" && e["type"] == "server_action" {
            let items = self
                .app
                .player
                .callback(&self.app, &self.id, &turn.request, e)
                .await;
            let mut answer = turn.vins("", false, false);
            answer["directive"]["payload"]["response"]["directives"] = json!(items);
            return self.message(answer).await;
        }
        match (s(&h["namespace"]), s(&h["name"])) {
            ("System", "SynchronizeState") => {
                self.message(json!({"directive":{"header":{"namespace":"System","name":"SynchronizeStateResponse","refMessageId":r},"payload":{"SessionId":self.ssid}}})).await?;
                let request_id = [
                    ((now() * 1000.) as u64 * 1000).to_string(),
                    r.to_owned(),
                    mid(),
                ]
                .join("$");
                self.message(push(json!({"analytics_meta_info":{"request_id":request_id},"directives":[{"name":"notify","payload":{"version_id":"0"}}]}))).await?;
            }
            ("System", "EchoRequest") => {
                self.message(directive("System", "EchoResponse", p.clone(), Some(r)))
                    .await?
            }
            ("Log", "Spotter") => {
                self.message(directive("Log", "Ack", json!({}), Some(r)))
                    .await?
            }
            (_, "RequestStat") => {
                let stamp = &p["timestamps"]["onSoundPlayerBeginTime"];
                if stamp
                    .as_f64()
                    .or_else(|| s(stamp).parse().ok())
                    .is_some_and(|v| v > 0.)
                    && let Some(code) = self.receipts.remove(s(&p["refMessageId"]))
                {
                    self.receipts.retain(|_, k| *k != code);
                    let _ = jobs::confirm(&self.app, self.id.clone(), code).await;
                }
                self.message(directive("Log", "RequestStatAck", json!({}), Some(r)))
                    .await?;
            }
            ("Vins", "CancelRequest") => self.cancel().await?,
            ("Vins", "VoiceInput") | ("ASR", "Recognize") => {
                self.cancel().await?;
                let sid = h["streamId"].as_u64().unwrap_or(1) as u32;
                self.voice = Some(Voice {
                    turn,
                    stream: sid,
                    validate: p["enable_spotter_validation"] == true,
                    started: Instant::now(),
                    n: 0,
                    input: audio::Input::new()?,
                    preview: None,
                });
                self.message(directive(
                    "System",
                    "InputStartAck",
                    json!({"input_start_ack":{"request_start_time":(now()*1e6)as i64}}),
                    Some(r),
                ))
                .await?;
            }
            ("Vins", "TextInput" | "VinsRequest" | "CustomInput") => {
                let e = &p["request"]["event"];
                let text = e["text"].as_str().unwrap_or(s(&p["text"]));
                if text.is_empty()
                    || text.chars().count() > 2000
                    || !matches!(s(&e["type"]), "" | "text_input")
                {
                    self.message(turn.vins("", false, false)).await?;
                } else {
                    self.cancel().await?;
                    self.respond(turn, text.to_owned(), false, false);
                }
            }
            ("TTS", "Generate") => {
                self.cancel().await?;
                self.respond(turn, workspace::short(s(&p["text"]), 2000), true, true);
            }
            ("Vins", _) => self.message(turn.vins("", false, false)).await?,
            _ => {}
        }
        Ok(())
    }
    async fn run(&mut self, mut rx: mpsc::Receiver<Command>) -> Result<()> {
        let stop = self.app.stop.clone();
        let mut timer = tokio::time::interval(Duration::from_millis(
            int(&self.app.cfg["asr"]["partial_interval_ms"]).clamp(50, 2000) as u64,
        ));
        timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            let busy = self.voice.is_some() || self.playing.is_some() || self.pending.is_some();
            self.status.busy.store(busy, Ordering::Relaxed);
            tokio::select! {
                _=stop.cancelled()=>{let _=self.ws.send(Message::Close(None)).await;break;}
                input=self.ws.recv()=>match input{
                    Some(Ok(Message::Text(data)))=>if let Ok(v)=serde_json::from_str(&data){self.event(v).await?;},
                    Some(Ok(Message::Binary(bytes)))=>if bytes.starts_with(b"AAPI"){
                        self.proto=true;
                        if let Ok(Some(v))=events::from_station(&bytes){self.event(v).await?;}
                    }else{self.packet(&bytes).await?;},
                    Some(Ok(Message::Ping(_)|Message::Pong(_)))=>{},
                    _=>break,
                },
                Some(cmd)=rx.recv()=>match cmd{
                    Command::Speak(t) if !busy=>self.respond(Turn::new(&self.ssid,&self.id,&Value::Null,&Value::Null),t,true,false),
                    Command::Push(d)=>self.message(push(json!({"directives":d}))).await?,
                    Command::Cancel=>self.cancel().await?,
                    _=>{}
                },
                _=timer.tick()=>{
                    if self.last_player.elapsed().as_secs()>25{self.status.playing.store(false,Ordering::Relaxed);}
                    if let Some(v)=&mut self.voice{
                        if v.started.elapsed().as_millis()>=int(&self.app.cfg["asr"]["max_utterance_ms"]).clamp(100,23000)as u128+3000{self.finalize(false,false);}
                        else{let partial=asr(&v.turn.reference,"",v.input.ms(),v.n,false);v.n+=1;self.message(partial).await?;}
                    }
                }
                result=async{self.pending.as_mut().unwrap().await},if self.pending.is_some()=>{
                    self.pending=None;
                    self.complete(result??).await?;
                }
                page=async{self.playing.as_mut().unwrap().stream.next().await},if self.playing.is_some()=>{
                    let out=self.playing.as_mut().unwrap();
                    if let Some((bytes,seconds))=page{self.ws.send(Message::Binary(frame_stream(out.sid,&bytes).into())).await?;self.status.buffered(seconds);}
                    else{let sid=out.sid;self.playing=None;self.message(close(sid)).await?;}
                }
            }
        }
        Ok(())
    }
}
pub async fn session(app: App, ws: WebSocket, h: HeaderMap) {
    let id = header(&h, "x-uprx-device-id");
    let id = if id.is_empty() { "unknown" } else { id }.to_owned();
    if id.starts_with("acc:") || id.len() > 200 {
        return;
    }
    let ssid = header(&h, "x-uprx-ssid");
    let ssid = if ssid.is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        ssid.to_owned()
    };
    let (tx, rx) = mpsc::channel(16);
    let status = Arc::new(Status::default());
    let peer = Peer {
        tx,
        status: status.clone(),
    };
    app.peers
        .0
        .lock()
        .unwrap()
        .entry(id.clone())
        .or_default()
        .push(peer.clone());
    let _registration = Registration(app.clone(), id.clone(), peer);
    if id != "unknown" && app.peers.ids().len() == 1 {
        let station = id.clone();
        let _ = app
            .db
            .run(move |db| {
                db::put(db, "household", "station", &json!(station))?;
                Ok(())
            })
            .await;
    }
    let mut state = Session {
        app,
        ws,
        id,
        ssid,
        proto: false,
        status,
        voice: None,
        pending: None,
        playing: None,
        stream: 2,
        receipts: HashMap::new(),
        last_player: Instant::now(),
    };
    if state.run(rx).await.is_err() {
        eprintln!("station stream ended with an error");
    }
}
