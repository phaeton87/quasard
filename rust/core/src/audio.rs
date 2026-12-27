use kolonka_station::audio;
use pyo3::{exceptions::PyValueError, prelude::*, types::PyBytes};

#[pyclass(module = "kolonka_native")]
#[derive(Default)]
pub struct OggDemuxer(audio::OggDemuxer);
#[pymethods]
impl OggDemuxer {
    #[new]
    fn new() -> Self {
        Self::default()
    }

    fn feed<'py>(&mut self, py: Python<'py>, data: &[u8]) -> PyResult<Vec<Bound<'py, PyBytes>>> {
        let packets = self.0.feed(data).map_err(PyValueError::new_err)?;
        Ok(packets.into_iter().map(|v| PyBytes::new(py, &v)).collect())
    }
}
#[pyfunction(signature=(data,max_chunk=32768))]
pub fn split_ogg_pages<'py>(
    py: Python<'py>,
    data: &[u8],
    max_chunk: usize,
) -> Vec<Bound<'py, PyBytes>> {
    audio::split_ogg_pages(data, max_chunk)
        .into_iter()
        .map(|v| PyBytes::new(py, v))
        .collect()
}

#[pyfunction]
pub fn frame_stream<'py>(py: Python<'py>, stream_id: u32, payload: &[u8]) -> Bound<'py, PyBytes> {
    PyBytes::new(py, &audio::frame_stream(stream_id, payload))
}

#[pyfunction]
pub fn parse_stream_frame<'py>(
    py: Python<'py>,
    data: &[u8],
) -> PyResult<(u32, Bound<'py, PyBytes>)> {
    let (id, body) = audio::parse_stream_frame(data).map_err(PyValueError::new_err)?;
    Ok((id, PyBytes::new(py, body)))
}
