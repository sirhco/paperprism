//! Run filesystem layout + write helpers + ndjson event sink.
//!
//! ```text
//! ~/.paperprism/runs/<run-id>/
//! ├── manifest.json
//! ├── run.json
//! ├── events.ndjson
//! ├── items/<item-id>/
//! │   ├── ctx.json
//! │   ├── plan.json
//! │   ├── style.json
//! │   ├── iterations/{N.json, N.png}
//! │   └── eval.json
//! └── feedback/<timestamp>.md
//! ```

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use paperprism_core::{EventSink, PipelineEvent, RunContext};
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;

#[derive(Debug, thiserror::Error)]
pub enum PersistError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialize: {0}")]
    Serialize(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunMetaFile {
    pub run_id: String,
    pub started_at: DateTime<Utc>,
    pub exp_mode: String,
    pub vlm_provider: String,
    pub vlm_model: String,
    pub image_provider: String,
    pub image_model: String,
}

#[derive(Debug, Clone)]
pub struct RunPaths {
    pub root: PathBuf,
    pub run_id: String,
}

impl RunPaths {
    pub fn new(root: impl Into<PathBuf>, run_id: impl Into<String>) -> Self {
        Self {
            root: root.into(),
            run_id: run_id.into(),
        }
    }

    pub fn run_dir(&self) -> PathBuf {
        self.root.join("runs").join(&self.run_id)
    }

    pub fn manifest(&self) -> PathBuf {
        self.run_dir().join("manifest.json")
    }

    pub fn run_meta(&self) -> PathBuf {
        self.run_dir().join("run.json")
    }

    pub fn events(&self) -> PathBuf {
        self.run_dir().join("events.ndjson")
    }

    pub fn item_dir(&self, item_id: &str) -> PathBuf {
        self.run_dir().join("items").join(item_id)
    }

    pub fn item_ctx(&self, item_id: &str) -> PathBuf {
        self.item_dir(item_id).join("ctx.json")
    }

    pub fn iteration(&self, item_id: &str, round: u32, ext: &str) -> PathBuf {
        self.item_dir(item_id)
            .join("iterations")
            .join(format!("{round}.{ext}"))
    }

    pub fn ensure_run_dir(&self) -> Result<(), PersistError> {
        std::fs::create_dir_all(self.run_dir())?;
        Ok(())
    }

    pub fn ensure_item_dir(&self, item_id: &str) -> Result<(), PersistError> {
        std::fs::create_dir_all(self.item_dir(item_id).join("iterations"))?;
        Ok(())
    }
}

pub fn default_root() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        Path::new(&home).join(".paperprism")
    } else {
        PathBuf::from(".paperprism")
    }
}

/// Atomic JSON write — writes to a temp sibling then renames.
pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), PersistError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    serde_json::to_writer_pretty(&mut f, value)?;
    drop(f);
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn write_run_meta(paths: &RunPaths, meta: &RunMetaFile) -> Result<(), PersistError> {
    paths.ensure_run_dir()?;
    write_json_atomic(&paths.run_meta(), meta)
}

pub fn write_item_ctx(paths: &RunPaths, ctx: &RunContext) -> Result<(), PersistError> {
    paths.ensure_item_dir(&ctx.run_meta.item_id)?;
    write_json_atomic(&paths.item_ctx(&ctx.run_meta.item_id), ctx)
}

/// Append-only ndjson event sink. One file per run, shared across items.
pub struct NdjsonEventSink {
    inner: Arc<Mutex<tokio::fs::File>>,
}

impl NdjsonEventSink {
    pub async fn create(paths: &RunPaths) -> Result<Self, PersistError> {
        paths.ensure_run_dir()?;
        let f = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(paths.events())
            .await?;
        Ok(Self {
            inner: Arc::new(Mutex::new(f)),
        })
    }

    pub fn handle(&self) -> NdjsonEventHandle {
        NdjsonEventHandle {
            inner: self.inner.clone(),
        }
    }
}

#[derive(Clone)]
pub struct NdjsonEventHandle {
    inner: Arc<Mutex<tokio::fs::File>>,
}

#[async_trait]
impl EventSink for NdjsonEventHandle {
    async fn emit(&mut self, event: PipelineEvent) {
        let line = match serde_json::to_string(&event) {
            Ok(s) => s,
            Err(_) => return,
        };
        let mut f = self.inner.lock().await;
        let _ = f.write_all(line.as_bytes()).await;
        let _ = f.write_all(b"\n").await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperprism_core::{SourceInputs, TaskKind};

    #[test]
    fn paths_layout() {
        let p = RunPaths::new("/tmp/pp", "01ABC");
        assert!(p.run_dir().ends_with("runs/01ABC"));
        assert!(p.iteration("foo", 2, "png").ends_with("iterations/2.png"));
    }

    #[test]
    fn writes_ctx_atomic() {
        let tmp = tempdir();
        let paths = RunPaths::new(&tmp, "r1");
        let ctx = RunContext::new(
            TaskKind::Diagram,
            SourceInputs {
                caption: Some("c".into()),
                ..Default::default()
            },
            "item-x",
        );
        write_item_ctx(&paths, &ctx).unwrap();
        let path = paths.item_ctx("item-x");
        assert!(path.exists());
    }

    fn tempdir() -> PathBuf {
        let d = std::env::temp_dir().join(format!("pp-test-{}", ulid::Ulid::new()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
}
