use kolonka_station::calendar::{self, Clock, Date, Parsed};
use pyo3::{exceptions::PyValueError, prelude::*};

#[pyclass(frozen, module = "kolonka_native")]
pub struct Calendar(calendar::Calendar);
#[pymethods]
impl Calendar {
    #[new]
    fn new(months: Vec<String>, weekdays: Vec<String>) -> PyResult<Self> {
        calendar::Calendar::new(months, weekdays)
            .map(Self)
            .map_err(PyValueError::new_err)
    }
    fn parse(&self, n: String, today: Date, clock: Clock) -> PyResult<Parsed> {
        self.0.parse(n, today, clock).map_err(PyValueError::new_err)
    }
}
