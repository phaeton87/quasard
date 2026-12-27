//! Task drafts remain private until an explicit confirmation binds them to one home.
use super::*;
use chrono_tz::Tz;
use db::rows;
use panel::{User, conflict, invalid};
use regex::Regex;
use rusqlite::{Connection, params};
use std::sync::LazyLock;
use workspace::{HOUSE, bounded};

fn due(t: &str, tz: Tz) -> Reply<f64> {
    if matches!(t, "сейчас" | "сразу" | "") {
        return Ok(0.);
    }
    let normalized = t.replace("после ", "в ").replace("к ", "в ");
    let (at, rec, rest) = local::when(&normalized, tz, now()).ok_or_else(invalid)?;
    if rec.get("days").is_some() || !rest.is_empty() {
        return Err(invalid());
    }
    Ok(at)
}
fn step(kind: &str, params: Value) -> Value {
    json!({"kind":kind,"params":params})
}
fn vacuum(t: &str, mode: &str) -> Reply<Value> {
    let name = devices::room(t.trim().trim_start_matches("в ").trim_start_matches("на "))
        .ok_or_else(invalid)?;
    Ok(step("vacuum", json!({"mode":mode,"room":name})))
}
pub fn preview(input: &str, tz: Tz) -> Reply<Value> {
    static NEGATE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:не|нет|отмена|отмени|отбой|кроме|либо|или|если|никогда|каждый|каждую|ежедневно|вместо|передумал[аи]?|нельзя|точнее|лучше|возможно|параллельно|одновременно)\b").unwrap()
    });
    static ACTION: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:убери|убрать|помой|помыть|вымой|почисти|пропылесось|запусти|отправь|верни|очисти|включи|выключи|останови|поставь|добавь|добавить|запиши|купи|купить|напомни|напомнить|скажи|пылесос|лоток)\b").unwrap()
    });
    static SPLIT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\s*(?:,|\b(?:а потом|и потом|после этого|потом|затем|далее|и)\b)\s*").unwrap()
    });
    let text = local::normal(&input.replace(';', ","));
    if NEGATE.is_match(&text) {
        return Err(reject(
            422,
            "Выпиши только нужные действия, без отрицаний и условий",
        ));
    }
    let start = ACTION.find(&text).ok_or_else(invalid)?.start();
    let mut head = text[..start].to_owned();
    let guests = head.contains("гост");
    for filler in [
        "сначала",
        "сперва",
        "нужно",
        "надо",
        "пожалуйста",
        "придут гости",
        "гости придут",
    ] {
        head = head.replace(filler, "");
    }
    let head = head.trim_matches([' ', '.', ',']);
    let at = due(head, tz)?;
    let deadline = if head.starts_with("к ") { at } else { 0. };
    let timing = if deadline > 0. {
        "deadline"
    } else if head.starts_with("после ") {
        "after"
    } else {
        "start"
    };
    let mut steps = vec![];
    let mut current = "";
    for part in SPLIT.split(&text[start..]).filter(|x| !x.is_empty()) {
        let part = part
            .trim_start_matches("а ")
            .trim_start_matches("затем ")
            .trim();
        let fixed = match part {
            "почисти лоток"
            | "очисти лоток"
            | "убери лоток"
            | "убрать лоток"
            | "лоток"
            | "запусти очистку лотка" => Some(step("lotok", json!({}))),
            "пылесос на базу" | "отправь пылесос на базу" | "верни пылесос на базу" => {
                Some(step("vacuum_dock", json!({})))
            }
            "выключи телевизор" | "включи телевизор" => {
                Some(step("tv", json!({"on":part.starts_with("включи")})))
            }
            "останови музыку" | "выключи музыку" | "поставь музыку на паузу" => {
                Some(step("music_pause", json!({})))
            }
            _ => None,
        };
        if let Some(item) = fixed {
            steps.push(item);
            current = "";
            continue;
        }
        let mut body = part;
        for (prefix, kind) in [
            ("помой ", "mop"),
            ("помыть ", "mop"),
            ("вымой ", "mop"),
            ("убери ", "vacuum"),
            ("убрать ", "vacuum"),
            ("пропылесось ", "vacuum"),
            ("добавь в покупки ", "shopping"),
            ("добавь в список покупок ", "shopping"),
            ("купи ", "shopping"),
            ("купить ", "shopping"),
            ("запиши в покупки ", "shopping"),
            ("добавь в дела ", "todo"),
            ("добавь в список дел ", "todo"),
            ("запиши в дела ", "todo"),
            ("напомни мне ", "remind"),
            ("напомни ", "remind"),
            ("напомнить ", "remind"),
            ("скажи ", "notify"),
        ] {
            if let Some(rest) = part.strip_prefix(prefix) {
                current = kind;
                body = rest;
                break;
            }
        }
        if body.is_empty() || body.chars().count() > 500 {
            return Err(invalid());
        }
        steps.push(match current {
            "vacuum" | "mop" => vacuum(body, current)?,
            "todo" | "shopping" if !ACTION.is_match(body) => step(current, json!({"text":body})),
            "remind" | "notify" => {
                let (delta, title) = kolonka_station::commands::interval(&local::digits(body));
                let name = if delta.is_none() { body } else { title.trim() };
                if name.is_empty() || name.starts_with("через ") {
                    return Err(invalid());
                }
                let out = step(
                    current,
                    json!({"text":name,"delay":delta.unwrap_or_default()}),
                );
                current = "";
                out
            }
            _ => return Err(invalid()),
        });
    }
    if !(1..=12).contains(&steps.len()) {
        return Err(invalid());
    }
    Ok(
        json!({"label":if guests{"К приходу гостей"}else{"Поручение"},"due":if deadline>0.{0.}else{at},"deadline":deadline,"timing":timing,"steps":steps}),
    )
}
fn parse(v: &Value) -> Result<Value> {
    if let Some(v) = v.as_str() {
        Ok(serde_json::from_str(v)?)
    } else {
        Ok(v.clone())
    }
}
pub fn describe(step: &Value) -> String {
    let p = parse(&step["params"]).unwrap_or_default();
    let text = s(&p["text"]);
    match s(&step["kind"]) {
        "shopping" => format!("В покупки · {text}"),
        "todo" => format!("В дела · {text}"),
        "notify" => format!("Сказать · {text}"),
        "remind" => format!(
            "Напомнить через {} с · {text}",
            p["delay"].as_f64().unwrap_or_default()
        ),
        "vacuum" => format!(
            "{} · {}",
            if p["mode"] == "mop" {
                "Помыть"
            } else {
                "Пропылесосить"
            },
            s(&p["room"])
        ),
        "vacuum_dock" => "Пылесос на базу".into(),
        "music_pause" => "Музыка на паузу".into(),
        "lotok" => "Очистить лоток".into(),
        "tv" => {
            if p["on"] == true {
                "Включить телевизор".into()
            } else {
                "Выключить телевизор".into()
            }
        }
        "cinema" => format!("Кино · {}", s(&p["title"])),
        _ => s(&step["kind"]).to_string(),
    }
}
fn control(action: &str, label: &str, id: i64, field: &str, confirm: bool) -> Value {
    json!({"action":action,"label":label,"step":id,"field":field,"confirm":confirm})
}
fn draft_card(id: i64, rev: &str, p: &Value, tz: Tz) -> Reply<Value> {
    let steps = p["steps"].as_array().ok_or_else(invalid)?;
    let mut actions = vec![];
    let mut lines = vec![];
    let at = p["due"].as_f64().unwrap_or_default();
    let deadline = p["deadline"].as_f64().unwrap_or_default();
    let mut summary = if at > 0. {
        format!("Начало · {}", local::stamp(at, tz))
    } else {
        "После подтверждения".into()
    };
    if deadline > 0. {
        if at >= deadline {
            return Err(invalid());
        }
        summary = format!(
            "К {} · {}",
            local::stamp(deadline, tz),
            if at > 0. {
                &summary
            } else {
                "Когда начать?"
            }
        );
    }
    if at > 0. || deadline == 0. {
        actions.push(control(
            "confirm",
            "Подтвердить и передать дому",
            0,
            "",
            true,
        ));
    }
    actions.push(control(
        "revise",
        "Изменить фразой",
        0,
        "Например, замени коридор на спальню",
        false,
    ));
    if p["_history"].as_array().is_some_and(|v| !v.is_empty()) {
        actions.push(control("undo", "Отменить последнюю правку", 0, "", false));
    }
    for (i, item) in steps.iter().enumerate() {
        lines.push(format!("{}. {}", i + 1, describe(item)));
        if item["kind"] == "vacuum" {
            actions.push(control(
                "replace",
                &format!("Заменить комнату · шаг {}", i + 1),
                i as i64,
                "Новая комната",
                false,
            ));
        }
        if steps.len() > 1 {
            actions.push(control(
                "drop",
                &format!("Убрать шаг {}", i + 1),
                i as i64,
                "",
                false,
            ));
        }
    }
    actions.push(control(
        "schedule",
        "Назначить начало",
        0,
        "Когда начать",
        false,
    ));
    actions.push(control("discard", "Удалить черновик", 0, "", true));
    Ok(
        json!({"kind":"draft","id":id,"rev":rev,"label":p["label"],"status":"Черновик · 30 минут","summary":format!("{summary} · {tz}"),"actions":actions,"lines":lines}),
    )
}
fn save(db: &Connection, u: &User, p: &Value, previous: Option<&Value>, tz: Tz) -> Reply<Value> {
    let nonce = token(20)?;
    let expires = now() + 1800.;
    let id = if let Some(old) = previous {
        let id = int(&old["id"]);
        if db.execute("UPDATE task_drafts SET nonce=?,rev=rev+1,payload=?,expires=? WHERE id=? AND owner=? AND home=? AND nonce=? AND expires>? AND plan IS NULL",params![nonce,p.to_string(),expires,id,u.owner,u.home,s(&old["nonce"]),now()])?!=1{return Err(conflict());}
        id
    } else {
        db.execute(
            "INSERT INTO task_drafts(owner,home,nonce,payload,expires) VALUES(?,?,?,?,?)",
            params![u.owner, u.home, nonce, p.to_string(), expires],
        )?;
        db.last_insert_rowid()
    };
    Ok(json!({"ok":true,"card":draft_card(id,&nonce,p,tz)?}))
}
fn commit(db: &Connection, u: &User, d: &Value, p: &Value) -> Reply<Value> {
    let start = p["due"].as_f64().unwrap_or_default();
    let limit = p["deadline"].as_f64().unwrap_or_default();
    let t = now();
    if !u.shared {
        return Err(conflict());
    }
    if start > 0. && start < t - 60. || limit > 0. && (start <= 0. || start >= limit || limit < t) {
        return Err(invalid());
    }
    db.execute("INSERT INTO plans(device,label,due,created,updated,source) VALUES(?1,?2,?3,?4,?4,'workspace')",params![u.home,s(&p["label"]),start.max(t),t])?;
    let plan = db.last_insert_rowid();
    let mut last = None;
    for (i, item) in p["steps"]
        .as_array()
        .ok_or_else(invalid)?
        .iter()
        .enumerate()
    {
        let kind = s(&item["kind"]);
        let immediate = matches!(kind, "shopping" | "todo");
        let deps = if immediate {
            json!([])
        } else {
            json!(last.into_iter().collect::<Vec<i64>>())
        };
        db.execute(
            "INSERT INTO plan_steps(plan_id,ord,kind,params,wait_after,deps) VALUES(?,?,?,?,?,?)",
            params![
                plan,
                i,
                kind,
                item["params"].to_string(),
                kind == "vacuum",
                deps.to_string()
            ],
        )?;
        let sid = db.last_insert_rowid();
        if immediate {
            db.execute(
                "INSERT INTO items(device,kind,title,created) VALUES(?,?,?,?)",
                params![u.home, kind, bounded(&item["params"]["text"], 500)?, t],
            )?;
            db.execute(
                "UPDATE plan_steps SET status='done',finished=?,result='Добавлено' WHERE id=?",
                params![t, sid],
            )?;
        } else {
            last = Some(sid);
        }
    }
    if db.execute("UPDATE task_drafts SET plan=?,payload='{}' WHERE id=? AND owner=? AND home=? AND nonce=? AND plan IS NULL AND expires>?",params![plan,int(&d["id"]),u.owner,u.home,s(&d["rev"]),t])?!=1{return Err(conflict());}
    Ok(json!({"ok":true,"plan":plan}))
}

