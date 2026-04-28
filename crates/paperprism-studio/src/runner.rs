use std::sync::Arc;

use chrono::Utc;
use paperprism_config as cfg;
use paperprism_core::{ExpMode, Manifest, RunContext, SourceInputs, TaskKind};
use paperprism_persist::{
    NdjsonEventSink, RunMetaFile, RunPaths, default_root, write_item_ctx, write_json_atomic,
    write_run_meta,
};
use paperprism_pipeline::{BatchRunner, Pipeline, TwoPhasePipelineBuilder};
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
    #[serde(default)]
    pub reference_ids: Vec<String>,
    #[serde(default)]
    pub plot_code: Option<String>,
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

pub async fn start_single_run(
    state: AppState,
    req: StartRunRequest,
) -> anyhow::Result<StartRunResponse> {
    let conf = cfg::load_or_default()?;
    let source = SourceInputs {
        method_text: req.method_text.clone(),
        caption: req.caption.clone(),
        visual_intent: req.visual_intent.clone(),
        reference_ids: req.reference_ids.clone(),
        plot_code: req.plot_code.clone(),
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
            vlm_provider: conf.vlm.provider.name().into(),
            vlm_model: conf.vlm.model.clone(),
            image_provider: conf.image_gen.provider.name().into(),
            image_model: conf.image_gen.model.clone(),
        },
    )?;

    let tx = state.register(&run_id).await;
    let event_sink = NdjsonEventSink::create(&paths).await?;
    let inner_sink: Box<dyn paperprism_core::EventSink> = Box::new(event_sink.handle());
    let mut sink = BroadcastEventSink::new(tx, inner_sink);

    let pipeline =
        TwoPhasePipelineBuilder::new(cfg::build_vlm(&conf)?, cfg::build_image_gen(&conf)?)
            .exp_mode(req.exp_mode)
            .max_critic_rounds(req.max_critic_rounds)
            .vlm_model(conf.vlm.model.clone())
            .image_model(conf.image_gen.model.clone())
            .run_dir(paths.run_dir())
            .build();

    let state_clone = state.clone();
    let paths_clone = paths.clone();
    let run_id_clone = run_id.clone();
    tokio::spawn(async move {
        match pipeline.run(ctx, &mut sink).await {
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

#[derive(Debug, Clone, serde::Serialize)]
pub struct BatchResponse {
    pub run_id: String,
    pub item_count: usize,
}

pub async fn start_batch(state: AppState, m: Manifest) -> anyhow::Result<BatchResponse> {
    let conf = cfg::load_or_default()?;
    let run_id = ulid::Ulid::new().to_string();
    let paths = RunPaths::new(default_root(), &run_id);
    paths.ensure_run_dir()?;
    write_json_atomic(&paths.manifest(), &m)?;
    write_run_meta(
        &paths,
        &RunMetaFile {
            run_id: run_id.clone(),
            started_at: Utc::now(),
            exp_mode: format!("{:?}", m.defaults.exp_mode),
            vlm_provider: m.defaults.vlm.provider.name().into(),
            vlm_model: m.defaults.vlm.model.clone(),
            image_provider: m.defaults.image_gen.provider.name().into(),
            image_model: m.defaults.image_gen.model.clone(),
        },
    )?;

    let tx = state.register(&run_id).await;
    let event_sink = NdjsonEventSink::create(&paths).await?;
    let inner_sink: Box<dyn paperprism_core::EventSink> = Box::new(event_sink.handle());
    let sink = crate::broadcast_sink::BroadcastEventSink::new(tx, inner_sink);

    let vlm = cfg::build_vlm_from(m.defaults.vlm.provider, &conf)?;
    let img = cfg::build_image_gen_from(m.defaults.image_gen.provider, &conf)?;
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

    // Sink consumed; tx for batch progress can be added later. For now just
    // run the batch and persist results.
    drop(sink);
    let state_clone = state.clone();
    let paths_clone = paths.clone();
    let run_id_clone = run_id.clone();
    tokio::spawn(async move {
        let runner = BatchRunner::new(pipeline, 4);
        let results = runner.run_all(ctxs).await;
        for r in results.into_iter().flatten() {
            let _ = write_item_ctx(&paths_clone, &r);
        }
        state_clone.finish(&run_id_clone, true).await;
    });

    Ok(BatchResponse { run_id, item_count })
}

#[derive(Debug, Clone, Deserialize)]
pub struct PolishRequest {
    pub image_path: String,
    pub method_text: Option<String>,
    pub caption: Option<String>,
}

pub async fn start_polish(state: AppState, req: PolishRequest) -> anyhow::Result<StartRunResponse> {
    let conf = cfg::load_or_default()?;
    let img_path = std::path::PathBuf::from(&req.image_path);
    if !img_path.exists() {
        anyhow::bail!("image not found: {}", img_path.display());
    }
    let source = SourceInputs {
        method_text: req.method_text,
        caption: req.caption,
        existing_image_path: Some(img_path.clone()),
        ..Default::default()
    };
    let mut ctx = RunContext::new(TaskKind::Diagram, source, "polish");
    // Seed an iteration so Stylist+Critic have an image to look at.
    ctx.iterations.push(paperprism_core::IterationArtifact {
        round: 0,
        description_used: "user-supplied diagram".into(),
        image_path: Some(img_path),
        succeeded: true,
        critic_notes: None,
        timestamp: chrono::Utc::now(),
    });
    let run_id = ctx.run_meta.run_id.clone();
    let paths = RunPaths::new(default_root(), &run_id);
    paths.ensure_run_dir()?;
    write_run_meta(
        &paths,
        &RunMetaFile {
            run_id: run_id.clone(),
            started_at: Utc::now(),
            exp_mode: "polish".into(),
            vlm_provider: conf.vlm.provider.name().into(),
            vlm_model: conf.vlm.model.clone(),
            image_provider: conf.image_gen.provider.name().into(),
            image_model: conf.image_gen.model.clone(),
        },
    )?;

    let tx = state.register(&run_id).await;
    let event_sink = NdjsonEventSink::create(&paths).await?;
    let inner_sink: Box<dyn paperprism_core::EventSink> = Box::new(event_sink.handle());
    let mut sink = BroadcastEventSink::new(tx, inner_sink);

    // Reuse DevPlannerCritic with 1 round — Planner emits revised description,
    // Critic scores. Visualizer is skipped (the existing image is the input).
    let pipeline =
        TwoPhasePipelineBuilder::new(cfg::build_vlm(&conf)?, cfg::build_image_gen(&conf)?)
            .exp_mode(ExpMode::DevPlannerStylist)
            .max_critic_rounds(0)
            .vlm_model(conf.vlm.model.clone())
            .image_model(conf.image_gen.model.clone())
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
                tracing::error!("polish failed: {e}");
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
    let conf = cfg::load_or_default()?;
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

    let pipeline =
        TwoPhasePipelineBuilder::new(cfg::build_vlm(&conf)?, cfg::build_image_gen(&conf)?)
            .exp_mode(ExpMode::DevPlannerCritic)
            .max_critic_rounds(1)
            .vlm_model(conf.vlm.model.clone())
            .image_model(conf.image_gen.model.clone())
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
