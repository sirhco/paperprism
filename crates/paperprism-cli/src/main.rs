mod config;
mod factory;
mod secrets;

use std::path::PathBuf;
use std::sync::Arc;

use chrono::Utc;
use clap::{Parser, Subcommand};
use paperprism_core::{
    EventSink, ExpMode, Manifest, ManifestItem, RunContext, SourceInputs, TaskKind,
};
use paperprism_persist::{
    NdjsonEventSink, RunMetaFile, RunPaths, default_root, write_item_ctx, write_json_atomic,
    write_run_meta,
};
use paperprism_pipeline::{BatchRunner, Pipeline, TwoPhasePipelineBuilder};

#[derive(Parser)]
#[command(
    name = "paperprism",
    version,
    about = "Multi-agent academic figure generator"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Initialize a default config in `~/.paperprism/config.toml`.
    Init,
    /// Generate a single figure from a method text + caption.
    Run {
        #[arg(long)]
        method: Option<PathBuf>,
        #[arg(long)]
        caption: Option<String>,
        #[arg(long, default_value = "diagram")]
        task: String,
        #[arg(long, default_value = "dev_full")]
        exp_mode: String,
    },
    /// Run a manifest of items concurrently.
    Batch {
        manifest: PathBuf,
        #[arg(long, default_value_t = 10)]
        max_concurrent: usize,
    },
    /// Manage API keys in the OS keyring (M2).
    Keys {
        #[command(subcommand)]
        action: KeysAction,
    },
    /// Launch the Studio web UI (M3).
    Studio {
        #[arg(long, default_value_t = 8721)]
        port: u16,
    },
}

#[derive(Subcommand)]
enum KeysAction {
    Set { provider: String },
    Unset { provider: String },
    List,
}

fn parse_task(s: &str) -> anyhow::Result<TaskKind> {
    match s {
        "diagram" => Ok(TaskKind::Diagram),
        "plot" => Ok(TaskKind::Plot),
        _ => anyhow::bail!("--task must be diagram or plot"),
    }
}

fn parse_exp_mode(s: &str) -> anyhow::Result<ExpMode> {
    Ok(match s {
        "vanilla" => ExpMode::Vanilla,
        "dev_planner" => ExpMode::DevPlanner,
        "dev_planner_stylist" => ExpMode::DevPlannerStylist,
        "dev_planner_critic" => ExpMode::DevPlannerCritic,
        "dev_full" => ExpMode::DevFull,
        "demo_full" => ExpMode::DemoFull,
        "auto_refine" => ExpMode::AutoRefine,
        _ => anyhow::bail!("unknown exp_mode: {s}"),
    })
}

