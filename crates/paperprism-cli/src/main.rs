use std::path::PathBuf;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use paperprism_core::{ExpMode, NoopEventSink, RunContext, SourceInputs, TaskKind};
use paperprism_pipeline::{Pipeline, TwoPhasePipelineBuilder};
use paperprism_providers::{FakeImageGenProvider, FakeVlmProvider};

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
    },
    /// Run a manifest of items concurrently.
    Batch {
        manifest: PathBuf,
        #[arg(long, default_value_t = 10)]
        max_concurrent: usize,
    },
    /// Manage API keys in the OS keyring.
    Keys {
        #[command(subcommand)]
        action: KeysAction,
    },
    /// Launch the Studio web UI.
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
            println!("init: not yet implemented (M1)");
        }
        Cmd::Run {
            method,
            caption,
            task,
        } => {
            let task_kind = match task.as_str() {
                "diagram" => TaskKind::Diagram,
                "plot" => TaskKind::Plot,
                _ => anyhow::bail!("--task must be diagram or plot"),
            };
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

            let vlm = Arc::new(FakeVlmProvider::default());
            let image_gen = Arc::new(FakeImageGenProvider);
            let pipeline = TwoPhasePipelineBuilder::new(vlm, image_gen)
                .exp_mode(ExpMode::DevFull)
                .max_critic_rounds(1)
                .build();

            let mut sink = NoopEventSink;
            let result = pipeline.run(ctx, &mut sink).await?;
            println!(
                "ok: {} iteration(s), run_id={}",
                result.iterations.len(),
                result.run_meta.run_id
            );
        }
        Cmd::Batch { manifest, .. } => {
            let _ = manifest;
            println!("batch: not yet implemented (M1)");
        }
        Cmd::Keys { action } => match action {
            KeysAction::Set { provider } => println!("keys set {provider}: not yet implemented"),
            KeysAction::Unset { provider } => {
                println!("keys unset {provider}: not yet implemented")
            }
            KeysAction::List => println!("keys list: not yet implemented"),
        },
        Cmd::Studio { port } => println!("studio on :{port}: not yet implemented"),
    }
    Ok(())
}
