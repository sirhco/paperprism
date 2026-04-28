//! mflux ImageGen provider.
//!
//! Two execution modes:
//! - **shell** (default): spawn `mflux-generate` per call. Reliable but slow
//!   due to MLX model load on every invocation.
//! - **sidecar**: long-lived `mflux-generate --serve` subprocess accepting
//!   newline-delimited JSON requests on stdin and emitting NDJSON
//!   responses on stdout. Started lazily on first call.
//!
//! Apple Silicon only (MLX). Caller can detect arch and fall back if
//! needed.

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use paperprism_core::{
    ImageData, ImageGenProvider, ImageGenRequest, ImageGenResponse, ProviderError, ProviderId,
};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Copy)]
pub enum MfluxMode {
    Shell,
    Sidecar,
}

#[derive(Clone)]
pub struct MfluxProvider {
    pub bin: String,
    pub workdir: PathBuf,
    pub steps: u32,
    pub mode: MfluxMode,
    sidecar: Arc<Mutex<Option<Sidecar>>>,
}

impl std::fmt::Debug for MfluxProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MfluxProvider")
            .field("bin", &self.bin)
            .field("steps", &self.steps)
            .field("mode", &self.mode)
            .finish()
    }
}

impl Default for MfluxProvider {
    fn default() -> Self {
        Self {
            bin: "mflux-generate".into(),
            workdir: std::env::temp_dir(),
            steps: 4,
            mode: MfluxMode::Shell,
            sidecar: Arc::new(Mutex::new(None)),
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

    pub fn with_mode(mut self, mode: MfluxMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn with_steps(mut self, steps: u32) -> Self {
        self.steps = steps;
        self
    }
}

struct Sidecar {
    stdin: tokio::process::ChildStdin,
    stdout: BufReader<tokio::process::ChildStdout>,
    _child: tokio::process::Child,
}

#[derive(Serialize)]
struct SidecarReq<'a> {
    model: &'a str,
    prompt: &'a str,
    steps: u32,
    seed: Option<u64>,
}

#[derive(Deserialize)]
struct SidecarResp {
    #[serde(default)]
    image_b64: Option<String>,
    #[serde(default)]
    error: Option<String>,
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
        match self.mode {
            MfluxMode::Shell => self.generate_shell(&req).await,
            MfluxMode::Sidecar => self.generate_sidecar(&req).await,
        }
    }
}

impl MfluxProvider {
    async fn generate_shell(
        &self,
        req: &ImageGenRequest,
    ) -> Result<ImageGenResponse, ProviderError> {
        let id = nanos();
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

    async fn generate_sidecar(
        &self,
        req: &ImageGenRequest,
    ) -> Result<ImageGenResponse, ProviderError> {
        let mut guard = self.sidecar.lock().await;
        if guard.is_none() {
            *guard = Some(self.spawn_sidecar()?);
        }
        let sidecar = guard.as_mut().expect("just set");

        let body = SidecarReq {
            model: &req.model,
            prompt: &req.prompt,
            steps: self.steps,
            seed: req.seed,
        };
        let line = format!("{}\n", serde_json::to_string(&body).unwrap_or_default());
        sidecar
            .stdin
            .write_all(line.as_bytes())
            .await
            .map_err(|e| ProviderError::Transport(format!("sidecar write: {e}")))?;
        sidecar
            .stdin
            .flush()
            .await
            .map_err(|e| ProviderError::Transport(format!("sidecar flush: {e}")))?;

        let mut response_line = String::new();
        sidecar
            .stdout
            .read_line(&mut response_line)
            .await
            .map_err(|e| ProviderError::Transport(format!("sidecar read: {e}")))?;
        let resp: SidecarResp = serde_json::from_str(response_line.trim())
            .map_err(|e| ProviderError::Malformed(format!("sidecar parse: {e}")))?;
        if let Some(err) = resp.error {
            return Err(ProviderError::Unavailable(err));
        }
        let b64 = resp
            .image_b64
            .ok_or_else(|| ProviderError::Malformed("sidecar: no image_b64".into()))?;
        let bytes = STANDARD
            .decode(b64.as_bytes())
            .map_err(|e| ProviderError::Malformed(format!("sidecar base64: {e}")))?;
        Ok(ImageGenResponse {
            image: ImageData::new(bytes, "image/png"),
        })
    }

    fn spawn_sidecar(&self) -> Result<Sidecar, ProviderError> {
        let mut child = Command::new(&self.bin)
            .arg("--serve")
            .arg("--steps")
            .arg(self.steps.to_string())
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::inherit())
            .spawn()
            .map_err(|e| ProviderError::Transport(format!("spawn mflux --serve: {e}")))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| ProviderError::Transport("no stdin".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| ProviderError::Transport("no stdout".into()))?;
        Ok(Sidecar {
            stdin,
            stdout: BufReader::new(stdout),
            _child: child,
        })
    }
}

fn nanos() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{n:x}")
}
