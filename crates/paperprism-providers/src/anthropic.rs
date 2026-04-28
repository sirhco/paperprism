//! Anthropic Messages API VLM provider.

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use paperprism_core::{
    ContentPart, ProviderError, ProviderId, VlmProvider, VlmRequest, VlmResponse,
};
use serde::{Deserialize, Serialize};

const DEFAULT_BASE: &str = "https://api.anthropic.com/v1";
const API_VERSION: &str = "2023-06-01";

#[derive(Debug, Clone)]
pub struct AnthropicProvider {
    pub base_url: String,
    pub api_key: String,
    client: reqwest::Client,
}

impl AnthropicProvider {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_base(api_key, DEFAULT_BASE)
    }

    pub fn with_base(api_key: impl Into<String>, base: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: base.into(),
            client: reqwest::Client::builder().build().expect("reqwest client"),
        }
    }
}

#[derive(Serialize)]
struct MsgReq<'a> {
    model: &'a str,
    messages: Vec<UserMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    max_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
}

#[derive(Serialize)]
struct UserMessage {
    role: &'static str,
    content: Vec<Block>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Block {
    Text { text: String },
    Image { source: ImageSource },
}

#[derive(Serialize)]
struct ImageSource {
    #[serde(rename = "type")]
    src_type: &'static str,
    media_type: String,
    data: String,
}

#[derive(Deserialize)]
struct MsgResp {
    content: Vec<RespBlock>,
    #[serde(default)]
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct RespBlock {
    #[serde(rename = "type")]
    block_type: String,
    #[serde(default)]
    text: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    #[serde(default)]
    input_tokens: Option<u32>,
    #[serde(default)]
    output_tokens: Option<u32>,
}

#[async_trait]
impl VlmProvider for AnthropicProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Anthropic
    }

    fn supports_vision(&self) -> bool {
        true
    }

    async fn complete(&self, req: VlmRequest) -> Result<VlmResponse, ProviderError> {
        let blocks: Vec<Block> = req
            .parts
            .iter()
            .map(|p| match p {
                ContentPart::Text(t) => Block::Text { text: t.clone() },
                ContentPart::Image(img) => Block::Image {
                    source: ImageSource {
                        src_type: "base64",
                        media_type: img.mime.clone(),
                        data: STANDARD.encode(&img.bytes),
                    },
                },
            })
            .collect();

        let body = MsgReq {
            model: &req.model,
            messages: vec![UserMessage {
                role: "user",
                content: blocks,
            }],
            system: req.system,
            max_tokens: req.max_output_tokens.unwrap_or(4096),
            temperature: req.temperature,
        };

        let url = format!("{}/messages", self.base_url.trim_end_matches('/'));
        let resp = self
            .client
            .post(&url)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", API_VERSION)
            .json(&body)
            .send()
            .await
            .map_err(|e| ProviderError::Transport(e.to_string()))?;

        let status = resp.status();
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(ProviderError::RateLimited);
        }
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(ProviderError::Auth(status.to_string()));
        }
        if status.is_server_error() {
            return Err(ProviderError::Unavailable(status.to_string()));
        }
        if !status.is_success() {
            let txt = resp.text().await.unwrap_or_default();
            return Err(ProviderError::Malformed(format!("{status}: {txt}")));
        }

        let parsed: MsgResp = resp
            .json()
            .await
            .map_err(|e| ProviderError::Malformed(e.to_string()))?;

        let text = parsed
            .content
            .into_iter()
            .filter(|b| b.block_type == "text")
            .filter_map(|b| b.text)
            .collect::<Vec<_>>()
            .join("\n");

        Ok(VlmResponse {
            text,
            usage_input_tokens: parsed.usage.as_ref().and_then(|u| u.input_tokens),
            usage_output_tokens: parsed.usage.and_then(|u| u.output_tokens),
        })
    }
}
