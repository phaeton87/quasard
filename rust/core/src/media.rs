use kolonka_station::media;
use pyo3::{exceptions::PyValueError, prelude::*};

#[pyclass(frozen, module = "kolonka_native")]
pub struct MusicRules(media::MusicRules);
#[pymethods]
impl MusicRules {
    #[new]
    fn new(
        rules: Vec<(String, String)>,
        modifiers: Vec<String>,
        blocked: Vec<String>,
        volume: &str,
    ) -> PyResult<Self> {
        media::MusicRules::new(rules, modifiers, blocked, volume)
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    fn resolve<'a>(&'a self, text: &str, question: bool) -> Option<(&'a str, String)> {
        self.0.resolve(text, question)
    }
}
