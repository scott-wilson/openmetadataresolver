use std::io::prelude::*;

#[derive(Debug, Clone, Copy, Default)]
pub enum CompressionOptions {
    #[default]
    None,
    Gzip {
        level: u32,
    },
    Zlib {
        level: u32,
    },
    Deflate {
        level: u32,
    },
}

impl CompressionOptions {
    pub fn new_none() -> Self {
        Self::None
    }

    pub fn new_gzip(level: u32) -> Self {
        Self::Gzip { level }
    }

    pub fn new_zlib(level: u32) -> Self {
        Self::Zlib { level }
    }

    pub fn new_deflate(level: u32) -> Self {
        Self::Deflate { level }
    }

    fn compress(&self, data: &[u8]) -> Result<Vec<u8>, crate::Error> {
        match self {
            Self::None => Self::compress_none(data),
            Self::Gzip { level } => Self::compress_gzip(data, *level),
            Self::Zlib { level } => Self::compress_zlib(data, *level),
            Self::Deflate { level } => Self::compress_deflate(data, *level),
        }
    }

    fn decompress(data: &[u8]) -> Result<Vec<u8>, crate::Error> {
        if let Ok(data) = Self::decompress_gzip(data) {
            Ok(data)
        } else if let Ok(data) = Self::decompress_zlib(data) {
            Ok(data)
        } else if let Ok(data) = Self::decompress_deflate(data) {
            Ok(data)
        } else {
            Self::decompress_none(data)
        }
    }

    fn compress_none(data: &[u8]) -> Result<Vec<u8>, crate::Error> {
        Ok(data.to_vec())
    }

    fn decompress_none(data: &[u8]) -> Result<Vec<u8>, crate::Error> {
        Ok(data.to_vec())
    }

    fn compress_gzip(data: &[u8], level: u32) -> Result<Vec<u8>, crate::Error> {
        let mut encoder =
            flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(level));
        encoder.write_all(data)?;

        Ok(encoder.finish()?)
    }

    fn decompress_gzip(data: &[u8]) -> Result<Vec<u8>, crate::Error> {
        let mut decoder = flate2::read::GzDecoder::new(data);
        let mut buffer = Vec::new();
        decoder.read_to_end(buffer.as_mut())?;

        Ok(buffer)
    }

    fn compress_zlib(data: &[u8], level: u32) -> Result<Vec<u8>, crate::Error> {
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::new(level));
        encoder.write_all(data)?;

        Ok(encoder.finish()?)
    }

    fn decompress_zlib(data: &[u8]) -> Result<Vec<u8>, crate::Error> {
        let mut decoder = flate2::read::ZlibDecoder::new(data);
        let mut buffer = Vec::new();
        decoder.read_to_end(buffer.as_mut())?;

        Ok(buffer)
    }

    fn compress_deflate(data: &[u8], level: u32) -> Result<Vec<u8>, crate::Error> {
        let mut encoder =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::new(level));
        encoder.write_all(data)?;

        Ok(encoder.finish()?)
    }

    fn decompress_deflate(data: &[u8]) -> Result<Vec<u8>, crate::Error> {
        let mut decoder = flate2::read::DeflateDecoder::new(data);
        let mut buffer = Vec::new();
        decoder.read_to_end(buffer.as_mut())?;

        Ok(buffer)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum FormatOptions {
    Json {
        pretty: bool,
        compression: CompressionOptions,
    },
    Ron {
        pretty: bool,
        compression: CompressionOptions,
    },
    Binary,
}

impl FormatOptions {
    pub fn new_json(pretty: bool, compression: CompressionOptions) -> Self {
        Self::Json {
            pretty,
            compression,
        }
    }

    pub fn new_ron(pretty: bool, compression: CompressionOptions) -> Self {
        Self::Ron {
            pretty,
            compression,
        }
    }

    pub fn new_binary() -> Self {
        Self::Binary
    }

    pub(crate) fn load(path: impl AsRef<std::path::Path>) -> Result<crate::Metadata, crate::Error> {
        let data = std::fs::read(path.as_ref())?;
        let decompressed_data = CompressionOptions::decompress(&data)?;

        if let Ok(metadata) = Self::load_json(&decompressed_data) {
            Ok(metadata)
        } else if let Ok(metadata) = Self::load_ron(&decompressed_data) {
            Ok(metadata)
        } else if let Ok(metadata) = Self::load_binary(&decompressed_data) {
            Ok(metadata)
        } else {
            Err(crate::Error::UnsupportedFormat)
        }
    }

    pub(crate) fn save(
        &self,
        path: impl AsRef<std::path::Path>,
        metadata: &crate::Metadata,
    ) -> Result<(), crate::Error> {
        let data = match self {
            Self::Json {
                pretty,
                compression,
            } => Self::save_json(metadata, *pretty, compression),
            Self::Ron {
                pretty,
                compression,
            } => Self::save_ron(metadata, *pretty, compression),
            Self::Binary => Self::save_binary(metadata),
        }?;

        std::fs::write(path, data)?;
        Ok(())
    }

    fn load_json(data: &[u8]) -> Result<crate::Metadata, crate::Error> {
        serde_json::from_slice(data).map_err(crate::Error::JsonDecodeError)
    }

    fn save_json(
        metadata: &crate::Metadata,
        pretty: bool,
        compression: &CompressionOptions,
    ) -> Result<Vec<u8>, crate::Error> {
        let data = if pretty {
            serde_json::to_vec_pretty(metadata).map_err(crate::Error::JsonEncodeError)?
        } else {
            serde_json::to_vec(metadata).map_err(crate::Error::JsonEncodeError)?
        };

        compression.compress(&data)
    }

    fn load_ron(data: &[u8]) -> Result<crate::Metadata, crate::Error> {
        Ok(ron::de::from_bytes(data)?)
    }

    fn save_ron(
        metadata: &crate::Metadata,
        pretty: bool,
        compression: &CompressionOptions,
    ) -> Result<Vec<u8>, crate::Error> {
        let mut data = String::new();

        if pretty {
            ron::ser::to_writer_pretty(&mut data, metadata, Default::default())?;
        } else {
            ron::ser::to_writer(&mut data, metadata)?;
        }

        compression.compress(data.as_bytes())
    }

    fn load_binary(data: &[u8]) -> Result<crate::Metadata, crate::Error> {
        Ok(rmp_serde::from_slice(data)?)
    }

    fn save_binary(metadata: &crate::Metadata) -> Result<Vec<u8>, crate::Error> {
        Ok(rmp_serde::to_vec(metadata)?)
    }
}
