use super::*;
use db::{put, rows, setting};
use panel::{User, conflict, invalid};
use rusqlite::{Connection, params};
pub const HOUSE: &str = "(device=?1 OR (?2 AND device IN(SELECT 'acc:'||username FROM accounts)))";
pub fn bounded(v: &Value, max: usize) -> Reply<&str> {
    let t = s(v).trim();
    if t.is_empty() || t.chars().count() > max {
        return Err(invalid());
    }
    Ok(t)
}
pub fn short(t: &str, max: usize) -> String {
    t.chars().take(max).collect()
}
fn revision(t: &Value, v: &Value) -> String {
    hex(&sha256(json!([t, v]).to_string().as_bytes()))
}
fn list(db: &Connection, u: &User, select: &str, condition: &str) -> Result<Vec<Value>> {
    rows(
        db,
        &format!("{select} WHERE {HOUSE} {condition}"),
        params![u.home, u.shared],
    )
}
fn row(db: &Connection, u: &User, table: &str, id: i64) -> Reply<Value> {
    rows(
        db,
        &format!("SELECT * FROM {table} WHERE {HOUSE} AND id=?3"),
        params![u.home, u.shared, id],
    )?
    .pop()
    .ok_or_else(|| reject(404, "Запись не найдена"))
}
fn overview(app: &Bridge, db: &Connection, u: &User) -> Reply<Value> {
    let (owner, home) = (&u.owner, &u.home);
    let mut settings = json!({});
    for k in [
        "notifications",
        "dnd",
        "verbosity",
        "scene_away",
        "scene_sleep",
        "scene_cinema",
    ] {
        settings[k] = setting(db, home, k)?;
    }
    let private = u.private(db)?;
    settings["chat_private"] = json!(private);
    settings["private"] = json!(private);
    settings["station_private"] = if u.shared {
        json!(setting(db, home, "private")? == true)
    } else {
        Value::Null
    };
    settings["workspace"] = json!(4);
    settings["panel_session"] = json!(hex(&sha256(u.session.as_bytes())));
    settings["chat_epoch"] = json!(int(&setting(db, owner, "chat_epoch")?));
    settings["topic_ids"] = rows(
        db,
        "SELECT id FROM chat_topics WHERE owner=? ORDER BY id",
        [owner],
    )?
    .into_iter()
    .map(|x| x["id"].clone())
    .collect();
    settings["calendar_connected"] = json!(!s(&setting(db, home, "calendar_ics")?).is_empty());
    if dialog::flash(app) {
        let e = setting(db, owner, "chat_reasoning")?;
        settings["chat_reasoning"] = json!(e.as_str().unwrap_or("none"));
    }
    let mut items = list(
        db,
        u,
        "SELECT id,kind,title,value,done,created FROM items",
        "AND done=0 ORDER BY id",
    )?;
    for i in &mut items {
        if i["kind"] == "note" {
            i["revision"] = json!(revision(&i["title"], &i["value"]));
        }
    }
    let mut jobs = list(
        db,
        u,
        "SELECT id,kind,label,due,status,remaining,recurrence FROM jobs",
        "AND status IN ('active','paused','ringing','notifying','failed','executing') ORDER BY due,id",
    )?;
    for j in &mut jobs {
        let v: Value = serde_json::from_str(s(&j["recurrence"])).unwrap_or_default();
        j["recurrence"] = v
            .get("days")
            .filter(|x| x.is_array())
            .cloned()
            .unwrap_or(json!([]));
    }
    let mut plans = list(
        db,
        u,
        "SELECT id,label,status,due FROM plans",
        "AND status IN ('planned','running','failed') ORDER BY id DESC",
    )?;
    for p in &mut plans {
        p["steps"] = json!(rows(
            db,
            "SELECT id,ord,status,attempts,kind AS 'desc', CASE WHEN status IN ('failed','unknown') THEN 'Проверь выполнение шага' ELSE '' END AS error FROM plan_steps WHERE plan_id=? ORDER BY ord",
            [int(&p["id"])]
        )?);
    }
    let memory = list(
        db,
        u,
        "SELECT id,kind,title,substr(body,1,500) AS body,source,created,status FROM memory",
        "AND status IN ('active','superseded') ORDER BY updated DESC,id DESC",
    )?;
    let history = if private {
        vec![]
    } else {
        rows(
            db,
            "SELECT role,substr(content,1,500) AS content,created FROM history WHERE device=? ORDER BY id DESC LIMIT 20",
            [owner],
        )?
    };
    let scenes = setting(db, home, "custom_scenarios")?;
    let tasks = list(
        db,
        u,
        "SELECT label,status FROM plans",
        "AND source='workspace' AND status IN ('planned','running','failed','paused') ORDER BY status='failed' DESC,id DESC LIMIT 1",
    )?;
    Ok(
        json!({"items":items,"settings":settings,"jobs":jobs,"memory":memory,"plans":plans,"history":history,"role":u.role,
        "location":"посёлок Знамя Октября","timezone":app.cfg["device"]["timezone"],"custom_scenarios":scenes.as_array().cloned().unwrap_or_default(),
        "task_summary":tasks.first().map(|p|s(&p["label"])).unwrap_or("Поручения и шаблоны")}),
    )
}
fn item(db: &Connection, u: &User, path: &str, d: &Value) -> Reply<Value> {
    let id = int(&d["id"]);
    let action = s(&d["action"]);
    if path == "/item" && !matches!(action, "delete" | "done") {
        let title = bounded(&d["title"], 1000)?;
        let kind = s(&d["kind"]);
        if !matches!(kind, "shopping" | "todo" | "note" | "fact") {
            return Err(invalid());
        }
        db.execute(
            "INSERT INTO items(device,kind,title,created) VALUES(?,?,?,?)",
            params![u.home, kind, title, now()],
        )?;
        return Ok(json!({"ok":true}));
    }
    let current = row(db, u, "items", id)?;
    let key = format!("undo:{id}");
    if path == "/note/edit" {
        if current["kind"] != "note" {
            return Err(reject(404, "Заметка не найдена"));
        }
        let title = bounded(&d["title"], 1000)?;
        let body = d["value"]
            .as_str()
            .filter(|t| t.chars().count() <= 4000)
            .ok_or_else(invalid)?;
        if s(&d["revision"]).len() != 64 {
            return Err(invalid());
        }
        if revision(&current["title"], &current["value"]) != s(&d["revision"]) {
            return Err(conflict());
        }
        db.execute(
            "UPDATE items SET title=?,value=? WHERE id=?",
            params![title, body, id],
        )?;
        return Ok(json!({"ok":true,"revision":revision(&json!(title),&d["value"])}));
    }
    if path == "/item/undo" {
        if s(&d["token"]).len() != 32 {
            return Err(invalid());
        }
        let v = setting(db, &u.owner, &key)?;
        if v["created"] != current["created"]
            || v["expires"].as_f64().unwrap_or_default() < now()
            || v["signature"] != signature(u, s(&d["token"]))
            || db.execute(
                "UPDATE items SET done=0 WHERE id=? AND done=1 AND kind IN ('shopping','todo')",
                [id],
            )? != 1
        {
            return Err(conflict());
        }
    } else if action == "delete" {
        db.execute("DELETE FROM items WHERE id=?", [id])?;
    } else if db.execute("UPDATE items SET done=1 WHERE id=? AND done=0", [id])? == 1
        && d["want_undo"] == true
        && matches!(s(&current["kind"]), "todo" | "shopping")
    {
        let code = token(24)?;
        db.execute(
            "DELETE FROM settings WHERE name LIKE 'undo:%' AND json_extract(value,'$.expires')<?",
            [now()],
        )?;
        put(
            db,
            &u.owner,
            &key,
            &json!({"created":current["created"],"expires":now()+90.,"signature":signature(u,&code)}),
        )?;
        return Ok(json!({"ok":true,"undo":{"seconds":90,"token":code,"id":id}}));
    }
    db.execute(
        "DELETE FROM settings WHERE device=? AND name=?",
        [&u.owner, &key],
    )?;
    Ok(json!({"ok":true}))
}
fn signature(user: &User, code: &str) -> String {
    hex(&sha256(format!("{}:{code}", user.session).as_bytes()))
}
fn job(db: &Connection, u: &User, d: &Value) -> Reply<()> {
    if d["action"] == "cancel" {
        let id = int(&d["id"]);
        let current = row(db, u, "jobs", id)?;
        if !matches!(s(&current["status"]), "active" | "paused") {
            return Err(conflict());
        }
        db.execute("UPDATE jobs SET status='cancelled' WHERE id=?", [id])?;
        db.execute(
            "UPDATE outbox SET status='cancelled' WHERE job_id=? AND status IN ('pending','sent')",
            [id],
        )?;
    } else {
        let kind = d["kind"].as_str().unwrap_or("reminder");
        let due = d["due"].as_f64().ok_or_else(invalid)?;
        if !matches!(kind, "reminder" | "alarm" | "timer")
            || due <= now()
            || due >= now() + 366. * 86400.
        {
            return Err(invalid());
        }
        db.execute(
            "INSERT INTO jobs(device,kind,label,due,created) VALUES(?,?,?,?,?)",
            params![u.home, kind, bounded(&d["label"], 500)?, due, now()],
        )?;
    }
    Ok(())
}
fn plan(db: &Connection, u: &User, d: &Value) -> Reply<()> {
    let step = int(&d["step_id"]);
    let id = match s(&d["action"]) {
        "cancel_plan" => int(&d["id"]),
        "cancel_step" => db
            .query_row("SELECT plan_id FROM plan_steps WHERE id=?", [step], |r| {
                r.get::<_, i64>(0)
            })
            .map_err(|_| reject(404, "Шаг не найден"))?,
        _ => return Err(invalid()),
    };
    if row(db, u, "plans", id)?["source"] == "workspace" {
        return Err(conflict());
    }
    if d["action"] == "cancel_plan" {
        db.execute(
            "UPDATE plan_steps SET status='cancelled' WHERE plan_id=? AND status='pending'",
            [id],
        )?;
        db.execute(
            "UPDATE plans SET status='cancelled',updated=? WHERE id=?",
            params![now(), id],
        )?;
    } else if db.execute(
        "UPDATE plan_steps SET status='cancelled' WHERE id=? AND status='pending'",
        [step],
    )? != 1
    {
        return Err(conflict());
    }
    Ok(())
}
pub fn memory(db: &Connection, u: &User, d: &Value) -> Reply<Value> {
    let id = int(&d["id"]);
    match s(&d["action"]) {
        "add" => {
            let kind = s(&d["kind"]);
            let title = bounded(&d["title"], 300)?;
            if !matches!(
                kind,
                "fact"
                    | "decision"
                    | "preference"
                    | "movie"
                    | "place"
                    | "idea"
                    | "rejected"
                    | "other"
            ) {
                return Err(invalid());
            }
            db.execute("INSERT INTO memory(device,kind,title,body,source,created,updated) VALUES(?1,?2,?3,?3,'panel',?4,?4)",params![u.home,kind,title,now()])?;
        }
        "delete" => {
            let m = row(db, u, "memory", id)?;
            let chain = rows(
                db,
                "WITH RECURSIVE versions(id) AS (SELECT ?1 UNION SELECT m.id FROM memory m JOIN versions v ON m.superseded_by=v.id WHERE m.status='superseded' AND m.device=?2) SELECT id FROM versions",
                params![id, s(&m["device"])],
            )?;
            for old in chain {
                db.execute("DELETE FROM memory_vec WHERE id=?", [int(&old["id"])])?;
                db.execute("DELETE FROM memory WHERE id=?", [int(&old["id"])])?;
            }
        }
        "update" => {
            row(db, u, "memory", id)?;
            let body = s(&d["body"]).trim();
            if body.chars().count() > 2000 {
                return Err(invalid());
            }
            db.execute(
                "UPDATE memory SET title=?,body=?,updated=? WHERE id=?",
                params![bounded(&d["title"], 300)?, body, now(), id],
            )?;
            db.execute("DELETE FROM memory_vec WHERE id=?", [id])?;
        }
        _ => return Err(invalid()),
    }
    Ok(json!({"ok":true}))
}

