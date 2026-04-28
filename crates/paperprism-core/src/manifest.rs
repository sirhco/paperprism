use std::path::{Path, PathBuf};

use garde::Validate;
use serde::{Deserialize, Serialize};

use crate::context::TaskKind;
use crate::exp_mode::ExpMode;
use crate::provider::ProviderId;

/// Top-level manifest for batch generation.
///
/// Same schema for diagram and plot batches; per-item `task` overrides default.
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Manifest {
    #[garde(range(min = 1, max = 1))]
    pub version: u32,

    #[garde(dive)]
    pub defaults: ManifestDefaults,

    #[garde(length(min = 1))]
    #[garde(dive)]
    pub items: Vec<ManifestItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ManifestDefaults {
    #[garde(skip)]
    pub task: TaskKind,

    #[garde(skip)]
    pub exp_mode: ExpMode,

    #[garde(skip)]
    pub vlm: ProviderRef,

    #[garde(skip)]
    pub image_gen: ProviderRef,

    #[garde(range(min = 0, max = 10))]
    pub max_critic_rounds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderRef {
    pub provider: ProviderId,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ManifestItem {
    #[garde(length(min = 1))]
    pub id: String,

    #[garde(skip)]
    pub task: Option<TaskKind>,

    #[garde(skip)]
    pub method_text_path: Option<PathBuf>,

    #[garde(skip)]
    pub method_text: Option<String>,

    #[garde(skip)]
    pub caption: Option<String>,

    #[garde(skip)]
    pub visual_intent: Option<String>,

    #[garde(skip)]
    pub csv_path: Option<PathBuf>,

    #[garde(skip)]
    pub pdf_path: Option<PathBuf>,

    #[garde(skip)]
    pub output: Option<PathBuf>,

    /// Manual reference selection. When non-empty, the Retriever skips its
    /// scoring and uses these IDs directly (must exist in the cached
    /// PaperBananaBench split). Empty = auto-retrieve.
    #[serde(default)]
    #[garde(skip)]
    pub reference_ids: Vec<String>,

    /// User-supplied plot code (matplotlib Python). Bypasses VLM PlotSpec
    /// emission; rendered via the `python` plot backend.
    #[serde(default)]
    #[garde(skip)]
    pub plot_code: Option<String>,

    /// Path to a plot code file (alternative to inline `plot_code`).
    #[serde(default)]
    #[garde(skip)]
    pub plot_code_path: Option<PathBuf>,
}

impl Manifest {
    pub fn from_path(path: &Path) -> Result<Self, ManifestLoadError> {
        let text = std::fs::read_to_string(path)?;
        let manifest: Manifest = match path.extension().and_then(|e| e.to_str()) {
            Some("yaml") | Some("yml") => serde_yaml::from_str(&text)?,
            Some("json") => serde_json::from_str(&text)?,
            _ => return Err(ManifestLoadError::UnknownExtension),
        };
        manifest.validate().map_err(ManifestLoadError::Invalid)?;
        Ok(manifest)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ManifestLoadError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("yaml: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("manifest path must end in .yaml, .yml, or .json")]
    UnknownExtension,
    #[error("validation: {0}")]
    Invalid(garde::Report),
}