fn item_to_ctx(item: &ManifestItem, default_task: TaskKind) -> anyhow::Result<RunContext> {
    let task = item.task.unwrap_or(default_task);
    let method_text = match (&item.method_text_path, &item.method_text) {
        (Some(p), _) => Some(std::fs::read_to_string(p)?),
        (None, Some(t)) => Some(t.clone()),
        _ => None,
    };
    let source = SourceInputs {
        method_text,
        caption: item.caption.clone(),
        visual_intent: item.visual_intent.clone(),
        csv_path: item.csv_path.clone(),
        data_inline: None,
        pdf_paths: item.pdf_path.clone().into_iter().collect(),
    };
    Ok(RunContext::new(task, source, item.id.clone()))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Init => {
            let path = config::config_path();
            if path.exists() {
                println!("config exists: {}", path.display());
                return Ok(());
            }
            config::write(&path, &config::CliConfig::default())?;
            println!("wrote {}", path.display());
        }
        Cmd::Run {
            method,
            caption,
            task,
            exp_mode,
        } => {
            let cfg = config::load_or_default()?;
            let task_kind = parse_task(&task)?;
            let mode = parse_exp_mode(&exp_mode)?;

            let method_text = match method {
                Some(p) => Some(std::fs::read_to_string(p)?),
                None => None,
            };
            let source = SourceInputs {
                method_text,
                caption,
                ..Default::default()
            };
            let ctx = RunContext::new(task_kind, source, "single");
            let run_id = ctx.run_meta.run_id.clone();
            let paths = RunPaths::new(default_root(), &run_id);
            paths.ensure_run_dir()?;

            write_run_meta(
                &paths,
                &RunMetaFile {
                    run_id: run_id.clone(),
                    started_at: Utc::now(),
                    exp_mode: exp_mode.clone(),
                    vlm_provider: cfg.vlm.provider.name().into(),
                    vlm_model: cfg.vlm.model.clone(),
                    image_provider: cfg.image_gen.provider.name().into(),
                    image_model: cfg.image_gen.model.clone(),
                },
            )?;

            let pipeline = TwoPhasePipelineBuilder::new(
                factory::build_vlm(&cfg)?,
                factory::build_image_gen(&cfg)?,
            )
            .exp_mode(mode)
            .max_critic_rounds(cfg.defaults.max_critic_rounds)
            .vlm_model(cfg.vlm.model.clone())
            .image_model(cfg.image_gen.model.clone())
            .run_dir(paths.run_dir())
            .build();

            let event_sink = NdjsonEventSink::create(&paths).await?;
            let mut sink: Box<dyn EventSink> = Box::new(event_sink.handle());
            let result = pipeline.run(ctx, sink.as_mut()).await?;
            write_item_ctx(&paths, &result)?;

            println!(
                "ok: {} iteration(s), run_id={}",
                result.iterations.len(),
                result.run_meta.run_id
            );
            println!("run dir: {}", paths.run_dir().display());
        }
        Cmd::Batch {
            manifest,
            max_concurrent,
        } => {
            let cfg = config::load_or_default()?;
            let m = Manifest::from_path(&manifest)
                .map_err(|e| anyhow::anyhow!("manifest load: {e}"))?;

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

            let pipeline = Arc::new(
                TwoPhasePipelineBuilder::new(
                    factory::build_vlm_from(m.defaults.vlm.provider, &cfg)?,
                    factory::build_image_gen_from(m.defaults.image_gen.provider, &cfg)?,
                )
                .exp_mode(m.defaults.exp_mode)
                .max_critic_rounds(m.defaults.max_critic_rounds)
                .vlm_model(m.defaults.vlm.model.clone())
                .image_model(m.defaults.image_gen.model.clone())
                .run_dir(paths.run_dir())
                .build(),
            );

            let mut ctxs = Vec::with_capacity(m.items.len());
            for item in &m.items {
                let mut ctx = item_to_ctx(item, m.defaults.task)?;
                ctx.run_meta.run_id = run_id.clone();
                ctxs.push(ctx);
            }

            let runner = BatchRunner::new(pipeline, max_concurrent);
            let results = runner.run_all(ctxs).await;

            let mut ok = 0usize;
            let mut fail = 0usize;
            for r in results {
                match r {
                    Ok(ctx) => {
                        write_item_ctx(&paths, &ctx)?;
                        ok += 1;
                    }
                    Err(e) => {
                        eprintln!("item failed: {e}");
                        fail += 1;
                    }
                }
            }
            println!(
                "batch done: {ok} ok, {fail} failed. run dir: {}",
                paths.run_dir().display()
            );
        }
        Cmd::Keys { action } => match action {
            KeysAction::Set { provider } => {
                let pid = secrets::parse_provider(&provider)?;
                let prompt = format!("API key for {}: ", pid.name());
                let secret = rpassword::prompt_password(&prompt)?;
                if secret.is_empty() {
                    anyhow::bail!("empty key — aborted");
                }
                secrets::set(pid, &secret)?;
                println!("stored {} in keyring", pid.name());
            }
            KeysAction::Unset { provider } => {
                let pid = secrets::parse_provider(&provider)?;
                secrets::unset(pid)?;
                println!("removed {}", pid.name());
            }
            KeysAction::List => {
                for (p, present) in secrets::list() {
                    let mark = if present { "set" } else { "—" };
                    println!("{:20} {}", p.name(), mark);
                }
            }
        },
        Cmd::Studio { port } => println!("studio on :{port}: M3"),
    }
    Ok(())
}
