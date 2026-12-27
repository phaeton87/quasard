//! Private topics, history, saved decisions and delivery receipts.
use super::*;
use db::rows;
use panel::{User, conflict, invalid};
use rusqlite::{Connection, params};
use workspace::{bounded, short};
pub fn topic(db: &Connection, u: &User, id: i64) -> Reply<Value> {
    rows(
        db,
        "SELECT id,title,archived,pinned,rev FROM chat_topics WHERE owner=? AND id=?",
        params![u.owner, id],
    )?
    .pop()
    .ok_or_else(|| reject(404, "Тема не найдена"))
}
fn message(db: &Connection, u: &User, tid: i64, mid: i64) -> Reply<String> {
    let missing = || reject(404, "Нет такого сообщения");
    if tid != 0 {
        topic(db, u, tid)?;
        return db
            .query_row(
                "SELECT content FROM chat_messages WHERE topic=? AND id=?",
                [tid, mid],
                |r| r.get(0),
            )
            .map_err(|_| missing());
    }
    if u.private(db)? {
        return Err(conflict());
    }
    db.query_row(
        "SELECT content FROM history WHERE device=? AND id=?",
        params![u.owner, mid],
        |r| r.get(0),
    )
    .map_err(|_| missing())
}
fn sources(db: &Connection, u: &User, tid: i64, mid: i64) -> Result<Vec<Value>> {
    rows(
        db,
        "SELECT d.id,d.text AS title,d.topic,d.message,d.created FROM decision_links l JOIN chat_decisions d ON d.id=l.decision WHERE l.owner=?1 AND d.owner=?1 AND l.topic=?2 AND l.answer=?3 AND d.current=1",
        params![u.owner, tid, mid],
    )
}
pub fn receipt(db: &Connection, u: &User, rid: &str, stamp: Option<&str>) -> Reply<Option<Value>> {
    let Some(r) = rows(
        db,
        "SELECT * FROM chat_receipts WHERE owner=? AND rid=?",
        [&u.owner, rid],
    )?
    .pop() else {
        return Ok(None);
    };
    let (tid, mid) = (int(&r["topic"]), int(&r["answer"]));
    if stamp.is_some_and(|expected| r["stamp"] != expected) || mid == 0 {
        return Err(conflict());
    }
    Ok(Some(
        json!({"ok":true,"answer":message(db,u,tid,mid)?,"message_id":mid,"sources":sources(db,u,tid,mid)?,
        "source":r["source"].as_str().unwrap_or("Колонка"),"reasoning_effort":r["effort"],"spoken":true,"replayed":true}),
    ))
}
pub fn history(db: &Connection, u: &User, tid: i64, before: i64, n: i64) -> Reply<Vec<Value>> {
    let until = if before == 0 { i64::MAX } else { before };
    let mut data = if tid != 0 {
        topic(db, u, tid)?;
        rows(
            db,
            "SELECT id,role,content,created,source,effort AS reasoning_effort,rid FROM chat_messages WHERE topic=? AND id<? ORDER BY id DESC LIMIT ?",
            [tid, until, n],
        )?
    } else if u.private(db)? {
        vec![]
    } else {
        rows(
            db,
            "SELECT h.id,h.role,h.content,h.created,r.source,r.effort AS reasoning_effort,r.rid FROM history h LEFT JOIN chat_receipts r ON r.owner=h.device AND r.topic=0 AND r.answer=h.id WHERE h.device=? AND h.id<? ORDER BY h.id DESC LIMIT ?",
            params![u.owner, until, n],
        )?
    };
    data.reverse();
    Ok(data)
}
pub fn save(db: &Connection, u: &User, d: &Value, answer: &str, source: &str) -> Reply<i64> {
    let tid = int(&d["topic"]);
    let rid = s(&d["request_id"]);
    let effort = d["reasoning_effort"].as_str();
    let t = now();
    if tid == 0 {
        for (role, text) in [("user", s(&d["text"])), ("assistant", answer)] {
            db.execute(
                "INSERT INTO history(device,role,content,created) VALUES(?,?,?,?)",
                params![u.owner, role, text, t],
            )?;
        }
    } else {
        if topic(db, u, tid)?["archived"] == 1 {
            return Err(conflict());
        }
        db.execute(
            "INSERT INTO chat_messages(topic,role,content,created) VALUES(?,'user',?,?)",
            params![tid, s(&d["text"]), t],
        )?;
        db.execute("INSERT INTO chat_messages(topic,role,content,created,source,effort,rid) VALUES(?,'assistant',?,?,?,?,?)",params![tid,answer,t,source,effort,rid])?;
        db.execute(
            "UPDATE chat_topics SET updated=?,rev=rev+1 WHERE id=?",
            params![t, tid],
        )?;
    }
    let mid = db.last_insert_rowid();
    if !rid.is_empty() {
        db.execute(
            "UPDATE chat_receipts SET answer=?,source=?,effort=? WHERE owner=? AND rid=?",
            params![mid, source, effort, u.owner, rid],
        )?;
    }
    if tid == 0 {
        db::put(db, &u.owner, "last_answer", &json!(answer))?;
    }
    Ok(mid)
}
pub fn action(db: &Connection, u: &User, d: &Value) -> Reply<Value> {
    let mut tid = int(&d["topic"]);
    let id = int(&d["id"]);
    let owner = &u.owner;
    let op = d["action"].as_str().unwrap_or("list");
    match op {
        "list" => {}
        "page" => {
            let anchor = int(&d["anchor"]);
            let before = if anchor != 0 {
                message(db, u, tid, anchor)?;
                anchor.saturating_add(1)
            } else {
                int(&d["before"])
            };
            let mut list = history(db, u, tid, before, 33)?;
            let more = list.len() > 32;
            if more {
                list.remove(0);
            }
            for r in &mut list {
                if r["role"] == "assistant" {
                    r["sources"] = json!(sources(db, u, tid, int(&r["id"]))?);
                }
            }
            return Ok(json!({"ok":true,"messages":list,"more":more}));
        }
        "create" => {
            if u.private(db)? {
                return Err(conflict());
            }
            db.execute(
                "INSERT INTO chat_topics(owner,title,updated) VALUES(?,?,?)",
                params![owner, bounded(&d["title"], 120)?, now()],
            )?;
            tid = db.last_insert_rowid();
        }
        "rename" | "archive" | "pin" | "delete" => {
            let current = topic(db, u, tid)?;
            if int(&d["rev"]) != int(&current["rev"]) {
                return Err(conflict());
            }
            if op == "delete" {
                db.execute("DELETE FROM chat_messages WHERE topic=?", [tid])?;
                db.execute(
                    "DELETE FROM chat_receipts WHERE topic=? AND owner=?",
                    params![tid, owner],
                )?;
                db.execute(
                    "UPDATE chat_decisions SET topic=NULL,message=NULL WHERE topic=? AND owner=?",
                    params![tid, owner],
                )?;
                db.execute("DELETE FROM chat_topics WHERE id=?", [tid])?;
                tid = 0;
            } else if op == "rename" {
                db.execute(
                    "UPDATE chat_topics SET title=?,rev=rev+1 WHERE id=?",
                    params![bounded(&d["title"], 120)?, tid],
                )?;
            } else {
                let k = if op == "pin" { "pinned" } else { "archived" };
                db.execute(
                    &format!("UPDATE chat_topics SET {k}=1-{k},rev=rev+1 WHERE id=?"),
                    [tid],
                )?;
            }
        }
        "remember" | "revise" | "versions" | "forget" | "note" | "share" => {
            let mut mid = int(&d["message"]);
            if matches!(op, "revise" | "versions" | "forget") {
                let prev = rows(
                    db,
                    "SELECT topic,message FROM chat_decisions WHERE owner=? AND id=? AND current=1",
                    params![owner, id],
                )?
                .pop()
                .ok_or_else(conflict)?;
                tid = int(&prev["topic"]);
                mid = int(&prev["message"]);
                if op != "revise" {
                    let chain=rows(db,"WITH RECURSIVE chain(id,replaces,text,created) AS (
                        SELECT id,replaces,text,created FROM chat_decisions WHERE owner=?1 AND id=?2 UNION
                        SELECT d.id,d.replaces,d.text,d.created FROM chat_decisions d JOIN chain ON d.id=chain.replaces WHERE d.owner=?1)
                        SELECT * FROM chain ORDER BY id DESC",params![owner,id])?;
                    if op == "versions" {
                        return Ok(json!({"ok":true,"versions":chain}));
                    }
                    for r in chain {
                        db.execute(
                            "DELETE FROM chat_decisions WHERE owner=? AND id=?",
                            params![owner, int(&r["id"])],
                        )?;
                    }
                    return Ok(json!({"ok":true}));
                }
                db.execute("UPDATE chat_decisions SET current=0 WHERE id=?", [id])?;
            } else if mid != 0 {
                message(db, u, tid, mid)?;
            } else if tid != 0 {
                topic(db, u, tid)?;
            }
            let text = bounded(&d["text"], if op == "note" { 4000 } else { 1000 })?;
            if matches!(op, "note" | "share") && d["confirm"] != true {
                return Err(conflict());
            }
            match op{
                "note"=>db.execute("INSERT INTO items(device,kind,title,value,created) VALUES(?,'note',?,?,?)",params![u.home,short(text,80),text,now()])?,
                "share"=>db.execute("INSERT INTO memory(device,kind,title,body,source,created,updated) VALUES(?1,'decision',?2,?3,'panel',?4,?4)",params![u.home,short(text,200),text,now()])?,
                _=>db.execute("INSERT INTO chat_decisions(owner,topic,message,text,created,replaces) VALUES(?,?,?,?,?,?)",params![owner,tid,mid,text,now(),(op=="revise").then_some(id)])?
            };
            return Ok(json!({"ok":true,"id":db.last_insert_rowid()}));
        }
        "search" => {
            let text = bounded(&d["query"], 300)?.to_lowercase();
            let mut found = rows(
                db,
                "SELECT d.id,d.topic,d.message,d.text AS title,d.text AS body,d.created,'decision' AS kind FROM chat_decisions d WHERE owner=? AND current=1 ORDER BY id DESC",
                [owner],
            )?;
            found.extend(rows(db,"SELECT m.id AS message,t.id AS topic,t.title,m.content AS body,m.created,'message' AS kind FROM chat_topics t JOIN chat_messages m ON t.id=m.topic WHERE t.owner=? ORDER BY m.id DESC",[owner])?);
            found.extend(rows(db,&format!("SELECT title,body,created,'memory' AS kind FROM memory WHERE {} AND status='active' ORDER BY id DESC",workspace::HOUSE),params![u.home,u.shared])?);
            found.retain(|r| {
                ["title", "body"]
                    .iter()
                    .any(|k| s(&r[*k]).to_lowercase().contains(&text))
            });
            found.truncate(40);
            for r in &mut found {
                r["body"] = json!(short(s(&r["body"]), 500));
            }
            return Ok(json!({"ok":true,"results":found}));
        }
        _ => return Err(invalid()),
    }
    Ok(json!({"ok":true,"topic":tid,"private":u.private(db)?,
        "topics":rows(db,"SELECT id,title,rev,pinned,archived,updated FROM chat_topics WHERE owner=? ORDER BY pinned DESC,updated DESC,id DESC",[owner])?,
        "decisions":rows(db,"SELECT id,topic,message,text,created FROM chat_decisions WHERE owner=? AND current=1 ORDER BY id DESC LIMIT 100",[owner])?}))
}
