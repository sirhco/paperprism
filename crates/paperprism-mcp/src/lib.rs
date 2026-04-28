//! PaperPrism MCP server (stdio).
//!
//! Tools:
//! - `generate_diagram` — kick off a diagram pipeline, return image_path + run_id
//! - `generate_plot`    — same for plots (plotters renderer)
//! - `evaluate_diagram` — Critic-based 5-dim scoring
//! - `batch_generate`   — load a manifest and run all items
//! - `get_run`          — read run dir contents
//! - `continue_run`     — re-enter critic loop with feedback

use std::path::PathBuf;
use std::sync::Arc;

use chrono::Utc;
use paperprism_agents::Critic;
use paperprism_config as cfg;
use paperprism_core::{
    Agent as _, EventSink, ExpMode, Manifest, NoopEventSink, RunContext, SourceInputs, TaskKind,
};
use paperprism_persist::{
    NdjsonEventSink, RunMetaFile, RunPaths, default_root, write_item_ctx, write_json_atomic,
    write_run_meta,
};
use paperprism_pipeline::{Pipeline, TwoPhasePipelineBuilder};
use rmcp::handler::server::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, Content};
use rmcp::{ErrorData, ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct PaperPrismServer {
    #[allow(dead_code)] // accessed via tool_handler macro expansion
    tool_router: ToolRouter<Self>,
}

impl Default for PaperPrismServer {
    fn default() -> Self {
        Self::new()
    }
}

impl PaperPrismServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GenerateDiagramArgs {
    /// Methodology section text from the paper (optional).
    #[serde(default)]
    pub method_text: Option<String>,
    /// Caption / target intent for the figure.
    pub caption: String,
    /// Path to a methodology PDF (optional, used for context extraction).
    #[serde(default)]
    pub pdf_path: Option<PathBuf>,
    /// Experiment mode: vanilla | dev_planner | dev_planner_stylist |
    /// dev_planner_critic | dev_full | demo_full | auto_refine.
    #[serde(default = "default_diagram_mode")]
    pub exp_mode: String,
    #[serde(default = "default_max_rounds")]
    pub max_critic_rounds: u32,
}

fn default_diagram_mode() -> String {
    "dev_full".into()
}
fn default_max_rounds() -> u32 {
    2
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GeneratePlotArgs {
    /// Visual intent (e.g. "grouped bar chart of accuracy on 3 datasets").
    pub visual_intent: String,
    /// Inline CSV/JSON data, or use `csv_path`.
    #[serde(default)]
    pub data_inline: Option<serde_json::Value>,
    #[serde(default)]
    pub csv_path: Option<PathBuf>,
    #[serde(default = "default_plot_mode")]
    pub exp_mode: String,
    #[serde(default = "default_max_rounds_plot")]
    pub max_critic_rounds: u32,
}

fn default_plot_mode() -> String {
    "dev_planner_stylist".into()
}
fn default_max_rounds_plot() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EvaluateDiagramArgs {
    /// Path to the rendered diagram image.
    pub image_path: PathBuf,
    /// Methodology section the diagram depicts.
    #[serde(default)]
    pub method_text: Option<String>,
    /// Caption the diagram should match.
    #[serde(default)]
    pub caption: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct BatchGenerateArgs {
    pub manifest_path: PathBuf,
    #[serde(default = "default_concurrency")]
    pub max_concurrent: usize,
}

fn default_concurrency() -> usize {
    4
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetRunArgs {
    pub run_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PolishDiagramArgs {
    /// Path to the existing diagram image.
    pub image_path: PathBuf,
    #[serde(default)]
    pub method_text: Option<String>,
    #[serde(default)]
    pub caption: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ContinueRunArgs {
    pub run_id: String,
    pub item_id: String,
    /// Markdown user feedback to feed into the critic.
    pub feedback: String,
}

#[derive(Debug, Serialize)]
pub struct GenerateResult {
    pub run_id: String,
    pub image_path: Option<PathBuf>,
    pub iterations: usize,
    pub run_dir: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct EvalResult {
    pub overall: f32,
    pub faithfulness: Option<f32>,
    pub conciseness: Option<f32>,
    pub readability: Option<f32>,
    pub aesthetics: Option<f32>,
    pub critic_notes: String,
}

#[tool_router]
impl PaperPrismServer {
    #[tool(description = "Generate a publication-quality academic diagram. \
        Returns image_path + run_id. The image is persisted to ~/.paperprism/runs/<run_id>.")]
    pub async fn generate_diagram(
        &self,
        Parameters(args): Parameters<GenerateDiagramArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let mode = parse_mode(&args.exp_mode)?;
        let pdf_paths = args.pdf_path.into_iter().collect();
        let source = SourceInputs {
            method_text: args.method_text,
            caption: Some(args.caption.clone()),
            visual_intent: Some(args.caption),
            pdf_paths,
            ..Default::default()
        };
        let result = run_pipeline(TaskKind::Diagram, source, mode, args.max_critic_rounds).await?;
        Ok(CallToolResult::success(vec![Content::text(
            serde_json::to_string(&result).unwrap_or_default(),
        )]))
    }

    #[tool(
        description = "Generate a publication-quality statistical plot via the plotters \
        backend. Returns image_path + run_id."
    )]
    pub async fn generate_plot(
        &self,
        Parameters(args): Parameters<GeneratePlotArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let mode = parse_mode(&args.exp_mode)?;
        let source = SourceInputs {
            visual_intent: Some(args.visual_intent),
            data_inline: args.data_inline,
            csv_path: args.csv_path,
            ..Default::default()
        };
        let result = run_pipeline(TaskKind::Plot, source, mode, args.max_critic_rounds).await?;
        Ok(CallToolResult::success(vec![Content::text(
            serde_json::to_string(&result).unwrap_or_default(),
        )]))
    }

    #[tool(
        description = "Evaluate a generated diagram. Reuses the Critic agent to emit \
        five-dimension scores (faithfulness, conciseness, readability, aesthetics, overall)."
    )]
    pub async fn evaluate_diagram(
        &self,
        Parameters(args): Parameters<EvaluateDiagramArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let result = evaluate(args).await?;
        Ok(CallToolResult::success(vec![Content::text(
            serde_json::to_string(&result).unwrap_or_default(),
        )]))
    }

    #[tool(description = "Run a manifest YAML/JSON of items concurrently. \
        Returns run_id and item count; progress can be inspected via get_run.")]
    pub async fn batch_generate(
        &self,
        Parameters(args): Parameters<BatchGenerateArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let m = Manifest::from_path(&args.manifest_path)
            .map_err(|e| ErrorData::invalid_params(format!("manifest load: {e}"), None))?;
        let result = run_batch(m, args.max_concurrent).await?;
        Ok(CallToolResult::success(vec![Content::text(
            serde_json::to_string(&result).unwrap_or_default(),
        )]))
    }

    #[tool(description = "List items + iterations for a run by id.")]
    pub async fn get_run(
        &self,
        Parameters(args): Parameters<GetRunArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let root = default_root();
        let run_dir = root.join("runs").join(&args.run_id);
        if !run_dir.exists() {
            return Err(ErrorData::invalid_params(
                format!("run {} not found", args.run_id),
                None,
            ));
        }
        let items_dir = run_dir.join("items");
        let mut items = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&items_dir) {
            for entry in rd.flatten() {
                if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let ctx_path = items_dir.join(&name).join("ctx.json");
                    let ctx = std::fs::read_to_string(&ctx_path)
                        .ok()
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
                    items.push(serde_json::json!({ "item_id": name, "ctx": ctx }));
                }
            }
        }
        let payload = serde_json::json!({
            "run_id": args.run_id,
            "run_dir": run_dir,
            "items": items,
        });
        Ok(CallToolResult::success(vec![Content::text(
            payload.to_string(),
        )]))
    }

    #[tool(
        description = "Polish an existing diagram. Runs Stylist agent against the \
        NeurIPS 2025 style guide on a user-supplied image; returns a revised description."
    )]
    pub async fn polish_diagram(
        &self,
        Parameters(args): Parameters<PolishDiagramArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let result = polish(args).await?;
        Ok(CallToolResult::success(vec![Content::text(
            serde_json::to_string(&result).unwrap_or_default(),
        )]))
    }

    #[tool(
        description = "Continue a run with user feedback. Re-enters the Critic loop on \
        the named item, prepending feedback as a round-zero verdict."
    )]
    pub async fn continue_run(
        &self,
        Parameters(args): Parameters<ContinueRunArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let result = continue_pipeline(args).await?;
        Ok(CallToolResult::success(vec![Content::text(
            serde_json::to_string(&result).unwrap_or_default(),
        )]))
    }
}

