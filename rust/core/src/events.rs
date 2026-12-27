use kolonka_station::events;
use pyo3::{exceptions::PyValueError, prelude::*, types::PyBytes};
#[pyfunction]
pub fn from_station(frame: &[u8]) -> PyResult<Option<String>> {
    Ok(events::from_station(frame)
        .map_err(PyValueError::new_err)?
        .map(|v| v.to_string()))
}
#[pyfunction]
pub fn to_station<'py>(py: Python<'py>, data: &str) -> PyResult<Option<Bound<'py, PyBytes>>> {
    let value = serde_json::from_str(data).map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(events::to_station(&value)
        .map_err(PyValueError::new_err)?
        .map(|v| PyBytes::new(py, &v)))
}