pub fn invalidate(db: &Connection, owner: &str, clear: bool) -> Result<()> {
    put(
        db,
        owner,
        "chat_epoch",
        &json!(int(&setting(db, owner, "chat_epoch")?) + 1),
    )?;
    if clear {
        db.execute("DELETE FROM history WHERE device=?", [owner])?;
        db.execute("DELETE FROM context WHERE device=?", [owner])?;
        put(db, owner, "last_answer", &json!(""))?;
    }
    Ok(())
}
fn privacy(db: &Connection, u: &User, k: &str, v: &Value) -> Reply<()> {
    let (home, owner) = (&u.home, &u.owner);
    if k == "station_private" && u.role != "admin" {
        return Err(reject(403, "Только админ"));
    }
    if k == "private"
        && v == false
        && (setting(db, owner, "privacy_v4")? == true
            || (u.role == "admin" && setting(db, home, "privacy_v4")? == true))
    {
        return Ok(());
    }
    if k != "private" {
        put(db, owner, "privacy_v4", &json!(true))?;
    }
    if k != "station_private" {
        if v != u.private(db)? || v == true {
            invalidate(db, owner, v == true)?;
        }
        put(db, owner, "chat_private", v)?;
    }
    if k != "chat_private" && u.role == "admin" {
        if !u.shared {
            return if k == "station_private" {
                Err(conflict())
            } else {
                Ok(())
            };
        }
        if k == "station_private" && setting(db, home, "privacy_v4")? != true {
            for r in rows(db, "SELECT 'acc:'||username AS owner FROM accounts", [])? {
                let id = s(&r["owner"]);
                if setting(db, id, "chat_private")?.is_null() {
                    put(
                        db,
                        id,
                        "chat_private",
                        &json!(panel::private(db, id, home)?),
                    )?;
                }
            }
            put(db, home, "privacy_v4", &json!(true))?;
        }
        invalidate(db, home, v == true)?;
        put(db, home, "private", v)?;
    }
    Ok(())
}
fn actions(v: &Value) -> Reply<&Vec<Value>> {
    let a = v.as_array().ok_or_else(invalid)?;
    if a.iter().any(|k| {
        !matches!(
            s(k),
            "tv_off"
                | "tv_on"
                | "music_off"
                | "music_on"
                | "vacuum_all"
                | "vacuum_mop_all"
                | "vacuum_dock"
                | "lotok_clean"
                | "lotok_flatten"
        )
    }) {
        return Err(invalid());
    }
    for group in [
        &["tv_on", "tv_off"][..],
        &["music_on", "music_off"],
        &["vacuum_all", "vacuum_mop_all", "vacuum_dock"],
    ] {
        if group.iter().filter(|k| a.iter().any(|x| x == **k)).count() > 1 {
            return Err(invalid());
        }
    }
    Ok(a)
}
fn scenes(previous: Value, v: &Value) -> Reply<Value> {
    let mut output = vec![];
    let mut names = std::collections::HashSet::new();
    for item in v.as_array().filter(|a| a.len() <= 12).ok_or_else(invalid)? {
        let label = bounded(&item["label"], 40)?;
        let a = actions(&item["actions"])?;
        if !names.insert(label.to_lowercase()) || a.is_empty() {
            return Err(invalid());
        }
        let old = previous
            .as_array()
            .and_then(|p| p.iter().find(|v| v["label"] == label));
        let mut next = json!({"label":label,"actions":a});
        if !s(&item["text"]).is_empty() {
            next["text"] = json!(bounded(&item["text"], 500)?);
        }
        let delays = item
            .get("delays")
            .or_else(|| old.and_then(|sc| sc.get("delays")));
        if let Some(delays) = delays {
            next["delays"] = json!({});
            for (k, secs) in delays.as_object().ok_or_else(invalid)? {
                if !a.iter().any(|x| x == k) || secs.as_f64().unwrap_or_default() <= 0. {
                    return Err(invalid());
                }
                next["delays"][k] = secs.clone();
            }
        }
        output.push(next);
    }
    Ok(json!(output))
}
fn settings(app: &Bridge, db: &Connection, u: &User, d: &Value) -> Reply<()> {
    for (k, v) in d.as_object().ok_or_else(invalid)? {
        let home = &u.home;
        match k.as_str() {
            "chat_reasoning"
                if dialog::flash(app) && matches!(s(v), "none" | "low" | "high" | "max") =>
            {
                put(db, &u.owner, k, v)?
            }
            "chat_private" | "station_private" | "private" if v.is_boolean() => {
                privacy(db, u, k, v)?
            }
            "notifications" if v.is_boolean() => put(db, home, k, v)?,
            "dnd"
                if v.is_null()
                    || v.as_array().is_some_and(|a| {
                        a.len() == 2 && a.iter().all(|x| x.as_u64().is_some_and(|n| n < 24))
                    }) =>
            {
                put(db, home, k, v)?
            }
            "calendar_ics"
                if v.is_string()
                    && (s(v).is_empty() || s(v).starts_with("https://") && s(v).len() <= 2000) =>
            {
                put(db, home, k, v)?
            }
            "verbosity" if matches!(s(v), "short" | "long") => put(db, home, k, v)?,
            "custom_scenarios" => put(db, home, k, &scenes(setting(db, home, k)?, v)?)?,
            "scene_away" | "scene_sleep" | "scene_cinema" => {
                actions(v)?;
                put(db, home, k, v)?;
            }
            _ => return Err(invalid()),
        }
    }
    Ok(())
}
pub fn today(app: &Bridge, db: &Connection, u: &User) -> Reply<Value> {
    let timeline = list(
        db,
        u,
        "SELECT kind,label,due,status FROM jobs",
        "AND status IN ('active','paused','ringing','notifying') ORDER BY due LIMIT 6",
    )?;
    let count = |kind: &str| -> Result<i64> {
        Ok(db.query_row(
            &format!("SELECT count(*) FROM items WHERE {HOUSE} AND kind=?3 AND done=0"),
            params![u.home, u.shared, kind],
            |r| r.get(0),
        )?)
    };
    let steps:i64=db.query_row(&format!("SELECT count(*) FROM plan_steps WHERE status IN ('pending','waiting') AND plan_id IN (SELECT id FROM plans WHERE {HOUSE} AND status IN ('planned','running'))"),params![u.home,u.shared],|r|r.get(0))?;
    let station = if app.peers.ids().len() > 1 {
        "ambiguous"
    } else if app.peers.ids().contains(&u.home) {
        "online"
    } else {
        "offline"
    };
    Ok(
        json!({"timeline":timeline,"shopping":count("shopping")?,"todos":count("todo")?,"steps":steps,"station":station}),
    )
}
pub fn request(
    app: &Bridge,
    db: &Connection,
    u: &User,
    method: &str,
    path: &str,
    d: &Value,
    q: &Params,
) -> Reply<Value> {
    match (method, path) {
        ("POST", "/scenario/parse") => {
            return Ok(json!({"steps":scenario::parse(&short(s(&d["text"]),2000))}));
        }
        ("GET", "/scenario/runs") => {
            return scenario::runs(
                db,
                u,
                q.get("label").map(String::as_str).unwrap_or_default(),
                None,
            );
        }
        ("POST", "/scenario/cancel") => {
            return scenario::runs(db, u, s(&d["label"]), Some(int(&d["id"])));
        }
        ("POST", "/tasks") => return board::api(db, u, d, jobs::zone(app)),
        ("GET", "/data") => return overview(app, db, u),
        ("GET", "/weekly") => return Ok(json!({"digest":agenda::weekly(db,&u.home)?})),
        ("GET", "/events") => {
            let kind = q.get("kind").cloned().unwrap_or_default();
            let n = q
                .get("limit")
                .and_then(|t| t.parse::<i64>().ok())
                .unwrap_or(40)
                .clamp(1, 200);
            return Ok(
                json!({"events":rows(db,"SELECT id,kind,title,ts,kind AS label FROM events WHERE device=?1 AND (?2='' OR kind=?2) ORDER BY ts DESC LIMIT ?3",params![u.home,kind,n])?}),
            );
        }
        ("GET", "/pet") => {
            let days = rows(
                db,
                "SELECT day,visits,cleanings,cat FROM pet_log WHERE device=? ORDER BY day DESC LIMIT 7",
                [&u.home],
            )?;
            let cat = days
                .iter()
                .map(|d| s(&d["cat"]))
                .find(|s| !s.is_empty())
                .unwrap_or_default();
            let total: i64 = days.iter().map(|d| int(&d["visits"])).sum();
            let today = days.first().map_or(0, |d| int(&d["visits"]));
            return Ok(
                json!({"days":days,"cat":cat,"week":total,"today":today,"line":format!("Посещений за неделю {total}, сегодня {today}.")}),
            );
        }
        ("POST", "/item" | "/note/edit" | "/item/undo") => return item(db, u, path, d),
        ("POST", "/settings") => settings(app, db, u, d)?,
        ("POST", "/history") if d["action"] == "clear" => invalidate(db, &u.owner, true)?,
        ("POST", "/job") => job(db, u, d)?,
        ("POST", "/plan") => plan(db, u, d)?,
        _ => return Err(reject(404, "Нет такого действия")),
    }
    Ok(json!({"ok":true}))
}
