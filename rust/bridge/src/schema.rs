//! SQLite schema shared with existing on-disk data.
pub const CREATE: &str = r#"
CREATE TABLE IF NOT EXISTS auto_memory (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device TEXT NOT NULL, kind TEXT NOT NULL, text TEXT NOT NULL,
    slot TEXT NOT NULL, created REAL NOT NULL, UNIQUE(device, slot));
CREATE TABLE IF NOT EXISTS jobs (
                id INTEGER PRIMARY KEY, device TEXT NOT NULL, kind TEXT NOT NULL,
                label TEXT NOT NULL, due REAL NOT NULL, status TEXT NOT NULL DEFAULT 'active',
                remaining REAL NOT NULL DEFAULT 0, recurrence TEXT NOT NULL DEFAULT '{}',
                payload TEXT NOT NULL DEFAULT '{}', created REAL NOT NULL);
            CREATE INDEX IF NOT EXISTS due_jobs ON jobs(status,due);
            CREATE TABLE IF NOT EXISTS outbox (
                token TEXT PRIMARY KEY, job_id INTEGER, device TEXT NOT NULL, text TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending', attempts INTEGER NOT NULL DEFAULT 0,
                created REAL NOT NULL, next_try REAL NOT NULL, spoken REAL,
                FOREIGN KEY(job_id) REFERENCES jobs(id));
            CREATE TABLE IF NOT EXISTS items (
                id INTEGER PRIMARY KEY, device TEXT NOT NULL, kind TEXT NOT NULL,
                title TEXT NOT NULL, value TEXT NOT NULL DEFAULT '', done INTEGER NOT NULL DEFAULT 0,
                created REAL NOT NULL);
            CREATE TABLE IF NOT EXISTS settings (device TEXT, name TEXT, value TEXT,
                PRIMARY KEY(device,name));
            CREATE TABLE IF NOT EXISTS context (device TEXT PRIMARY KEY, value TEXT, updated REAL);
            CREATE TABLE IF NOT EXISTS history (id INTEGER PRIMARY KEY, device TEXT,
                role TEXT, content TEXT, created REAL);
            CREATE TABLE IF NOT EXISTS panel_sessions (token TEXT PRIMARY KEY, expires REAL);
            CREATE TABLE IF NOT EXISTS accounts (
                username TEXT PRIMARY KEY, pass_hash TEXT NOT NULL, role TEXT NOT NULL,
                email TEXT NOT NULL DEFAULT '', created REAL NOT NULL);
            CREATE TABLE IF NOT EXISTS recovery (
                token_hash TEXT PRIMARY KEY, username TEXT NOT NULL, expires REAL NOT NULL);
            CREATE TABLE IF NOT EXISTS plans (
                id INTEGER PRIMARY KEY, device TEXT NOT NULL, label TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'planned', due REAL NOT NULL DEFAULT 0,
                created REAL NOT NULL, updated REAL NOT NULL, source TEXT NOT NULL DEFAULT 'voice');
            CREATE INDEX IF NOT EXISTS due_plans ON plans(status,due);
            CREATE TABLE IF NOT EXISTS plan_steps (
                id INTEGER PRIMARY KEY, plan_id INTEGER NOT NULL, ord INTEGER NOT NULL,
                kind TEXT NOT NULL, params TEXT NOT NULL DEFAULT '{}',
                status TEXT NOT NULL DEFAULT 'pending', due REAL NOT NULL DEFAULT 0,
                wait_after INTEGER NOT NULL DEFAULT 0, deps TEXT NOT NULL DEFAULT '[]',
                started REAL, finished REAL, result TEXT, attempts INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY(plan_id) REFERENCES plans(id));
            CREATE INDEX IF NOT EXISTS plan_steps_status ON plan_steps(plan_id,status);
            CREATE TABLE IF NOT EXISTS memory (
                id INTEGER PRIMARY KEY, device TEXT NOT NULL, kind TEXT NOT NULL,
                title TEXT NOT NULL, body TEXT NOT NULL DEFAULT '',
                source TEXT NOT NULL DEFAULT 'explicit', provenance TEXT NOT NULL DEFAULT 'explicit',
                status TEXT NOT NULL DEFAULT 'active', superseded_by INTEGER,
                created REAL NOT NULL, updated REAL NOT NULL, meta TEXT NOT NULL DEFAULT '{}');
            CREATE INDEX IF NOT EXISTS memory_device ON memory(device,status,kind);
            CREATE TABLE IF NOT EXISTS memory_vec (
                id INTEGER PRIMARY KEY, model TEXT NOT NULL, dim INTEGER NOT NULL, vec BLOB NOT NULL);
            CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY, device TEXT NOT NULL, kind TEXT NOT NULL,
                title TEXT NOT NULL DEFAULT '', ts REAL NOT NULL);
            CREATE INDEX IF NOT EXISTS events_device_ts ON events(device, ts);
            CREATE TABLE IF NOT EXISTS pet_log (
                device TEXT NOT NULL, day TEXT NOT NULL, visits INTEGER NOT NULL DEFAULT 0,
                cleanings INTEGER NOT NULL DEFAULT 0, cat TEXT NOT NULL DEFAULT '', updated REAL NOT NULL,
                PRIMARY KEY (device, day));
