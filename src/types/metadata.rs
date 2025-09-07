use crate::Collection;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Metadata {
    name: String,
    collections: Vec<Collection>,
}

impl Metadata {
    pub fn new(name: impl Into<String>, collections: Vec<Collection>) -> Self {
        Self {
            name: name.into(),
            collections,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn collections(&self) -> &[Collection] {
        &self.collections
    }

    pub fn save(
        &self,
        path: impl AsRef<std::path::Path>,
        formatter: &crate::FormatOptions,
    ) -> Result<(), crate::Error> {
        formatter.save(path, self)
    }

    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Self, crate::Error> {
        crate::FormatOptions::load(path)
    }
}
