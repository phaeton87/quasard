use pyo3::{exceptions::PyValueError, prelude::*, types::PyBytes};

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

#[pyclass(module = "kolonka_native")]
#[derive(Default)]
pub struct OggDemuxer {
    buf: Vec<u8>,
    partial: Vec<u8>,
}

#[pymethods]
impl OggDemuxer {
    #[new]
    fn new() -> Self {
        Self::default()
    }

    fn feed<'py>(&mut self, py: Python<'py>, data: &[u8]) -> PyResult<Vec<Bound<'py, PyBytes>>> {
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
                    return Err(PyValueError::new_err("oversized ogg packet"));
                }
                self.partial.extend_from_slice(&self.buf[cursor..end]);
                cursor = end;
                if len < 255 {
                    out.push(PyBytes::new(py, &self.partial));
                    self.partial.clear();
                }
            }
            pos += total;
        }
        self.buf.drain(..pos);
        Ok(out)
    }
}

#[pyfunction(signature=(data,max_chunk=32768))]
pub fn split_ogg_pages<'py>(
    py: Python<'py>,
    data: &[u8],
    max_chunk: usize,
) -> Vec<Bound<'py, PyBytes>> {
    let mut chunks = Vec::new();
    let (mut start, mut pos) = (0, 0);
    while pos < data.len() {
        let size = page(&data[pos..]).map_or(data.len() - pos, |(_, n)| n);
        if pos > start && pos - start + size > max_chunk {
            chunks.push(PyBytes::new(py, &data[start..pos]));
            start = pos;
        }
        pos += size;
    }
    if start < data.len() {
        chunks.push(PyBytes::new(py, &data[start..]));
    }
    chunks
}

#[pyfunction]
pub fn frame_stream<'py>(
    py: Python<'py>,
    stream_id: u32,
    payload: &[u8],
) -> PyResult<Bound<'py, PyBytes>> {
    PyBytes::new_with(py, payload.len() + 4, |buf| {
        buf[..4].copy_from_slice(&stream_id.to_be_bytes());
        buf[4..].copy_from_slice(payload);
        Ok(())
    })
}

#[pyfunction]
pub fn parse_stream_frame<'py>(
    py: Python<'py>,
    data: &[u8],
) -> PyResult<(u32, Bound<'py, PyBytes>)> {
    let (id, body) = data
        .split_first_chunk::<4>()
        .ok_or_else(|| PyValueError::new_err("short stream frame"))?;
    Ok((u32::from_be_bytes(*id), PyBytes::new(py, body)))
}
