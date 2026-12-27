use kolonka_station::endpoint;
use pyo3::prelude::*;

#[pyclass(module = "kolonka_native")]
#[derive(Default)]
pub struct Endpoint(endpoint::Endpoint);

#[pymethods]
impl Endpoint {
    #[new]
    fn new() -> Self {
        Self::default()
    }
    #[getter]
    fn started(&self) -> bool {
        self.0.started
    }
    fn feed(&mut self, flags: Vec<bool>, skip: usize) -> bool {
        self.0.feed(flags, skip)
    }
    fn finished(&self, duration: usize, max_ms: usize, timeout_ms: usize, need: usize) -> bool {
        self.0.finished(duration, max_ms, timeout_ms, need)
    }
}

#[pyfunction]
pub fn last_voice(flags: Vec<bool>, start: usize, hints: Vec<bool>) -> Option<usize> {
    endpoint::last_voice(flags, start, hints)
}

#[pyfunction]
pub fn speech_ranges(
    flags: Vec<bool>,
    start: usize,
    hints: Vec<bool>,
    pad: usize,
    gap: usize,
    win: usize,
    samples: usize,
) -> Vec<(usize, usize)> {
    endpoint::speech_ranges(flags, start, hints, pad, gap, win, samples)
}
