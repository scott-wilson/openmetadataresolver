use crate::Metadata;
use pyo3::{exceptions::PyNotImplementedError, prelude::*};

#[pyclass(subclass)]
pub(crate) struct MetadataPlugin {}

#[pymethods]
impl MetadataPlugin {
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

    fn load<'py>(
        &self,
        #[allow(unused_variables)] path: std::path::PathBuf,
    ) -> PyResult<Bound<'py, PyAny>> {
        Err(PyNotImplementedError::new_err("load is not implemented."))
    }

    fn save<'py>(
        &self,
        #[allow(unused_variables)] path: std::path::PathBuf,
        #[allow(unused_variables)] metadata: &Metadata,
        #[allow(unused_variables)] formatter: &crate::FormatOptions,
    ) -> PyResult<Bound<'py, PyAny>> {
        Err(PyNotImplementedError::new_err("load is not implemented."))
    }

    fn plugin_name(&self) -> PyResult<String> {
        Err(PyNotImplementedError::new_err(
            "plugin_name is not implemented.",
        ))
    }
}
