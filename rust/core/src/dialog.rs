use kolonka_station::dialog;
use pyo3::prelude::*;

#[pyclass(module = "kolonka_native")]
pub struct SentenceSplitter(dialog::SentenceSplitter);
#[pymethods]
impl SentenceSplitter {
    #[new]
    #[pyo3(signature=(first_min=12, soft_max=120, *, quick_start=false))]
    fn new(first_min: usize, soft_max: usize, quick_start: bool) -> Self {
        Self(dialog::SentenceSplitter::new(
            first_min,
            soft_max,
            quick_start,
        ))
    }
    #[getter]
    fn quick_start(&self) -> bool {
        self.0.quick_start
    }
    #[getter]
    fn first_min(&self) -> usize {
        self.0.first_min
    }
    #[getter]
    fn soft_max(&self) -> usize {
        self.0.soft_max
    }
    #[getter]
    fn count(&self) -> usize {
        self.0.count
    }
    #[getter]
    fn buf(&self) -> &str {
        &self.0.buf
    }
    fn feed(&mut self, chunk: &str) -> Vec<String> {
        self.0.feed(chunk)
    }
    fn flush(&mut self) -> Vec<String> {
        self.0.flush()
    }
}
#[pyfunction]
pub fn clean_for_speech(text: &str) -> String {
    dialog::clean_for_speech(text)
}
