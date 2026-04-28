use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use clap::{Parser, Subcommand};
use paperprism_config as cfg;
use paperprism_core::{EventSink, Manifest, ManifestItem, RunContext, SourceInputs, TaskKind};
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
    /// Manage API keys in the OS keyring.
    Keys {
        #[command(subcommand)]
        action: KeysAction,
    },
    /// List, inspect, or prune saved runs.
    Runs {
        #[command(subcommand)]
        action: RunsAction,
    },
    /// Launch the Studio web UI (M3).
    Studio {
        #[arg(long, default_value_t = 8721)]
        port: u16,
    },
    /// Manage the PaperBananaBench reference dataset.
    Bench {
        #[command(subcommand)]
        action: BenchAction,
    },
    /// Polish an existing diagram against the NeurIPS style guide.
    Polish {
        #[arg(long)]
        image: PathBuf,
        #[arg(long)]
        method: Option<PathBuf>,
        #[arg(long)]
        caption: Option<String>,
    },
}

#[derive(Subcommand)]
enum BenchAction {
    /// Download diagram + plot test JSON from HuggingFace.
    Fetch,
    /// Print number of cached items.
    Status,
}

#[derive(Subcommand)]
enum KeysAction {
    Set { provider: String },
    Unset { provider: String },
    List,
}

#[derive(Subcommand)]
enum RunsAction {
    /// List all saved runs (newest first).
    List,
    /// Print run.json + item ids for a run.
    Show { run_id: String },
    /// Delete runs older than the given duration (e.g. "7d", "24h").
    Prune {
        #[arg(long, default_value = "30d")]
        older_than: String,
        /// Don't actually delete; print what would be removed.
        #[arg(long)]
        dry_run: bool,
    },
}

fn item_to_ctx(item: &ManifestItem, default_task: TaskKind) -> anyhow::Result<RunContext> {
    let task = item.task.unwrap_or(default_task);
    let method_text = match (&item.method_text_path, &item.method_text) {
        (Some(p), _) => Some(std::fs::read_to_string(p)?),
        (None, Some(t)) => Some(t.clone()),
        _ => None,
    };
    let plot_code = match (&item.plot_code, &item.plot_code_path) {
        (Some(c), _) => Some(c.clone()),
        (None, Some(p)) => Some(std::fs::read_to_string(p)?),
        _ => None,
    };
    let source = SourceInputs {
        method_text,
        caption: item.caption.clone(),
        visual_intent: item.visual_intent.clone(),
        csv_path: item.csv_path.clone(),
        data_inline: None,
        pdf_paths: item.pdf_path.clone().into_iter().collect(),
        reference_ids: item.reference_ids.clone(),
        plot_code,
        existing_image_path: None,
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
            let path = cfg::config_path();
            if path.exists() {
                println!("config exists: {}", path.display());
                return Ok(());
            }
            cfg::write(&path, &cfg::CliConfig::default())?;
            println!("wrote {}", path.display());
        }
        Cmd::Run {
            method,
            caption,
            task,
            exp_mode,
        } => {
            let conf = cfg::load_or_default()?;
            let task_kind = cfg::parse_task_str(&task)?;
            let mode = cfg::parse_exp_mode(&exp_mode)?;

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
                    vlm_provider: conf.vlm.provider.name().into(),
                    vlm_model: conf.vlm.model.clone(),
                    image_provider: conf.image_gen.provider.name().into(),
                    image_model: conf.image_gen.model.clone(),
                },
            )?;

            let pipeline =
                TwoPhasePipelineBuilder::new(cfg::build_vlm(&conf)?, cfg::build_image_gen(&conf)?)
                    .exp_mode(mode)
                    .max_critic_rounds(conf.defaults.max_critic_rounds)
                    .vlm_model(conf.vlm.model.clone())
                    .image_model(conf.image_gen.model.clone())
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
            let conf = cfg::load_or_default()?;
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
                    cfg::build_vlm_from(m.defaults.vlm.provider, &conf)?,
                    cfg::build_image_gen_from(m.defaults.image_gen.provider, &conf)?,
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

            let (mut ok, mut fail) = (0usize, 0usize);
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
                let pid = cfg::parse_provider_str(&provider)?;
                let prompt = format!("API key for {}: ", pid.name());
                let secret = rpassword::prompt_password(&prompt)?;
                if secret.is_empty() {
                    anyhow::bail!("empty key — aborted");
                }
                cfg::set_secret(pid, &secret)?;
                println!("stored {} in keyring", pid.name());
            }
            KeysAction::Unset { provider } => {
                let pid = cfg::parse_provider_str(&provider)?;
                cfg::unset_secret(pid)?;
                println!("removed {}", pid.name());
            }
            KeysAction::List => {
                for (p, present) in cfg::list_secrets() {
                    let mark = if present { "set" } else { "—" };
                    println!("{:20} {}", p.name(), mark);
                }
            }
        },
        Cmd::Runs { action } => match action {
            RunsAction::List => list_runs(),
            RunsAction::Show { run_id } => show_run(&run_id)?,
            RunsAction::Prune {
                older_than,
                dry_run,
            } => prune_runs(&older_than, dry_run)?,
        },
        Cmd::Studio { port } => println!("studio on :{port}: launch via `paperprism-studio`"),
        Cmd::Polish {
            image,
            method,
            caption,
        } => {
            if !image.exists() {
                anyhow::bail!("image not found: {}", image.display());
            }
            let conf = cfg::load_or_default()?;
            let method_text = match method {
                Some(p) => Some(std::fs::read_to_string(p)?),
                None => None,
            };
            let mut ctx = RunContext::new(
                paperprism_core::TaskKind::Diagram,
                SourceInputs {
                    method_text,
                    caption,
                    existing_image_path: Some(image.clone()),
                    ..Default::default()
                },
                "polish",
            );
            ctx.iterations.push(paperprism_core::IterationArtifact {
                round: 0,
                description_used: "user-supplied diagram".into(),
                image_path: Some(image.clone()),
                succeeded: true,
                critic_notes: None,
                timestamp: Utc::now(),
            });
            let run_id = ctx.run_meta.run_id.clone();
            let paths = RunPaths::new(default_root(), &run_id);
            paths.ensure_run_dir()?;

            let pipeline =
                TwoPhasePipelineBuilder::new(cfg::build_vlm(&conf)?, cfg::build_image_gen(&conf)?)
                    .exp_mode(paperprism_core::ExpMode::DevPlannerStylist)
                    .max_critic_rounds(0)
                    .vlm_model(conf.vlm.model.clone())
                    .image_model(conf.image_gen.model.clone())
                    .run_dir(paths.run_dir())
                    .build();

            let event_sink = NdjsonEventSink::create(&paths).await?;
            let mut sink: Box<dyn EventSink> = Box::new(event_sink.handle());
            let result = pipeline.run(ctx, sink.as_mut()).await?;
            write_item_ctx(&paths, &result)?;

            println!("polished. run_id={run_id}");
            if let Some(s) = result.style.as_ref() {
                println!("\n--- styled description ---\n{}", s.styled_description);
            }
            println!("run dir: {}", paths.run_dir().display());
        }
        Cmd::Bench { action } => match action {
            BenchAction::Fetch => {
                let root = default_root();
                let (d, p) = paperprism_bench::fetch(&root).await?;
                println!(
                    "cached: diagram={d} items, plot={p} items at {}",
                    root.display()
                );
            }
            BenchAction::Status => {
                let root = default_root();
                let d = paperprism_bench::load_diagram(&root)?;
                let p = paperprism_bench::load_plot(&root)?;
                println!("diagram: {} items", d.len());
                println!("plot:    {} items", p.len());
            }
        },
    }
    Ok(())
}

