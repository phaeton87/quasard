use kolonka_station::session;
use pyo3::{
    exceptions::{PyIndexError, PyValueError},
    prelude::*,
    types::PyBytes,
};

#[pyclass(module = "kolonka_native")]
#[derive(Default)]
pub struct Receipts(session::Receipts);
#[pymethods]
impl Receipts {
    #[new]
    fn new() -> Self {
        Self::default()
    }
    fn remember(&mut self, session: &str, keys: Vec<String>) {
        self.0.remember(session, keys)
    }
    fn __contains__(&self, identity: (String, String)) -> bool {
        self.0.contains(identity)
    }
}
#[pyfunction]
pub fn speaker_female(data: &[u8], threshold: f64) -> bool {
    session::speaker_female(data, threshold)
}
#[pyfunction]
pub fn stream_transition(
    finalized: bool,
    action: Option<i32>,
    reason: Option<i32>,
) -> &'static str {
    session::stream_transition(finalized, action, reason)
}
#[pyfunction]
pub fn host_path<'a>(host: &'a str, path: &'a str) -> (&'a str, Option<String>) {
    session::host_path(host, path)
}

#[pyclass(module = "kolonka_native")]
#[derive(Default)]
pub struct ChatFrames(session::ChatFrames);
#[pymethods]
impl ChatFrames {
    #[new]
    fn new() -> Self {
        Self::default()
    }
    fn __len__(&self) -> usize {
        self.0.len()
    }
    fn append(&mut self, event: &str) -> PyResult<()> {
        self.0.append(event).map_err(PyValueError::new_err)
    }
    fn read<'py>(&self, py: Python<'py>, position: usize) -> PyResult<(bool, Bound<'py, PyBytes>)> {
        let (delta, bytes) = self
            .0
            .read(position)
            .ok_or_else(|| PyIndexError::new_err("missing frame"))?;
        Ok((delta, PyBytes::new(py, bytes)))
    }
    fn clear(&mut self) {
        self.0.clear();
    }
}
