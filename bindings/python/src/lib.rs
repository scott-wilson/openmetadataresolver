use pyo3::prelude::*;

mod types;

pub(crate) use types::{
    Collection, CollectionPlugin, CompressionOptions, FormatOptions, Metadata, MetadataPlugin,
    Value,
};

#[pymodule]
pub mod openmetadataresolver {
    #[pymodule_export]
    use super::{
        Collection, CollectionPlugin, CompressionOptions, FormatOptions, Metadata, MetadataPlugin,
    };
}
