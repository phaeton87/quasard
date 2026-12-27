//! Preloaded GigaAM worker or offline recognition parity runner.
use anyhow::{Result, ensure};
use kolonka_asr::Recognizer;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, time::Instant};

#[derive(Deserialize)]
struct Expected {
    text: String,
    ids: Vec<i64>,
    length: i64,
    sha: String,
}

fn memory() -> Result<()> {
    for filename in ["/proc/self/status", "/proc/self/smaps_rollup"] {
        for line in fs::read_to_string(filename)?.lines() {
            if ["VmHWM:", "Pss:", "Pss_File:", "Pss_Anon:", "SwapPss:"]
                .iter()
                .any(|key| line.starts_with(key))
            {
                println!("{line}");
            }
        }
    }
    Ok(())
}
fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    ensure!(
        args.len() == 2,
        "usage: kolonka-asr MODELS PCM_FIXTURES or kolonka-asr --serve MODELS"
    );
    let start = Instant::now();
    let dir = Path::new(&args[1]);
    tch::set_num_threads(1);
    tch::jit::f_set_profiling_mode(false)?;
    tch::jit::f_set_graph_executor_optimize(false)?;
    let serving = args[0] == "--serve";
    let recognizer = Recognizer::load(if serving { dir } else { Path::new(&args[0]) })?;
    recognizer.warm_up()?;
    if serving {
        eprintln!(
            "GigaAM loaded via Rust in {:?}, mapped={} MiB",
            start.elapsed(),
            recognizer.mapped_bytes / 1048576
        );
        kolonka_speech::serve(std::io::stdin().lock(), std::io::stdout().lock(), |pcm| {
            recognizer
                .transcribe(pcm)
                .map(|result| result.text)
                .map_err(std::io::Error::other)
        })?;
        return Ok(());
    }
    println!(
        "warm={:?} mapped_mib={}",
        start.elapsed(),
        recognizer.mapped_bytes / 1048576
    );
    memory()?;
    let expected: Vec<Expected> = serde_json::from_slice(&fs::read(dir.join("expected.json"))?)?;
    ensure!(expected.len() == 13, "incomplete ASR corpus");
    let mut timings = Vec::new();
    let mut mismatches = 0;
    for (i, reference) in expected.iter().enumerate() {
        let raw = fs::read(dir.join(format!("{i}.f32")))?;
        ensure!(raw.len().is_multiple_of(4), "partial f32 sample");
        let pcm = raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect::<Vec<_>>();
        let start = Instant::now();
        let result = recognizer.transcribe(&pcm)?;
        timings.push(start.elapsed());
        let encoded = result.encoded.contiguous();
        let n = encoded.numel();
        let mut buffer = vec![0u8; n * 4];
        encoded.f_copy_data_u8(&mut buffer, n)?;
        let correct = format!("{:x}", Sha256::digest(buffer)) == reference.sha;
        let tokens = result.ids == reference.ids;
        let text = result.text == reference.text;
        let length = result.frames == reference.length;
        if !(correct && tokens && text && length) {
            eprintln!("sample {i}: bitwise={correct} length={length} tokens={tokens} text={text}");
            mismatches += 1;
        }
    }
    let first = timings[0];
    timings.sort();
    println!(
        "samples={} first={first:?} median={:?}",
        expected.len(),
        timings[timings.len() / 2]
    );
    memory()?;
    ensure!(mismatches == 0, "ASR mismatch on {mismatches} samples");
    Ok(())
}