fn draft_action(db: &Connection, u: &User, d: &Value, tz: Tz) -> Reply<Value> {
    let id = int(&d["id"]);
    let op = s(&d["action"]);
    let row = rows(
        db,
        "SELECT * FROM task_drafts WHERE id=? AND home=? AND owner=? AND expires>?",
        params![id, u.home, u.owner, now()],
    )?
    .pop()
    .ok_or_else(conflict)?;
    if row["nonce"] != d["rev"] {
        return Err(conflict());
    }
    if !row["plan"].is_null() {
        if op == "confirm" {
            return Ok(json!({"ok":true,"plan":row["plan"]}));
        }
        return Err(conflict());
    }
    let mut payload = parse(&row["payload"])?;
    if op == "confirm" {
        return commit(db, u, d, &payload);
    }
    if op == "discard" {
        db.execute("DELETE FROM task_drafts WHERE id=?", [id])?;
        return Ok(json!({"ok":true}));
    }
    let mut history = payload
        .as_object_mut()
        .ok_or_else(invalid)?
        .remove("_history")
        .and_then(|x| x.as_array().cloned())
        .unwrap_or_default();
    let mut pos = d["step"].as_u64().unwrap_or(0) as usize;
    if op == "undo" {
        payload = history.pop().ok_or_else(conflict)?;
    } else {
        history.push(payload.clone());
        if history.len() > 5 {
            history.remove(0);
        }
        let value = local::normal(s(&d["value"]));
        if op == "schedule" {
            payload["due"] = json!(due(&value, tz)?);
        } else {
            let steps = payload["steps"].as_array_mut().ok_or_else(invalid)?;
            let mut target = value.as_str();
            if op == "revise" {
                let (old, new) = value
                    .strip_prefix("замени ")
                    .and_then(|x| x.split_once(" на "))
                    .ok_or_else(invalid)?;
                let old = devices::room(old).ok_or_else(invalid)?;
                let found: Vec<_> = steps
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| v["params"]["room"] == old)
                    .map(|(i, _)| i)
                    .collect();
                let [i] = found.as_slice() else {
                    return Err(conflict());
                };
                pos = *i;
                target = new;
            }
            if pos >= steps.len() {
                return Err(invalid());
            }
            match op {
                "drop" if steps.len() > 1 => {
                    steps.remove(pos);
                }
                "only" if !matches!(s(&steps[pos]["kind"]), "remind" | "notify") => {
                    *steps = vec![steps[pos].clone()];
                }
                "replace" | "revise" if steps[pos]["kind"] == "vacuum" => {
                    steps[pos]["params"]["room"] =
                        json!(devices::room(target).ok_or_else(invalid)?);
                }
                _ => return Err(invalid()),
            }
        }
    }
    payload["_history"] = json!(history);
    save(db, u, &payload, Some(&row), tz)
}
fn plan_card(p: &Value, steps: &[Value], tz: Tz) -> Value {
    let mut lines = vec![];
    let mut actions = vec![];
    let status = s(&p["status"]);
    let managed = p["source"] == "workspace";
    let active = managed && !matches!(status, "done" | "cancelled");
    let ver = hex(&sha256(json!([p, steps]).to_string().as_bytes()));
    for (i, step) in steps.iter().enumerate() {
        let sid = int(&step["id"]);
        let state = s(&step["status"]);
        let name = match state {
            "pending" => "ожидает",
            "waiting" => "проверяю",
            "running" => "отправляю",
            "done" => "готово",
            "cancelled" => "пропущено",
            "unknown" => "нужно проверить",
            "failed" => "ошибка",
            _ => state,
        };
        lines.push(format!("{}. {} — {name}", i + 1, describe(step)));
        if active && state == "pending" {
            if step["kind"] == "vacuum" {
                actions.push(control(
                    "room",
                    &format!("Заменить комнату · шаг {}", i + 1),
                    sid,
                    "Новая комната",
                    true,
                ));
            }
            actions.push(control(
                "skip",
                &format!("Пропустить шаг {}", i + 1),
                sid,
                "",
                true,
            ));
        }
        if active && matches!(state, "failed" | "unknown") {
            actions.push(control(
                "resolve",
                &format!("Шаг {} уже выполнен", i + 1),
                sid,
                "",
                true,
            ));
            actions.push(control(
                "retry",
                &format!("Повторить шаг {}", i + 1),
                sid,
                "",
                true,
            ));
        }
    }
    if active {
        if status == "planned" {
            actions.push(control(
                "move",
                "Перенести начало",
                0,
                "Новые дата и время",
                true,
            ));
        }
        if status == "paused" {
            actions.push(control("unpause", "Возобновить", 0, "", false));
        } else if matches!(status, "running" | "planned") {
            actions.push(control("pause", "Пауза следующих шагов", 0, "", false));
        }
        actions.push(control("cancel", "Отменить оставшиеся шаги", 0, "", true));
    }
    if managed {
        actions.push(control(
            "template",
            "Сохранить как шаблон",
            0,
            "Название общего шаблона",
            true,
        ));
    }
    let status = match status {
        "planned" => "Запланировано",
        "running" => "Выполняется",
        "paused" => "Пауза",
        "failed" => "Требует внимания",
        "done" => "Готово",
        "cancelled" => "Отменено",
        _ => status,
    };
    json!({"kind":"plan","id":p["id"],"rev":&ver[..24],"label":p["label"],"status":status,"summary":format!("{} · {tz}",local::stamp(p["due"].as_f64().unwrap_or_default(),tz)),"lines":lines,"actions":actions})
}
fn steps(db: &Connection, id: i64) -> Result<Vec<Value>> {
    rows(
        db,
        "SELECT * FROM plan_steps WHERE plan_id=? ORDER BY ord,id",
        [id],
    )
}
fn update(db: &Connection, u: &User, d: &Value, tz: Tz) -> Reply<Value> {
    if !u.shared {
        return Err(conflict());
    }
    let (op, id, sid) = (s(&d["action"]), int(&d["id"]), int(&d["step"]));
    let plan = rows(
        db,
        &format!("SELECT * FROM plans WHERE {HOUSE} AND id=?3"),
        params![u.home, u.shared, id],
    )?
    .pop()
    .ok_or_else(conflict)?;
    let items = steps(db, id)?;
    let card = plan_card(&plan, &items, tz);
    if d["rev"] != card["rev"]
        || !card["actions"].as_array().is_some_and(|a| {
            a.iter()
                .any(|x| x["action"] == op && int(&x["step"]) == sid)
        })
    {
        return Err(conflict());
    }
    let status = match op {
        "template" => {
            let mut clean = vec![];
            for item in &items {
                if item["status"] != "cancelled" {
                    clean.push(step(s(&item["kind"]), parse(&item["params"])?));
                }
            }
            if clean.is_empty() {
                return Err(conflict());
            }
            db.execute(
                "INSERT INTO task_templates(home,name,payload) VALUES(?,?,?)",
                params![u.home, bounded(&d["value"], 120)?, json!(clean).to_string()],
            )?;
            return Ok(json!({"ok":true}));
        }
        "pause" => "paused",
        "unpause" => {
            if plan["due"].as_f64().unwrap_or_default() > now() {
                "planned"
            } else {
                "running"
            }
        }
        "move" => {
            db.execute(
                "UPDATE plans SET due=? WHERE id=?",
                params![due(bounded(&d["value"], 150)?, tz)?.max(now()), id],
            )?;
            "planned"
        }
        "cancel" => {
            db.execute(
                "UPDATE plan_steps SET status='cancelled' WHERE plan_id=? AND status='pending'",
                [id],
            )?;
            "cancelled"
        }
        "room" => {
            let room = devices::room(&local::normal(s(&d["value"]))).ok_or_else(invalid)?;
            db.execute("UPDATE plan_steps SET params=json_set(params,'$.room',?) WHERE id=? AND status='pending'",params![room,sid])?;
            s(&plan["status"])
        }
        "skip" => {
            db.execute(
                "UPDATE plan_steps SET status='cancelled',finished=? WHERE id=?",
                params![now(), sid],
            )?;
            s(&plan["status"])
        }
        "resolve" | "retry" => {
            db.execute(
                "UPDATE plan_steps SET status=?,started=NULL,finished=?,result=NULL WHERE id=?",
                params![
                    if op == "retry" { "pending" } else { "done" },
                    (op == "resolve").then(now),
                    sid
                ],
            )?;
            db.execute("DELETE FROM task_marks WHERE step=?", [sid])?;
            "running"
        }
        _ => return Err(invalid()),
    };
    db.execute(
        "UPDATE plans SET status=?,updated=? WHERE id=?",
        params![status, now(), id],
    )?;
    Ok(json!({"ok":true}))
}
pub fn api(db: &Connection, u: &User, d: &Value, tz: Tz) -> Reply<Value> {
    db.execute("DELETE FROM task_drafts WHERE expires<?", [now()])?;
    let id = int(&d["id"]);
    match d["action"].as_str().unwrap_or("list") {
        "preview" => save(db, u, &preview(bounded(&d["text"], 1000)?, tz)?, None, tz),
        "list" => {
            let mut cards = vec![];
            for draft in rows(
                db,
                "SELECT id,nonce,payload FROM task_drafts WHERE owner=? AND home=? AND plan IS NULL ORDER BY id DESC",
                [&u.owner, &u.home],
            )? {
                cards.push(draft_card(
                    int(&draft["id"]),
                    s(&draft["nonce"]),
                    &parse(&draft["payload"])?,
                    tz,
                )?);
            }
            let mut finished = 0;
            for plan in rows(
                db,
                &format!(
                    "SELECT * FROM plans WHERE {HOUSE} AND (status NOT IN ('done','cancelled') OR source='workspace') ORDER BY status IN ('done','cancelled'),id DESC"
                ),
                params![u.home, u.shared],
            )? {
                if matches!(s(&plan["status"]), "done" | "cancelled") {
                    finished += 1;
                    if finished > 10 {
                        break;
                    }
                }
                cards.push(plan_card(&plan, &steps(db, int(&plan["id"]))?, tz));
            }
            Ok(
                json!({"ok":true,"cards":cards,"templates":rows(db,"SELECT id,name FROM task_templates WHERE home=? ORDER BY id DESC",[&u.home])?}),
            )
        }
        "use" | "delete_template" => {
            let tpl = rows(
                db,
                "SELECT * FROM task_templates WHERE id=? AND home=?",
                params![id, u.home],
            )?
            .pop()
            .ok_or_else(conflict)?;
            if d["action"] == "delete_template" {
                db.execute("DELETE FROM task_templates WHERE id=?", [id])?;
                return Ok(json!({"ok":true}));
            }
            let mut steps = parse(&tpl["payload"])?;
            let items = steps.as_array_mut().ok_or_else(invalid)?;
            if d["skip_shopping"] == true {
                items.retain(|s| s["kind"] != "shopping");
            }
            if items.is_empty() {
                return Err(invalid());
            }
            save(
                db,
                u,
                &json!({"label":tpl["name"],"steps":steps,"due":0,"deadline":0,"timing":"start"}),
                None,
                tz,
            )
        }
        _ if d["kind"] == "draft" => draft_action(db, u, d, tz),
        _ => update(db, u, d, tz),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_draft_atomic_confirmation() -> Reply<()> {
        let db = Connection::open_in_memory()?;
        db.execute_batch(schema::CREATE)?;
        let tz = chrono_tz::Europe::Moscow;
        let u = User {
            home: "test".into(),
            owner: "acc:a".into(),
            shared: true,
            role: "user".into(),
            session: "x".into(),
        };
        let c = api(
            &db,
            &u,
            &json!({"action":"preview","text":"Добавь в покупки молоко и хлеб, потом убери кухню и спальню"}),
            tz,
        )?;
        let card = &c["card"];
        assert_eq!(card["lines"].as_array().unwrap().len(), 4);
        assert_eq!(
            api(
                &db,
                &User {
                    owner: "acc:b".into(),
                    ..u.clone()
                },
                &json!({}),
                tz
            )?["cards"],
            json!([])
        );
        let commit = json!({"action":"confirm","kind":"draft","id":card["id"],"rev":card["rev"]});
        let first = api(&db, &u, &commit, tz)?;
        assert_eq!(first, api(&db, &u, &commit, tz)?);
        assert_eq!(rows(&db, "SELECT id FROM items", [])?.len(), 2);
        let steps = steps(&db, int(&first["plan"]))?;
        assert_eq!(parse(&steps[3]["deps"])?, json!([steps[2]["id"]]));
        assert!(preview("не убирай кухню", tz).is_err());
        Ok(())
    }
}