#[tool_handler]
impl ServerHandler for PaperPrismServer {}

fn parse_mode(s: &str) -> Result<ExpMode, ErrorData> {
    Ok(match s {
        "vanilla" => ExpMode::Vanilla,
        "dev_planner" => ExpMode::DevPlanner,
        "dev_planner_stylist" => ExpMode::DevPlannerStylist,
        "dev_planner_critic" => ExpMode::DevPlannerCritic,
        "dev_full" => ExpMode::DevFull,
        "demo_full" => ExpMode::DemoFull,
        "auto_refine" => ExpMode::AutoRefine,
        _ => {
            return Err(ErrorData::invalid_params(
                format!("unknown exp_mode: {s}"),
                None,
            ));
        }
    })
}

async fn run_pipeline(
    task: TaskKind,
    source: SourceInputs,
    mode: ExpMode,
    max_rounds: u32,
) -> Result<GenerateResult, ErrorData> {
    let conf = cfg::load_or_default()
        .map_err(|e| ErrorData::internal_error(format!("config: {e}"), None))?;
    let ctx = RunContext::new(task, source, "single");
    let run_id = ctx.run_meta.run_id.clone();
    let paths = RunPaths::new(default_root(), &run_id);
    paths
        .ensure_run_dir()
        .map_err(|e| ErrorData::internal_error(format!("ensure run dir: {e}"), None))?;
    write_run_meta(
        &paths,
        &RunMetaFile {
            run_id: run_id.clone(),
            started_at: Utc::now(),
            exp_mode: format!("{mode:?}"),
            vlm_provider: conf.vlm.provider.name().into(),
            vlm_model: conf.vlm.model.clone(),
            image_provider: conf.image_gen.provider.name().into(),
            image_model: conf.image_gen.model.clone(),
        },
    )
    .map_err(|e| ErrorData::internal_error(format!("write run meta: {e}"), None))?;

    let vlm =
        cfg::build_vlm(&conf).map_err(|e| ErrorData::internal_error(format!("vlm: {e}"), None))?;
    let img = cfg::build_image_gen(&conf)
        .map_err(|e| ErrorData::internal_error(format!("image gen: {e}"), None))?;
    let pipeline = TwoPhasePipelineBuilder::new(vlm, img)
        .exp_mode(mode)
        .max_critic_rounds(max_rounds)
        .vlm_model(conf.vlm.model.clone())
        .image_model(conf.image_gen.model.clone())
        .run_dir(paths.run_dir())
        .build();

    let event_sink = NdjsonEventSink::create(&paths)
        .await
        .map_err(|e| ErrorData::internal_error(format!("event sink: {e}"), None))?;
    let mut sink: Box<dyn EventSink> = Box::new(event_sink.handle());
    let final_ctx = pipeline
        .run(ctx, sink.as_mut())
        .await
        .map_err(|e| ErrorData::internal_error(format!("pipeline: {e}"), None))?;

    write_item_ctx(&paths, &final_ctx)
        .map_err(|e| ErrorData::internal_error(format!("write ctx: {e}"), None))?;

    let image_path = final_ctx
        .last_successful()
        .and_then(|i| i.image_path.clone());

    Ok(GenerateResult {
        run_id,
        image_path,
        iterations: final_ctx.iterations.len(),
        run_dir: paths.run_dir(),
    })
}

