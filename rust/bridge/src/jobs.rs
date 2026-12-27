//! Durable delivery. A successful CLI write does not acknowledge playback.
use super::*;
use chrono::{DateTime, Datelike, Days, Timelike};
use chrono_tz::Tz;
use db::{rows, setting};
use kolonka_station::scheduler::{DeliveryPolicy, one_shot_status};
use rusqlite::{Connection, OptionalExtension, params};
pub const MARKER: &str = "__kolonka_notify__:";
pub fn zone(app: &Bridge) -> Tz {
    s(&app.cfg["device"]["timezone"])
        .parse()
        .unwrap_or(chrono_tz::Europe::Moscow)
}
pub fn enqueue(db: &Connection, id: &str, text: &str, job: Option<i64>) -> Result<String> {
    let code = token(24)?;
    db.execute(
        "INSERT INTO outbox(token,job_id,device,text,created,next_try) VALUES(?1,?2,?3,?4,?5,?5)",
        params![code, job, id, text, now()],
    )?;
    Ok(code)
}
pub fn repeat(due: f64, v: &Value, now: f64, zone: Tz) -> Option<f64> {
    let local = DateTime::from_timestamp(due as i64, 0)?.with_timezone(&zone);
    for n in 1..=370 {
        let Some(next) = local.checked_add_days(Days::new(n)) else {
            continue;
        };
        let at = next.timestamp() as f64 + due.fract();
        if at > now
            && v.get("days").is_none_or(|days| {
                days.as_array().is_some_and(|list| {
                    list.contains(&json!(next.weekday().num_days_from_monday()))
                })
            })
        {
            return Some(at);
        }
    }
    None
}
fn due(db: &Connection, t: f64, ids: &[String], zone: Tz) -> Result<()> {
    db.execute("UPDATE outbox SET status='dismissed' WHERE status IN ('pending','sent') AND job_id IN (SELECT id FROM jobs WHERE status='ringing' AND due<=?)",[t-600.])?;
    db.execute(
        "UPDATE jobs SET status='done' WHERE status='ringing' AND due<=?",
        [t - 600.],
    )?;
    for job in rows(
        db,
        "SELECT * FROM jobs WHERE status='active' AND due<=? AND kind IN ('timer','alarm','reminder','pomodoro') ORDER BY due LIMIT 64",
        [t],
    )? {
        let id = int(&job["id"]);
        let kind = s(&job["kind"]);
        let label = s(&job["label"]);
        let at = job["due"].as_f64().unwrap_or(t);
        let (home, _) = db::household(db, s(&job["device"]), ids.to_vec())?;
        let mut msg = if t - at > 120. {
            "Пропущенное оповещение. ".to_owned()
        } else {
            String::new()
        };
        msg += &match kind {
            "timer" => format!("{label} закончился."),
            "alarm" => format!("Будильник. {label}. Пора вставать."),
            "pomodoro" => "Рабочий интервал закончился. Сделай пятиминутный перерыв.".to_owned(),
            _ => format!("Напоминаю: {label}."),
        };
        enqueue(db, &home, &msg, Some(id))?;
        let recurrence: Value = serde_json::from_str(s(&job["recurrence"])).unwrap_or_default();
        let (status, deadline) = if recurrence.as_object().is_some_and(|v| !v.is_empty()) {
            repeat(at, &recurrence, t, zone).map_or(("done", at), |n| ("active", n))
        } else {
            (one_shot_status(kind), at)
        };
        db.execute(
            "UPDATE jobs SET device=?,status=?,due=? WHERE id=?",
            params![home, status, deadline, id],
        )?;
    }
    Ok(())
}
pub async fn confirm(app: &App, id: String, code: String) -> Reply<()> {
    app.db.run(move|db|{
        let tx=db.transaction()?;
        if tx.execute("UPDATE outbox SET status='spoken',spoken=? WHERE token=? AND device=? AND status IN ('sent','pending')",params![now(),code,id])?==1{
            let job:Option<i64>=tx.query_row("SELECT job_id FROM outbox WHERE token=?",[code],|r|r.get(0))?;
            if tx.execute("UPDATE jobs SET status='done' WHERE id=? AND device=? AND status='notifying' AND kind='reminder'",params![job,id])?==1{
                tx.execute("UPDATE outbox SET status='cancelled' WHERE job_id=? AND status IN ('pending','sent')",[job])?;
            }
        }
        tx.commit()?;
        Ok(())
    }).await
}
pub async fn delivery(app: &App, id: String, code: String) -> Option<String> {
    app.db.run(move|db|Ok(db.query_row("SELECT text FROM outbox WHERE token=? AND device=? AND status IN ('sent','pending')",[code,id],|r|r.get(0)).optional()?)).await.ok().flatten()
}
fn quiet(db: &Connection, id: &str, t: f64, zone: Tz) -> Result<bool> {
    if setting(db, id, "quiet_until")?.as_f64().unwrap_or_default() > t {
        return Ok(true);
    }
    let dnd = setting(db, id, "dnd")?;
    if !dnd.is_array() {
        return Ok(false);
    }
    let h = chrono::Utc::now().with_timezone(&zone).hour() as i64;
    let (a, b) = (int(&dnd[0]), int(&dnd[1]));
    Ok(if a <= b {
        a <= h && h < b
    } else {
        a <= h || h < b
    })
}
async fn tick(app: &App) -> Reply<()> {
    let ids = app.peers.ids();
    let zone = zone(app);
    let peers = app.clone();
    let chosen=app.db.run(move|db|{
        let t=now();
        let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        due(&tx,t,&ids,zone)?;
        let mut chosen=None;
        let queue=rows(&tx,"SELECT o.token,o.device,o.created,o.attempts,o.next_try,j.kind FROM outbox o LEFT JOIN jobs j ON j.id=o.job_id WHERE o.status IN ('pending','sent') AND o.next_try<=? ORDER BY CASE WHEN j.kind IN ('timer','alarm','pomodoro') THEN 0 ELSE 1 END,o.created LIMIT 20",[t])?;
        for item in queue{
            let id=s(&item["device"]);
            if ids.len()!=1||ids[0]!=id{continue;}
            let age=t-item["created"].as_f64().unwrap_or(t);
            let policy=DeliveryPolicy::new(s(&item["kind"]),age,int(&item["attempts"])as u64,t-item["next_try"].as_f64().unwrap_or(t));
            let (busy,playing)=peers.peers.state(id);
            let code=s(&item["token"]);
            if policy.decide(quiet(&tx,id,t,zone)?,true,busy,playing,(age/15.) as usize)=="send"{
                tx.execute("UPDATE outbox SET status='sent',attempts=attempts+1,next_try=?+max(30,min(180,20+length(text)/10.)) WHERE token=?",params![t,code])?;
                chosen=Some(code.to_owned());break;
            }
        }
        tx.commit()?;
        Ok(chosen)
    }).await?;
    if let Some(code) = chosen
        && !station::cli(json!({"command":"q","text":format!("{MARKER}{code}")})).await
    {
        app.db
            .run(move |db| {
                db.execute(
                    "UPDATE outbox SET status='pending',next_try=? WHERE token=? AND status='sent'",
                    params![now() + 8., code],
                )?;
                Ok(())
            })
            .await?;
    }
    Ok(())
}
pub async fn run(app: App) {
    let worker = app.clone();
    let actions = tokio::spawn(async move {
        loop {
            tokio::select! {_=worker.stop.cancelled()=>break,_=tokio::time::sleep(Duration::from_secs(1))=>{if scenario::dispatch(&worker).await.is_err(){eprintln!("scheduled action failed");}}}
        }
    });
    let mut previous = (0, false, 0.);
    let mut clock = tokio::time::interval(Duration::from_millis(500));
    clock.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            _=app.stop.cancelled()=>{actions.abort();break},
            _=clock.tick()=>{app.peers.speaker_state(&app.cfg.dir,&mut previous).await;if tick(&app).await.is_err(){eprintln!("scheduler tick failed");}}
        }
    }
}
#[test]
fn recurrence_uses_local_time() {
    use chrono::TimeZone;
    let tz = chrono_tz::Europe::Berlin;
    let start = tz
        .with_ymd_and_hms(2024, 3, 30, 8, 0, 0)
        .unwrap()
        .timestamp() as f64;
    assert_eq!(
        repeat(start, &json!({"days":[6]}), start, tz),
        Some(start + 23. * 3600.)
    );
    assert_eq!(repeat(start, &json!({"days":[]}), start, tz), None);
}
