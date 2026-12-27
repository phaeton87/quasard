//! Index local memory outside the SQLite write transaction. Recheck the source
//! row and the requesting session before committing a vector.
use super::*;
use panel::User;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashSet;
use workspace::{HOUSE, bounded, short};
fn words(s: &str) -> HashSet<String> {
    local::normal(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| {
            w.chars().count() >= 2
                && !matches!(
                    *w,
                    "что"
                        | "где"
                        | "как"
                        | "уже"
                        | "про"
                        | "или"
                        | "из"
                        | "на"
                        | "это"
                        | "для"
                        | "ты"
                        | "мне"
                        | "мы"
                        | "мой"
                )
        })
        .map(|w| {
            let word = [
                "иями", "ого", "ому", "ами", "ах", "ях", "ов", "ой", "ей", "ая", "ое", "ые", "ый",
                "ий", "ые", "а", "е", "и", "ы", "у", "ю", "я",
            ]
            .iter()
            .find_map(|suffix| w.strip_suffix(suffix).filter(|s| s.chars().count() > 3))
            .unwrap_or(w);
            word.to_owned()
        })
        .collect()
}
fn similarity(a: &[f32], v: &[u8]) -> Option<f64> {
    if v.len() != a.len() * 4 || a.is_empty() {
        return None;
    }
    let (mut norm1, mut norm2, mut dot) = (0., 0., 0.);
    for (l, r) in a.iter().zip(v.as_chunks::<4>().0) {
        let (x, y) = (f64::from(*l), f64::from(f32::from_le_bytes(*r)));
        dot += x * y;
        norm1 += x * x;
        norm2 += y * y;
    }
    let cos = dot / (norm1 * norm2).sqrt();
    cos.is_finite().then_some(cos.clamp(-1., 1.))
}
async fn embed(app: &Bridge, texts: &[String], search: bool) -> Result<Vec<Vec<f32>>> {
    let cfg = &app.cfg["memory"];
    ensure!(cfg["enabled"] == true, "index disabled");
    let limit = if search {
        0.18
    } else {
        cfg["embed_timeout"].as_f64().unwrap_or(10.).clamp(0.1, 60.)
    };
    let url = format!("{}/api/embed", s(&cfg["embed_url"]).trim_end_matches('/'));
    let res: Value = app
        .web
        .post(url)
        .json(&json!({"model":cfg["embed_model"],"input":texts}))
        .timeout(Duration::from_secs_f64(limit))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let vectors: Vec<Vec<f32>> = serde_json::from_value(res["embeddings"].clone())?;
    ensure!(
        vectors.len() == texts.len()
            && vectors
                .iter()
                .all(|v| !v.is_empty() && v.len() <= 32768 && v.iter().all(|x| x.is_finite())),
        "invalid embedding"
    );
    Ok(vectors)
}
pub fn search(
    db: &Connection,
    user: &User,
    query: &str,
    model: &str,
    vector: Option<&[f32]>,
) -> Result<Vec<Value>> {
    let terms = words(query);
    let mut hit = Vec::new();
    let rows = db::rows(
        db,
        &format!(
            "SELECT id,kind,title,body,created FROM memory WHERE {HOUSE} AND status='active' ORDER BY created DESC,id DESC"
        ),
        params![user.home, user.shared],
    )?;
    let mut stmt = db.prepare("SELECT vec FROM memory_vec WHERE id=? AND model=? AND dim=?")?;
    for mut r in rows {
        let doc = format!("{} {}", s(&r["title"]), s(&r["body"]));
        let tokens = words(&doc);
        let mut score = if doc.to_lowercase().contains(&query.to_lowercase()) {
            1.
        } else {
            terms.intersection(&tokens).count() as f64 / terms.len().max(1) as f64
        };
        let mut method = "lexical";
        if let Some(vec) = vector
            && let Some(blob) = stmt
                .query_row(params![int(&r["id"]), model, vec.len()], |row| {
                    row.get::<_, Vec<u8>>(0)
                })
                .optional()?
            && let Some(cos) = similarity(vec, &blob)
            && cos >= if score >= 0.55 { 0.55 } else { 0.65 }
        {
            method = "semantic";
            score = score.max(0.8 * cos + 0.2 * score);
        }
        if method == "semantic" || score >= 0.55 {
            r["score"] = json!((score * 100.).round() / 100.);
            r["method"] = json!(method);
            r["body"] = json!(short(s(&r["body"]), 500));
            hit.push(r);
        }
    }
    hit.sort_by(|a, b| {
        b["score"]
            .as_f64()
            .partial_cmp(&a["score"].as_f64())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    hit.truncate(10);
    Ok(hit)
}
async fn index(app: &App, user: User, all: bool) -> Reply<Value> {
    let model = s(&app.cfg["memory"]["embed_model"]).to_owned();
    let (who, name) = (user.clone(), model.clone());
    let data=app.db.run(move|db|{
        who.require(db)?;
        let q=format!("SELECT id,device,title,body,updated FROM memory WHERE {HOUSE} AND status='active' AND (?3 OR NOT EXISTS(SELECT 1 FROM memory_vec v WHERE v.id=memory.id AND model=?4)) ORDER BY updated DESC LIMIT ?5");
        Ok(db::rows(db,&q,params![who.home,who.shared,all,name,if all{-1}else{32}])?)
    }).await?;
    let mut indexed = 0;
    for batch in data.chunks(32) {
        let input: Vec<_> = batch
            .iter()
            .map(|row| {
                format!("{}. {}", s(&row["title"]), s(&row["body"]))
                    .trim()
                    .to_string()
            })
            .collect();
        let Ok(vectors) = embed(app, &input, false).await else {
            break;
        };
        let (batch, name, owner) = (batch.to_vec(), model.clone(), user.clone());
        indexed+=app.db.run(move|db|{
            let tx=db.transaction()?;
            owner.require(&tx)?;
            let mut n=0;
            for (r,vec) in batch.iter().zip(vectors){
                let blob:Vec<_>=vec.iter().flat_map(|v|v.to_le_bytes()).collect();
                n+=tx.execute("INSERT OR REPLACE INTO memory_vec(id,model,dim,vec) SELECT id,?,?,? FROM memory WHERE id=? AND device=? AND updated=? AND title=? AND body=? AND status='active'",params![name,vec.len(),blob,int(&r["id"]),s(&r["device"]),r["updated"].as_f64(),s(&r["title"]),s(&r["body"])])?;
            }
            tx.commit()?;Ok(n)
        }).await?;
    }
    app.db.run(move|db|{
        user.require(db)?;
        let (total,vectors):(i64,i64)=db.query_row(&format!("SELECT count(*),count(v.id) FROM memory m LEFT JOIN memory_vec v ON v.id=m.id AND v.model=?3 WHERE {HOUSE} AND m.status='active'"),params![user.home,user.shared,model],|r|Ok((r.get(0)?,r.get(1)?)))?;
        Ok(json!({"indexed":indexed,"rows":total,"vec_count":vectors,"mismatch":total-vectors}))
    }).await
}
pub async fn api(app: App, user: User, d: Value) -> Reply {
    match s(&d["action"]) {
        "search" => {
            let query = bounded(&d["query"], 300)?.to_owned();
            let model = s(&app.cfg["memory"]["embed_model"]).to_owned();
            let v = embed(&app, std::slice::from_ref(&query), true)
                .await
                .ok()
                .and_then(|mut a| a.pop());
            let results = app
                .db
                .run(move |db| {
                    user.require(db)?;
                    Ok(search(db, &user, &query, &model, v.as_deref())?)
                })
                .await?;
            Ok(response(json!({"ok":true,"results":results})))
        }
        "rebuild" => Ok(response(
            json!({"ok":true,"report":index(&app,user,true).await?}),
        )),
        _ => {
            let changed = matches!(s(&d["action"]), "add" | "update");
            let owner = user.clone();
            let result = app
                .db
                .run(move |db| {
                    let tx = db.transaction()?;
                    owner.require(&tx)?;
                    let result = workspace::memory(&tx, &owner, &d)?;
                    tx.commit()?;
                    Ok(result)
                })
                .await?;
            if changed && app.cfg["memory"]["enabled"] == true {
                tokio::spawn(async move {
                    let _ = index(&app, user, false).await;
                });
            }
            Ok(response(result))
        }
    }
}
#[test]
fn filter_before_ranking() -> Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(schema::CREATE)?;
    let u = User {
        owner: "acc:me".into(),
        home: "one".into(),
        role: "user".into(),
        shared: false,
        session: "test".into(),
    };
    for device in ["one", "two"] {
        db.execute("INSERT INTO memory(device,kind,title,created,updated) VALUES(?,'fact','Дата поездки',0,0)",[device])?;
    }
    let hits = search(&db, &u, "поездка", "model", None)?;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0]["id"], 1);
    assert!(similarity(&[1., 1.], &[0; 8]).is_none());
    assert!(similarity(&[1., 1.], &[0; 3]).is_none());
    Ok(())
}
