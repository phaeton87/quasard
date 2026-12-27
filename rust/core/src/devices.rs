use kolonka_station::devices::{self, Cleaning};
use pyo3::{exceptions::PyValueError, prelude::*};
use std::collections::HashMap;
#[pyclass(frozen, module = "kolonka_native")]
pub struct Commands(devices::Commands);
#[pymethods]
impl Commands {
    #[new]
    fn new(source: Vec<(String, String)>) -> PyResult<Self> {
        devices::Commands::new(source)
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    fn lookup(&self, text: &str) -> Option<(String, String)> {
        self.0.lookup(text)
    }
}
#[pyclass(frozen, module = "kolonka_native")]
pub struct Vacuum(devices::Vacuum);
#[pymethods]
impl Vacuum {
    #[new]
    fn new(rooms: HashMap<String, String>, controls: Vec<(String, String)>) -> PyResult<Self> {
        devices::Vacuum::new(rooms, controls)
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    fn resolve(&self, input: &str) -> Option<Cleaning> {
        self.0.resolve(input)
    }
}
#[pyfunction]
pub fn lotok(text: &str) -> bool {
    devices::lotok(text)
}
#[pyfunction]
pub fn title_stems(title: &str) -> Vec<String> {
    devices::title_stems(title)
}
#[pyfunction]
pub fn music_score(query: &str, name: &str) -> u8 {
    devices::music_score(query, name)
}
#[pyfunction]
pub fn result_phrase(kind: &str, matched: &Bound<'_, PyAny>) -> PyResult<String> {
    let part = |index: usize| matched.get_item(index)?.extract::<String>();
    let pair = if matches!(kind, "tv" | "clean") {
        (part(1)?, part(2)?)
    } else {
        Default::default()
    };
    devices::result_phrase(kind, &pair.0, &pair.1).map_err(PyValueError::new_err)
}
#[pyfunction]
pub fn focus_deadline(clock: &Bound<'_, PyAny>, ttl: f64) -> PyResult<f64> {
    Ok(clock.call_method0("monotonic")?.extract::<f64>()? + ttl)
}
