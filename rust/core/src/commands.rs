use kolonka_station::commands;
use pyo3::{exceptions::PyValueError, prelude::*};
use std::collections::HashMap;
#[pyclass(frozen, module = "kolonka_native")]
pub struct Numbers(commands::Numbers);
#[pymethods]
impl Numbers {
    #[new]
    fn new(values: HashMap<String, u64>) -> Self {
        Self(commands::Numbers::new(values))
    }
    fn spoken(&self, text: &str) -> String {
        self.0.spoken(text)
    }
    fn single(&self, words: &str) -> Option<u64> {
        self.0.single(words)
    }
}
#[pyfunction]
pub fn duration(text: &str) -> Option<f64> {
    commands::duration(text)
}
#[pyfunction]
pub fn interval(text: &str) -> (Option<f64>, String) {
    commands::interval(text)
}

#[pyclass(frozen, module = "kolonka_native")]
pub struct ScenarioRules(commands::ScenarioRules);
#[pymethods]
impl ScenarioRules {
    #[new]
    fn new(
        patterns: Vec<Vec<String>>,
        negation: &str,
        quiet: &str,
        room: &str,
        ambiguous: &str,
    ) -> PyResult<Self> {
        commands::ScenarioRules::new(patterns, negation, quiet, room, ambiguous)
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    fn classify(&self, text: &str) -> (&'static str, Option<usize>, bool) {
        self.0.classify(text)
    }
}
