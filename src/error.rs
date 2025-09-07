#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO error: {0}")]
    IOError(#[from] std::io::Error),
    #[error("JSON encode error: {0}")]
    JsonEncodeError(serde_json::Error),
    #[error("JSON decode error: {0}")]
    JsonDecodeError(serde_json::Error),
    #[error("Ron encode error: {0}")]
    RonEncodeError(#[from] ron::error::Error),
    #[error("Ron decode error: {0}")]
    RonDecodeError(#[from] ron::error::SpannedError),
    #[error("Ron encode error: {0}")]
    BinaryEncodeError(#[from] rmp_serde::encode::Error),
    #[error("Ron decode error: {0}")]
    BinaryDecodeError(#[from] rmp_serde::decode::Error),
    #[error("Format is unsupported")]
    UnsupportedFormat,
}
