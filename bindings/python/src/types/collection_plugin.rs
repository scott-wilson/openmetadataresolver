use pyo3::{exceptions::PyNotImplementedError, prelude::*};

#[pyclass(subclass)]
pub(crate) struct CollectionPlugin {}

#[pymethods]
impl CollectionPlugin {
    #[new]
    fn new() -> Self {
        Self {}
    }

    fn render<'py>(
        &self,
        #[allow(unused_variables)] context: Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        Err(PyNotImplementedError::new_err("render is not implemented."))
    }

    fn plugin_name(&self) -> PyResult<String> {
        Err(PyNotImplementedError::new_err(
            "plugin_name is not implemented.",
        ))
    }
}
