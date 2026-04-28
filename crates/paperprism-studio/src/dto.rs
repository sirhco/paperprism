//! Wire types shared by SSR handlers and hydrated components. Keep these
//! tiny and serde-friendly so they compile under both `ssr` and `hydrate`
//! feature sets.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyEntry {
    pub provider: String,
    pub present: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeySetReq {
    pub key: String,
}

/// Capability descriptor handed to the Settings UI so it can render
/// per-variant fields without hardcoding the list. Mirrors the in-core
/// `MfluxCaps` struct one-to-one.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfluxVariantSpec {
    pub slug: String,
    pub label: String,
    pub task: String,
    pub binary: String,
    pub model_arg: Option<String>,
    pub takes_prompt: bool,
    pub takes_refs: bool,
    pub takes_mask: bool,
    pub takes_dimensions: bool,
    pub takes_steps: bool,
    pub takes_guidance: bool,
    pub takes_negative_prompt: bool,
    pub takes_lora: bool,
    pub takes_quantize: bool,
    pub takes_resolution: bool,
    pub takes_softness: bool,
    pub takes_low_ram: bool,
    pub takes_mlx_cache_limit: bool,
    pub takes_prompt_file: bool,
    pub takes_metadata: bool,
    pub default_steps: Option<u32>,
    pub default_guidance: Option<f32>,
    pub approx_size_gb: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os: String,
    pub arch: String,
    pub is_apple_silicon: bool,
    pub providers: Vec<ProviderProbe>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderProbe {
    pub provider: String,
    pub available: bool,
    /// Short reason when `available == false`, suitable for display next to
    /// the disabled option (e.g. "Not reachable at http://localhost:11434").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// For Ollama / Shimmy: discovered installed model ids (datalist source).
    /// For mflux: per-variant slugs whose binary was found on PATH.
    #[serde(default)]
    pub models: Vec<String>,
    /// One-line install / setup pointer surfaced to the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_hint: Option<String>,
}

impl MfluxVariantSpec {
    pub fn from_variant(v: paperprism_core::MfluxVariant) -> Self {
        let c = v.caps();
        Self {
            slug: v.slug().into(),
            label: v.label().into(),
            task: match c.task {
                paperprism_core::MfluxTask::TextToImage => "text-to-image".into(),
                paperprism_core::MfluxTask::Edit => "edit".into(),
                paperprism_core::MfluxTask::Upscale => "upscale".into(),
                paperprism_core::MfluxTask::Depth => "depth".into(),
            },
            binary: c.binary.into(),
            model_arg: c.model_arg.map(String::from),
            takes_prompt: c.takes_prompt,
            takes_refs: c.takes_refs,
            takes_mask: c.takes_mask,
            takes_dimensions: c.takes_dimensions,
            takes_steps: c.takes_steps,
            takes_guidance: c.takes_guidance,
            takes_negative_prompt: c.takes_negative_prompt,
            takes_lora: c.takes_lora,
            takes_quantize: c.takes_quantize,
            takes_resolution: c.takes_resolution,
            takes_softness: c.takes_softness,
            takes_low_ram: c.takes_low_ram,
            takes_mlx_cache_limit: c.takes_mlx_cache_limit,
            takes_prompt_file: c.takes_prompt_file,
            takes_metadata: c.takes_metadata,
            default_steps: c.default_steps,
            default_guidance: c.default_guidance,
            approx_size_gb: c.approx_size_gb,
        }
    }
}
