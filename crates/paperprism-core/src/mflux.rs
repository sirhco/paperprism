//! MFlux variant catalog + capability matrix.
//!
//! mflux ships several distinct console_scripts (one per family of models),
//! each with overlapping but not identical CLI surfaces. This module
//! enumerates every shipped variant and exposes the per-variant capability
//! flags so both the provider crate (argv builder) and the studio crate
//! (UI rendering) can drive off a single source of truth without depending
//! on each other.

use serde::{Deserialize, Serialize};

/// Configuration for the MFlux image-gen provider. Lives in `paperprism-core`
/// so both `paperprism-config` (TOML round-trip) and `paperprism-providers`
/// (argv builder) can share a single source of truth without a dep cycle.
///
/// Every field is optional so the union can host all variant-specific knobs
/// without touching variants that don't accept them. `#[serde(skip_serializing_if)]`
/// keeps the TOML clean across variant switches.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MfluxOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bin_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guidance: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantize: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lora_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lora_scales: Vec<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_ram: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub softness: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mask_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mlx_cache_limit_gb: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MfluxTask {
    TextToImage,
    Edit,
    Upscale,
    Depth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MfluxVariant {
    Flux1,
    ZImage,
    ZImageTurbo,
    Flux2Klein4b,
    Flux2Klein9b,
    Flux2KleinBase4b,
    Flux2KleinBase9b,
    Flux2Edit,
    Fibo,
    FiboLite,
    FiboEdit,
    FiboEditRmbg,
    Qwen,
    QwenEdit,
    Seedvr2_3b,
    Seedvr2_7b,
    DepthPro,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct MfluxCaps {
    pub task: MfluxTask,
    pub binary: &'static str,
    pub model_arg: Option<&'static str>,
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

const fn t2i(
    binary: &'static str,
    model_arg: Option<&'static str>,
    default_steps: u32,
    default_guidance: Option<f32>,
    takes_negative_prompt: bool,
    takes_lora: bool,
    approx_size_gb: u32,
) -> MfluxCaps {
    MfluxCaps {
        task: MfluxTask::TextToImage,
        binary,
        model_arg,
        takes_prompt: true,
        takes_refs: false,
        takes_mask: false,
        takes_dimensions: true,
        takes_steps: true,
        takes_guidance: default_guidance.is_some(),
        takes_negative_prompt,
        takes_lora,
        takes_quantize: true,
        takes_resolution: false,
        takes_softness: false,
        takes_low_ram: false,
        takes_mlx_cache_limit: false,
        takes_prompt_file: false,
        takes_metadata: false,
        default_steps: Some(default_steps),
        default_guidance,
        approx_size_gb: Some(approx_size_gb),
    }
}

impl MfluxVariant {
    pub const ALL: &'static [Self] = &[
        Self::Flux1,
        Self::ZImage,
        Self::ZImageTurbo,
        Self::Flux2Klein4b,
        Self::Flux2Klein9b,
        Self::Flux2KleinBase4b,
        Self::Flux2KleinBase9b,
        Self::Flux2Edit,
        Self::Fibo,
        Self::FiboLite,
        Self::FiboEdit,
        Self::FiboEditRmbg,
        Self::Qwen,
        Self::QwenEdit,
        Self::Seedvr2_3b,
        Self::Seedvr2_7b,
        Self::DepthPro,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Flux1 => "flux1",
            Self::ZImage => "z-image",
            Self::ZImageTurbo => "z-image-turbo",
            Self::Flux2Klein4b => "flux2-klein-4b",
            Self::Flux2Klein9b => "flux2-klein-9b",
            Self::Flux2KleinBase4b => "flux2-klein-base-4b",
            Self::Flux2KleinBase9b => "flux2-klein-base-9b",
            Self::Flux2Edit => "flux2-edit",
            Self::Fibo => "fibo",
            Self::FiboLite => "fibo-lite",
            Self::FiboEdit => "fibo-edit",
            Self::FiboEditRmbg => "fibo-edit-rmbg",
            Self::Qwen => "qwen",
            Self::QwenEdit => "qwen-edit",
            Self::Seedvr2_3b => "seedvr2-3b",
            Self::Seedvr2_7b => "seedvr2-7b",
            Self::DepthPro => "depth-pro",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Flux1 => "FLUX.1 (legacy)",
            Self::ZImage => "Z-Image",
            Self::ZImageTurbo => "Z-Image Turbo",
            Self::Flux2Klein4b => "FLUX.2 Klein 4B (distilled)",
            Self::Flux2Klein9b => "FLUX.2 Klein 9B (distilled)",
            Self::Flux2KleinBase4b => "FLUX.2 Klein Base 4B",
            Self::Flux2KleinBase9b => "FLUX.2 Klein Base 9B",
            Self::Flux2Edit => "FLUX.2 Edit",
            Self::Fibo => "FIBO",
            Self::FiboLite => "FIBO Lite",
            Self::FiboEdit => "FIBO Edit",
            Self::FiboEditRmbg => "FIBO Edit (background removal)",
            Self::Qwen => "Qwen Image",
            Self::QwenEdit => "Qwen Image Edit",
            Self::Seedvr2_3b => "SeedVR2 3B (upscale)",
            Self::Seedvr2_7b => "SeedVR2 7B (upscale)",
            Self::DepthPro => "Depth Pro (depth map)",
        }
    }

    pub fn caps(self) -> MfluxCaps {
        match self {
            Self::Flux1 => MfluxCaps {
                task: MfluxTask::TextToImage,
                binary: "mflux-generate",
                model_arg: None,
                takes_prompt: true,
                takes_refs: false,
                takes_mask: false,
                takes_dimensions: true,
                takes_steps: true,
                takes_guidance: true,
                takes_negative_prompt: true,
                takes_lora: true,
                takes_quantize: true,
                takes_resolution: false,
                takes_softness: false,
                takes_low_ram: false,
                takes_mlx_cache_limit: false,
                takes_prompt_file: false,
                takes_metadata: false,
                default_steps: Some(14),
                default_guidance: Some(3.5),
                approx_size_gb: Some(24),
            },
            Self::ZImage => t2i(
                "mflux-generate-z-image",
                None,
                50,
                Some(4.0),
                true,
                true,
                12,
            ),
            Self::ZImageTurbo => t2i(
                "mflux-generate-z-image-turbo",
                None,
                9,
                Some(4.0),
                true,
                true,
                12,
            ),
            Self::Flux2Klein4b => t2i(
                "mflux-generate-flux2",
                Some("flux2-klein-4b"),
                4,
                Some(1.0),
                false,
                true,
                15,
            ),
            Self::Flux2Klein9b => t2i(
                "mflux-generate-flux2",
                Some("flux2-klein-9b"),
                4,
                Some(1.0),
                false,
                true,
                32,
            ),
            Self::Flux2KleinBase4b => t2i(
                "mflux-generate-flux2",
                Some("flux2-klein-base-4b"),
                50,
                Some(3.5),
                false,
                true,
                15,
            ),
            Self::Flux2KleinBase9b => t2i(
                "mflux-generate-flux2",
                Some("flux2-klein-base-9b"),
                50,
                Some(3.5),
                false,
                true,
                32,
            ),
            Self::Flux2Edit => MfluxCaps {
                task: MfluxTask::Edit,
                binary: "mflux-generate-flux2-edit",
                model_arg: Some("flux2-klein-4b"),
                takes_prompt: true,
                takes_refs: true,
                takes_mask: false,
                takes_dimensions: true,
                takes_steps: true,
                takes_guidance: false,
                takes_negative_prompt: false,
                takes_lora: true,
                takes_quantize: true,
                takes_resolution: false,
                takes_softness: false,
                takes_low_ram: false,
                takes_mlx_cache_limit: false,
                takes_prompt_file: false,
                takes_metadata: false,
                default_steps: Some(4),
                default_guidance: None,
                approx_size_gb: Some(15),
            },
            Self::Fibo => MfluxCaps {
                task: MfluxTask::TextToImage,
                binary: "mflux-generate-fibo",
                model_arg: Some("fibo"),
                takes_prompt: true,
                takes_refs: false,
                takes_mask: false,
                takes_dimensions: true,
                takes_steps: true,
                takes_guidance: true,
                takes_negative_prompt: false,
                takes_lora: false,
                takes_quantize: true,
                takes_resolution: false,
                takes_softness: false,
                takes_low_ram: false,
                takes_mlx_cache_limit: false,
                takes_prompt_file: true,
                takes_metadata: true,
                default_steps: Some(50),
                default_guidance: Some(4.0),
                approx_size_gb: Some(32),
            },
            Self::FiboLite => MfluxCaps {
                task: MfluxTask::TextToImage,
                binary: "mflux-generate-fibo",
                model_arg: Some("fibo-lite"),
                takes_prompt: true,
                takes_refs: false,
                takes_mask: false,
                takes_dimensions: true,
                takes_steps: true,
                takes_guidance: true,
                takes_negative_prompt: false,
                takes_lora: false,
                takes_quantize: true,
                takes_resolution: false,
                takes_softness: false,
                takes_low_ram: false,
                takes_mlx_cache_limit: false,
                takes_prompt_file: true,
                takes_metadata: true,
                default_steps: Some(8),
                default_guidance: Some(1.0),
                approx_size_gb: Some(32),
            },
            Self::FiboEdit => MfluxCaps {
                task: MfluxTask::Edit,
                binary: "mflux-generate-fibo-edit",
                model_arg: Some("fibo-edit"),
                takes_prompt: true,
                takes_refs: true,
                takes_mask: true,
                takes_dimensions: true,
                takes_steps: true,
                takes_guidance: true,
                takes_negative_prompt: false,
                takes_lora: false,
                takes_quantize: true,
                takes_resolution: false,
                takes_softness: false,
                takes_low_ram: false,
                takes_mlx_cache_limit: false,
                takes_prompt_file: false,
                takes_metadata: true,
                default_steps: Some(50),
                default_guidance: Some(4.0),
                approx_size_gb: Some(32),
            },
            Self::FiboEditRmbg => MfluxCaps {
                task: MfluxTask::Edit,
                binary: "mflux-generate-fibo-edit",
                model_arg: Some("fibo-edit-rmbg"),
                takes_prompt: true,
                takes_refs: true,
                takes_mask: false,
                takes_dimensions: true,
                takes_steps: true,
                takes_guidance: true,
                takes_negative_prompt: false,
                takes_lora: false,
                takes_quantize: true,
                takes_resolution: false,
                takes_softness: false,
                takes_low_ram: false,
                takes_mlx_cache_limit: false,
                takes_prompt_file: false,
                takes_metadata: true,
                default_steps: Some(10),
                default_guidance: Some(1.0),
                approx_size_gb: Some(32),
            },
            Self::Qwen => MfluxCaps {
                task: MfluxTask::TextToImage,
                binary: "mflux-generate-qwen",
                model_arg: None,
                takes_prompt: true,
                takes_refs: false,
                takes_mask: false,
                takes_dimensions: true,
                takes_steps: true,
                takes_guidance: false,
                takes_negative_prompt: true,
                takes_lora: false,
                takes_quantize: true,
                takes_resolution: false,
                takes_softness: false,
                takes_low_ram: false,
                takes_mlx_cache_limit: false,
                takes_prompt_file: false,
                takes_metadata: false,
                default_steps: Some(30),
                default_guidance: None,
                approx_size_gb: Some(58),
            },
            Self::QwenEdit => MfluxCaps {
                task: MfluxTask::Edit,
                binary: "mflux-generate-qwen-edit",
                model_arg: None,
                takes_prompt: true,
                takes_refs: true,
                takes_mask: false,
                takes_dimensions: true,
                takes_steps: true,
                takes_guidance: true,
                takes_negative_prompt: false,
                takes_lora: true,
                takes_quantize: false,
                takes_resolution: false,
                takes_softness: false,
                takes_low_ram: false,
                takes_mlx_cache_limit: false,
                takes_prompt_file: false,
                takes_metadata: false,
                default_steps: Some(30),
                default_guidance: Some(2.5),
                approx_size_gb: Some(58),
            },
            Self::Seedvr2_3b => MfluxCaps {
                task: MfluxTask::Upscale,
                binary: "mflux-generate-seedvr2",
                model_arg: Some("seedvr2-3b"),
                takes_prompt: false,
                takes_refs: true,
                takes_mask: false,
                takes_dimensions: false,
                takes_steps: false,
                takes_guidance: false,
                takes_negative_prompt: false,
                takes_lora: false,
                takes_quantize: false,
                takes_resolution: true,
                takes_softness: true,
                takes_low_ram: true,
                takes_mlx_cache_limit: true,
                takes_prompt_file: false,
                takes_metadata: false,
                default_steps: None,
                default_guidance: None,
                approx_size_gb: Some(6),
            },
            Self::Seedvr2_7b => MfluxCaps {
                task: MfluxTask::Upscale,
                binary: "mflux-generate-seedvr2",
                model_arg: Some("seedvr2-7b"),
                takes_prompt: false,
                takes_refs: true,
                takes_mask: false,
                takes_dimensions: false,
                takes_steps: false,
                takes_guidance: false,
                takes_negative_prompt: false,
                takes_lora: false,
                takes_quantize: false,
                takes_resolution: true,
                takes_softness: true,
                takes_low_ram: true,
                takes_mlx_cache_limit: true,
                takes_prompt_file: false,
                takes_metadata: false,
                default_steps: None,
                default_guidance: None,
                approx_size_gb: Some(14),
            },
            Self::DepthPro => MfluxCaps {
                task: MfluxTask::Depth,
                binary: "mflux-save-depth",
                model_arg: None,
                takes_prompt: false,
                takes_refs: true,
                takes_mask: false,
                takes_dimensions: false,
                takes_steps: false,
                takes_guidance: false,
                takes_negative_prompt: false,
                takes_lora: false,
                takes_quantize: true,
                takes_resolution: false,
                takes_softness: false,
                takes_low_ram: false,
                takes_mlx_cache_limit: false,
                takes_prompt_file: false,
                takes_metadata: false,
                default_steps: None,
                default_guidance: None,
                approx_size_gb: Some(2),
            },
        }
    }
}

