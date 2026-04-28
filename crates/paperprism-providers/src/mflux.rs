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

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use paperprism_core::{
    ImageData, ImageGenProvider, ImageGenRequest, ImageGenResponse, MfluxOptions, MfluxTask,
    MfluxVariant, ProviderError, ProviderId,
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
    pub mode: MfluxMode,
    pub variant: MfluxVariant,
    pub opts: MfluxOptions,
    sidecar: Arc<Mutex<Option<Sidecar>>>,
}

impl std::fmt::Debug for MfluxProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MfluxProvider")
            .field("bin", &self.bin)
            .field("variant", &self.variant)
            .field("mode", &self.mode)
            .finish()
    }
}

impl Default for MfluxProvider {
    fn default() -> Self {
        Self {
            bin: MfluxVariant::Flux1.caps().binary.into(),
            workdir: std::env::temp_dir(),
            mode: MfluxMode::Shell,
            variant: MfluxVariant::Flux1,
            opts: MfluxOptions::default(),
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
        self.opts.steps = Some(steps);
        self
    }

    pub fn with_variant(mut self, variant: MfluxVariant) -> Self {
        self.variant = variant;
        self.bin = variant.caps().binary.into();
        self
    }

    /// Build a provider from a `MfluxOptions` config slot. Variant is resolved
    /// from `opts.variant` (slug) — defaults to `Flux1` when unset/unparseable.
    /// Binary is resolved as `opts.bin_dir.join(variant.caps().binary)` when
    /// `bin_dir` is set, else just `variant.caps().binary` (PATH lookup).
    pub fn from_cfg(opts: &MfluxOptions) -> Self {
        let variant = opts
            .variant
            .as_deref()
            .and_then(|s| s.parse::<MfluxVariant>().ok())
            .unwrap_or_default();
        let caps = variant.caps();
        let bin = match opts.bin_dir.as_deref() {
            Some(dir) => Path::new(dir)
                .join(caps.binary)
                .to_string_lossy()
                .into_owned(),
            None => caps.binary.into(),
        };
        // Always use shell mode from `from_cfg`. Sidecar mode requires the
        // legacy `mflux-generate --serve` flag and stays opt-in via
        // `MfluxProvider::with_mode(MfluxMode::Sidecar)`.
        let mode = MfluxMode::Shell;
        Self {
            bin,
            workdir: std::env::temp_dir(),
            mode,
            variant,
            opts: opts.clone(),
            sidecar: Arc::new(Mutex::new(None)),
        }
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
        match self.mode {
            MfluxMode::Shell => self.generate_shell(&req).await,
            MfluxMode::Sidecar => {
                if !matches!(self.variant, MfluxVariant::Flux1) {
                    return Err(ProviderError::Unavailable(format!(
                        "mflux sidecar mode only supported for flux1, not {}",
                        self.variant.slug()
                    )));
                }
                self.generate_sidecar(&req).await
            }
        }
    }
}

/// Stage `reference_images` to disk so variants that need `--image-path(s)`
/// can pass real filesystem paths to mflux.
async fn stage_refs(workdir: &Path, refs: &[ImageData]) -> Result<Vec<PathBuf>, ProviderError> {
    let mut paths = Vec::with_capacity(refs.len());
    for (i, img) in refs.iter().enumerate() {
        let ext = match img.mime.as_str() {
            "image/jpeg" | "image/jpg" => "jpg",
            "image/webp" => "webp",
            _ => "png",
        };
        let p = workdir.join(format!("paperprism-mflux-ref-{}-{}.{ext}", nanos(), i));
        tokio::fs::write(&p, &img.bytes)
            .await
            .map_err(|e| ProviderError::Transport(format!("write ref image: {e}")))?;
        paths.push(p);
    }
    Ok(paths)
}

/// Build the argv vector for a given variant. Pure function, no I/O — every
/// caller passes pre-staged ref paths and a target output path. Returned
/// argv is ready to hand to `Command::new(bin).args(...)`.
pub fn build_argv(
    variant: MfluxVariant,
    opts: &MfluxOptions,
    req: &ImageGenRequest,
    output: &Path,
    ref_paths: &[PathBuf],
) -> Vec<OsString> {
    let caps = variant.caps();
    let mut a: Vec<OsString> = Vec::new();
    let push_pair = |a: &mut Vec<OsString>, key: &str, val: OsString| {
        a.push(OsString::from(key));
        a.push(val);
    };

    // --model: prefer caller's req.model when non-empty AND variant lacks a
    // hardcoded model_arg; fall back to caps.model_arg; finally to opts.model.
    let model_arg = opts
        .model
        .clone()
        .or_else(|| caps.model_arg.map(String::from))
        .or_else(|| {
            if !req.model.is_empty() {
                Some(req.model.clone())
            } else {
                None
            }
        });
    if let Some(m) = model_arg {
        push_pair(&mut a, "--model", m.into());
    }

    if caps.takes_prompt && !req.prompt.is_empty() {
        push_pair(&mut a, "--prompt", req.prompt.clone().into());
    }
    if caps.takes_prompt_file
        && let Some(p) = &opts.prompt_file
    {
        push_pair(&mut a, "--prompt-file", p.clone().into());
    }
    if caps.takes_negative_prompt
        && let Some(np) = &opts.negative_prompt
    {
        push_pair(&mut a, "--negative-prompt", np.clone().into());
    }

    if caps.takes_dimensions {
        if let Some(w) = opts.width {
            push_pair(&mut a, "--width", w.to_string().into());
        }
        if let Some(h) = opts.height {
            push_pair(&mut a, "--height", h.to_string().into());
        }
    }
    if caps.takes_steps {
        let steps = opts.steps.or(caps.default_steps);
        if let Some(s) = steps {
            push_pair(&mut a, "--steps", s.to_string().into());
        }
    }
    if caps.takes_guidance {
        let g = opts.guidance.or(caps.default_guidance);
        if let Some(g) = g {
            push_pair(&mut a, "--guidance", format!("{g}").into());
        }
    }
    if caps.takes_quantize
        && let Some(q) = opts.quantize
    {
        push_pair(&mut a, "--quantize", q.to_string().into());
    }
    if caps.takes_lora && !opts.lora_paths.is_empty() {
        a.push("--lora-paths".into());
        for p in &opts.lora_paths {
            a.push(p.clone().into());
        }
        if !opts.lora_scales.is_empty() {
            a.push("--lora-scales".into());
            for s in &opts.lora_scales {
                a.push(format!("{s}").into());
            }
        }
    }
    if caps.takes_resolution
        && let Some(r) = &opts.resolution
    {
        push_pair(&mut a, "--resolution", r.clone().into());
    }
    if caps.takes_softness
        && let Some(s) = opts.softness
    {
        push_pair(&mut a, "--softness", format!("{s}").into());
    }
    if caps.takes_low_ram && opts.low_ram == Some(true) {
        a.push("--low-ram".into());
    }
    if caps.takes_mlx_cache_limit
        && let Some(c) = opts.mlx_cache_limit_gb
    {
        push_pair(&mut a, "--mlx-cache-limit-gb", c.to_string().into());
    }
    if caps.takes_metadata && opts.metadata == Some(true) {
        a.push("--metadata".into());
    }
    if caps.takes_mask
        && let Some(p) = &opts.mask_path
    {
        push_pair(&mut a, "--mask-path", p.clone().into());
    }
    if caps.takes_refs && !ref_paths.is_empty() {
        // Variants that take a single image use `--image-path`; variants that
        // take multiple use `--image-paths`. We pick by task.
        let key = match caps.task {
            MfluxTask::Upscale | MfluxTask::Depth => "--image-path",
            _ if matches!(variant, MfluxVariant::FiboEdit | MfluxVariant::FiboEditRmbg) => {
                "--image-path"
            }
            _ => "--image-paths",
        };
        a.push(key.into());
        if key == "--image-path" {
            a.push(ref_paths[0].clone().into_os_string());
        } else {
            for p in ref_paths {
                a.push(p.clone().into_os_string());
            }
        }
    }

    if let Some(seed) = req.seed {
        push_pair(&mut a, "--seed", seed.to_string().into());
    }

    // depth-pro writes to <input>_depth.png and ignores --output.
    if !matches!(caps.task, MfluxTask::Depth) {
        push_pair(&mut a, "--output", output.as_os_str().to_owned());
    }

    a
}

impl MfluxProvider {
    async fn generate_shell(
        &self,
        req: &ImageGenRequest,
    ) -> Result<ImageGenResponse, ProviderError> {
        let caps = self.variant.caps();
        let id = nanos();
        let out = self
            .workdir
            .join(format!("paperprism-mflux-{}-{id}.png", self.variant.slug()));

        if caps.takes_refs && req.reference_images.is_empty() {
            return Err(ProviderError::Malformed(format!(
                "{} requires reference images",
                self.variant.slug()
            )));
        }

        let ref_paths = if caps.takes_refs {
            stage_refs(&self.workdir, &req.reference_images).await?
        } else {
            Vec::new()
        };

        let argv = build_argv(self.variant, &self.opts, req, &out, &ref_paths);

        let status = Command::new(&self.bin)
            .args(&argv)
            .status()
            .await
            .map_err(|e| ProviderError::Transport(format!("spawn {}: {e}", self.bin)))?;
        if !status.success() {
            // Best-effort cleanup of staged refs.
            for p in &ref_paths {
                let _ = tokio::fs::remove_file(p).await;
            }
            return Err(ProviderError::Unavailable(format!(
                "mflux ({}) exit {:?}",
                self.variant.slug(),
                status.code()
            )));
        }

        // depth-pro: read sibling <input>_depth.png.
        let read_path: PathBuf = if matches!(caps.task, MfluxTask::Depth) {
            let src = ref_paths
                .first()
                .cloned()
                .ok_or_else(|| ProviderError::Malformed("depth-pro: no input image".into()))?;
            depth_output_path(&src)
        } else {
            out.clone()
        };

        let bytes = tokio::fs::read(&read_path).await.map_err(|e| {
            ProviderError::Malformed(format!("read mflux output {}: {e}", read_path.display()))
        })?;
        let _ = tokio::fs::remove_file(&read_path).await;
        for p in &ref_paths {
            let _ = tokio::fs::remove_file(p).await;
        }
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
            steps: self.opts.steps.unwrap_or(4),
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
            .arg(self.opts.steps.unwrap_or(4).to_string())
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

/// `mflux-save-depth` writes `<input>_depth.png` next to the input image
/// regardless of any `--output` flag. Locate that sibling.
fn depth_output_path(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{stem}_depth.png"))
}

fn nanos() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{n:x}")
}

#[cfg(test)]
mod argv_tests {
    use super::*;

