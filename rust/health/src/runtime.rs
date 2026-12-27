use crate::{now, run};
use anyhow::{Context, Result, ensure};
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    os::unix::fs::MetadataExt,
    path::Path,
    time::UNIX_EPOCH,
};

fn mapped(rows: &str, path: &Path, dev: u64, inode: u64) -> bool {
    let device = format!("{:02x}:{:02x}", libc::major(dev), libc::minor(dev));
    rows.lines().any(|line| {
        let cols: Vec<_> = line.split_whitespace().collect();
        cols.len() == 6
            && cols[3] == device
            && cols[4].parse::<u64>() == Ok(inode)
            && Path::new(cols[5]) == path
    })
}
fn library(rows: &str, path: &Path) -> Result<()> {
    let stat = path.symlink_metadata()?;
    ensure!(
        stat.is_file() && mapped(rows, path, stat.dev(), stat.ino()),
        "stale or missing {}",
        path.display()
    );
    Ok(())
}
fn native(root: &Path, name: &str, pid: u32) -> Result<()> {
    let file = root.join("bin").join(name).symlink_metadata()?;
    let active = fs::metadata(format!("/proc/{pid}/exe"))?;
    ensure!(
        file.is_file() && (active.dev(), active.ino()) == (file.dev(), file.ino()),
        "stale executable"
    );
    let rows = fs::read_to_string(format!("/proc/{pid}/maps"))?;
    ensure!(
        !["libpython", "kolonka_native.so", "/.venv"]
            .iter()
            .any(|k| rows.contains(k)),
        "unexpected interpreter"
    );
    match name {
        "kolonka-wake" => library(&rows, &root.join("lib/libvosk.so"))?,
        "kolonka-tts" | "kolonka-asr" => {
            for lib in ["libtorch_cpu.so", "libc10.so"] {
                library(&rows, &root.join("lib").join(lib))?;
            }
            if name == "kolonka-asr" {
                library(&rows, &root.join("models/gigaam-v3_e2e_rnnt/encoder.pt"))?;
            }
        }
        _ => {}
    }
    Ok(())
}
fn start(props: &HashMap<&str, &str>) -> Result<f64> {
    let stamp = props
        .get("ActiveEnterTimestamp")
        .context("missing active timestamp")?;
    let base: f64 = run("date", &["--date", stamp, "+%s"])?.trim().parse()?;
    if let Some(micro) = props
        .get("ActiveEnterTimestampMonotonic")
        .and_then(|s| s.parse::<u64>().ok())
    {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: ts is an initialized, writable timespec for this call.
        if unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) } == 0 {
            let estimate =
                now()? - (ts.tv_sec as f64 + ts.tv_nsec as f64 / 1e9) + micro as f64 / 1e6;
            if (estimate - base).abs() <= 1.5 {
                return Ok(estimate);
            }
        }
    }
    Ok(base)
}
fn fresh(path: &Path, since: f64) -> Result<()> {
    let mtime = path
        .metadata()?
        .modified()?
        .duration_since(UNIX_EPOCH)?
        .as_secs_f64();
    ensure!(mtime <= since, "stale {}", path.display());
    Ok(())
}
fn sources(dir: &Path, since: f64) -> Result<()> {
    for child in fs::read_dir(dir)? {
        let child = child?;
        if child.file_type()?.is_dir() {
            sources(&child.path(), since)?;
        } else if child.path().extension().is_some_and(|ext| ext == "py") {
            fresh(&child.path(), since)?;
        }
    }
    Ok(())
}
fn bridge(root: &Path, pid: u32, since: f64) -> Result<()> {
    let maps = fs::read_to_string(format!("/proc/{pid}/maps"))?;
    let unit = fs::read_to_string(root.join("tools/units/kolonka-bridge.service"))?;
    if unit
        .lines()
        .any(|line| line == "ExecStart=/opt/kolonka/bin/kolonka-bridge")
    {
        native(root, "kolonka-bridge", pid)?;
        fresh(&root.join("alice_server/assets/silero_vad.onnx"), since)?;
    } else {
        library(&maps, &root.join("kolonka_native.so"))?;
        sources(&root.join("alice_server"), since)?;
        fresh(&root.join("kolonka_async.py"), since)?;
    }
    library(&maps, &root.join("lib/libonnxruntime.so.1.22.0"))?;
    fresh(&root.join("config.toml"), since)?;
    let children = run("pgrep", &["-P", &pid.to_string(), "-x", "kolonka-asr"])
        .context("GigaAM worker unavailable")?;
    let mut pids = children.lines();
    let worker = pids
        .next()
        .context("missing GigaAM worker")?
        .parse::<u32>()?;
    ensure!(pids.next().is_none(), "duplicate GigaAM worker");
    native(root, "kolonka-asr", worker)
}
fn service(root: &Path, unit: &str) -> Result<()> {
    let data = run(
        "systemctl",
        &[
            "show",
            unit,
            "-p",
            "ActiveState,ActiveEnterTimestamp,ActiveEnterTimestampMonotonic,MainPID",
        ],
    )?;
    let props: HashMap<_, _> = data.lines().filter_map(|l| l.split_once('=')).collect();
    ensure!(props.get("ActiveState") == Some(&"active"), "inactive");
    let pid = props
        .get("MainPID")
        .context("missing MainPID")?
        .parse::<u32>()?;
    ensure!(pid != 0, "dead");
    let name = unit.strip_suffix(".service").context("service expected")?;
    match name {
        "kolonka-cli" | "kolonka-tts" | "kolonka-wake" | "kolonka-proxy" | "kolonka-vacuum" => {
            native(root, name, pid)?
        }
        "kolonka-bridge" => bridge(root, pid, start(&props)?)?,
        _ => {}
    }
    for arg in fs::read_to_string(format!("/proc/{pid}/cmdline"))?.split('\0') {
        if Path::new(arg).starts_with(root) && arg.ends_with(".py") {
            fresh(Path::new(arg), start(&props)?)?;
        }
    }
    println!("{unit} active pid={pid}");
    Ok(())
}
fn list(data: &str) -> BTreeSet<&str> {
    data.split_whitespace()
        .filter(|s| {
            s.starts_with("kolonka-") && s.ends_with(".service") && *s != "kolonka-liveness.service"
        })
        .collect()
}
pub fn services(root: &Path) -> Result<()> {
    let data = run(
        "systemctl",
        &[
            "list-units",
            "--all",
            "--no-pager",
            "--no-legend",
            "kolonka-*.service",
        ],
    )?;
    let mut units = list(&data);
    for unit in ["bridge", "cli", "wake", "vacuum", "proxy", "tts", "qwen4"] {
        ensure!(
            units.contains(format!("kolonka-{unit}.service").as_str()),
            "missing {unit}"
        );
    }
    let mut failed = false;
    while let Some(unit) = units.pop_first() {
        if let Err(e) = service(root, unit) {
            eprintln!("{unit} FAIL ({e:#})");
            failed = true;
        }
    }
    ensure!(!failed, "stale or inactive services");
    Ok(())
}
#[test]
fn failed_and_oneshot() {
    assert_eq!(
        list(
            "● kolonka-bridge.service loaded failed\nkolonka-liveness.service loaded inactive\nsshd.service active"
        ),
        BTreeSet::from(["kolonka-bridge.service"])
    );
}
#[test]
fn stale_mapping() {
    let row = "001-102 r-xp 000 08:01 123 /path/test.so";
    let path = Path::new("/path/test.so");
    let device = libc::makedev(8, 1);
    assert!(mapped(row, path, device, 123));
    assert!(!mapped(row, path, device, 122));
    assert!(!mapped(&format!("{row} (deleted)"), path, device, 123));
    assert!(!mapped(row, path, libc::makedev(9, 1), 123));
}
