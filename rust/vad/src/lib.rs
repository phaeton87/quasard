//! Silero VAD v6 with the 16 kHz graph bundled in the station distribution.
//! Each utterance has separate LSTM and context state. The session is reusable.
use anyhow::{Result, ensure};
use ort::{logging::LogLevel, session::Session, value::Tensor};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

pub const WINDOW: usize = 512;
const CONTEXT: usize = 64;
const HIDDEN: usize = 128;
const STATE: usize = 2 * HIDDEN + CONTEXT;
const MODEL_SHA: &str = "4cbf549b8326f60f80f2536d9eefeb450a9abe83365a098031c89719f1be17d2";
const LIB_SHA: &str = "09fb71acf9debf4c5755f2c49522bfa80e580223be83d3f4e18744788d4be7db";

pub struct State {
    h: [f32; HIDDEN],
    c: [f32; HIDDEN],
    context: [f32; CONTEXT],
}
impl Default for State {
    fn default() -> Self {
        Self {
            h: [0.; HIDDEN],
            c: [0.; HIDDEN],
            context: [0.; CONTEXT],
        }
    }
}
pub fn samples(data: &[u8]) -> Result<Vec<f32>> {
    let (chunks, tail) = data.as_chunks::<4>();
    ensure!(tail.is_empty(), "truncated PCM");
    Ok(chunks.iter().copied().map(f32::from_le_bytes).collect())
}
impl State {
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        ensure!(data.len() == 4 * STATE, "bad VAD state");
        let v = samples(data)?;
        Ok(Self {
            h: v[..HIDDEN].try_into()?,
            c: v[HIDDEN..2 * HIDDEN].try_into()?,
            context: v[2 * HIDDEN..].try_into()?,
        })
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        self.h
            .iter()
            .chain(&self.c)
            .chain(&self.context)
            .flat_map(|x| x.to_le_bytes())
            .collect()
    }
}
pub struct Vad(Session);

impl Vad {
    pub fn load(library: &Path, model: &Path) -> Result<Self> {
        let library = library.canonicalize()?;
        ensure!(
            format!("{:x}", Sha256::digest(fs::read(&library)?)) == LIB_SHA,
            "unexpected ONNX Runtime"
        );
        let model = fs::read(model)?;
        ensure!(
            format!("{:x}", Sha256::digest(&model)) == MODEL_SHA,
            "unexpected VAD model"
        );
        ort::init_from(library.display()).commit()?;
        let session = Session::builder()?
            .with_intra_threads(1)?
            .with_inter_threads(1)?
            .with_log_level(LogLevel::Fatal)?
            .commit_from_memory(&model)?;
        Ok(Self(session))
    }
    /// Process complete windows only. The stream decoder keeps the remainder.
    pub fn probabilities(&mut self, pcm: &[f32], state: &mut State) -> Result<Vec<f32>> {
        let (windows, _) = pcm.as_chunks::<WINDOW>();
        let n = windows.len();
        if n == 0 {
            return Ok(vec![]);
        }
        let mut batch = Vec::with_capacity(n * (CONTEXT + WINDOW));
        let previous = state.context;
        let mut context = previous.as_slice();
        for frame in windows {
            batch.extend_from_slice(context);
            batch.extend_from_slice(frame);
            context = &frame[WINDOW - CONTEXT..];
        }
        let outputs = self.0.run(ort::inputs![
            "input"=>Tensor::from_array(([n,WINDOW+CONTEXT],batch))?,
            "h"=>Tensor::from_array(([1,1,HIDDEN],state.h.to_vec()))?,
            "c"=>Tensor::from_array(([1,1,HIDDEN],state.c.to_vec()))?,
        ])?;
        ensure!(outputs.len() == 3, "missing VAD outputs");
        let (_, p) = outputs[0].try_extract_tensor::<f32>()?;
        let (_, h) = outputs[1].try_extract_tensor::<f32>()?;
        let (_, c) = outputs[2].try_extract_tensor::<f32>()?;
        ensure!(
            p.len() >= n && h.len() == HIDDEN && c.len() == HIDDEN,
            "bad VAD output shape"
        );
        state.h.copy_from_slice(h);
        state.c.copy_from_slice(c);
        state.context.copy_from_slice(context);
        Ok(p[..n].to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recurrent_state() {
        let mut original = State::default();
        original.c[77] = 0.75;
        original.context[0] = 0.5;
        original.h[127] = -0.25;
        let data = original.to_bytes();
        assert_eq!(State::from_bytes(&data).unwrap().to_bytes(), data);
        assert!(State::from_bytes(&data[1..]).is_err());
        assert!(samples(&[0; 5]).is_err());
    }
}
