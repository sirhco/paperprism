use bytes::Bytes;
use serde::{Deserialize, Serialize};

/// A piece of multimodal content sent to a VLM provider.
///
/// Stored without base64 encoding; conversion happens at the provider boundary.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ContentPart {
    Text(String),
    Image(ImageData),
}

/// Raw image bytes plus MIME type.
///
/// Persisted in JSON via a file-path reference, not inline — so this type is
/// not normally serialized. The default derive serializes `bytes` as a number
/// array, which is fine for tests/round-trips.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageData {
    pub bytes: Vec<u8>,
    pub mime: String,
}

impl ImageData {
    pub fn new(bytes: impl Into<Vec<u8>>, mime: impl Into<String>) -> Self {
        Self {
            bytes: bytes.into(),
            mime: mime.into(),
        }
    }

    pub fn as_bytes(&self) -> Bytes {
        Bytes::from(self.bytes.clone())
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}