#[derive(Debug, Serialize)]
pub struct BatchResult {
    pub run_id: String,
    pub item_count: usize,
    pub run_dir: PathBuf,
}

async fn run_batch(m: Manifest, max_concurrent: usize) -> Result<BatchResult, ErrorData> {
    let conf = cfg::load_or_default()
        .map_err(|e| ErrorData::internal_error(format!("config: {e}"), None))?;
    let run_id = ulid::Ulid::new().to_string();
    let paths = RunPaths::new(default_root(), &run_id);
    paths
        .ensure_run_dir()
        .map_err(|e| ErrorData::internal_error(format!("ensure run dir: {e}"), None))?;
    write_json_atomic(&paths.manifest(), &m)
        .map_err(|e| ErrorData::internal_error(format!("write manifest: {e}"), None))?;

    let vlm = cfg::build_vlm_from(m.defaults.vlm.provider, &conf)
        .map_err(|e| ErrorData::internal_error(format!("vlm: {e}"), None))?;
    let img = cfg::build_image_gen_from(m.defaults.image_gen.provider, &conf)
        .map_err(|e| ErrorData::internal_error(format!("image gen: {e}"), None))?;
    let pipeline = Arc::new(
        TwoPhasePipelineBuilder::new(vlm, img)
            .exp_mode(m.defaults.exp_mode)
            .max_critic_rounds(m.defaults.max_critic_rounds)
            .vlm_model(m.defaults.vlm.model.clone())
            .image_model(m.defaults.image_gen.model.clone())
            .run_dir(paths.run_dir())
            .build(),
    );

    let mut ctxs = Vec::with_capacity(m.items.len());
    for item in &m.items {
        let task = item.task.unwrap_or(m.defaults.task);
        let method_text = match (&item.method_text_path, &item.method_text) {
            (Some(p), _) => std::fs::read_to_string(p).ok(),
            (_, Some(t)) => Some(t.clone()),
            _ => None,
        };
        let mut ctx = RunContext::new(
            task,
            SourceInputs {
                method_text,
                caption: item.caption.clone(),
                visual_intent: item.visual_intent.clone(),
                csv_path: item.csv_path.clone(),
                pdf_paths: item.pdf_path.clone().into_iter().collect(),
                ..Default::default()
            },
            item.id.clone(),
        );
        ctx.run_meta.run_id = run_id.clone();
        ctxs.push(ctx);
    }

    let item_count = ctxs.len();
    let runner = paperprism_pipeline::BatchRunner::new(pipeline, max_concurrent);
    let results = runner.run_all(ctxs).await;
    for r in results.into_iter().flatten() {
        let _ = write_item_ctx(&paths, &r);
    }

    Ok(BatchResult {
        run_id,
        item_count,
        run_dir: paths.run_dir(),
    })
}

