use crate::{ROOT, run};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, io, path::Path};

fn digest(file: &Path) -> Result<[u8; 32]> {
    ensure!(file.is_file(), "missing {}", file.display());
    let mut hash = Sha256::new();
    io::copy(&mut fs::File::open(file)?, &mut hash)?;
    Ok(hash.finalize().into())
}
fn compare(a: &Path, b: &Path) -> Result<()> {
    ensure!(
        digest(a)? == digest(b)?,
        "content differs for {}",
        a.display()
    );
    Ok(())
}
pub fn units(root: &Path, live: &Path) -> Result<()> {
    let mirror = root.join("tools/units");
    for entry in fs::read_dir(&mirror)? {
        let source = entry?.path();
        let name = source.strip_prefix(&mirror)?;
        if !name.to_string_lossy().starts_with("kolonka-") {
            continue;
        }
        if source.is_dir() {
            for part in fs::read_dir(&source)? {
                let part = part?;
                if part.path().is_file() {
                    compare(&part.path(), &live.join(name).join(part.file_name()))?;
                }
            }
        } else {
            compare(&source, &live.join(name))?;
        }
    }
    for entry in fs::read_dir(live)? {
        let file = entry?.file_name();
        let s = file.to_string_lossy();
        if s.starts_with("kolonka-") && (s.ends_with(".service") || s.ends_with(".timer")) {
            ensure!(mirror.join(&file).is_file(), "unmirrored {s}");
        }
    }
    Ok(())
}
pub fn apk(root: &Path) -> Result<()> {
    let dir = root.join("downloads");
    let version: Value = serde_json::from_slice(&fs::read(dir.join("version.json"))?)?;
    let v = version["version_name"].as_str().context("no APK version")?;
    ensure!(!v.is_empty() && !v.contains('/'), "invalid APK version");
    compare(
        &dir.join("kolonka-panel.apk"),
        &dir.join(format!("archive/kolonka-{v}.apk")),
    )
}

fn git(repo: &str, args: &[&str]) -> Result<String> {
    let mut params = vec!["--no-optional-locks", "-C", repo];
    params.extend_from_slice(args);
    run("git", &params)
}
pub fn repository() -> Result<()> {
    ensure!(
        git(ROOT, &["status", "--porcelain", "-z"])?.is_empty(),
        "dirty production checkout"
    );
    ensure!(
        git(
            ROOT,
            &["rev-list", "--count", "fork/improve/hygiene-20261214..HEAD"]
        )?
        .trim()
            == "0",
        "unpushed commits"
    );
    Ok(())
}
fn mirrorable(key: &str) -> bool {
    let path = Path::new(key);
    matches!(
        key,
        "Cargo.toml"
            | "Cargo.lock"
            | ".gitignore"
            | "requirements.txt"
            | "home/requirements.txt"
            | "tests/spoken_examples.txt"
            | "config.example.toml"
            | "ruff.toml"
            | "alice_server/assets/SILERO_VAD_LICENSE"
            | "android/res/layout/layout_chat.xml"
            | "downloads/version.json"
    ) || (key.starts_with("rust/")
        && (key.ends_with(".rs") || key.ends_with("/Cargo.toml") || key.ends_with("/Cargo.lock")))
        || matches!(
            path.extension().and_then(|s| s.to_str()),
            Some(
                "py" | "js"
                    | "html"
                    | "svg"
                    | "png"
                    | "webp"
                    | "md"
                    | "java"
                    | "sh"
                    | "ps1"
                    | "service"
                    | "timer"
                    | "desc"
                    | "onnx"
                    | "css"
            )
        )
}
fn paths(repo: &str) -> Result<BTreeSet<String>> {
    let list = git(repo, &["ls-files", "-z"])?;
    let items: BTreeSet<_> = list
        .split('\0')
        .filter(|s| mirrorable(s))
        .map(String::from)
        .collect();
    ensure!(!items.is_empty(), "empty source inventory");
    Ok(items)
}
pub fn verify(root: &Path, valid: &Path) -> Result<()> {
    let production = paths(root.to_str().context("root path")?)?;
    let control = paths(valid.to_str().context("validation path")?)?;
    if let Some(name) = production.symmetric_difference(&control).next() {
        anyhow::bail!("inventory mismatch {name}");
    }
    for rel in &production {
        compare(&root.join(rel), &valid.join(rel))?;
    }
    println!("validation: {} files", production.len());
    Ok(())
}
#[test]
fn validation_filter() {
    for file in [
        "Cargo.lock",
        "rust/health/Cargo.toml",
        "rust/core/Cargo.lock",
        "rust/a/b.rs",
        "alice_server/app.py",
        "downloads/version.json",
        "tools/units/kolonka-bridge.service",
        "alice_server/assets/silero_vad.onnx",
    ] {
        assert!(mirrorable(file));
    }
    for file in [
        "config.toml",
        "home/account.json",
        "notes.rs",
        "data/user.db",
        "bridge.service.d/local.conf",
    ] {
        assert!(!mirrorable(file));
    }
}

#[test]
fn detects_unit_changes_and_extra_services() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let source = tmp.path().join("tools/units");
    let live = tmp.path().join("live");
    for dir in [&source, &live] {
        fs::create_dir_all(dir.join("kolonka-tts.service.d"))?;
        fs::write(dir.join("kolonka-tts.service"), b"ExecStart=service")?;
        fs::write(dir.join("kolonka-tts.service.d/voice.conf"), b"voice")?;
    }
    units(tmp.path(), &live)?;
    fs::write(live.join("kolonka-other.service"), b"untracked")?;
    assert!(units(tmp.path(), &live).is_err());
    fs::remove_file(live.join("kolonka-other.service"))?;
    fs::write(live.join("kolonka-tts.service.d/voice.conf"), b"other")?;
    assert!(units(tmp.path(), &live).is_err());
    Ok(())
}
#[test]
fn missing_and_diverging_apk() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path().join("downloads");
    fs::create_dir_all(dir.join("archive"))?;
    fs::write(dir.join("version.json"), br#"{"version_name":"1.2.3"}"#)?;
    fs::write(dir.join("archive/kolonka-1.2.3.apk"), b"release")?;
    assert!(apk(tmp.path()).is_err());
    fs::write(dir.join("kolonka-panel.apk"), b"release")?;
    apk(tmp.path())?;
    fs::write(dir.join("kolonka-panel.apk"), b"changed")?;
    assert!(apk(tmp.path()).is_err());
    Ok(())
}
#[test]
fn both_inventory_and_content_must_match() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let one = tmp.path().join("a");
    let two = tmp.path().join("b");
    for path in [&one, &two] {
        fs::create_dir(path)?;
        let repo = path.to_str().unwrap();
        git(repo, &["init", "-q"])?;
        fs::write(path.join("code.py"), b"ok")?;
        git(repo, &["add", "--", "code.py"])?;
    }
    verify(&one, &two)?;
    fs::write(two.join("code.py"), b"no")?;
    assert!(verify(&one, &two).is_err());
    fs::write(two.join("code.py"), b"ok")?;
    fs::write(two.join("script.sh"), b"new")?;
    git(two.to_str().unwrap(), &["add", "--", "script.sh"])?;
    assert!(verify(&one, &two).is_err());
    Ok(())
}
