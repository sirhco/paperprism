//! PDF text extraction. M2: pure-Rust via `pdf-extract`.
//!
//! Figure (image) extraction lands later — `lopdf` walking `/Image` XObjects
//! requires more care for color spaces and is gated behind a future
//! `figures` feature.

use std::path::Path;

use bytes::Bytes;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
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
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("extract: {0}")]
    Extract(String),
}

pub fn extract(path: &Path) -> Result<PdfDoc, PdfError> {
    let text = pdf_extract::extract_text(path).map_err(|e| PdfError::Extract(e.to_string()))?;
    let figures = extract_figures(path).unwrap_or_default();
    Ok(PdfDoc { text, figures })
}

#[cfg(feature = "figures")]
fn extract_figures(path: &Path) -> Result<Vec<ExtractedFigure>, PdfError> {
    use lopdf::{Document, Object};
    let doc = Document::load(path).map_err(|e| PdfError::Extract(e.to_string()))?;
    let mut figures = Vec::new();
    for (object_id, obj) in &doc.objects {
        let stream = match obj {
            Object::Stream(s) => s,
            _ => continue,
        };
        let dict = &stream.dict;
        let subtype = dict.get(b"Subtype").ok().and_then(|o| o.as_name().ok());
        if subtype != Some(b"Image") {
            continue;
        }
        let filter = dict.get(b"Filter").ok().and_then(|o| o.as_name().ok());
        let mime = match filter {
            Some(b"DCTDecode") => "image/jpeg",
            Some(b"FlateDecode") | Some(b"LZWDecode") => "image/png",
            _ => "application/octet-stream",
        };
        figures.push(ExtractedFigure {
            page: object_id.0,
            mime: mime.into(),
            bytes: bytes::Bytes::from(stream.content.clone()),
        });
    }
    Ok(figures)
}

#[cfg(not(feature = "figures"))]
fn extract_figures(_path: &Path) -> Result<Vec<ExtractedFigure>, PdfError> {
    Ok(Vec::new())
}

/// Extract relevant excerpts heuristically — splits on blank lines, scores each
/// chunk by keyword overlap with the query, returns top-k.
pub fn relevant_excerpts(text: &str, query: &str, k: usize) -> Vec<String> {
    if query.trim().is_empty() {
        return text
            .split("\n\n")
            .filter(|c| !c.trim().is_empty())
            .take(k)
            .map(|s| s.trim().to_string())
            .collect();
    }
    let q_terms: Vec<String> = query
        .split_whitespace()
        .filter(|w| w.len() > 3)
        .map(|w| w.to_lowercase())
        .collect();
    let mut scored: Vec<(usize, &str)> = text
        .split("\n\n")
        .filter(|c| c.trim().len() > 40)
        .map(|chunk| {
            let lc = chunk.to_lowercase();
            let score: usize = q_terms.iter().filter(|t| lc.contains(t.as_str())).count();
            (score, chunk)
        })
        .filter(|(score, _)| *score > 0)
        .collect();
    scored.sort_by_key(|x| std::cmp::Reverse(x.0));
    scored
        .into_iter()
        .take(k)
        .map(|(_, c)| c.trim().to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_path_errors() {
        let e = extract(Path::new("/nonexistent/file.pdf"));
        assert!(e.is_err());
    }

    #[test]
    fn excerpts_pick_keyword_chunks() {
        let text = "intro paragraph here, generic words.\n\nthe attention mechanism uses softmax over query/key dot products.\n\nrandom unrelated material about cooking pasta and tomatoes.";
        let out = relevant_excerpts(text, "attention softmax", 2);
        assert!(!out.is_empty());
        assert!(out[0].contains("attention"));
    }

    #[test]
    fn empty_query_returns_first_chunks() {
        let text = "alpha\n\nbeta\n\ngamma";
        let out = relevant_excerpts(text, "", 2);
        assert_eq!(out.len(), 2);
    }
}
