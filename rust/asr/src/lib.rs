//! Batch-one, CPU GigaAM v3 E2E RNN-T. Input is mono float32 PCM at 16 kHz.
//! Each transcription owns its decoder state, including speculative previews.
mod mapped;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{fs, path::Path};
use tch::{CModule, Device, IValue, Kind, Tensor};

use kolonka_speech::MAX_SAMPLES as LIMIT;

#[derive(Deserialize)]
struct Metadata {
    layers: i64,
    hidden: i64,
    window: usize,
    blank: i64,
    max_symbols: usize,
    tokens: Vec<String>,
}

pub struct Recognizer {
    pub mapped_bytes: usize,
    meta: Metadata,
    encoder: CModule,
    decoder: CModule,
    joint: CModule,
}
pub struct Transcript {
    pub text: String,
    pub ids: Vec<i64>,
    pub encoded: Tensor,
    pub frames: i64,
}

impl Recognizer {
    pub fn load(dir: &Path) -> Result<Self> {
        mapped::check_files(dir)?;
        let meta: Metadata = serde_json::from_slice(&fs::read(dir.join("config.json"))?)?;
        ensure!(
            meta.layers == 1
                && meta.hidden == 320
                && meta.window == 8
                && meta.max_symbols == 10
                && meta.blank == 1024
                && meta.tokens.len() == 1024,
            "unsupported GigaAM decoder"
        );
        let (encoder, mapped_bytes) = mapped::load(&dir.join("encoder.pt"))?;
        Ok(Self {
            meta,
            encoder,
            mapped_bytes,
            decoder: CModule::load(dir.join("decoder.pt"))?,
            joint: CModule::load(dir.join("joint.pt"))?,
        })
    }

    pub fn warm_up(&self) -> Result<()> {
        self.transcribe(&[0.; 8000]).map(drop)
    }

    pub fn transcribe(&self, pcm: &[f32]) -> Result<Transcript> {
        let _guard = tch::no_grad_guard();
        let pcm = &pcm[..pcm.len().min(LIMIT)];
        ensure!(
            pcm.len() >= 512 && pcm.iter().all(|s| s.is_finite()),
            "invalid PCM"
        );
        let signal = Tensor::from_slice(pcm).view([1, -1]);
        let length = Tensor::from_slice(&[pcm.len() as i64]);
        let (encoded, lens): (Tensor, Tensor) = self
            .encoder
            .forward_is(&[IValue::Tensor(signal), IValue::Tensor(length)])?
            .try_into()?;
        let frames = lens.int64_value(&[0]);
        let shape = encoded.size();
        ensure!(
            shape.len() == 3
                && shape[0] == 1
                && shape[1] == 768
                && frames > 0
                && frames <= shape[2],
            "invalid encoder length"
        );
        let ids = self.decode(encoded.transpose(1, 2), frames)?;
        let text = detokenize(&self.meta.tokens, &ids)?;
        Ok(Transcript {
            text,
            ids,
            encoded,
            frames,
        })
    }

    fn decode(&self, x: Tensor, frames: i64) -> Result<Vec<i64>> {
        let m = &self.meta;
        let zeros = || Tensor::zeros([m.layers, 1, m.hidden], (Kind::Float, Device::Cpu));
        let mut h = zeros();
        let mut c = zeros();
        // The lookup for blank is the verified zero vector used for BOS.
        let mut label = m.blank;
        let mut pos = 0;
        let mut repeats = 0;
        let mut ids = Vec::new();
        while pos < frames {
            let token = Tensor::from_slice(&[label]).view([1, 1]);
            let (g, next_h, next_c): (Tensor, Tensor, Tensor) = self
                .decoder
                .forward_is(&[IValue::Tensor(token), IValue::Tensor(h), IValue::Tensor(c)])?
                .try_into()?;
            h = next_h;
            c = next_c;
            // On blank the prediction and LSTM state stay unchanged. Read
            // ahead eight frames and discard scores after the first token.
            while pos < frames {
                let count = m.window.min((frames - pos) as usize);
                let indices = (0..m.window)
                    .map(|i| (pos + i as i64).min(x.size()[1] - 1))
                    .collect::<Vec<_>>();
                let features = x.index_select(1, &Tensor::from_slice(&indices));
                let scores = self.joint.forward_ts(&[&features, &g])?;
                let row = Vec::<i64>::try_from(scores.view([-1]))?;
                ensure!(row.len() == m.window, "invalid joint output");
                let Some(delta) = row[..count].iter().position(|&t| t != m.blank) else {
                    pos += count as i64;
                    repeats = 0;
                    continue;
                };
                pos += delta as i64;
                label = row[delta];
                ensure!((0..m.blank).contains(&label), "unknown label");
                ids.push(label);
                repeats = if delta == 0 { repeats + 1 } else { 1 };
                if repeats >= m.max_symbols {
                    pos += 1;
                    repeats = 0;
                }
                break;
            }
        }
        Ok(ids)
    }
}

fn detokenize(vocabulary: &[String], ids: &[i64]) -> Result<String> {
    let mut text = String::new();
    for &id in ids {
        let token = vocabulary.get(id as usize).context("missing wordpiece")?;
        if token == "<unk>" {
            text.push_str(" ⁇ ");
        } else {
            text.push_str(token);
        }
    }
    Ok(text.strip_prefix('▁').unwrap_or(&text).replace('▁', " "))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whitespace_and_punctuation() {
        let pieces = ["▁Доб", "рый", "▁вечер", "!"].map(String::from);
        assert_eq!(detokenize(&pieces, &[0, 1, 2, 3]).unwrap(), "Добрый вечер!");
        assert_eq!(detokenize(&pieces, &[]).unwrap(), "");
        assert!(detokenize(&pieces, &[-1]).is_err());
    }
}