    fn req(prompt: &str, model: &str, seed: Option<u64>) -> ImageGenRequest {
        ImageGenRequest {
            model: model.into(),
            prompt: prompt.into(),
            reference_images: vec![],
            aspect_ratio: None,
            seed,
        }
    }

    fn argv_strs(av: &[OsString]) -> Vec<String> {
        av.iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn argv_z_image_turbo_uses_default_steps_and_guidance() {
        let opts = MfluxOptions::default();
        let r = req("a cat", "Tongyi-MAI/Z-Image", Some(42));
        let out = std::path::PathBuf::from("/tmp/x.png");
        let av = build_argv(MfluxVariant::ZImageTurbo, &opts, &r, &out, &[]);
        let s = argv_strs(&av);
        assert!(s.iter().any(|x| x == "--prompt"));
        assert!(s.iter().any(|x| x == "a cat"));
        assert_eq!(
            s.iter()
                .position(|x| x == "--steps")
                .map(|i| s[i + 1].clone()),
            Some("9".into()),
            "got: {s:?}"
        );
        assert_eq!(
            s.iter()
                .position(|x| x == "--seed")
                .map(|i| s[i + 1].clone()),
            Some("42".into())
        );
        assert_eq!(
            s.iter()
                .position(|x| x == "--output")
                .map(|i| s[i + 1].clone()),
            Some("/tmp/x.png".into())
        );
    }

    #[test]
    fn argv_flux2_omits_negative_prompt() {
        let opts = MfluxOptions {
            negative_prompt: Some("bad".into()),
            ..Default::default()
        };
        let r = req("hi", "", None);
        let out = std::path::PathBuf::from("/tmp/x.png");
        let av = build_argv(MfluxVariant::Flux2Klein4b, &opts, &r, &out, &[]);
        let s = argv_strs(&av);
        assert!(
            !s.iter().any(|x| x == "--negative-prompt"),
            "flux2 must skip --negative-prompt; got {s:?}"
        );
        // Model arg from caps.
        assert_eq!(
            s.iter()
                .position(|x| x == "--model")
                .map(|i| s[i + 1].clone()),
            Some("flux2-klein-4b".into())
        );
    }

    #[test]
    fn argv_seedvr2_uses_image_path() {
        let opts = MfluxOptions {
            resolution: Some("2x".into()),
            softness: Some(0.5),
            low_ram: Some(true),
            ..Default::default()
        };
        let r = req("", "", None);
        let out = std::path::PathBuf::from("/tmp/x.png");
        let refs = vec![std::path::PathBuf::from("/tmp/in.png")];
        let av = build_argv(MfluxVariant::Seedvr2_3b, &opts, &r, &out, &refs);
        let s = argv_strs(&av);
        assert_eq!(
            s.iter()
                .position(|x| x == "--image-path")
                .map(|i| s[i + 1].clone()),
            Some("/tmp/in.png".into())
        );
        assert_eq!(
            s.iter()
                .position(|x| x == "--resolution")
                .map(|i| s[i + 1].clone()),
            Some("2x".into())
        );
        assert_eq!(
            s.iter()
                .position(|x| x == "--softness")
                .map(|i| s[i + 1].clone()),
            Some("0.5".into())
        );
        assert!(s.iter().any(|x| x == "--low-ram"));
    }

    #[test]
    fn argv_fibo_with_prompt_file() {
        let opts = MfluxOptions {
            prompt_file: Some("p.json".into()),
            metadata: Some(true),
            ..Default::default()
        };
        let r = req("hi", "", None);
        let out = std::path::PathBuf::from("/tmp/x.png");
        let av = build_argv(MfluxVariant::Fibo, &opts, &r, &out, &[]);
        let s = argv_strs(&av);
        assert_eq!(
            s.iter()
                .position(|x| x == "--prompt-file")
                .map(|i| s[i + 1].clone()),
            Some("p.json".into())
        );
        assert!(s.iter().any(|x| x == "--metadata"));
    }

    #[test]
    fn argv_lora_pairs_aligned() {
        let opts = MfluxOptions {
            lora_paths: vec!["a.safetensors".into(), "b.safetensors".into()],
            lora_scales: vec![0.5, 0.7],
            ..Default::default()
        };
        let r = req("hi", "", None);
        let out = std::path::PathBuf::from("/tmp/x.png");
        let av = build_argv(MfluxVariant::ZImage, &opts, &r, &out, &[]);
        let s = argv_strs(&av);
        let lora_idx = s.iter().position(|x| x == "--lora-paths").unwrap();
        assert_eq!(s[lora_idx + 1], "a.safetensors");
        assert_eq!(s[lora_idx + 2], "b.safetensors");
        let scales_idx = s.iter().position(|x| x == "--lora-scales").unwrap();
        assert_eq!(s[scales_idx + 1], "0.5");
        assert_eq!(s[scales_idx + 2], "0.7");
    }

    #[test]
    fn argv_depth_pro_omits_output() {
        let opts = MfluxOptions::default();
        let r = req("", "", None);
        let out = std::path::PathBuf::from("/tmp/x.png");
        let refs = vec![std::path::PathBuf::from("/tmp/photo.png")];
        let av = build_argv(MfluxVariant::DepthPro, &opts, &r, &out, &refs);
        let s = argv_strs(&av);
        assert!(
            !s.iter().any(|x| x == "--output"),
            "depth-pro ignores --output; got {s:?}"
        );
        assert_eq!(
            s.iter()
                .position(|x| x == "--image-path")
                .map(|i| s[i + 1].clone()),
            Some("/tmp/photo.png".into())
        );
    }

    #[test]
    fn argv_qwen_edit_uses_image_paths_plural() {
        let opts = MfluxOptions::default();
        let r = req("edit me", "", None);
        let out = std::path::PathBuf::from("/tmp/x.png");
        let refs = vec![
            std::path::PathBuf::from("/tmp/a.png"),
            std::path::PathBuf::from("/tmp/b.png"),
        ];
        let av = build_argv(MfluxVariant::QwenEdit, &opts, &r, &out, &refs);
        let s = argv_strs(&av);
        let idx = s.iter().position(|x| x == "--image-paths").unwrap();
        assert_eq!(s[idx + 1], "/tmp/a.png");
        assert_eq!(s[idx + 2], "/tmp/b.png");
    }

    #[test]
    fn depth_output_path_sibling() {
        let p = depth_output_path(std::path::Path::new("/tmp/photo.png"));
        assert_eq!(p, std::path::PathBuf::from("/tmp/photo_depth.png"));
    }
}
