//! Only reuse a resident prefix for an identified, unchanged Strata process.
use super::*;
use chrono::{Datelike, Utc};
const STAMP: &str = "/run/kolonka-bridge/qwen.sha256";
const LOCAL: &str = "http://127.0.0.1:19137/v1";
pub fn enabled(cfg: &Value) -> bool {
    cfg["preload_fallback"] == true
        && !s(&cfg["fallback_model"]).is_empty()
        && url::Url::parse(s(&cfg["fallback_base_url"])).is_ok_and(|u| {
            u.scheme() == "http"
                && matches!(u.host_str(), Some("127.0.0.1" | "[::1]"))
                && u.username().is_empty()
                && u.password().is_none()
                && u.query().is_none()
                && u.fragment().is_none()
        })
}
pub async fn system(app: &Bridge, local: bool) -> String {
    let cfg = &app.cfg["llm"];
    let input = tokio::fs::read_to_string(app.cfg.root.join(s(&cfg["system_prompt_file"])))
        .await
        .unwrap_or_default();
    let mut text = input.trim_start_matches('\u{feff}').trim();
    if text.is_empty() {
        text = s(&cfg["system_prompt"]);
    }
    let tz = jobs::zone(app);
    let date = Utc::now().with_timezone(&tz);
    let day = [
        "понедельник",
        "вторник",
        "среда",
        "четверг",
        "пятница",
        "суббота",
        "воскресенье",
    ][date.weekday().num_days_from_monday() as usize];
    let mut out = format!("{text}{}", prompt::DIALOG);
    if local {
        out += &format!(
            "{}\nСегодня {day}, {}. Время в начале вопроса указано по {tz}.",
            prompt::LOCAL,
            date.format("%d.%m.%Y")
        );
    } else {
        out += &format!(
            "\nТекущие дата и время: {day}, {} ({tz}).",
            date.format("%d.%m.%Y %H:%M")
        );
    }
    out
}
fn identity() -> Option<Value> {
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    let root = Path::new("/sys/fs/cgroup");
    let processes = ["", "system.slice"].iter().find_map(|dir| {
        fs::read_to_string(root.join(dir).join("kolonka-qwen4.service/cgroup.procs")).ok()
    })?;
    let mut ids = vec![];
    for p in processes.split_whitespace() {
        let pid = p.parse::<u32>().ok()?;
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let start = stat
            .rsplit_once(')')?
            .1
            .split_whitespace()
            .nth(19)?
            .parse::<u64>()
            .ok()?;
        ids.push((pid, start));
    }
    ids.sort_unstable();
    (!ids.is_empty() && !boot.trim().is_empty()).then(|| json!([boot.trim(), ids]))
}
#[derive(Debug, PartialEq)]
struct Stats {
    epoch: Value,
    requests: u64,
    slots: Vec<u64>,
    prompts: Vec<u64>,
}
impl Stats {
    fn parse(d: &Value, model: &str) -> Option<Self> {
        let (l, e, t) = (&d["live"], &d["engine"], &d["totals"]);
        let rows = l["slots"].as_array()?;
        let generation = e["gen"].as_u64()?;
        if e["model"] != model
            || l["state"] != "idle"
            || e["slot_cache"] != true
            || rows.is_empty()
            || e["batch_slots"] != rows.len()
            || t["since"].as_f64()? <= 0.
            || ["running", "queued", "waiting", "admitting"]
                .iter()
                .any(|n| l[*n] != 0)
        {
            return None;
        }
        let mut slots = vec![];
        for (i, slot) in rows.iter().enumerate() {
            if slot["slot"] != i || slot["state"] != "idle" {
                return None;
            }
            slots.push(slot["held_tokens"].as_u64()?);
        }
        let mut prompts = vec![];
        for r in d["requests"].as_array()?.iter().take(2) {
            if r["gen"] != generation
                || !matches!(s(&r["finish"]), "length" | "stop")
                || r["output_tokens"].as_u64().unwrap_or_default() == 0
                || r["prompt_tokens"].as_u64().unwrap_or_default() == 0
            {
                break;
            }
            prompts.push(r["prompt_tokens"].as_u64()?);
        }
        Some(Self {
            epoch: json!([generation, t["since"]]),
            requests: t["requests"].as_u64()?,
            slots,
            prompts,
        })
    }
    fn digest(&self, key: &Value, n: usize) -> Option<String> {
        if n == 0 || self.slots.len() < n || self.prompts.len() < n {
            return None;
        }
        let mut held = self.slots.clone();
        let mut need = self.prompts[..n].to_vec();
        need.sort_unstable_by(|a, b| b.cmp(a));
        held.sort_unstable_by(|a, b| b.cmp(a));
        if need.into_iter().zip(held).any(|(a, b)| a > b) {
            return None;
        }
        Some(hex(&sha256(
            json!([
                "bridge-rs-v1",
                key,
                self.epoch,
                self.requests,
                self.slots,
                self.prompts
            ])
            .to_string()
            .as_bytes(),
        )))
    }
    fn follows(&self, before: &Self, n: usize) -> bool {
        self.epoch == before.epoch && before.requests.checked_add(n as u64) == Some(self.requests)
    }
}
async fn snapshot(app: &Bridge) -> Option<Stats> {
    let mut response = app
        .web
        .get("http://127.0.0.1:19137/metrics")
        .timeout(Duration::from_millis(500))
        .send()
        .await
        .ok()?;
    if response.status() != 200 {
        return None;
    }
    let mut buf = vec![];
    while let Some(chunk) = response.chunk().await.ok()? {
        if buf.len() + chunk.len() > 1048576 {
            return None;
        }
        buf.extend_from_slice(&chunk);
    }
    Stats::parse(
        &serde_json::from_slice(&buf).ok()?,
        s(&app.cfg["llm"]["fallback_model"]),
    )
}
async fn attempt(app: &Bridge, last: &Option<Value>) -> Result<Option<Value>> {
    let cfg = &app.cfg["llm"];
    let mut prompts = vec![(system(app, true).await, false)];
    let base = s(&cfg["fallback_base_url"]).trim_end_matches('/');
    if cfg["semantic_commands"] == true
        && cfg["plan_model"] == cfg["fallback_model"]
        && s(&cfg["plan_base_url"]).trim_end_matches('/') == base
    {
        prompts.push((prompt::COMMAND.to_owned(), true));
    }
    let count = prompts.len();
    let pid = identity();
    let key = json!([
        pid,
        base,
        cfg["fallback_model"],
        cfg["temperature"],
        cfg["semantic_commands"],
        cfg["plan_base_url"],
        cfg["plan_model"],
        prompts
    ]);
    if pid.is_some() && last.as_ref() == Some(&key) {
        return Ok(Some(key));
    }
    let reuse = base == LOCAL && cfg["reuse_warmup"] == true;
    let stamp = Path::new(STAMP);
    let before = if reuse && pid.is_some() {
        snapshot(app).await
    } else {
        None
    };
    if let Some(digest) = before.as_ref().and_then(|m| m.digest(&key, count))
        && fs::read(stamp)
            .as_deref()
            .is_ok_and(|data| data == digest.as_bytes())
        && pid == identity()
    {
        eprintln!("Qwen4 warmup verified");
        return Ok(Some(key));
    }
    if reuse {
        let _ = fs::remove_file(stamp);
    }
    for (prompt, structured) in prompts {
        let messages = [
            json!({"role":"system","content":prompt}),
            json!({"role":"user","content":"Привет"}),
        ];
        let answer = dialog::prepare(app, &messages, structured).await?;
        if structured {
            ensure!(
                serde_json::from_str::<Value>(&answer)? == json!({"action":"none","arg":""}),
                "planner not ready"
            );
        }
    }
    if let Some(before) = before
        && let Some(after) = snapshot(app).await
        && after.follows(&before, count)
        && pid == identity()
        && let Some(digest) = after.digest(&key, count)
    {
        let _ = private_file(stamp, digest.as_bytes(), true);
    }
    eprintln!("Qwen4 ready ({count} templates)");
    Ok(pid
        .filter(|_| identity() == key.get(0).cloned())
        .map(|_| key))
}
pub async fn run(app: App) {
    if !enabled(&app.cfg["llm"]) {
        return;
    }
    let mut last = None;
    loop {
        tokio::select! {
            _=app.stop.cancelled()=>return,
            result=attempt(&app,&last)=>match result{
                Ok(key)=>last=key,
                Err(_)=>{last=None;eprintln!("local fallback warmup unavailable");}
            }
        }
        tokio::select! {_=app.stop.cancelled()=>return,_=tokio::time::sleep(Duration::from_secs(60))=>{}}
    }
}
#[test]
fn require_resident_uninterrupted_generation() {
    let mut v = json!({"live":{"state":"idle","running":0,"queued":0,"waiting":0,"admitting":0,"slots":[{"state":"idle","slot":0,"held_tokens":120},{"state":"idle","slot":1,"held_tokens":60}]},"engine":{"model":"test","gen":2,"slot_cache":true,"batch_slots":2},"totals":{"requests":10,"since":0.5},"requests":[{"gen":2,"finish":"stop","prompt_tokens":50,"output_tokens":2},{"gen":2,"finish":"length","prompt_tokens":120,"output_tokens":1}]});
    let old = Stats::parse(&v, "test").unwrap();
    v["totals"]["requests"] = json!(12);
    let current = Stats::parse(&v, "test").unwrap();
    assert!(current.follows(&old, 2));
    assert!(!current.follows(&old, 1));
    assert_ne!(
        current.digest(&json!("a"), 2),
        current.digest(&json!("b"), 2)
    );
    v["live"]["slots"][0]["held_tokens"] = json!(119);
    assert!(
        Stats::parse(&v, "test")
            .unwrap()
            .digest(&Value::Null, 2)
            .is_none()
    );
    v["live"]["running"] = json!(1);
    assert!(Stats::parse(&v, "test").is_none());
}
