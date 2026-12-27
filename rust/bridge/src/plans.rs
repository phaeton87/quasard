//! Durable execution. Only claim a step after its dependencies have completed.
//! Do not hold the database lock while a device is being contacted.
use super::*;
use db::rows;
use rusqlite::{Connection, params};
fn dependencies(step: &Value, steps: &[Value]) -> Result<bool> {
    let deps: Vec<i64> = serde_json::from_str(s(&step["deps"]))?;
    Ok(deps.into_iter().all(|id| {
        steps
            .iter()
            .any(|v| int(&v["id"]) == id && matches!(s(&v["status"]), "done" | "cancelled"))
    }))
}
fn next(db: &Connection, t: f64) -> Result<Option<Value>> {
    db.execute(
        "UPDATE plans SET status='running',updated=?1 WHERE status='planned' AND due<=?1",
        [t],
    )?;
    for p in rows(
        db,
        "SELECT id,device,label,source FROM plans WHERE status='running' ORDER BY updated,id",
        [],
    )? {
        let pid = int(&p["id"]);
        let id = s(&p["device"]);
        let steps = rows(
            db,
            "SELECT * FROM plan_steps WHERE plan_id=? ORDER BY ord,id",
            [pid],
        )?;
        if steps
            .iter()
            .any(|r| matches!(s(&r["status"]), "failed" | "unknown"))
        {
            db.execute(
                "UPDATE plans SET status='failed',updated=? WHERE id=?",
                params![t, pid],
            )?;
            continue;
        }
        if steps
            .iter()
            .all(|r| matches!(s(&r["status"]), "done" | "cancelled"))
        {
            db.execute(
                "UPDATE plans SET status='done',updated=? WHERE id=?",
                params![t, pid],
            )?;
            if !steps.is_empty() {
                jobs::enqueue(
                    db,
                    id,
                    &format!("Задание выполнено. {}", s(&p["label"])),
                    None,
                )?;
            }
            continue;
        }
        for step in &steps {
            if step["status"] != "pending"
                || step["due"].as_f64().unwrap_or_default() > t
                || !dependencies(step, &steps)?
            {
                continue;
            }
            let kind = s(&step["kind"]);
            let sid = int(&step["id"]);
            let parameters: Value = serde_json::from_str(s(&step["params"]))?;
            if matches!(kind,"vacuum"|"cinema")&&db.query_row("SELECT EXISTS(SELECT 1 FROM plan_steps s JOIN plans p ON p.id=s.plan_id WHERE p.device=? AND s.kind=? AND s.status IN ('running','waiting','unknown') AND p.status!='cancelled')",params![id,kind],|r|r.get::<_,bool>(0))?{continue;}
            if db.execute("UPDATE plan_steps SET status='running',started=?,attempts=attempts+1 WHERE id=? AND status='pending'",params![t,sid])?!=1{continue;}
            if matches!(kind, "remind" | "notify" | "todo" | "shopping") {
                let text = workspace::short(s(&parameters["text"]), 500);
                match kind {
                    "remind" => {
                        let delay = parameters["delay"].as_f64().unwrap_or_default();
                        db.execute("INSERT INTO jobs(device,kind,label,due,created) VALUES(?,'reminder',?,?,?)",params![id,text,t+delay,t])?;
                    }
                    "notify" => {
                        jobs::enqueue(db, id, &text, None)?;
                    }
                    _ => {
                        db.execute(
                            "INSERT INTO items(device,kind,title,created) VALUES(?,?,?,?)",
                            params![id, kind, text, t],
                        )?;
                    }
                }
                db.execute(
                    "UPDATE plan_steps SET status='done',finished=? WHERE id=?",
                    params![t, sid],
                )?;
                continue;
            }
            return Ok(Some(
                json!({"id":sid,"plan":pid,"device":id,"kind":kind,"params":parameters,"source":p["source"],"wait":int(&step["wait_after"])!=0}),
            ));
        }
    }
    Ok(None)
}
async fn finish(app: &App, job: &Value, status: &'static str, detail: &str) -> Reply<()> {
    let (sid, pid, detail) = (int(&job["id"]), int(&job["plan"]), detail.to_owned());
    app.db.run(move|db|{
        let tx=db.transaction()?;
        let t=now();
        let changed=tx.execute("UPDATE plan_steps SET status=?,result=?,finished=? WHERE id=? AND plan_id=? AND status IN ('waiting','running') AND plan_id IN (SELECT id FROM plans WHERE status IN ('running','paused'))",params![status,detail,(status!="waiting").then_some(t),sid,pid])?;
        if changed==1{
            tx.execute("INSERT INTO task_marks(step,plan,detail,changed) VALUES(?,?,?,?) ON CONFLICT(step) DO UPDATE SET detail=excluded.detail,changed=excluded.changed",params![sid,pid,detail,t])?;
            if matches!(status,"failed"|"unknown"){
                tx.execute("UPDATE plans SET status='failed',updated=? WHERE id=?",params![t,pid])?;
                let id:String=tx.query_row("SELECT device FROM plans WHERE id=?",[pid],|r|r.get(0))?;
                jobs::enqueue(&tx,&id,&format!("Поручение требует проверки. {detail}"),None)?;
            }
        }
        tx.commit()?;Ok(())
    }).await
}
async fn robot(app: &App) -> String {
    match tokio::time::timeout(
        Duration::from_secs(4),
        devices::vacuum(app, "status", &Value::Null),
    )
    .await
    {
        Ok(Ok(v)) => s(&v["state"]).to_owned(),
        _ => String::new(),
    }
}
pub fn docked(status: &str) -> bool {
    matches!(
        status,
        "charging" | "charging_completed" | "docked" | "idle" | "fully_charged"
    )
}
pub fn cleaning(status: &str) -> bool {
    matches!(
        status,
        "cleaning"
            | "spot_cleaning"
            | "segment_cleaning"
            | "zoned_cleaning"
            | "clean_mop_cleaning"
            | "segment_clean_mop_cleaning"
            | "zoned_clean_mop_cleaning"
            | "robot_status_mopping"
            | "segment_mopping"
            | "zoned_mopping"
            | "clean_mop_mopping"
            | "segment_clean_mop_mopping"
            | "zoned_clean_mop_mopping"
    )
}
async fn poll(app: &App) -> Reply<()> {
    let waiting=app.db.run(move|db|Ok(rows(db,"SELECT s.id,s.kind,s.result,s.plan_id AS 'plan',s.started FROM plan_steps s JOIN plans p ON p.id=s.plan_id WHERE p.status IN ('running','paused') AND s.status='waiting' AND s.kind IN ('wait_vacuum','vacuum') AND coalesce((SELECT changed FROM task_marks WHERE step=s.id),0)<?",[now()-8.])?)).await?;
    if waiting.is_empty() {
        return Ok(());
    }
    let state = robot(app).await;
    for w in waiting {
        let age = now() - w["started"].as_f64().unwrap_or_default();
        let seen = w["result"] == "Робот начал уборку" || w["kind"] == "wait_vacuum";
        if age > 14400.
            || matches!(
                state.as_str(),
                "" | "unknown" | "offline" | "device_offline"
            )
        {
            finish(app, &w, "unknown", "Проверь, чем закончилась уборка.").await?;
        } else if cleaning(&state) {
            finish(app, &w, "waiting", "Робот начал уборку").await?;
        } else if docked(&state) && seen {
            finish(app, &w, "done", "Уборка завершена").await?;
        } else if !seen && age > 180. {
            finish(app, &w, "unknown", "Не удалось подтвердить начало уборки.").await?;
        } else {
            let sid = int(&w["id"]);
            app.db
                .run(move |db| {
                    db.execute(
                        "UPDATE task_marks SET changed=? WHERE step=?",
                        params![now(), sid],
                    )?;
                    Ok(())
                })
                .await?;
        }
    }
    Ok(())
}
async fn tick(app: &App) -> Reply<()> {
    poll(app).await?;
    let selected = app
        .db
        .run(move |db| {
            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let claimed = next(&tx, now())?;
            tx.commit()?;
            Ok(claimed)
        })
        .await?;
    let Some(job) = selected else { return Ok(()) };
    let params = &job["params"];
    let action = match s(&job["kind"]) {
        "vacuum" => {
            if job["source"] == "workspace" && !docked(&robot(app).await) {
                return finish(app, &job, "failed", "Робот занят или недоступен.").await;
            }
            "vacuum_room"
        }
        "wait_vacuum" => return finish(app, &job, "waiting", "Жду окончания уборки").await,
        "tv" => {
            if params["on"] == true {
                "tv_on"
            } else {
                "tv_off"
            }
        }
        "lotok" => "lotok_clean",
        "vacuum_dock" => "vacuum_dock",
        "music_pause" => "music_off",
        _ => return finish(app, &job, "unknown", "Проверь шаг перед продолжением.").await,
    };
    let pid = int(&job["plan"]);
    let active = app
        .db
        .run(move |db| {
            Ok(
                db.query_row("SELECT status FROM plans WHERE id=?", [pid], |r| {
                    r.get::<_, String>(0)
                })?,
            )
        })
        .await?;
    if active != "running" {
        let sid = int(&job["id"]);
        app.db.run(move|db|{
            db.execute("UPDATE plan_steps SET status=?,started=NULL,attempts=attempts-1 WHERE id=? AND status='running'",params![if active=="paused"{"pending"}else{"cancelled"},sid])?;
            Ok(())
        }).await?;
        return Ok(());
    }
    match devices::execute(app, s(&job["device"]), action, params).await {
        Ok(reply) => {
            finish(
                app,
                &job,
                if action == "vacuum_room" && job["wait"] == true {
                    "waiting"
                } else {
                    "done"
                },
                &reply,
            )
            .await
        }
        Err(_) => {
            finish(
                app,
                &job,
                "unknown",
                "Команда не подтверждена. Проверь устройство перед повтором.",
            )
            .await
        }
    }
}
pub async fn run(app: App) {
    loop {
        tokio::select! {
            _=app.stop.cancelled()=>break,
            _=tokio::time::sleep(Duration::from_secs(1))=>{
                if tick(&app).await.is_err(){eprintln!("plan processing failed");}
            }
        }
    }
}
#[test]
fn prerequisites_and_single_delivery() -> Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(schema::CREATE)?;
    db.execute(
        "INSERT INTO plans(id,device,label,created,updated) VALUES(1,'station','test',0,0)",
        [],
    )?;
    db.execute("INSERT INTO plan_steps(id,plan_id,ord,kind,params,deps) VALUES(1,1,0,'vacuum','{}','[]'),(2,1,1,'remind','{}','[1]')",[])?;
    assert_eq!(next(&db, 1.)?.unwrap()["kind"], "vacuum");
    assert!(next(&db, 2.)?.is_none());
    assert!(rows(&db, "SELECT id FROM jobs", [])?.is_empty());
    db.execute("UPDATE plan_steps SET status='done' WHERE id=1", [])?;
    for t in [3., 4., 5.] {
        next(&db, t)?;
    }
    assert_eq!(rows(&db, "SELECT id FROM jobs", [])?.len(), 1);
    assert_eq!(
        rows(&db, "SELECT status FROM plans", [])?[0]["status"],
        "done"
    );
    Ok(())
}