CREATE TABLE IF NOT EXISTS chat_topics(
        id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, title TEXT NOT NULL,
        pinned INTEGER DEFAULT 0, archived INTEGER DEFAULT 0, rev INTEGER DEFAULT 1, updated REAL NOT NULL);
    CREATE INDEX IF NOT EXISTS topics_owner ON chat_topics(owner,pinned,updated);
    CREATE TABLE IF NOT EXISTS chat_messages(
        id INTEGER PRIMARY KEY AUTOINCREMENT, topic INTEGER NOT NULL, role TEXT NOT NULL, content TEXT NOT NULL,
        created REAL NOT NULL, source TEXT, effort TEXT, rid TEXT);
    CREATE INDEX IF NOT EXISTS topic_history ON chat_messages(topic,id);
    CREATE TABLE IF NOT EXISTS chat_receipts(
        owner TEXT NOT NULL, rid TEXT NOT NULL, topic INTEGER NOT NULL, stamp TEXT NOT NULL, created REAL NOT NULL,
        answer INTEGER, source TEXT, effort TEXT, PRIMARY KEY(owner,rid));
    CREATE INDEX IF NOT EXISTS receipt_message ON chat_receipts(owner,topic,answer);
    CREATE TRIGGER IF NOT EXISTS forget_receipt AFTER DELETE ON history BEGIN
        UPDATE chat_receipts SET answer=NULL WHERE owner=old.device AND topic=0 AND answer=old.id;
    END;
    CREATE TABLE IF NOT EXISTS chat_decisions(
        id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, topic INTEGER, message INTEGER,
        text TEXT NOT NULL, created REAL NOT NULL, replaces INTEGER, current INTEGER DEFAULT 1);
    CREATE TRIGGER IF NOT EXISTS forget_quick_source AFTER DELETE ON history BEGIN
        UPDATE chat_decisions SET message=NULL WHERE owner=old.device AND topic=0 AND message=old.id;
    END;
    CREATE TABLE IF NOT EXISTS decision_vectors(id INTEGER PRIMARY KEY, model TEXT, vec BLOB);
    CREATE TABLE IF NOT EXISTS decision_links(owner TEXT,topic INTEGER,answer INTEGER,decision INTEGER,
        PRIMARY KEY(owner,topic,answer,decision));
    CREATE TRIGGER IF NOT EXISTS clear_links AFTER DELETE ON chat_decisions BEGIN
        DELETE FROM decision_vectors WHERE id=old.id;
        DELETE FROM decision_links WHERE decision=old.id;
    END;
    CREATE TRIGGER IF NOT EXISTS clear_vector AFTER UPDATE OF current ON chat_decisions BEGIN
        DELETE FROM decision_vectors WHERE id=old.id;
    END;
    CREATE TRIGGER IF NOT EXISTS clear_quick_links AFTER DELETE ON history BEGIN
        DELETE FROM decision_links WHERE owner=old.device AND topic=0 AND answer=old.id;
    END;
    CREATE TRIGGER IF NOT EXISTS clear_topic_links AFTER DELETE ON chat_topics BEGIN
        DELETE FROM decision_links WHERE owner=old.owner AND topic=old.id;
    END;
    CREATE INDEX IF NOT EXISTS decisions_owner ON chat_decisions(owner,current);
CREATE TABLE IF NOT EXISTS task_drafts(
        id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, home TEXT NOT NULL,
        nonce TEXT UNIQUE, rev INTEGER DEFAULT 1, payload TEXT NOT NULL, expires REAL NOT NULL, plan INTEGER);
    CREATE TABLE IF NOT EXISTS task_templates(
        id INTEGER PRIMARY KEY AUTOINCREMENT, home TEXT NOT NULL, name TEXT NOT NULL, payload TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS task_marks(
        step INTEGER PRIMARY KEY, plan INTEGER NOT NULL, detail TEXT, changed REAL, binding TEXT);
"#;
