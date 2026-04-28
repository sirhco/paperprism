use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::content::{ContentPart, ImageData};
use crate::error::ProviderError;

/// Identifier used in config / manifests to select a provider implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderId {
    Fake,
    Ollama,
    Shimmy,
    Mflux,
    GeminiDirect,
    GeminiVertex,
    OpenAi,
    Anthropic,
    OpenRouter,
}

impl ProviderId {
    pub const ALL: &'static [Self] = &[
        Self::Fake,
        Self::Ollama,
        Self::Shimmy,
        Self::Mflux,
        Self::GeminiDirect,
        Self::GeminiVertex,
        Self::OpenAi,
        Self::Anthropic,
        Self::OpenRouter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ProviderId::Fake => "fake",
            ProviderId::Ollama => "ollama",
            ProviderId::Shimmy => "shimmy",
            ProviderId::Mflux => "mflux",
            ProviderId::GeminiDirect => "gemini_direct",
            ProviderId::GeminiVertex => "gemini_vertex",
            ProviderId::OpenAi => "openai",
            ProviderId::Anthropic => "anthropic",
            ProviderId::OpenRouter => "openrouter",
        }
    }

    pub fn supports_vlm(self) -> bool {
        !matches!(self, Self::Mflux)
    }

    pub fn supports_image(self) -> bool {
        matches!(
            self,
            Self::Fake | Self::GeminiDirect | Self::GeminiVertex | Self::Mflux
        )
    }

    pub fn needs_api_key(self) -> bool {
        matches!(
            self,
            Self::OpenAi | Self::Anthropic | Self::GeminiDirect | Self::OpenRouter
        )
    }
}

impl std::str::FromStr for ProviderId {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "fake" => Self::Fake,
            "ollama" => Self::Ollama,
            "shimmy" => Self::Shimmy,
            "mflux" => Self::Mflux,
            "google" | "gemini" | "gemini_direct" => Self::GeminiDirect,
            "vertex" | "gemini_vertex" => Self::GeminiVertex,
            "openai" => Self::OpenAi,
            "anthropic" | "claude" => Self::Anthropic,
            "openrouter" => Self::OpenRouter,
            other => return Err(format!("unknown provider: {other}")),
        })
    }
}

#[cfg(test)]
mod provider_id_tests {
    use super::*;

    #[test]
    fn all_has_nine_entries() {
        assert_eq!(ProviderId::ALL.len(), 9);
    }

    #[test]
    fn name_from_str_roundtrip() {
        for &p in ProviderId::ALL {
            let parsed: ProviderId = p.name().parse().unwrap();
            assert_eq!(parsed, p);
        }
    }

    #[test]
    fn from_str_aliases() {
        assert_eq!(
            "google".parse::<ProviderId>().unwrap(),
            ProviderId::GeminiDirect
        );
        assert_eq!(
            "claude".parse::<ProviderId>().unwrap(),
            ProviderId::Anthropic
        );
        assert_eq!(
            "vertex".parse::<ProviderId>().unwrap(),
            ProviderId::GeminiVertex
        );
    }

    #[test]
    fn role_predicates() {
        assert!(ProviderId::Anthropic.supports_vlm());
        assert!(!ProviderId::Mflux.supports_vlm());
        assert!(ProviderId::Mflux.supports_image());
        assert!(!ProviderId::Anthropic.supports_image());
        assert!(ProviderId::Anthropic.needs_api_key());
        assert!(!ProviderId::Ollama.needs_api_key());
    }
}

#[derive(Debug, Clone)]
pub struct VlmRequest {
    pub model: String,
    pub system: Option<String>,
    pub parts: Vec<ContentPart>,
    pub temperature: Option<f32>,
    pub max_output_tokens: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct VlmResponse {
    pub text: String,
    pub usage_input_tokens: Option<u32>,
    pub usage_output_tokens: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct ImageGenRequest {
    pub model: String,
    pub prompt: String,
    pub reference_images: Vec<ImageData>,
    pub aspect_ratio: Option<String>,
    pub seed: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct ImageGenResponse {
    pub image: ImageData,
}

#[async_trait]
pub trait VlmProvider: Send + Sync {
    fn id(&self) -> ProviderId;
    fn supports_vision(&self) -> bool;
    async fn complete(&self, req: VlmRequest) -> Result<VlmResponse, ProviderError>;
}

#[async_trait]
pub trait ImageGenProvider: Send + Sync {
    fn id(&self) -> ProviderId;
    async fn generate(&self, req: ImageGenRequest) -> Result<ImageGenResponse, ProviderError>;
}

// Blanket impls so `Arc<dyn Trait>` itself impls the trait — needed when
// stacking decorators like `RetryProvider<Arc<dyn VlmProvider>>`.

#[async_trait]
impl VlmProvider for std::sync::Arc<dyn VlmProvider> {
    fn id(&self) -> ProviderId {
        (**self).id()
    }
    fn supports_vision(&self) -> bool {
        (**self).supports_vision()
    }
    async fn complete(&self, req: VlmRequest) -> Result<VlmResponse, ProviderError> {
        (**self).complete(req).await
    }
}

#[async_trait]
impl ImageGenProvider for std::sync::Arc<dyn ImageGenProvider> {
    fn id(&self) -> ProviderId {
        (**self).id()
    }
    async fn generate(&self, req: ImageGenRequest) -> Result<ImageGenResponse, ProviderError> {
        (**self).generate(req).await
    }
}
