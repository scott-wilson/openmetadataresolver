use crate::Collection;

pub trait CollectionPlugin {
    type Context;
    type Error: std::error::Error;

    fn render(&self, context: &Self::Context) -> Result<Collection, Self::Error>;
    fn plugin_name<'a>(&'a self) -> Result<std::borrow::Cow<'a, str>, Self::Error>;
}
