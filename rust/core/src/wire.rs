use kolonka_station::wire;
use pyo3::{exceptions::PyValueError, prelude::*, types::PyBytes};
#[pyfunction]
pub fn decode(frame: &[u8], client: bool) -> PyResult<String> {
    Ok(wire::read(frame, client)
        .map_err(PyValueError::new_err)?
        .to_string())
}
#[pyfunction]
pub fn encode<'py>(py: Python<'py>, data: &str, client: bool) -> PyResult<Bound<'py, PyBytes>> {
    let value = serde_json::from_str(data).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let bytes = wire::to_wire(value, client).map_err(PyValueError::new_err)?;
    Ok(PyBytes::new(py, &bytes))
}
