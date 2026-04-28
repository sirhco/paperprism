//! mflux ImageGen provider — shells out to the `mflux-generate` CLI.
//!
//! Apple Silicon only (MLX). The provider does not check the host architecture;
//! callers can detect arch and fall back to a cloud provider if needed.

use std::path::PathBuf;

use async_trait::async_trait;
use paperprism_core::{
    ImageData, ImageGenProvider, ImageGenRequest, ImageGenResponse, ProviderError, ProviderId,
};
use tokio::process::Command;

#[derive(Debug, Clone)]
pub struct MfluxProvider {
    /// Path to `mflux-generate`. Defaults to looking it up on PATH.
    pub bin: String,
    /// Workdir for the temp output PNG.
    pub workdir: PathBuf,
    /// Default steps (e.g. 4 for schnell, 20-30 for dev).
    pub steps: u32,
}

impl Default for MfluxProvider {
    fn default() -> Self {
        Self {
            bin: "mflux-generate".into(),
            workdir: std::env::temp_dir(),
            steps: 4,
        }
    }
}

impl MfluxProvider {
    pub fn new(bin: impl Into<String>) -> Self {
        Self {
            bin: bin.into(),
            ..Default::default()
        }
    }
}

#[async_trait]
impl ImageGenProvider for MfluxProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Mflux
    }

    async fn generate(&self, req: ImageGenRequest) -> Result<ImageGenResponse, ProviderError> {
        if !req.reference_images.is_empty() {
            tracing::warn!("mflux ignores reference_images");
        }

        let id = ulid_like();
        let out = self.workdir.join(format!("paperprism-mflux-{id}.png"));

        let mut cmd = Command::new(&self.bin);
        cmd.arg("--model")
            .arg(&req.model)
            .arg("--prompt")
            .arg(&req.prompt)
            .arg("--steps")
            .arg(self.steps.to_string())
            .arg("--output")
            .arg(&out);
        if let Some(seed) = req.seed {
            cmd.arg("--seed").arg(seed.to_string());
        }

        let status = cmd
            .status()
            .await
            .map_err(|e| ProviderError::Transport(format!("spawn mflux: {e}")))?;
        if !status.success() {
            return Err(ProviderError::Unavailable(format!(
                "mflux exit {:?}",
                status.code()
            )));
        }

        let bytes = tokio::fs::read(&out)
            .await
            .map_err(|e| ProviderError::Malformed(format!("read mflux output: {e}")))?;
        let _ = tokio::fs::remove_file(&out).await;
        Ok(ImageGenResponse {
            image: ImageData::new(bytes, "image/png"),
        })
    }
}

fn ulid_like() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}
