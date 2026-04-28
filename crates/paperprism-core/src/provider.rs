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
