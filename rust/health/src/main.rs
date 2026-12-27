//! Read-only production checks. Only the timer starts this process.
//! It never restarts services, repairs data, or contacts the remote repository.
mod inventory;
mod runtime;
use anyhow::{Context, Result, bail, ensure};
use chrono::NaiveDateTime;
use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

const ROOT: &str = "/opt/kolonka";
const VALID: &str = "/devel/kolonka-validation-20261207";
const SNAPSHOTS: &str = "/srv/backups/.zfs/snapshot";

fn run(program: &str, args: &[&str]) -> Result<String> {
    let result = Command::new(format!("/usr/bin/{program}"))
        .env("LC_ALL", "C")
        .args(args)
        .output()
        .with_context(|| format!("could not start {program}"))?;
    // Never log command output on failures. It may contain private data.
    ensure!(
        result.status.success(),
        "{program} exited with {}",
        result.status
    );
    Ok(String::from_utf8(result.stdout)?)
}

fn now() -> Result<f64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs_f64())
}

fn snapshot_time(name: &str) -> Option<i64> {
    let key = name.strip_prefix("projects-daily-")?.split('-').next()?;
    NaiveDateTime::parse_from_str(key, "%Y%m%dT%H%M%SZ")
        .ok()
        .map(|v| v.and_utc().timestamp())
}
fn backup() -> Result<()> {
    let mut newest = None;
    for entry in fs::read_dir(SNAPSHOTS)? {
        newest = newest.max(snapshot_time(&entry?.file_name().to_string_lossy()));
    }
    let age = (now()? - newest.context("no daily snapshots")? as f64) / 3600.;
    println!("backup: zfs-latest={age:.1}h (limit 48h)");
    ensure!((0.0..=48.).contains(&age), "unexpected backup age");
    Ok(())
}
fn disk(path: &str) -> Result<()> {
    let raw = run("stat", &["--file-system", "--format=%b %f", path])?;
    let mut stats = raw.split_whitespace();
    let total: f64 = stats.next().context("block count")?.parse()?;
    let free: f64 = stats.next().context("free blocks")?.parse()?;
    let used = 100. * (total - free) / total;
    println!("disk: {path} {used:.1}%");
    ensure!((0.0..=90.).contains(&used), "disk pressure");
    Ok(())
}
fn database(file: &str) -> Result<()> {
    let result = run(
        "sqlite3",
        &[
            "-init",
            "/dev/null",
            "-readonly",
            "-batch",
            "-bail",
            "-cmd",
            ".timeout 5000",
            file,
            "PRAGMA integrity_check; PRAGMA foreign_key_check;",
        ],
    )?;
    ensure!(
        result.trim() == "ok",
        "SQLite integrity or foreign key violation"
    );
    Ok(())
}
fn certificate() -> Result<()> {
    let cert = "/etc/letsencrypt/live/kolonka.ssh24.ru/fullchain.pem";
    run(
        "openssl",
        &["x509", "-in", cert, "-noout", "-checkend", "2592000"],
    )
    .context("unreadable certificate or expires within 30 days")?;
    Ok(())
}

fn online(status: &Value) -> Result<()> {
    let devices = status["devices"].as_array().context("missing devices")?;
    let mut active = false;
    for (id, number) in status["connections"]
        .as_object()
        .context("missing connections")?
    {
        let count = number.as_u64().context("invalid station count")?;
        if count == 0 {
            continue;
        }
        ensure!(count == 1 && !active, "ambiguous station");
        ensure!(
            !id.is_empty()
                && id != "unknown"
                && !id.starts_with("acc:")
                && devices.iter().any(|d| d["id"].as_str() == Some(id)),
            "unknown station"
        );
        active = true;
    }
    ensure!(active, "station offline");
    Ok(())
}
fn local_curl(args: &[&str]) -> Result<String> {
    let mut opts = vec![
        "-q",
        "--silent",
        "--noproxy",
        "*",
        "--max-time",
        "4",
        "--max-filesize",
        "4194304",
        "--write-out",
        "%{http_code}",
    ];
    opts.extend_from_slice(args);
    run("curl", &opts)
}
fn station() -> Result<()> {
    let result = local_curl(&["http://127.0.0.1:9080/_status"])?;
    let data = result.strip_suffix("200").context("status not 200")?;
    online(&serde_json::from_str(data)?)
}
fn tls() -> Result<()> {
    let page = local_curl(&[
        "--resolve",
        "uniproxy.alice.yandex.net:443:127.0.0.1",
        "--cacert",
        "/opt/kolonka/certs/ca.crt",
        "https://uniproxy.alice.yandex.net/assistant/",
    ])?;
    ensure!(
        page.ends_with("200") && page.contains("/assistant/static/panel_app.js?v="),
        "unexpected panel response"
    );
    Ok(())
}
fn authentication() -> Result<()> {
    let status = local_curl(&[
        "--output",
        "/dev/null",
        "--header",
        "Content-Type: application/json",
        "--data",
        r#"{"text":"что дальше в очереди ЗГПД?"}"#,
        "http://127.0.0.1:9080/assistant/ask",
    ])?;
    ensure!(status == "401", "expected HTTP 401");
    Ok(())
}

