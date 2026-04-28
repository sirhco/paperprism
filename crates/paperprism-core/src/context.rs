use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    Diagram,
    Plot,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SourceInputs {
    pub method_text: Option<String>,
    pub caption: Option<String>,
    pub visual_intent: Option<String>,
    pub csv_path: Option<PathBuf>,
    pub data_inline: Option<serde_json::Value>,
    pub pdf_paths: Vec<PathBuf>,
    /// Manual reference IDs (skips Retriever's scoring when non-empty).
    #[serde(default)]
    pub reference_ids: Vec<String>,
    /// User-supplied plot code (matplotlib Python). Skips VLM PlotSpec.
    #[serde(default)]
    pub plot_code: Option<String>,
    /// Existing image to polish (for the Polish flow).
    #[serde(default)]
    pub existing_image_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizedInput {
    pub clarified_intent: String,
    pub derived_caption: Option<String>,
    pub pdf_excerpts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanArtifact {
    pub description: String,
    pub references: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleArtifact {
    pub styled_description: String,
    pub style_guide_id: String,
}

/// One round of (Visualize → Critic) inside the refinement loop.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IterationArtifact {
    pub round: u32,
    pub description_used: String,
    pub image_path: Option<PathBuf>,
    /// Successful generation? Failed visualize attempts are recorded but
    /// the previous successful image remains the "best".
    pub succeeded: bool,
    pub critic_notes: Option<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvalDim {
    Faithfulness,
    Conciseness,
    Readability,
    Aesthetics,
    Overall,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EvalArtifact {
    pub scores: std::collections::BTreeMap<EvalDim, f32>,
    pub commentary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunMeta {
    pub run_id: String,
    pub item_id: String,
    pub started_at: DateTime<Utc>,
}

impl RunMeta {
    pub fn new(item_id: impl Into<String>) -> Self {
        Self {
            run_id: Ulid::new().to_string(),
            item_id: item_id.into(),
            started_at: Utc::now(),
        }
    }
}

/// Mutable per-item state passed through the pipeline.
///
/// Replaces PaperBanana's `Dict[str, Any]`. Every first-class field is typed;
/// `extras` is the forward-compat escape hatch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunContext {
    pub task: TaskKind,
    pub source: SourceInputs,
    pub optimized_input: Option<OptimizedInput>,
    pub plan: Option<PlanArtifact>,
    pub style: Option<StyleArtifact>,
    pub iterations: Vec<IterationArtifact>,
    pub eval: Option<EvalArtifact>,
    pub run_meta: RunMeta,
    pub extras: serde_json::Map<String, serde_json::Value>,
}

impl RunContext {
    pub fn new(task: TaskKind, source: SourceInputs, item_id: impl Into<String>) -> Self {
        Self {
            task,
            source,
            optimized_input: None,
            plan: None,
            style: None,
            iterations: Vec::new(),
            eval: None,
            run_meta: RunMeta::new(item_id),
            extras: serde_json::Map::new(),
        }
    }

    /// Most recent successful iteration, if any.
    pub fn last_successful(&self) -> Option<&IterationArtifact> {
        self.iterations.iter().rev().find(|it| it.succeeded)
    }
}
