use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunSummary {
    pub run_id: String,
    pub started_at: Option<DateTime<Utc>>,
    pub exp_mode: Option<String>,
    pub vlm_provider: Option<String>,
    pub image_provider: Option<String>,
    pub item_count: usize,
}

pub fn list_runs(root: &std::path::Path) -> Vec<RunSummary> {
    let runs_dir = root.join("runs");
    let Ok(entries) = std::fs::read_dir(&runs_dir) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for entry in entries.flatten() {
        if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        let dir = entry.path();
        let meta_path = dir.join("run.json");
        let mut summary = RunSummary {
            run_id: id,
            started_at: None,
            exp_mode: None,
            vlm_provider: None,
            image_provider: None,
            item_count: count_items(&dir),
        };
        if let Ok(text) = std::fs::read_to_string(&meta_path)
            && let Ok(meta) = serde_json::from_str::<RunMeta>(&text)
        {
            summary.started_at = Some(meta.started_at);
            summary.exp_mode = Some(meta.exp_mode);
            summary.vlm_provider = Some(meta.vlm_provider);
            summary.image_provider = Some(meta.image_provider);
        }
        out.push(summary);
    }
    out.sort_by_key(|x| std::cmp::Reverse(x.started_at));
    out
}

#[derive(Deserialize)]
struct RunMeta {
    #[serde(default = "Utc::now")]
    started_at: DateTime<Utc>,
    #[serde(default)]
    exp_mode: String,
    #[serde(default)]
    vlm_provider: String,
    #[serde(default)]
    image_provider: String,
}

fn count_items(run_dir: &std::path::Path) -> usize {
    let items_dir = run_dir.join("items");
    std::fs::read_dir(&items_dir)
        .map(|it| it.flatten().count())
        .unwrap_or(0)
}

pub fn read_item_ctx(
    root: &std::path::Path,
    run_id: &str,
    item_id: &str,
) -> Option<serde_json::Value> {
    let path = item_ctx_path(root, run_id, item_id);
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn item_ctx_path(root: &std::path::Path, run_id: &str, item_id: &str) -> PathBuf {
    root.join("runs")
        .join(run_id)
        .join("items")
        .join(item_id)
        .join("ctx.json")
}

pub fn list_items(root: &std::path::Path, run_id: &str) -> Vec<String> {
    let dir = root.join("runs").join(run_id).join("items");
    let mut v: Vec<String> = std::fs::read_dir(&dir)
        .map(|it| {
            it.flatten()
                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}
