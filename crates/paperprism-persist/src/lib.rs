//! Run filesystem layout + resume. M0: just defines the path conventions.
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
//! │   ├── iterations/{N.json, N.jpg}
//! │   └── eval.json
//! └── feedback/<timestamp>.md
//! ```

use std::path::{Path, PathBuf};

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

    pub fn iteration(&self, item_id: &str, round: u32, ext: &str) -> PathBuf {
        self.item_dir(item_id)
            .join("iterations")
            .join(format!("{round}.{ext}"))
    }
}

pub fn default_root() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        Path::new(&home).join(".paperprism")
    } else {
        PathBuf::from(".paperprism")
    }
}
