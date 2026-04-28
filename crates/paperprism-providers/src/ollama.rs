//! Ollama VLM provider. Hits `POST {base_url}/api/chat` (non-streaming).

use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use paperprism_core::{
    ContentPart, ProviderError, ProviderId, VlmProvider, VlmRequest, VlmResponse,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct OllamaProvider {
    pub base_url: String,
    client: reqwest::Client,
}

impl OllamaProvider {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            client: reqwest::Client::builder().build().expect("reqwest client"),
        }
    }
}

impl Default for OllamaProvider {
    fn default() -> Self {
        Self::new("http://localhost:11434")
    }
}

#[derive(Serialize)]
struct ChatReq<'a> {
    model: &'a str,
    messages: Vec<Msg>,
    stream: bool,
    options: Options,
}

#[derive(Serialize)]
struct Options {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "num_predict")]
    max_tokens: Option<u32>,
}

#[derive(Serialize)]
struct Msg {
    role: &'static str,
    content: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    images: Vec<String>,
}

#[derive(Deserialize)]
struct ChatResp {
    message: RespMsg,
    #[serde(default)]
    prompt_eval_count: Option<u32>,
    #[serde(default)]
    eval_count: Option<u32>,
}

#[derive(Deserialize)]
struct RespMsg {
    content: String,
}

#[async_trait]
impl VlmProvider for OllamaProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Ollama
    }

    fn supports_vision(&self) -> bool {
        true
    }

    async fn complete(&self, req: VlmRequest) -> Result<VlmResponse, ProviderError> {
        let mut text = String::new();
        let mut images = Vec::new();
        for part in &req.parts {
            match part {
                ContentPart::Text(t) => {
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(t);
                }
                ContentPart::Image(img) => {
                    images.push(STANDARD.encode(&img.bytes));
                }
            }
        }

        let mut messages = Vec::new();
        if let Some(sys) = req.system {
            messages.push(Msg {
                role: "system",
                content: sys,
                images: Vec::new(),
            });
        }
        messages.push(Msg {
            role: "user",
            content: text,
            images,
        });

        let body = ChatReq {
            model: &req.model,
            messages,
            stream: false,
            options: Options {
                temperature: req.temperature,
                max_tokens: req.max_output_tokens,
            },
        };

        let url = format!("{}/api/chat", self.base_url.trim_end_matches('/'));
        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| classify(e.to_string()))?;

        let status = resp.status();
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(ProviderError::RateLimited);
        }
        if status.is_server_error() {
            return Err(ProviderError::Unavailable(format!("{status}")));
        }
        if !status.is_success() {
            let txt = resp.text().await.unwrap_or_default();
            return Err(ProviderError::Malformed(format!("{status}: {txt}")));
        }

        let parsed: ChatResp = resp
            .json()
            .await
            .map_err(|e| ProviderError::Malformed(e.to_string()))?;

        Ok(VlmResponse {
            text: parsed.message.content,
            usage_input_tokens: parsed.prompt_eval_count,
            usage_output_tokens: parsed.eval_count,
        })
    }
}

fn classify(msg: String) -> ProviderError {
    ProviderError::Transport(msg)
}
