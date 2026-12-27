//! The station uses mono Ogg Opus with a 48 kHz granule clock.
//! Decoder output goes straight to the 16 kHz VAD and ASR.
use super::*;
use kolonka_station::audio::OggDemuxer;
use std::{ffi::c_void, ptr::NonNull};
#[link(name = "libopus.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn opus_decoder_create(rate: i32, channels: i32, error: *mut i32) -> *mut c_void;
    fn opus_decode_float(
        ptr: *mut c_void,
        data: *const u8,
        size: i32,
        pcm: *mut f32,
        n: i32,
        fec: i32,
    ) -> i32;
    fn opus_decoder_destroy(ptr: *mut c_void);
    fn opus_encoder_create(rate: i32, channels: i32, app: i32, error: *mut i32) -> *mut c_void;
    fn opus_encode_float(
        ptr: *mut c_void,
        pcm: *const f32,
        n: i32,
        data: *mut u8,
        size: i32,
    ) -> i32;
    fn opus_encoder_destroy(ptr: *mut c_void);
}
pub struct Decoder {
    state: NonNull<c_void>,
    demux: OggDemuxer,
    skip: usize,
    ready: bool,
}
// The handle is owned by one input and all libopus calls require exclusive access.
unsafe impl Send for Decoder {}
impl Drop for Decoder {
    fn drop(&mut self) {
        unsafe { opus_decoder_destroy(self.state.as_ptr()) }
    }
}
impl Decoder {
    pub fn new() -> Result<Self> {
        let mut error = 0;
        let state = NonNull::new(unsafe { opus_decoder_create(16000, 1, &mut error) })
            .context("opus decoder")?;
        Ok(Self {
            state,
            demux: OggDemuxer::new(),
            skip: 0,
            ready: false,
        })
    }
    pub fn feed(&mut self, data: &[u8], target: &mut Vec<f32>) -> Result<()> {
        for packet in self.demux.feed(data).map_err(anyhow::Error::msg)? {
            if packet.starts_with(b"OpusHead") {
                ensure!(
                    packet.len() >= 19 && (1..=2).contains(&packet[9]),
                    "invalid opus header"
                );
                self.skip = u16::from_le_bytes([packet[10], packet[11]]) as usize / 3;
                self.ready = true;
                continue;
            }
            if !self.ready || packet.starts_with(b"OpusTags") || packet.is_empty() {
                continue;
            }
            let mut pcm = [0f32; 1920];
            // One channel and capacity for the maximum (120 ms) decoded packet.
            let n = unsafe {
                opus_decode_float(
                    self.state.as_ptr(),
                    packet.as_ptr(),
                    packet.len().try_into()?,
                    pcm.as_mut_ptr(),
                    1920,
                    0,
                )
            };
            ensure!(n >= 0, "invalid opus packet");
            let skip = self.skip.min(n as usize);
            self.skip -= skip;
            ensure!(
                target.len() + n as usize - skip <= 24 * 16000,
                "input too long"
            );
            target.extend_from_slice(&pcm[skip..n as usize]);
        }
        Ok(())
    }
}
struct Encoder(NonNull<c_void>);
impl Drop for Encoder {
    fn drop(&mut self) {
        unsafe { opus_encoder_destroy(self.0.as_ptr()) }
    }
}
fn page(out: &mut Vec<u8>, id: u32, index: u32, flags: u8, granule: u64, packet: &[u8]) {
    let start = out.len();
    out.extend_from_slice(b"OggS\0");
    out.push(flags);
    out.extend_from_slice(&granule.to_le_bytes());
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&index.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.push((packet.len() / 255 + 1) as u8);
    out.extend(std::iter::repeat_n(255, packet.len() / 255));
    out.push((packet.len() % 255) as u8);
    out.extend_from_slice(packet);
    let mut crc = 0u32;
    for b in &out[start..] {
        crc ^= u32::from(*b) << 24;
        for _ in 0..8 {
            crc = (crc << 1)
                ^ if crc & 0x8000_0000 != 0 {
                    0x04c1_1db7
                } else {
                    0
                };
        }
    }
    out[start + 22..start + 26].copy_from_slice(&crc.to_le_bytes());
}

