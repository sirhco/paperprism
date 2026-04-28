use std::sync::Arc;

use chrono::Utc;
use paperprism_core::{ExpMode, RunContext, SourceInputs, TaskKind};
use paperprism_persist::{
    NdjsonEventSink, RunMetaFile, RunPaths, default_root, write_item_ctx, write_run_meta,
};
use paperprism_pipeline::{Pipeline, TwoPhasePipelineBuilder};
use paperprism_providers::{FakeImageGenProvider, FakeVlmProvider};
use serde::Deserialize;

use crate::app_state::AppState;
use crate::broadcast_sink::BroadcastEventSink;

#[derive(Debug, Clone, Deserialize)]
pub struct StartRunRequest {
    pub task: TaskKind,
    pub method_text: Option<String>,
    pub caption: Option<String>,
    pub visual_intent: Option<String>,
    #[serde(default = "default_exp_mode")]
    pub exp_mode: ExpMode,
    #[serde(default = "default_max_rounds")]
    pub max_critic_rounds: u32,
}

fn default_exp_mode() -> ExpMode {
    ExpMode::DevFull
}
fn default_max_rounds() -> u32 {
    2
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct StartRunResponse {
    pub run_id: String,
}

/// Kicks off a single-item pipeline in the background.
/// Returns immediately with the run_id; UI subscribes to SSE for progress.
pub async fn start_single_run(
    state: AppState,
    req: StartRunRequest,
) -> anyhow::Result<StartRunResponse> {
    let source = SourceInputs {
        method_text: req.method_text.clone(),
        caption: req.caption.clone(),
        visual_intent: req.visual_intent.clone(),
        ..Default::default()
    };
    let ctx = RunContext::new(req.task, source, "single");
    let run_id = ctx.run_meta.run_id.clone();
    let paths = RunPaths::new(default_root(), &run_id);
    paths.ensure_run_dir()?;
    write_run_meta(
        &paths,
        &RunMetaFile {
            run_id: run_id.clone(),
            started_at: Utc::now(),
            exp_mode: format!("{:?}", req.exp_mode),
            vlm_provider: "fake".into(),
            vlm_model: "fake".into(),
            image_provider: "fake".into(),
            image_model: "fake".into(),
        },
    )?;

    let tx = state.register(&run_id).await;
    let event_sink = NdjsonEventSink::create(&paths).await?;
    let inner_sink: Box<dyn paperprism_core::EventSink> = Box::new(event_sink.handle());
    let mut sink = BroadcastEventSink::new(tx, inner_sink);

    let pipeline = TwoPhasePipelineBuilder::new(
        Arc::new(FakeVlmProvider::default()),
        Arc::new(FakeImageGenProvider),
    )
    .exp_mode(req.exp_mode)
    .max_critic_rounds(req.max_critic_rounds)
    .vlm_model("fake")
    .image_model("fake")
    .run_dir(paths.run_dir())
    .build();

    let state_clone = state.clone();
    let paths_clone = paths.clone();
    let run_id_clone = run_id.clone();
    tokio::spawn(async move {
        let res = pipeline.run(ctx, &mut sink).await;
        match res {
            Ok(final_ctx) => {
                let _ = write_item_ctx(&paths_clone, &final_ctx);
                state_clone.finish(&run_id_clone, true).await;
            }
            Err(e) => {
                tracing::error!("pipeline failed: {e}");
                state_clone.finish(&run_id_clone, false).await;
            }
        }
    });

    Ok(StartRunResponse { run_id })
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContinueRunRequest {
    pub item_id: String,
    pub feedback: String,
}

pub async fn continue_run(
    state: AppState,
    run_id: String,
    req: ContinueRunRequest,
) -> anyhow::Result<StartRunResponse> {
    let paths = RunPaths::new(default_root(), &run_id);
    let ctx_path = paths.item_ctx(&req.item_id);
    let text = std::fs::read_to_string(&ctx_path)?;
    let mut ctx: RunContext = serde_json::from_str(&text)?;

    ctx.extras
        .insert("user_feedback".into(), serde_json::json!(req.feedback));
    if let Some(last) = ctx.iterations.last_mut() {
        last.critic_notes = Some(req.feedback.clone());
    }

    let tx = state.register(&run_id).await;
    let event_sink = NdjsonEventSink::create(&paths).await?;
    let inner_sink: Box<dyn paperprism_core::EventSink> = Box::new(event_sink.handle());
    let mut sink = BroadcastEventSink::new(tx, inner_sink);

    // Re-run only the critic loop with one round to apply feedback.
    let pipeline = TwoPhasePipelineBuilder::new(
        Arc::new(FakeVlmProvider::default()),
        Arc::new(FakeImageGenProvider),
    )
    .exp_mode(ExpMode::DevPlannerCritic)
    .max_critic_rounds(1)
    .vlm_model("fake")
    .image_model("fake")
    .run_dir(paths.run_dir())
    .build();

    let state_clone = state.clone();
    let paths_clone = paths.clone();
    let run_id_clone = run_id.clone();
    tokio::spawn(async move {
        match pipeline.run(ctx, &mut sink).await {
            Ok(c) => {
                let _ = write_item_ctx(&paths_clone, &c);
                state_clone.finish(&run_id_clone, true).await;
            }
            Err(e) => {
                tracing::error!("continue failed: {e}");
                state_clone.finish(&run_id_clone, false).await;
            }
        }
    });

    Ok(StartRunResponse { run_id })
}
