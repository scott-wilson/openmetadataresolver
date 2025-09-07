use crate::Metadata;

pub trait MetadataPlugin {
    type Context;
    type Error: std::error::Error;

    fn render(&self, context: &Self::Context) -> Result<Metadata, Self::Error>;
    fn load(&self, path: impl AsRef<std::path::Path> + Send) -> Result<Metadata, Self::Error>;
    fn save(
        &self,
        path: impl AsRef<std::path::Path> + Send,
        metadata: &Metadata,
        formatter: &crate::FormatOptions,
    ) -> Result<(), Self::Error>;
    fn plugin_name<'a>(&'a self) -> Result<std::borrow::Cow<'a, str>, Self::Error>;
}