pub struct Stream {
    enc: Encoder,
    id: u32,
    index: u32,
    samples: u64,
    tail: Vec<f32>,
}
// A stream is moved between executor threads but never shared. Repeated
// calls to libopus on this handle are serialized by the exclusive borrow.
unsafe impl Send for Stream {}
impl Stream {
    pub fn new() -> Result<Self> {
        let mut err = 0;
        let enc = Encoder(
            NonNull::new(unsafe { opus_encoder_create(48000, 1, 2049, &mut err) })
                .context("opus encoding failed")?,
        );
        Ok(Self {
            enc,
            id: uuid::Uuid::new_v4().as_u128() as u32,
            index: 0,
            samples: 0,
            tail: vec![],
        })
    }
    pub fn push(&mut self, pcm: &[f32], rate: usize) -> Result<Vec<u8>> {
        ensure!(
            (8000..=96000).contains(&rate) && !pcm.is_empty() && pcm.len() <= rate * 180,
            "invalid synthesis rate or size"
        );
        let length = pcm.len() * 48000 / rate;
        self.samples += length as u64;
        ensure!(self.samples <= 48000 * 600, "audio too long");
        self.tail.reserve(length);
        for i in 0..length {
            let pos = i * rate;
            let n = pos / 48000;
            let a = pcm[n];
            let b = pcm.get(n + 1).copied().unwrap_or_default();
            self.tail
                .push(a + (b - a) * ((pos % 48000) as f32 / 48000.));
        }
        self.pages(false)
    }
    pub fn finish(mut self) -> Result<Vec<u8>> {
        self.tail
            .resize((self.tail.len() + 312).div_ceil(960) * 960, 0.);
        self.pages(true)
    }
    fn pages(&mut self, eos: bool) -> Result<Vec<u8>> {
        let mut out = vec![];
        if self.index == 0 {
            page(
                &mut out,
                self.id,
                0,
                2,
                0,
                b"OpusHead\x01\x01\x38\x01\x80\xbb\x00\x00\x00\x00\x00",
            );
            page(
                &mut out,
                self.id,
                1,
                0,
                0,
                b"OpusTags\x07\x00\x00\x00kolonka\x00\x00\x00\x00",
            );
            self.index = 2;
        }
        let mut packet = [0u8; 4000];
        let (chunks, _) = self.tail.as_chunks::<960>();
        for (n, frame) in chunks.iter().enumerate() {
            let size = unsafe {
                opus_encode_float(
                    self.enc.0.as_ptr(),
                    frame.as_ptr(),
                    960,
                    packet.as_mut_ptr(),
                    4000,
                )
            };
            ensure!(size > 0, "opus encoding failed");
            let last = eos && n + 1 == chunks.len();
            let pos = if last {
                self.samples + 312
            } else {
                u64::from(self.index - 1) * 960
            };
            page(
                &mut out,
                self.id,
                self.index,
                if last { 4 } else { 0 },
                pos,
                &packet[..size as usize],
            );
            self.index += 1;
        }
        self.tail.drain(..chunks.len() * 960);
        Ok(out)
    }
}
#[cfg(test)]
pub fn encode(pcm: &[f32], rate: usize) -> Result<Vec<u8>> {
    let mut stream = Stream::new()?;
    let mut data = stream.push(pcm, rate)?;
    data.extend_from_slice(&stream.finish()?);
    Ok(data)
}
pub fn samples(data: &[u8]) -> Result<(Vec<f32>, usize)> {
    ensure!(
        data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WAVE"),
        "expected WAV"
    );
    let mut pos = 12;
    let mut rate = 0;
    while let Some(h) = data.get(pos..pos + 8) {
        let len = u32::from_le_bytes(h[4..8].try_into()?) as usize;
        pos += 8;
        let chunk = data.get(pos..pos + len).context("truncated WAV")?;
        match &h[..4] {
            b"fmt " => {
                ensure!(
                    len >= 16 && chunk[..4] == [1, 0, 1, 0] && chunk[14..16] == [16, 0],
                    "expected mono PCM16"
                );
                rate = u32::from_le_bytes(chunk[4..8].try_into()?) as usize;
            }
            b"data" => {
                let pcm: Vec<_> = chunk
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|p| i16::from_le_bytes([p[0], p[1]]) as f32 / 32768.)
                    .collect();
                ensure!(
                    (8000..=96000).contains(&rate) && !pcm.is_empty() && pcm.len() <= rate * 180,
                    "invalid synthesis rate or size"
                );
                return Ok((pcm, rate));
            }
            _ => {}
        }
        pos += len + (len % 2);
    }
    anyhow::bail!("missing PCM")
}

#[cfg(test)]
pub fn wav(data: &[u8]) -> Result<Vec<u8>> {
    let (pcm, rate) = samples(data)?;
    encode(&pcm, rate)
}
#[test]
fn single_logical_stream() -> Result<()> {
    let mut stream = Stream::new()?;
    let mut data = stream.push(&vec![0.2; 16000], 16000)?;
    data.extend(stream.push(&vec![0.1; 24000], 24000)?);
    data.extend(stream.finish()?);
    assert_eq!(data.windows(8).filter(|p| *p == b"OpusHead").count(), 1);
    let mut samples = vec![];
    Decoder::new()?.feed(&data, &mut samples)?;
    assert!((32000..=32320).contains(&samples.len()));
    assert!(wav(b"no wav").is_err());
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() -> Result<()> {
        let signal: Vec<_> = (0..24000).map(|n| 0.4 * (n as f32 * 0.12).sin()).collect();
        let encoded = encode(&signal, 24000)?;
        let mut decoder = Decoder::new()?;
        let mut out = vec![];
        for part in encoded.chunks(17) {
            decoder.feed(part, &mut out)?;
        }
        assert!((16000..=16320).contains(&out.len()));
        assert!(out.iter().any(|x| *x > 0.2));
        Ok(())
    }
}
