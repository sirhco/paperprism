//! PDF text + figure extraction. M0 stub — `pdf-extract` + `lopdf` integration in M2.

use std::path::Path;

use bytes::Bytes;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfDoc {
    pub text: String,
    pub figures: Vec<ExtractedFigure>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedFigure {
    pub page: u32,
    pub mime: String,
    #[serde(skip)]
    pub bytes: Bytes,
}

#[derive(Debug, thiserror::Error)]
pub enum PdfError {
    #[error("not implemented in M0")]
    NotImplemented,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

pub fn extract(_path: &Path) -> Result<PdfDoc, PdfError> {
    Err(PdfError::NotImplemented)
}
