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
        py: Python<'py>,
        #[allow(unused_variables)] context: Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        pyo3_async_runtimes::tokio::future_into_py::<_, PyErr>(py, async {
            Err(PyNotImplementedError::new_err("render is not implemented."))
        })
    }

    fn load<'py>(
        &self,
        py: Python<'py>,
        #[allow(unused_variables)] path: std::path::PathBuf,
    ) -> PyResult<Bound<'py, PyAny>> {
        pyo3_async_runtimes::tokio::future_into_py::<_, PyErr>(py, async {
            Err(PyNotImplementedError::new_err("load is not implemented."))
        })
    }

    fn save<'py>(
        &self,
        py: Python<'py>,
        #[allow(unused_variables)] path: std::path::PathBuf,
        #[allow(unused_variables)] metadata: &Metadata,
        #[allow(unused_variables)] formatter: &crate::FormatOptions,
    ) -> PyResult<Bound<'py, PyAny>> {
        pyo3_async_runtimes::tokio::future_into_py::<_, PyErr>(py, async {
            Err(PyNotImplementedError::new_err("load is not implemented."))
        })
    }

    fn plugin_name(&self) -> PyResult<String> {
        Err(PyNotImplementedError::new_err(
            "plugin_name is not implemented.",
        ))
    }
}
