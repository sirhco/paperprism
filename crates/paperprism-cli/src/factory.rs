use std::sync::Arc;

use paperprism_core::{ImageGenProvider, ProviderId, VlmProvider};
use paperprism_providers::{FakeImageGenProvider, FakeVlmProvider, OllamaProvider};

use crate::config::CliConfig;

pub fn build_vlm_from(
    provider: ProviderId,
    cfg: &CliConfig,
) -> anyhow::Result<Arc<dyn VlmProvider>> {
    match provider {
        ProviderId::Fake => Ok(Arc::new(FakeVlmProvider::default())),
        ProviderId::Ollama => {
            let base = cfg
                .providers
                .ollama
                .as_ref()
                .map(|c| c.base_url.clone())
                .unwrap_or_else(|| "http://localhost:11434".into());
            Ok(Arc::new(OllamaProvider::new(base)))
        }
        other => anyhow::bail!("VLM provider {} not yet implemented (M2)", other.name()),
    }
}

pub fn build_image_gen_from(provider: ProviderId) -> anyhow::Result<Arc<dyn ImageGenProvider>> {
    match provider {
        ProviderId::Fake => Ok(Arc::new(FakeImageGenProvider)),
        other => anyhow::bail!(
            "ImageGen provider {} not yet implemented (M2)",
            other.name()
        ),
    }
}

pub fn build_vlm(cfg: &CliConfig) -> anyhow::Result<Arc<dyn VlmProvider>> {
    build_vlm_from(cfg.vlm.provider, cfg)
}

pub fn build_image_gen(cfg: &CliConfig) -> anyhow::Result<Arc<dyn ImageGenProvider>> {
    build_image_gen_from(cfg.image_gen.provider)
}
