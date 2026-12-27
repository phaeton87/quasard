const CAPTURE: &[u8; 4] = b"OggS";
const HEADER: usize = 27;
const MAX_PACKET: usize = 16 * 1024 * 1024;

fn page(data: &[u8]) -> Option<(&[u8], usize)> {
    if !data.starts_with(CAPTURE) {
        return None;
    }
    let end = HEADER + usize::from(*data.get(26)?);
    let segments = data.get(HEADER..end)?;
    let size = end + segments.iter().map(|&x| usize::from(x)).sum::<usize>();
    (data.len() >= size).then_some((segments, size))
}

#[derive(Default)]
pub struct OggDemuxer {
    buf: Vec<u8>,
    partial: Vec<u8>,
}

impl OggDemuxer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, data: &[u8]) -> Result<Vec<Vec<u8>>, &'static str> {
        self.buf.extend_from_slice(data);
        let mut out = Vec::new();
        let mut pos = 0;
        while self.buf.len() - pos >= HEADER {
            let Some(offset) = self.buf[pos..].windows(4).position(|b| b == CAPTURE) else {
                // Keep a possible prefix of the next capture pattern.
                pos = self.buf.len() - 3;
                break;
            };
            pos += offset;
            let Some((segments, total)) = page(&self.buf[pos..]) else {
                break;
            };
            let mut cursor = pos + HEADER + segments.len();
            for &len in segments {
                let end = cursor + len as usize;
                if self.partial.len() + len as usize > MAX_PACKET {
                    self.buf.clear();
                    self.partial.clear();
                    return Err("oversized ogg packet");
                }
                self.partial.extend_from_slice(&self.buf[cursor..end]);
                cursor = end;
                if len < 255 {
                    out.push(std::mem::take(&mut self.partial));
                }
            }
            pos += total;
        }
        self.buf.drain(..pos);
        Ok(out)
    }
}

pub fn split_ogg_pages(data: &[u8], max_chunk: usize) -> Vec<&[u8]> {
    let mut chunks = Vec::new();
    let (mut start, mut pos) = (0, 0);
    while pos < data.len() {
        let size = page(&data[pos..]).map_or(data.len() - pos, |(_, n)| n);
        if pos > start && pos - start + size > max_chunk {
            chunks.push(&data[start..pos]);
            start = pos;
        }
        pos += size;
    }
    if start < data.len() {
        chunks.push(&data[start..]);
    }
    chunks
}

pub fn frame_stream(stream_id: u32, payload: &[u8]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(4 + payload.len());
    buf.extend(stream_id.to_be_bytes());
    buf.extend_from_slice(payload);
    buf
}

pub fn parse_stream_frame(data: &[u8]) -> Result<(u32, &[u8]), &'static str> {
    let (id, body) = data.split_first_chunk::<4>().ok_or("short stream frame")?;
    Ok((u32::from_be_bytes(*id), body))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make_page(size: u8, value: u8) -> Vec<u8> {
        let mut page = vec![0; HEADER];
        page[..4].copy_from_slice(CAPTURE);
        page[26] = 1;
        page.push(size);
        page.extend(vec![value; size as usize]);
        page
    }
    #[test]
    fn segmented_packet() {
        let data = [make_page(255, 42), make_page(2, 8)].concat();
        let parts = split_ogg_pages(&data, 284);
        assert_eq!(parts.len(), 2);
        let mut demux = OggDemuxer::new();
        let mut output = Vec::new();
        for byte in data {
            output.extend(demux.feed(&[byte]).unwrap());
        }
        assert_eq!(output, vec![[vec![42; 255], vec![8; 2]].concat()]);
        let wrapped = frame_stream(0xf1010203, &output[0]);
        assert_eq!(
            parse_stream_frame(&wrapped).unwrap(),
            (0xf1010203, output[0].as_slice())
        );
        assert!(parse_stream_frame(&wrapped[..3]).is_err());
    }
}
