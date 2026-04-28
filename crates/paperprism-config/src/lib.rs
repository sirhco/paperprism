//! Shared config + provider factory + secret resolution.
//! Used by CLI, Studio, and MCP server.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Context;
use keyring::Entry;
use paperprism_core::{ImageGenProvider, ProviderId, VlmProvider};
use paperprism_providers::{
    AnthropicProvider, FakeImageGenProvider, FakeVlmProvider, GeminiDirectProvider, MfluxProvider,
    OllamaProvider, OpenAiCompatProvider, RetryConfig, RetryProvider,
};
use serde::{Deserialize, Serialize};

const KEYRING_SERVICE: &str = "paperprism";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliConfig {
    pub defaults: Defaults,
    pub vlm: ProviderEntry,
    pub image_gen: ProviderEntry,
    #[serde(default)]
    pub providers: Providers,
    #[serde(default)]
    pub plot: PlotCfg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Defaults {
    pub task: String,
    pub exp_mode: String,
    pub max_critic_rounds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderEntry {
    pub provider: ProviderId,
    pub model: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Providers {
    pub ollama: Option<OllamaCfg>,
    pub shimmy: Option<ShimmyCfg>,
    pub gemini_direct: Option<GeminiCfg>,
    pub gemini_vertex: Option<VertexCfg>,
    pub mflux: Option<MfluxCfg>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaCfg {
    pub base_url: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShimmyCfg {
    pub base_url: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeminiCfg {}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VertexCfg {
    pub project: String,
    pub location: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MfluxCfg {
    pub bin: Option<String>,
    pub steps: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotCfg {
    pub backend: String,
}
impl Default for PlotCfg {
    fn default() -> Self {
        Self {
            backend: "plotters".into(),
        }
    }
}

impl Default for CliConfig {
    fn default() -> Self {
        Self {
            defaults: Defaults {
                task: "diagram".into(),
                exp_mode: "dev_full".into(),
                max_critic_rounds: 3,
            },
            vlm: ProviderEntry {
                provider: ProviderId::Ollama,
                model: "qwen2.5-vl:7b".into(),
            },
            image_gen: ProviderEntry {
                provider: ProviderId::Fake,
                model: "fake".into(),
            },
            providers: Providers {
                ollama: Some(OllamaCfg {
                    base_url: "http://localhost:11434".into(),
                }),
                ..Default::default()
            },
            plot: PlotCfg::default(),
        }
    }
}

pub fn default_root() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        Path::new(&home).join(".paperprism")
    } else {
        PathBuf::from(".paperprism")
    }
}

pub fn config_path() -> PathBuf {
    default_root().join("config.toml")
}

pub fn load_or_default() -> anyhow::Result<CliConfig> {
    let path = config_path();
    if !path.exists() {
        return Ok(CliConfig::default());
    }
    let text = std::fs::read_to_string(path)?;
    Ok(toml::from_str(&text)?)
}

pub fn write(path: &Path, cfg: &CliConfig) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, toml::to_string_pretty(cfg)?)?;
    Ok(())
}

// ───── secrets ─────

#[derive(Debug, Clone, Copy)]
pub struct SecretSpec {
    pub keyring_account: &'static str,
    pub env_var: &'static str,
}

pub fn spec_for(p: ProviderId) -> Option<SecretSpec> {
    match p {
        ProviderId::GeminiDirect => Some(SecretSpec {
            keyring_account: "google_api_key",
            env_var: "GOOGLE_API_KEY",
        }),
        ProviderId::OpenAi => Some(SecretSpec {
            keyring_account: "openai_api_key",
            env_var: "OPENAI_API_KEY",
        }),
        ProviderId::Anthropic => Some(SecretSpec {
            keyring_account: "anthropic_api_key",
            env_var: "ANTHROPIC_API_KEY",
        }),
        ProviderId::OpenRouter => Some(SecretSpec {
            keyring_account: "openrouter_api_key",
            env_var: "OPENROUTER_API_KEY",
        }),
        _ => None,
    }
}

pub fn resolve_secret(p: ProviderId) -> Option<String> {
    let spec = spec_for(p)?;
    if let Ok(entry) = Entry::new(KEYRING_SERVICE, spec.keyring_account)
        && let Ok(s) = entry.get_password()
    {
        return Some(s);
    }
    if let Ok(v) = std::env::var(spec.env_var)
        && !v.is_empty()
    {
        return Some(v);
    }
    None
}

pub fn set_secret(p: ProviderId, secret: &str) -> anyhow::Result<()> {
    let spec = spec_for(p).context("provider does not use a secret")?;
    Entry::new(KEYRING_SERVICE, spec.keyring_account)?.set_password(secret)?;
    Ok(())
}

pub fn unset_secret(p: ProviderId) -> anyhow::Result<()> {
    let spec = spec_for(p).context("provider does not use a secret")?;
    let entry = Entry::new(KEYRING_SERVICE, spec.keyring_account)?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn list_secrets() -> Vec<(ProviderId, bool)> {
    use ProviderId::*;
    [GeminiDirect, OpenAi, Anthropic, OpenRouter]
        .into_iter()
        .map(|p| {
            let present = spec_for(p)
                .and_then(|s| Entry::new(KEYRING_SERVICE, s.keyring_account).ok())
                .and_then(|e| e.get_password().ok())
                .is_some();
            (p, present)
        })
        .collect()
}

pub fn parse_provider_str(s: &str) -> anyhow::Result<ProviderId> {
    Ok(match s {
        "google" | "gemini" | "gemini_direct" => ProviderId::GeminiDirect,
        "openai" => ProviderId::OpenAi,
        "anthropic" | "claude" => ProviderId::Anthropic,
        "openrouter" => ProviderId::OpenRouter,
        "vertex" | "gemini_vertex" => {
            anyhow::bail!("vertex uses ADC, not a stored API key")
        }
        other => anyhow::bail!("unknown provider: {other}"),
    })
}

// ───── factory ─────

pub fn build_vlm_from(
    provider: ProviderId,
    cfg: &CliConfig,
) -> anyhow::Result<Arc<dyn VlmProvider>> {
    let raw: Arc<dyn VlmProvider> = match provider {
        ProviderId::Fake => Arc::new(FakeVlmProvider::default()),
        ProviderId::Ollama => {
            let base = cfg
                .providers
                .ollama
                .as_ref()
                .map(|c| c.base_url.clone())
                .unwrap_or_else(|| "http://localhost:11434".into());
            Arc::new(OllamaProvider::new(base))
        }
        ProviderId::Shimmy => {
            let base = cfg
                .providers
                .shimmy
                .as_ref()
                .map(|c| c.base_url.clone())
                .unwrap_or_else(|| "http://localhost:11435".into());
            Arc::new(OpenAiCompatProvider::shimmy(base))
        }
        ProviderId::OpenAi => Arc::new(OpenAiCompatProvider::openai(need_secret(provider)?)),
        ProviderId::OpenRouter => {
            Arc::new(OpenAiCompatProvider::openrouter(need_secret(provider)?))
        }
        ProviderId::Anthropic => Arc::new(AnthropicProvider::new(need_secret(provider)?)),
        ProviderId::GeminiDirect => Arc::new(GeminiDirectProvider::new(need_secret(provider)?)),
        ProviderId::GeminiVertex => {
            anyhow::bail!("gemini_vertex VLM requires async init; not yet wired in factory");
        }
        ProviderId::Mflux => anyhow::bail!("mflux is image-gen only, not a VLM"),
    };
    Ok(Arc::new(RetryProvider::new(raw, RetryConfig::default())))
}

pub fn build_image_gen_from(
    provider: ProviderId,
    cfg: &CliConfig,
) -> anyhow::Result<Arc<dyn ImageGenProvider>> {
    let raw: Arc<dyn ImageGenProvider> = match provider {
        ProviderId::Fake => Arc::new(FakeImageGenProvider),
        ProviderId::GeminiDirect => Arc::new(GeminiDirectProvider::new(need_secret(provider)?)),
        ProviderId::Mflux => {
            let mflux = cfg.providers.mflux.as_ref();
            let bin = mflux.and_then(|m| m.bin.clone()).unwrap_or_else(|| "mflux-generate".into());
            let steps = mflux.and_then(|m| m.steps);
            let mut p = MfluxProvider::new(bin);
            if let Some(s) = steps {
                p = p.with_steps(s);
            }
            Arc::new(p)
        }
        ProviderId::GeminiVertex => {
            anyhow::bail!("gemini_vertex requires async init; not yet wired");
        }
        other => anyhow::bail!(
            "ImageGen provider {} not supported (only fake/gemini_direct/gemini_vertex/mflux)",
            other.name()
        ),
    };
    Ok(Arc::new(RetryProvider::new(raw, RetryConfig::default())))
}

pub fn build_vlm(cfg: &CliConfig) -> anyhow::Result<Arc<dyn VlmProvider>> {
    build_vlm_from(cfg.vlm.provider, cfg)
}

pub fn build_image_gen(cfg: &CliConfig) -> anyhow::Result<Arc<dyn ImageGenProvider>> {
    build_image_gen_from(cfg.image_gen.provider, cfg)
}

fn need_secret(p: ProviderId) -> anyhow::Result<String> {
    resolve_secret(p).ok_or_else(|| {
        anyhow::anyhow!(
            "no API key for {} (set via `paperprism keys set <provider>` or env var)",
            p.name()
        )
    })
}

pub fn parse_exp_mode(s: &str) -> anyhow::Result<paperprism_core::ExpMode> {
    use paperprism_core::ExpMode;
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

pub fn parse_task_str(s: &str) -> anyhow::Result<paperprism_core::TaskKind> {
    match s {
        "diagram" => Ok(paperprism_core::TaskKind::Diagram),
        "plot" => Ok(paperprism_core::TaskKind::Plot),
        _ => anyhow::bail!("--task must be diagram or plot"),
    }
}
