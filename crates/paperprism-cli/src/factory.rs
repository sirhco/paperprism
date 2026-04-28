use std::sync::Arc;

use paperprism_core::{ImageGenProvider, ProviderId, VlmProvider};
use paperprism_providers::{
    AnthropicProvider, FakeImageGenProvider, FakeVlmProvider, GeminiDirectProvider, MfluxProvider,
    OllamaProvider, OpenAiCompatProvider, RetryConfig, RetryProvider,
};

use crate::config::CliConfig;
use crate::secrets;

fn need_secret(p: ProviderId) -> anyhow::Result<String> {
    secrets::resolve(p).ok_or_else(|| {
        anyhow::anyhow!(
            "no API key for {} (set via `paperprism keys set <provider>` or env var)",
            p.name()
        )
    })
}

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
    let _ = cfg;
    let raw: Arc<dyn ImageGenProvider> = match provider {
        ProviderId::Fake => Arc::new(FakeImageGenProvider),
        ProviderId::GeminiDirect => Arc::new(GeminiDirectProvider::new(need_secret(provider)?)),
        ProviderId::GeminiVertex => {
            anyhow::bail!("gemini_vertex requires async init; not yet wired in factory");
        }
        ProviderId::Mflux => Arc::new(MfluxProvider::default()),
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