async fn evaluate(args: EvaluateDiagramArgs) -> Result<EvalResult, ErrorData> {
    let bytes = std::fs::read(&args.image_path)
        .map_err(|e| ErrorData::invalid_params(format!("read image: {e}"), None))?;
    let mut ctx = RunContext::new(
        TaskKind::Diagram,
        SourceInputs {
            method_text: args.method_text,
            caption: args.caption,
            ..Default::default()
        },
        "eval",
    );
    // Inject a single iteration so the Critic has something to look at.
    ctx.iterations.push(paperprism_core::IterationArtifact {
        round: 0,
        description_used: "user-supplied diagram".into(),
        image_path: Some(args.image_path.clone()),
        succeeded: true,
        critic_notes: None,
        timestamp: Utc::now(),
    });
    drop(bytes); // we leave actual image loading to the agent

    let conf = cfg::load_or_default()
        .map_err(|e| ErrorData::internal_error(format!("config: {e}"), None))?;
    let vlm =
        cfg::build_vlm(&conf).map_err(|e| ErrorData::internal_error(format!("vlm: {e}"), None))?;
    let critic = Critic {
        vlm,
        model: conf.vlm.model.clone(),
    };
    critic
        .process(&mut ctx)
        .await
        .map_err(|e| ErrorData::internal_error(format!("critic: {e}"), None))?;

    let notes = ctx
        .iterations
        .last()
        .and_then(|i| i.critic_notes.clone())
        .unwrap_or_default();

    use paperprism_core::EvalDim::*;
    let scores = ctx.eval.as_ref().map(|e| &e.scores);
    let overall = scores
        .and_then(|s| s.get(&Overall).copied())
        .unwrap_or_else(|| {
            // fallback heuristic when critic didn't emit JSON scores
            if notes.trim().eq_ignore_ascii_case("no changes needed.") {
                5.0
            } else {
                let len = notes.len() as f32;
                (5.0 - (len / 400.0)).clamp(1.0, 5.0)
            }
        });
    Ok(EvalResult {
        overall,
        faithfulness: scores.and_then(|s| s.get(&Faithfulness).copied()),
        conciseness: scores.and_then(|s| s.get(&Conciseness).copied()),
        readability: scores.and_then(|s| s.get(&Readability).copied()),
        aesthetics: scores.and_then(|s| s.get(&Aesthetics).copied()),
        critic_notes: notes,
    })
}

