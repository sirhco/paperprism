//! Best-effort host introspection for the Settings UI.
//!
//! Probes which providers are usable on this machine right now:
//! - OS + arch detection (mflux requires Apple Silicon)
//! - Ollama / Shimmy reachability + model list (HTTP, ~800ms timeout each)
//! - mflux per-variant binary presence (PATH walk)
//! - cloud providers are reported as `available` without a network round-trip
//!
//! Runs on every `GET /api/system` call (cheap; everything is in parallel
//! with short timeouts). The Studio UI uses the result to disable
//! unavailable provider options and surface install hints.

use std::path::PathBuf;
use std::time::Duration;

use paperprism_config::CliConfig;
use paperprism_core::MfluxVariant;

use crate::dto::{ProviderProbe, SystemInfo};

const PROBE_TIMEOUT: Duration = Duration::from_millis(800);

pub async fn probe(cfg: &CliConfig) -> SystemInfo {
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();
    let is_apple_silicon = os == "macos" && arch == "aarch64";

    let (ollama, shimmy, mflux) = tokio::join!(
        probe_ollama(cfg),
        probe_shimmy(cfg),
        probe_mflux(is_apple_silicon),
    );

    let providers = vec![
        ProviderProbe {
            provider: "fake".into(),
            available: true,
            reason: None,
            models: vec![],
            install_hint: None,
        },
        ollama,
        shimmy,
        mflux,
        cloud(
            "gemini_direct",
            "Set GOOGLE_API_KEY in Settings → API keys.",
        ),
        cloud(
            "gemini_vertex",
            "Run `gcloud auth application-default login` and set project + location below.",
        ),
        cloud("openai", "Set OPENAI_API_KEY in Settings → API keys."),
        cloud("anthropic", "Set ANTHROPIC_API_KEY in Settings → API keys."),
        cloud(
            "openrouter",
            "Set OPENROUTER_API_KEY in Settings → API keys.",
        ),
    ];

    SystemInfo {
        os,
        arch,
        is_apple_silicon,
        providers,
    }
}

fn cloud(name: &str, hint: &str) -> ProviderProbe {
    ProviderProbe {
        provider: name.into(),
        available: true,
        reason: None,
        models: vec![],
        install_hint: Some(hint.into()),
    }
}

async fn probe_ollama(cfg: &CliConfig) -> ProviderProbe {
    let base = cfg
        .providers
        .ollama
        .as_ref()
        .map(|c| c.base_url.clone())
        .unwrap_or_else(|| "http://localhost:11434".into());
    let url = format!("{}/api/tags", base.trim_end_matches('/'));
    match tokio::time::timeout(PROBE_TIMEOUT, reqwest::get(&url)).await {
        Ok(Ok(resp)) if resp.status().is_success() => {
            let body: serde_json::Value = resp.json().await.unwrap_or(serde_json::json!({}));
            let models = body
                .get("models")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| m.get("name").and_then(|n| n.as_str()).map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            ProviderProbe {
                provider: "ollama".into(),
                available: true,
                reason: None,
                models,
                install_hint: Some(
                    "Pull more models with `ollama pull <name>` (e.g. qwen2.5-vl:7b).".into(),
                ),
            }
        }
        _ => ProviderProbe {
            provider: "ollama".into(),
            available: false,
            reason: Some(format!("Not reachable at {base}")),
            models: vec![],
            install_hint: Some(
                "Install: `brew install ollama` (macOS) then `ollama serve`. Pull a vision model: `ollama pull qwen2.5-vl:7b`.".into(),
            ),
        },
    }
}

async fn probe_shimmy(cfg: &CliConfig) -> ProviderProbe {
    let base = cfg
        .providers
        .shimmy
        .as_ref()
        .map(|c| c.base_url.clone())
        .unwrap_or_else(|| "http://localhost:11435".into());
    let url = format!("{}/v1/models", base.trim_end_matches('/'));
    match tokio::time::timeout(PROBE_TIMEOUT, reqwest::get(&url)).await {
        Ok(Ok(resp)) if resp.status().is_success() => {
            let body: serde_json::Value = resp.json().await.unwrap_or(serde_json::json!({}));
            let models = body
                .get("data")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| m.get("id").and_then(|n| n.as_str()).map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            ProviderProbe {
                provider: "shimmy".into(),
                available: true,
                reason: None,
                models,
                install_hint: None,
            }
        }
        _ => ProviderProbe {
            provider: "shimmy".into(),
            available: false,
            reason: Some(format!("Not reachable at {base}")),
            models: vec![],
            install_hint: Some(
                "Install: `cargo install shimmy`. Run: `shimmy serve --port 11435 --model <hf-id>`.".into(),
            ),
        },
    }
}

async fn probe_mflux(is_apple_silicon: bool) -> ProviderProbe {
    if !is_apple_silicon {
        return ProviderProbe {
            provider: "mflux".into(),
            available: false,
            reason: Some("Apple Silicon (macOS arm64) required — mflux uses MLX.".into()),
            models: vec![],
            install_hint: None,
        };
    }

    let installed: Vec<String> = MfluxVariant::ALL
        .iter()
        .filter(|v| which(v.caps().binary).is_some())
        .map(|v| v.slug().into())
        .collect();

    let available = !installed.is_empty();
    ProviderProbe {
        provider: "mflux".into(),
        available,
        reason: if available {
            None
        } else {
            Some("No mflux binaries found on PATH.".into())
        },
        models: installed,
        install_hint: Some("Install: `pip install mflux` in your active Python env.".into()),
    }
}

/// Walk `$PATH` looking for an executable named `bin`. No external deps.
fn which(bin: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(bin);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}
