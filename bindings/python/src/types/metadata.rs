use pyo3::prelude::*;

use crate::{Collection, FormatOptions};

#[derive(Debug, Clone)]
#[pyclass]
pub(crate) struct Metadata {
    pub(crate) inner: std::sync::Arc<base_openmetadataresolver::Metadata>,
}

#[pymethods]
impl Metadata {
    #[new]
    fn new(name: &str, value: Vec<Collection>) -> Self {
        let inner = std::sync::Arc::new(base_openmetadataresolver::Metadata::new(
            name,
            value
                .into_iter()
                .map(|v| v.inner.as_ref().clone())
                .collect(),
        ));
        Self { inner }
    }

    fn name(&self) -> &str {
        self.inner.name()
    }

    fn collections(&self) -> Vec<Collection> {
        self.inner
            .collections()
            .iter()
            .map(|v| Collection {
                inner: std::sync::Arc::new(v.clone()),
            })
            .collect()
    }

    fn save(&self, path: std::path::PathBuf, formatter: FormatOptions) -> PyResult<()> {
        let metadata = self.inner.clone();
        let formatter = formatter.inner;

        match metadata.save(path, &formatter) {
            Ok(_) => Ok(()),
            Err(e) => Err(pyo3::exceptions::PyException::new_err(format!("{}", e))),
        }?;

        Ok(())
    }

    #[staticmethod]
    fn load(path: std::path::PathBuf) -> PyResult<Self> {
        match base_openmetadataresolver::Metadata::load(path) {
            Ok(metadata) => Ok(Self {
                inner: std::sync::Arc::new(metadata),
            }),
            Err(e) => Err(pyo3::exceptions::PyException::new_err(format!("{}", e))),
        }
    }
}
