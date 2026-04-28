//! PaperBananaBench dataset fetcher + reference catalog.
//!
//! Pulls the diagram + plot test split JSON from HuggingFace and caches it
//! locally so the Retriever agent can pick top-k references.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const HF_DIAGRAM_URL: &str =
    "https://huggingface.co/datasets/dwzhu/PaperBananaBench/resolve/main/diagram/test.json";
const HF_PLOT_URL: &str =
    "https://huggingface.co/datasets/dwzhu/PaperBananaBench/resolve/main/plot/test.json";

#[derive(Debug, thiserror::Error)]
pub enum BenchError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("http: {0}")]
    Http(String),
    #[error("parse: {0}")]
    Parse(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchItem {
    pub id: String,
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub visual_intent: Option<String>,
}

pub fn cache_dir(root: &Path) -> PathBuf {
    root.join("bench")
}

pub fn diagram_cache_path(root: &Path) -> PathBuf {
    cache_dir(root).join("diagram_test.json")
}

pub fn plot_cache_path(root: &Path) -> PathBuf {
    cache_dir(root).join("plot_test.json")
}

pub async fn fetch(root: &Path) -> Result<(usize, usize), BenchError> {
    tokio::fs::create_dir_all(cache_dir(root)).await?;
    let d = download(HF_DIAGRAM_URL, &diagram_cache_path(root)).await?;
    let p = download(HF_PLOT_URL, &plot_cache_path(root)).await?;
    Ok((d, p))
}

async fn download(url: &str, target: &Path) -> Result<usize, BenchError> {
    tracing::info!("fetching {url}");
    let bytes = reqwest::get(url)
        .await
        .map_err(|e| BenchError::Http(e.to_string()))?
        .error_for_status()
        .map_err(|e| BenchError::Http(e.to_string()))?
        .bytes()
        .await
        .map_err(|e| BenchError::Http(e.to_string()))?;
    tokio::fs::write(target, &bytes).await?;
    let parsed: Vec<BenchItem> = serde_json::from_slice(&bytes)?;
    Ok(parsed.len())
}

pub fn load_diagram(root: &Path) -> Result<Vec<BenchItem>, BenchError> {
    load(&diagram_cache_path(root))
}

pub fn load_plot(root: &Path) -> Result<Vec<BenchItem>, BenchError> {
    load(&plot_cache_path(root))
}

fn load(path: &Path) -> Result<Vec<BenchItem>, BenchError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

/// Cheap keyword-overlap retrieval. The full VLM-scored top-10 selection
/// from PaperBanana lands behind this same API once benchmarks confirm it
/// improves output quality.
pub fn retrieve_top_k(items: &[BenchItem], query: &str, k: usize) -> Vec<BenchItem> {
    let q_terms: Vec<String> = query
        .split_whitespace()
        .filter(|w| w.len() > 3)
        .map(|w| w.to_lowercase())
        .collect();
    if q_terms.is_empty() {
        return items.iter().take(k).cloned().collect();
    }
    let mut scored: Vec<(usize, &BenchItem)> = items
        .iter()
        .map(|item| {
            let hay = format!(
                "{} {}",
                item.content.as_deref().unwrap_or(""),
                item.visual_intent.as_deref().unwrap_or("")
            )
            .to_lowercase();
            let score: usize = q_terms.iter().filter(|t| hay.contains(t.as_str())).count();
            (score, item)
        })
        .filter(|(s, _)| *s > 0)
        .collect();
    scored.sort_by_key(|x| std::cmp::Reverse(x.0));
    scored.into_iter().take(k).map(|(_, i)| i.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retrieves_by_keyword_overlap() {
        let items = vec![
            BenchItem {
                id: "a".into(),
                filename: None,
                content: Some("attention head with key value query".into()),
                visual_intent: None,
            },
            BenchItem {
                id: "b".into(),
                filename: None,
                content: Some("convolutional pyramid for vision".into()),
                visual_intent: None,
            },
        ];
        let r = retrieve_top_k(&items, "attention multi-head transformer", 1);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, "a");
    }
}
