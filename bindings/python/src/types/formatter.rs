use pyo3::prelude::*;

#[derive(Debug, Clone)]
#[pyclass]
pub(crate) struct CompressionOptions {
    pub(crate) inner: base_openmetadataresolver::CompressionOptions,
}

#[pymethods]
impl CompressionOptions {
    #[staticmethod]
    fn new_none() -> Self {
        Self {
            inner: base_openmetadataresolver::CompressionOptions::new_none(),
        }
    }

    #[staticmethod]
    fn new_gzip(level: u32) -> Self {
        Self {
            inner: base_openmetadataresolver::CompressionOptions::new_gzip(level),
        }
    }

    #[staticmethod]
    fn new_zlib(level: u32) -> Self {
        Self {
            inner: base_openmetadataresolver::CompressionOptions::new_zlib(level),
        }
    }

    #[staticmethod]
    fn new_deflate(level: u32) -> Self {
        Self {
            inner: base_openmetadataresolver::CompressionOptions::new_deflate(level),
        }
    }
}

#[derive(Debug, Clone)]
#[pyclass]
pub(crate) struct FormatOptions {
    pub(crate) inner: base_openmetadataresolver::FormatOptions,
}

#[pymethods]
impl FormatOptions {
    #[staticmethod]
    fn new_json(pretty: bool, compression: CompressionOptions) -> Self {
        Self {
            inner: base_openmetadataresolver::FormatOptions::new_json(pretty, compression.inner),
        }
    }

    #[staticmethod]
    fn new_ron(pretty: bool, compression: CompressionOptions) -> Self {
        Self {
            inner: base_openmetadataresolver::FormatOptions::new_ron(pretty, compression.inner),
        }
    }

    #[staticmethod]
    fn new_binary() -> Self {
        Self {
            inner: base_openmetadataresolver::FormatOptions::new_binary(),
        }
    }
}
