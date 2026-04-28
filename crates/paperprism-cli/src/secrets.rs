//! Secret resolution: keyring → env → none.
//!
//! Service name is `paperprism`; account names map per provider:
//!   - `google_api_key` (Gemini Direct, GOOGLE_API_KEY env)
//!   - `openai_api_key` (OPENAI_API_KEY)
//!   - `anthropic_api_key` (ANTHROPIC_API_KEY)
//!   - `openrouter_api_key` (OPENROUTER_API_KEY)

use anyhow::Context;
use keyring::Entry;
use paperprism_core::ProviderId;

const SERVICE: &str = "paperprism";

#[derive(Debug, Clone, Copy)]
pub struct SecretSpec {
    pub keyring_account: &'static str,
    pub env_var: &'static str,
}

pub fn spec_for(p: ProviderId) -> Option<SecretSpec> {
    match p {
        ProviderId::GeminiDirect => Some(SecretSpec {
            keyring_account: "google_api_key",
            env_var: "GOOGLE_API_KEY",
        }),
        ProviderId::OpenAi => Some(SecretSpec {
            keyring_account: "openai_api_key",
            env_var: "OPENAI_API_KEY",
        }),
        ProviderId::Anthropic => Some(SecretSpec {
            keyring_account: "anthropic_api_key",
            env_var: "ANTHROPIC_API_KEY",
        }),
        ProviderId::OpenRouter => Some(SecretSpec {
            keyring_account: "openrouter_api_key",
            env_var: "OPENROUTER_API_KEY",
        }),
        // Vertex uses ADC; Ollama/Shimmy/mflux/Fake need no key.
        _ => None,
    }
}

pub fn resolve(p: ProviderId) -> Option<String> {
    let spec = spec_for(p)?;
    if let Ok(entry) = Entry::new(SERVICE, spec.keyring_account)
        && let Ok(s) = entry.get_password()
    {
        return Some(s);
    }
    if let Ok(v) = std::env::var(spec.env_var)
        && !v.is_empty()
    {
        return Some(v);
    }
    None
}

pub fn set(p: ProviderId, secret: &str) -> anyhow::Result<()> {
    let spec = spec_for(p).context("provider does not use a secret")?;
    let entry = Entry::new(SERVICE, spec.keyring_account)?;
    entry.set_password(secret)?;
    Ok(())
}

pub fn unset(p: ProviderId) -> anyhow::Result<()> {
    let spec = spec_for(p).context("provider does not use a secret")?;
    let entry = Entry::new(SERVICE, spec.keyring_account)?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn list() -> Vec<(ProviderId, bool)> {
    use ProviderId::*;
    [GeminiDirect, OpenAi, Anthropic, OpenRouter]
        .into_iter()
        .map(|p| {
            let present = spec_for(p)
                .and_then(|s| Entry::new(SERVICE, s.keyring_account).ok())
                .and_then(|e| e.get_password().ok())
                .is_some();
            (p, present)
        })
        .collect()
}

pub fn parse_provider(s: &str) -> anyhow::Result<ProviderId> {
    Ok(match s {
        "google" | "gemini" | "gemini_direct" => ProviderId::GeminiDirect,
        "openai" => ProviderId::OpenAi,
        "anthropic" | "claude" => ProviderId::Anthropic,
        "openrouter" => ProviderId::OpenRouter,
        "vertex" | "gemini_vertex" => {
            anyhow::bail!("vertex uses Application Default Credentials, not a stored API key")
        }
        other => anyhow::bail!("unknown provider: {other}"),
    })
}
