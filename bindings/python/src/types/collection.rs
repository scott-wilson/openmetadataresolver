use crate::Value;
use pyo3::prelude::*;

#[derive(Debug, Clone)]
#[pyclass]
pub(crate) struct Collection {
    pub(crate) inner: std::sync::Arc<base_openmetadataresolver::Collection>,
}

#[pymethods]
impl Collection {
    #[new]
    fn new(name: &str, value: Value) -> Self {
        let inner = std::sync::Arc::new(base_openmetadataresolver::Collection::new(name, value.inner));
        Self { inner }
    }

    fn name(&self) -> &str {
        self.inner.name()
    }

    fn value(&self) -> Value {
        Value {
            inner: self.inner.value().clone(),
        }
    }
}
