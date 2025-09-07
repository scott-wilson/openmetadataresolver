use crate::Value;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Collection {
    name: String,
    value: Value,
}

impl Collection {
    pub fn new(name: impl Into<String>, value: Value) -> Self {
        Self {
            name: name.into(),
            value,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn value(&self) -> &Value {
        &self.value
    }
}