fn list_runs() {
    let runs_dir = default_root().join("runs");
    let Ok(rd) = std::fs::read_dir(&runs_dir) else {
        println!("no runs at {}", runs_dir.display());
        return;
    };
    let mut entries: Vec<(String, std::fs::Metadata)> = Vec::new();
    for e in rd.flatten() {
        if let Ok(m) = e.metadata()
            && m.is_dir()
        {
            entries.push((e.file_name().to_string_lossy().to_string(), m));
        }
    }
    entries.sort_by_key(|(_, m)| std::cmp::Reverse(m.modified().ok()));
    for (id, _) in entries {
        println!("{id}");
    }
}

fn show_run(run_id: &str) -> anyhow::Result<()> {
    let dir = default_root().join("runs").join(run_id);
    if !dir.exists() {
        anyhow::bail!("run not found: {}", dir.display());
    }
    let meta = std::fs::read_to_string(dir.join("run.json")).unwrap_or_default();
    println!("=== run.json ===\n{meta}");
    let items_dir = dir.join("items");
    if let Ok(rd) = std::fs::read_dir(&items_dir) {
        println!("=== items ===");
        for e in rd.flatten() {
            println!("- {}", e.file_name().to_string_lossy());
        }
    }
    Ok(())
}

fn prune_runs(older_than: &str, dry_run: bool) -> anyhow::Result<()> {
    let dur = parse_duration(older_than)?;
    let cutoff = std::time::SystemTime::now()
        .checked_sub(dur)
        .unwrap_or(std::time::UNIX_EPOCH);
    let runs_dir = default_root().join("runs");
    let Ok(rd) = std::fs::read_dir(&runs_dir) else {
        println!("no runs at {}", runs_dir.display());
        return Ok(());
    };
    let mut removed = 0usize;
    let mut bytes = 0u64;
    for e in rd.flatten() {
        let Ok(m) = e.metadata() else { continue };
        if !m.is_dir() {
            continue;
        }
        let modified = m.modified().unwrap_or(std::time::UNIX_EPOCH);
        if modified < cutoff {
            let path = e.path();
            let size = dir_size(&path).unwrap_or(0);
            if dry_run {
                println!("[dry] would remove {} ({} bytes)", path.display(), size);
            } else {
                std::fs::remove_dir_all(&path)?;
                println!("removed {}", path.display());
            }
            removed += 1;
            bytes += size;
        }
    }
    println!(
        "{}: {removed} run(s), {} bytes",
        if dry_run { "dry-run" } else { "pruned" },
        bytes
    );
    Ok(())
}

fn parse_duration(s: &str) -> anyhow::Result<Duration> {
    let s = s.trim();
    if let Some(num) = s.strip_suffix('d') {
        return Ok(Duration::from_secs(num.parse::<u64>()? * 86_400));
    }
    if let Some(num) = s.strip_suffix('h') {
        return Ok(Duration::from_secs(num.parse::<u64>()? * 3_600));
    }
    if let Some(num) = s.strip_suffix('m') {
        return Ok(Duration::from_secs(num.parse::<u64>()? * 60));
    }
    Ok(Duration::from_secs(s.parse::<u64>()?))
}

fn dir_size(path: &std::path::Path) -> std::io::Result<u64> {
    let mut total = 0u64;
    if path.is_file() {
        return Ok(path.metadata()?.len());
    }
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let p = entry.path();
        let m = entry.metadata()?;
        if m.is_dir() {
            total += dir_size(&p)?;
        } else {
            total += m.len();
        }
    }
    Ok(total)
}