fn main() -> Result<()> {
    ensure!(
        std::env::args_os().len() == 1,
        "kolonka-liveness takes no arguments"
    );
    let root = Path::new(ROOT);
    let mut failed = 0;
    let mut check = |label: &str, result: Result<()>| match result {
        Ok(()) => println!("{label}=ok"),
        Err(e) => {
            eprintln!("{label}=FAIL ({e:#})");
            failed += 1;
        }
    };
    check("SERVICES", runtime::services(root));
    check("STATION_CONNECTION", station());
    check("STATION_ROUTE", tls());
    check("PANEL_ASK_AUTH", authentication());
    check(
        "DB_INTEGRITY",
        database("/opt/kolonka/data/assistant.sqlite3"),
    );
    check("CERTIFICATE", certificate());
    check(
        "WEBROOT",
        fs::read_dir("/var/www/letsencrypt")
            .map(drop)
            .map_err(Into::into),
    );
    check("BACKUP", backup());
    for path in [ROOT, "/srv/backups"] {
        check(&format!("DISK {path}"), disk(path));
    }
    check(
        "UNIT_MIRROR",
        inventory::units(root, Path::new("/etc/systemd/system")),
    );
    check("APK", inventory::apk(root));
    check("GIT", inventory::repository());
    check("VALIDATION", inventory::verify(root, Path::new(VALID)));
    if failed > 0 {
        bail!("{failed} failed checks");
    }
    println!("OK");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn single_station() {
        for (id, connections, expected) in [
            ("box", json!({"box":1,"off":0}), true),
            ("box", json!({}), false),
            ("box", json!({"box":1,"other":1}), false),
            ("box", json!({"box":2}), false),
            ("box", json!({"box":true}), false),
            ("box", json!({"box":-1}), false),
            ("box", json!({"other":1}), false),
            ("acc:1", json!({"acc:1":1}), false),
            ("unknown", json!({"unknown":1}), false),
        ] {
            assert_eq!(
                online(&json!({"devices":[{"id":id}],"connections":connections})).is_ok(),
                expected
            );
        }
    }
    #[test]
    fn snapshot_format() {
        assert_eq!(
            snapshot_time("projects-daily-19700101T000001Z-extra"),
            Some(1)
        );
        assert_eq!(snapshot_time("projects-hourly-19700101T000001Z"), None);
        assert_eq!(snapshot_time("projects-daily-20260230T000001Z"), None);
    }
}

#[test]
fn sqlite_integrity_and_foreign_keys() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join("sample.db");
    let path = file.to_str().unwrap();
    assert!(database(path).is_err());
    assert!(!file.exists());
    run(
        "sqlite3",
        &[
            "-init",
            "/dev/null",
            path,
            "CREATE TABLE a(id INTEGER PRIMARY KEY); CREATE TABLE b(k INTEGER REFERENCES a(id));",
        ],
    )?;
    database(path)?;
    run(
        "sqlite3",
        &[
            "-init",
            "/dev/null",
            path,
            "PRAGMA foreign_keys=OFF; INSERT INTO b VALUES(5);",
        ],
    )?;
    assert!(database(path).is_err());
    fs::write(path, b"not a database")?;
    assert!(database(path).is_err());
    Ok(())
}