impl std::str::FromStr for MfluxVariant {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        for v in Self::ALL {
            if v.slug() == s {
                return Ok(*v);
            }
        }
        Err(format!("unknown mflux variant: {s}"))
    }
}

impl Default for MfluxVariant {
    fn default() -> Self {
        Self::Flux1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_has_seventeen_variants() {
        assert_eq!(MfluxVariant::ALL.len(), 17);
    }

    #[test]
    fn slug_from_str_roundtrip() {
        for v in MfluxVariant::ALL {
            let parsed: MfluxVariant = v.slug().parse().unwrap();
            assert_eq!(parsed, *v);
        }
    }

    #[test]
    fn upscale_variants_have_resolution() {
        assert!(MfluxVariant::Seedvr2_3b.caps().takes_resolution);
        assert!(MfluxVariant::Seedvr2_7b.caps().takes_resolution);
        assert!(!MfluxVariant::Flux1.caps().takes_resolution);
    }

    #[test]
    fn flux2_omits_negative_prompt() {
        assert!(!MfluxVariant::Flux2Klein4b.caps().takes_negative_prompt);
        assert!(!MfluxVariant::Flux2KleinBase9b.caps().takes_negative_prompt);
    }

    #[test]
    fn fibo_takes_prompt_file() {
        assert!(MfluxVariant::Fibo.caps().takes_prompt_file);
        assert!(MfluxVariant::FiboLite.caps().takes_prompt_file);
        assert!(!MfluxVariant::Flux1.caps().takes_prompt_file);
    }

    #[test]
    fn edit_variants_take_refs() {
        assert!(MfluxVariant::Flux2Edit.caps().takes_refs);
        assert!(MfluxVariant::FiboEdit.caps().takes_refs);
        assert!(MfluxVariant::QwenEdit.caps().takes_refs);
    }
}
