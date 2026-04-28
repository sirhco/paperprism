//! Live integration tests against a real Ollama server. Disabled by default;
//! enable with `RUN_LIVE_TESTS=1 cargo test -p paperprism-providers --test live_ollama`.
//!
//! Requires `ollama serve` running on localhost:11434 with a vision model
//! pulled (e.g. `ollama pull qwen2.5-vl:7b`).

use paperprism_core::{ContentPart, VlmProvider, VlmRequest};
use paperprism_providers::OllamaProvider;

fn live_enabled() -> bool {
    std::env::var("RUN_LIVE_TESTS")
        .map(|v| !v.is_empty())
        .unwrap_or(false)
}

#[tokio::test]
async fn ollama_vision_round_trip() {
    if !live_enabled() {
        eprintln!("skipping; set RUN_LIVE_TESTS=1 to enable");
        return;
    }
    let model = std::env::var("PP_LIVE_VLM_MODEL").unwrap_or_else(|_| "qwen2.5-vl:7b".into());
    let p = OllamaProvider::default();
    let resp = p
        .complete(VlmRequest {
            model,
            system: Some("Reply with one word.".into()),
            parts: vec![ContentPart::Text("What color is the sky usually?".into())],
            temperature: Some(0.0),
            max_output_tokens: Some(8),
        })
        .await
        .expect("ollama call");
    assert!(!resp.text.is_empty(), "expected non-empty response");
    eprintln!("ollama said: {}", resp.text);
}