#[derive(Debug, Serialize)]
pub struct PolishResult {
    pub run_id: String,
    pub run_dir: PathBuf,
    pub styled_description: Option<String>,
}

async fn polish(args: PolishDiagramArgs) -> Result<PolishResult, ErrorData> {
    if !args.image_path.exists() {
        return Err(ErrorData::invalid_params(
            format!("image not found: {}", args.image_path.display()),
            None,
        ));
    }
    let conf = cfg::load_or_default()
        .map_err(|e| ErrorData::internal_error(format!("config: {e}"), None))?;
    let mut ctx = RunContext::new(
        TaskKind::Diagram,
        SourceInputs {
            method_text: args.method_text,
            caption: args.caption,
            existing_image_path: Some(args.image_path.clone()),
            ..Default::default()
        },
        "polish",
    );
    ctx.iterations.push(paperprism_core::IterationArtifact {
        round: 0,
        description_used: "user-supplied diagram".into(),
        image_path: Some(args.image_path),
        succeeded: true,
        critic_notes: None,
        timestamp: Utc::now(),
    });
    let run_id = ctx.run_meta.run_id.clone();
    let paths = RunPaths::new(default_root(), &run_id);
    paths
        .ensure_run_dir()
        .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

    let vlm =
        cfg::build_vlm(&conf).map_err(|e| ErrorData::internal_error(format!("vlm: {e}"), None))?;
    let img = cfg::build_image_gen(&conf)
        .map_err(|e| ErrorData::internal_error(format!("image gen: {e}"), None))?;
    let pipeline = TwoPhasePipelineBuilder::new(vlm, img)
        .exp_mode(ExpMode::DevPlannerStylist)
        .max_critic_rounds(0)
        .vlm_model(conf.vlm.model.clone())
        .image_model(conf.image_gen.model.clone())
        .run_dir(paths.run_dir())
        .build();

    let mut sink = NoopEventSink;
    let final_ctx = pipeline
        .run(ctx, &mut sink)
        .await
        .map_err(|e| ErrorData::internal_error(format!("polish pipeline: {e}"), None))?;
    let _ = write_item_ctx(&paths, &final_ctx);

    Ok(PolishResult {
        run_id,
        run_dir: paths.run_dir(),
        styled_description: final_ctx.style.map(|s| s.styled_description),
    })
}

async fn continue_pipeline(args: ContinueRunArgs) -> Result<GenerateResult, ErrorData> {
    let paths = RunPaths::new(default_root(), &args.run_id);
    let ctx_path = paths.item_ctx(&args.item_id);
    let text = std::fs::read_to_string(&ctx_path)
        .map_err(|e| ErrorData::invalid_params(format!("read ctx: {e}"), None))?;
    let mut ctx: RunContext = serde_json::from_str(&text)
        .map_err(|e| ErrorData::invalid_params(format!("parse ctx: {e}"), None))?;

    ctx.extras
        .insert("user_feedback".into(), serde_json::json!(args.feedback));
    if let Some(last) = ctx.iterations.last_mut() {
        last.critic_notes = Some(args.feedback);
    }

    let conf = cfg::load_or_default()
        .map_err(|e| ErrorData::internal_error(format!("config: {e}"), None))?;
    let vlm =
        cfg::build_vlm(&conf).map_err(|e| ErrorData::internal_error(format!("vlm: {e}"), None))?;
    let img = cfg::build_image_gen(&conf)
        .map_err(|e| ErrorData::internal_error(format!("image gen: {e}"), None))?;
    let pipeline = TwoPhasePipelineBuilder::new(vlm, img)
        .exp_mode(ExpMode::DevPlannerCritic)
        .max_critic_rounds(1)
        .vlm_model(conf.vlm.model.clone())
        .image_model(conf.image_gen.model.clone())
        .run_dir(paths.run_dir())
        .build();

    let mut sink = NoopEventSink;
    let final_ctx = pipeline
        .run(ctx, &mut sink)
        .await
        .map_err(|e| ErrorData::internal_error(format!("pipeline: {e}"), None))?;
    let _ = write_item_ctx(&paths, &final_ctx);

    let image_path = final_ctx
        .last_successful()
        .and_then(|i| i.image_path.clone());
    Ok(GenerateResult {
        run_id: args.run_id,
        image_path,
        iterations: final_ctx.iterations.len(),
        run_dir: paths.run_dir(),
    })
}
