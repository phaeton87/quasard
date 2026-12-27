use super::*;
use rusqlite::{Connection, OptionalExtension, params, types::ValueRef};
use std::os::unix::fs::PermissionsExt;
#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);
pub fn rows(db: &Connection, sql: &str, p: impl rusqlite::Params) -> Result<Vec<Value>> {
    let mut stmt = db.prepare(sql)?;
    let names: Vec<_> = stmt.column_names().into_iter().map(String::from).collect();
    let mut results = stmt.query(p)?;
    let mut out = Vec::new();
    while let Some(r) = results.next()? {
        let mut obj = json!({});
        for (i, key) in names.iter().enumerate() {
            obj[key] = match r.get_ref(i)? {
                ValueRef::Null => Value::Null,
                ValueRef::Real(t) => json!(t),
                ValueRef::Integer(n) => json!(n),
                ValueRef::Text(text) => json!(std::str::from_utf8(text)?),
                ValueRef::Blob(_) => anyhow::bail!("unexpected binary column"),
            };
        }
        out.push(obj);
    }
    Ok(out)
}
pub fn setting(db: &Connection, owner: &str, key: &str) -> Result<Value> {
    let raw = db
        .query_row(
            "SELECT value FROM settings WHERE device=?1 AND name=?2",
            [owner, key],
            |r| r.get::<_, String>(0),
        )
        .optional()?;
    Ok(raw
        .map(|s| serde_json::from_str(&s))
        .transpose()?
        .unwrap_or(Value::Null))
}
pub fn put(db: &Connection, owner: &str, key: &str, v: &Value) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO settings(device,name,value) VALUES(?,?,?)",
        params![owner, key, v.to_string()],
    )?;
    Ok(())
}
pub fn household(db: &Connection, who: &str, mut ids: Vec<String>) -> Result<(String, bool)> {
    if ids.is_empty() {
        if let Some(saved) = setting(db, "household", "station")?
            .as_str()
            .filter(|id| !id.is_empty())
        {
            ids.push(saved.to_owned());
        } else {
            let mut select = db.prepare(
                "SELECT DISTINCT device FROM jobs WHERE device NOT LIKE 'acc:%' LIMIT 2",
            )?;
            ids = select
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<_>>()?;
        }
    }
    if let [id] = ids.as_slice()
        && !id.is_empty()
        && id != "unknown"
        && !id.starts_with("acc:")
        && (who.starts_with("acc:") || who == id)
    {
        return Ok((id.clone(), true));
    }
    Ok((who.to_owned(), false))
}
pub fn pass_hash(password: &str, salt: &str) -> Result<Vec<u8>> {
    ensure!(
        salt.len() == 32 && salt.bytes().all(|b| b.is_ascii_hexdigit()),
        "invalid salt"
    );
    let salt = (0..32)
        .step_by(2)
        .map(|n| u8::from_str_radix(&salt[n..n + 2], 16))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut out = vec![0u8; 32];
    openssl::pkcs5::pbkdf2_hmac(
        password.as_bytes(),
        &salt,
        200_000,
        openssl::hash::MessageDigest::sha256(),
        &mut out,
    )?;
    Ok(out)
}
pub fn password(password: &str) -> Result<String> {
    let salt = hex(&random(16)?);
    Ok([salt.clone(), hex(&pass_hash(password, &salt)?)].join("$"))
}
pub fn authorized(db: &Connection, id: &str, session: &str) -> Result<bool> {
    Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM panel_sessions p JOIN settings s ON p.token=s.name JOIN accounts a ON 'acc:'||a.username=?1 WHERE s.device='panel' AND s.value=?2 AND p.token=?3 AND p.expires>=?4)",params![id,json!(id).to_string(),session,now()],|r|r.get(0))?)
}
impl Db {
    pub fn open(dir: &Path) -> Result<Self> {
        let file = dir.join("assistant.sqlite3");
        let mut db = Connection::open(&file)?;
        fs::set_permissions(file, fs::Permissions::from_mode(0o600))?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "foreign_keys", true)?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        tx.execute_batch(schema::CREATE)?;
        let count: i64 = tx.query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))?;
        if count == 0 {
            let path = dir.join("admin_password.txt");
            if !path.exists() {
                private_file(&path, format!("{}\n", token(18)?).as_bytes(), false)?;
            }
            let pw = fs::read_to_string(&path)?;
            ensure!(!pw.trim().is_empty(), "empty initial password");
            tx.execute("INSERT INTO accounts(username,pass_hash,role,email,created) VALUES('admin',?1,'admin','',?2)",params![password(pw.trim())?,now()])?;
        }
        tx.execute_batch(r#"
            UPDATE jobs SET status='notifying' WHERE kind='reminder' AND status='done'
             AND EXISTS(SELECT 1 FROM outbox o WHERE o.job_id=jobs.id AND o.status IN ('pending','sent'));
            INSERT INTO memory(device,kind,title,body,source,provenance,created,updated,meta)
            SELECT i.device,'fact',i.title,i.value,'explicit','explicit',i.created,i.created,json_object('migrated_from_item',i.id)
            FROM items i WHERE i.kind='fact' AND NOT EXISTS (SELECT 1 FROM memory m WHERE m.device=i.device AND m.title=i.title AND m.created=i.created);
            DELETE FROM items WHERE kind='fact';
        "#)?;
        scenario::recover(&tx)?;
        tx.commit()?;
        Ok(Self(Arc::new(Mutex::new(db))))
    }
    // Keep one connection for the complete transaction, including on HTTP cancellation.
    pub async fn run<F, T>(&self, f: F) -> Reply<T>
    where
        F: FnOnce(&mut Connection) -> Reply<T> + Send + 'static,
        T: Send + 'static,
    {
        let db = self.clone();
        tokio::task::spawn_blocking(move || {
            let mut db =
                db.0.lock()
                    .map_err(|_| reject(503, "Хранилище недоступно"))?;
            f(&mut db)
        })
        .await?
    }
}
