use std::path::{Path, PathBuf};

use paperprism_core::ProviderId;
use serde::{Deserialize, Serialize};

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

pub fn config_path() -> PathBuf {
    paperprism_persist::default_root().join("config.toml")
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
    let text = toml::to_string_pretty(cfg)?;
    std::fs::write(path, text)?;
    Ok(())
}
