//! Compare the recurrent VAD with reference probabilities on synthetic PCM.
use anyhow::{Result, ensure};
use kolonka_vad::{State, Vad, WINDOW, samples};
use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};

fn main() -> Result<()> {
    let args = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    ensure!(
        args.len() == 3,
        "usage: kolonka-vad LIBONNX MODEL PCM_FIXTURES"
    );
    let mut vad = Vad::load(&args[0], &args[1])?;
    for step in [1, 7, 10000] {
        let mut digest = Sha256::new();
        let mut count = 0;
        for i in 0..13 {
            let mut state = State::default();
            let pcm = samples(&fs::read(args[2].join(format!("{i}.f32")))?)?;
            for chunk in pcm.chunks(step * WINDOW) {
                let values = vad.probabilities(chunk, &mut state)?;
                count += values.len();
                for v in values {
                    digest.update(v.to_le_bytes());
                }
            }
        }
        let hash = format!("{:x}", digest.finalize());
        println!("VAD step={step} windows={count} sha256={hash}");
        ensure!(
            count == 1395
                && hash == "6f9c37cce778367420bb82abdc9666baa6e083d6678ed501620be635263d88ce",
            "VAD regression"
        );
    }
    Ok(())
}
