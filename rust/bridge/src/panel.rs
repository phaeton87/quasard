use super::*;
use axum::http::HeaderValue;
use db::{put, rows, setting};
use rusqlite::{Connection, OptionalExtension, params};
use transport::Peer;

const TTL: i64 = 30 * 86400;
#[derive(Clone)]
pub struct User {
    pub owner: String,
    pub role: String,
    pub home: String,
    pub shared: bool,
    pub session: String,
}
impl User {
    pub fn require(&self, db: &Connection) -> Reply<()> {
        if !db::authorized(db, &self.owner, &self.session)? {
            return Err(expired());
        }
        Ok(())
    }
    pub fn private(&self, db: &Connection) -> Result<bool> {
        private(db, &self.owner, &self.home)
    }
}
pub fn private(db: &Connection, owner: &str, home: &str) -> Result<bool> {
    if let Some(b) = setting(db, owner, "chat_private")?.as_bool() {
        return Ok(b);
    }
    Ok(setting(db, owner, "private")? == true || setting(db, home, "private")? == true)
}
fn expired() -> Failure {
    reject(401, "Нужен логин и пароль.")
}
pub fn invalid() -> Failure {
    reject(422, "Проверь данные запроса")
}
pub fn conflict() -> Failure {
    reject(409, "Данные изменились. Обнови страницу.")
}
fn cookie(reply: &mut Response, session: &str, secure: bool) -> Reply<()> {
    let life = if session.is_empty() { 0 } else { TTL };
    let extra = if secure { "; Secure" } else { "" };
    reply.headers_mut().insert("set-cookie",HeaderValue::from_str(&format!("assistant_session={session}; Path=/assistant; Max-Age={life}; HttpOnly; SameSite=Lax{extra}"))?);
    Ok(())
}
fn origin(header_map: &HeaderMap) -> Reply<()> {
    let raw = header(header_map, "origin");
    if !raw.is_empty() {
        let host = raw
            .strip_prefix("https://")
            .or_else(|| raw.strip_prefix("http://"))
            .unwrap_or("");
        if host.is_empty() || !host.eq_ignore_ascii_case(header(header_map, "host")) {
            return Err(reject(403, "Запрос с другого сайта"));
        }
    }
    Ok(())
}
async fn asset(root: &Path, path: &str) -> Reply {
    let dir = root.join("alice_server");
    let dir = dir.join("static");
    let missing = || reject(404, "Нет такого файла");
    if let Some(name) = path.strip_prefix("/static/") {
        if name.contains('/') || name.contains('\\') || name.starts_with('.') {
            return Err(missing());
        }
        let path = tokio::fs::canonicalize(dir.join(name))
            .await
            .map_err(|_| missing())?;
        if !path.starts_with(&dir) {
            return Err(missing());
        }
        let mime = match path.extension().and_then(|v| v.to_str()).unwrap_or("") {
            "css" => "text/css",
            "js" | "mjs" => "text/javascript",
            "svg" => "image/svg+xml",
            "webp" => "image/webp",
            "png" => "image/png",
            "woff2" => "font/woff2",
            _ => "application/octet-stream",
        };
        let bytes = tokio::fs::read(path).await.map_err(|_| missing())?;
        return Ok((
            [
                ("cache-control", "public, max-age=600, must-revalidate"),
                ("x-content-type-options", "nosniff"),
                ("content-type", mime),
            ],
            bytes,
        )
            .into_response());
    }
    let html = tokio::fs::read_to_string(root.join("alice_server/assistant_panel.html")).await?;
    let js = tokio::fs::read_to_string(dir.join("panel_app.js")).await?;
    let version = js
        .split_once("const PANEL_VERSION = \"")
        .and_then(|(_, v)| v.split_once('"'))
        .map(|(v, _)| v)
        .context("panel version")?;
    let html = regex::Regex::new(r"panel_app\.js\?v=[\d.]+")?
        .replace_all(&html, format!("panel_app.js?v={version}"))
        .into_owned();
    Ok(([("cache-control","no-store"),("x-content-type-options","nosniff"),("referrer-policy","no-referrer"),
         ("content-security-policy","default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline' 'unsafe-eval'; frame-ancestors 'none'")],axum::response::Html(html)).into_response())
}
fn client(peer: Peer, h: &HeaderMap) -> String {
    if peer.addr.ip().is_loopback()
        && let Ok(ip) = header(h, "x-real-ip").parse::<std::net::IpAddr>()
    {
        return ip.to_string();
    }
    peer.addr.ip().to_string()
}
pub fn limit(app: &Bridge, ip: &str, when: f64) -> Reply<()> {
    let mut attempts = app.login.lock().unwrap();
    attempts.retain(|_, times| {
        times.retain(|t| *t > when - 300.);
        !times.is_empty()
    });
    let times = attempts.entry(ip.to_owned()).or_default();
    if times.len() >= if ip.starts_with("recovery-") { 5 } else { 10 } {
        return Err(reject(429, "Слишком много попыток. Подожди пять минут."));
    }
    times.push(when);
    Ok(())
}
async fn login(app: &App, ip: String, data: Value, secure: bool) -> Reply {
    let when = now();
    limit(app, &ip, when)?;
    let user = s(&data["username"]).trim().to_lowercase();
    let (session,role)=app.db.run(move|db|{
        let (stored,role)=db.query_row("SELECT pass_hash,role FROM accounts WHERE username=?",[&user],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?))).optional()?.unwrap_or_default();
        let (salt,digest)=stored.split_once('$').unwrap_or(("00000000000000000000000000000000",""));
        let hash=hex(&db::pass_hash(s(&data["password"]),salt)?);
        if digest.len()!=hash.len()||!openssl::memcmp::eq(hash.as_bytes(),digest.as_bytes()){return Err(reject(401,"Неверный логин или пароль"));}
        let session=token(32)?;
        let tx=db.transaction()?;
        tx.execute("INSERT INTO panel_sessions VALUES (?,?)",params![session,when+TTL as f64])?;
        tx.execute("DELETE FROM panel_sessions WHERE expires<?",[when])?;
        tx.execute("DELETE FROM settings WHERE device='panel' AND name NOT IN (SELECT token FROM panel_sessions)",[])?;
        put(&tx,"panel",&session,&json!(format!("acc:{user}")))?;
        tx.commit()?;
        Ok((session,role))
    }).await?;
    if let Some(v) = app.login.lock().unwrap().get_mut(&ip) {
        v.retain(|t| *t != when);
    }
    let mut reply = response(json!({"ok":true,"role":role}));
    cookie(&mut reply, &session, secure)?;
    Ok(reply)
}
async fn identity(app: &App, h: &HeaderMap) -> Reply<User> {
    let session = header(h, "cookie")
        .split(';')
        .find_map(|x| x.trim().strip_prefix("assistant_session="))
        .filter(|v| !v.is_empty())
        .ok_or_else(expired)?
        .to_owned();
    let expected = header(h, "x-panel-session");
    if !expected.is_empty() && expected != hex(&sha256(session.as_bytes())) {
        return Err(expired());
    }
    let ids = app.peers.ids();
    app.db
        .run(move |db| {
            let owner = s(&setting(db, "panel", &session)?).to_owned();
            let name = owner.strip_prefix("acc:").ok_or_else(expired)?;
            if !db::authorized(db, &owner, &session)? {
                return Err(expired());
            }
            let role = db.query_row("SELECT role FROM accounts WHERE username=?", [name], |r| {
                r.get::<_, String>(0)
            })?;
            db.execute(
                "UPDATE panel_sessions SET expires=? WHERE token=? AND expires<?",
                params![now() + TTL as f64, session, now() + TTL as f64 / 2.],
            )?;
            let (home, shared) = db::household(db, &owner, ids)?;
            Ok(User {
                owner,
                role,
                home,
                shared,
                session,
            })
        })
        .await
}
pub fn revoke(db: &Connection, owner: &str, keep: &str) -> Result<()> {
    let encoded = json!(owner).to_string();
    db.execute("DELETE FROM panel_sessions WHERE token IN(SELECT name FROM settings WHERE device='panel' AND value=? AND name<>?)",[&encoded,keep])?;
    db.execute(
        "DELETE FROM settings WHERE device='panel' AND value=? AND name<>?",
        [&encoded, keep],
    )?;
    Ok(())
}
fn remove(db: &Connection, name: &str, user: &User) -> Reply<()> {
    let id = format!("acc:{name}");
    if user.owner == id {
        return Err(reject(422, "Нельзя удалить свою учётку"));
    }
    revoke(db, &id, "")?;
    if user.shared {
        for table in ["items", "memory", "plans", "jobs"] {
            db.execute(
                &format!("UPDATE {table} SET device=? WHERE device=?"),
                [&user.home, &id],
            )?;
        }
    }
    for q in [
        "DELETE FROM chat_messages WHERE topic IN (SELECT id FROM chat_topics WHERE owner=?)",
        "DELETE FROM memory_vec WHERE id IN (SELECT id FROM memory WHERE device=?)",
        "DELETE FROM task_marks WHERE plan IN (SELECT id FROM plans WHERE device=?)",
        "DELETE FROM plan_steps WHERE plan_id IN (SELECT id FROM plans WHERE device=?)",
        "DELETE FROM outbox WHERE job_id IN (SELECT id FROM jobs WHERE device=?)",
        "DELETE FROM task_templates WHERE home=?",
    ] {
        db.execute(q, [&id])?;
    }
    for table in [
        "chat_receipts",
        "chat_decisions",
        "decision_links",
        "chat_topics",
        "task_drafts",
    ] {
        db.execute(&format!("DELETE FROM {table} WHERE owner=?"), [&id])?;
    }
    for table in [
        "outbox", "memory", "plans", "items", "jobs", "settings", "history", "context", "events",
        "pet_log",
    ] {
        db.execute(&format!("DELETE FROM {table} WHERE device=?"), [&id])?;
    }
    db.execute("DELETE FROM recovery WHERE username=?", [name])?;
    db.execute("DELETE FROM accounts WHERE username=?", [name])?;
    Ok(())
}
pub fn password(d: &Value) -> Reply<String> {
    let p = s(&d["password"]);
    if !(6..=200).contains(&p.chars().count()) {
        return Err(reject(422, "Пароль от 6 до 200 символов"));
    }
    Ok(db::password(p)?)
}
fn accounts(db: &Connection, user: &User, method: &str, path: &str, d: &Value) -> Reply<Value> {
    let name = &user.owner[4..];
    match (method, path) {
        ("POST", "/logout") => {
            db.execute("DELETE FROM panel_sessions WHERE token=?", [&user.session])?;
            db.execute(
                "DELETE FROM settings WHERE device='panel' AND name=?",
                [&user.session],
            )?;
        }
        ("GET", "/profile") => {
            return rows(
                db,
                "SELECT username,role,email FROM accounts WHERE username=?",
                [name],
            )?
            .pop()
            .ok_or_else(expired);
        }
        ("POST", "/profile") => {
            let email = s(&d["email"]).trim().to_lowercase();
            if !email.is_empty()
                && (email.len() > 254
                    || !regex::Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$")?.is_match(&email))
            {
                return Err(invalid());
            }
            db.execute(
                "UPDATE accounts SET email=? WHERE username=?",
                [&email, name],
            )?;
            return Ok(json!({"ok":true,"email":email}));
        }
        ("POST", "/profile/password") => {
            db.execute(
                "UPDATE accounts SET pass_hash=? WHERE username=?",
                [&password(d)?, name],
            )?;
            db.execute("DELETE FROM recovery WHERE username=?", [name])?;
            revoke(db, &user.owner, &user.session)?;
        }
        (_, "/users") if user.role != "admin" => return Err(reject(403, "Только админ")),
        ("GET", "/users") => {
            return Ok(
                json!({"users":rows(db,"SELECT username,role FROM accounts ORDER BY username",[])?}),
            );
        }
        ("POST", "/users") => {
            let name = s(&d["username"]).trim().to_lowercase();
            if d["action"] == "remove" {
                remove(db, &name, user)?;
            } else {
                if !regex::Regex::new("^[a-z0-9_.-]{3,32}$")?.is_match(&name) {
                    return Err(invalid());
                }
                if db.execute(
                    "INSERT OR IGNORE INTO accounts VALUES(?,?,'user','',?)",
                    params![name, password(d)?, now()],
                )? != 1
                {
                    return Err(conflict());
                }
            }
        }
        _ => return Err(reject(405, "Недоступный метод")),
    }
    Ok(json!({"ok":true}))
}
pub async fn route(
    app: App,
    peer: Peer,
    method: &str,
    path: &str,
    h: &HeaderMap,
    raw: &[u8],
    params: Params,
) -> Reply {
    if method == "GET" && (matches!(path, "" | "/") || path.starts_with("/static/")) {
        return asset(&app.cfg.root, path).await;
    }
    if method != "GET" {
        origin(h)?;
    }
    let secure =
        peer.secure || peer.addr.ip().is_loopback() && header(h, "x-forwarded-proto") == "https";
    let parse = || -> Reply<Value> {
        if raw.is_empty() {
            return Ok(json!({}));
        }
        let v: Value = serde_json::from_slice(raw).map_err(|_| invalid())?;
        if !v.is_object() {
            return Err(invalid());
        }
        Ok(v)
    };
    let mut reply = if method == "POST" && path == "/login" {
        login(&app, client(peer, h), parse()?, secure).await?
    } else if let Some(code) = path.strip_prefix("/recover/") {
        recovery::handle(&app, method, client(peer, h), code, parse()?).await?
    } else if method == "POST" && path == "/pair" {
        return Err(reject(410, "Войди с логином и паролем"));
    } else {
        let user = identity(&app, h).await?;
        let d = parse()?;
        if method == "GET" && path == "/today" {
            return agenda::today(app, user).await;
        }
        if method == "POST" && path == "/memory" {
            return memory::api(app, user, d).await;
        }
        if method == "GET" && path == "/diag" {
            return devices::diagnostics(&app, user).await;
        }
        if method == "POST" && path == "/scenario/run" {
            return scenario::run(&app, user, s(&d["label"])).await;
        }
        if method == "POST" && path == "/ask" {
            return dialog::ask(app, user, d).await;
        }
        if method == "POST" && path == "/chat" && matches!(s(&d["action"]), "stop" | "resume") {
            return dialog::resume(app, user, d).await;
        }
        let key = (method.to_owned(), path.to_owned());
        let app2 = app.clone();
        let session = user.session.clone();
        let result = app
            .db
            .run(move |db| {
                let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                user.require(&tx)?;
                let (method, path) = (key.0.as_str(), key.1.as_str());
                let answer = match path {
                    "/profile" | "/profile/password" | "/users" | "/logout" => {
                        accounts(&tx, &user, method, path, &d)?
                    }
                    "/chat" if method == "POST" => chat::action(&tx, &user, &d)?,
                    _ => workspace::request(&app2, &tx, &user, method, path, &d, &params)?,
                };
                tx.commit()?;
                if method == "POST" {
                    app2.chats.invalidate(db);
                }
                Ok(answer)
            })
            .await?;
        let mut reply = response(result);
        if path == "/data" {
            cookie(&mut reply, &session, secure)?;
        }
        if path == "/logout" {
            cookie(&mut reply, "", secure)?;
        }
        reply
    };
    reply
        .headers_mut()
        .insert("cache-control", HeaderValue::from_static("no-store"));
    Ok(reply)
}
