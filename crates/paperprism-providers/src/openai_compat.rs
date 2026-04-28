//! OpenAI chat-completions compatible client. Reused for OpenAI, OpenRouter,
//! Shimmy, and any other server speaking the same wire format.

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use paperprism_core::{
    ContentPart, ProviderError, ProviderId, VlmProvider, VlmRequest, VlmResponse,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct OpenAiCompatProvider {
    pub base_url: String,
    pub api_key: Option<String>,
    pub id: ProviderId,
    client: reqwest::Client,
}

impl OpenAiCompatProvider {
    pub fn new(id: ProviderId, base_url: impl Into<String>, api_key: Option<String>) -> Self {
        Self {
            id,
            base_url: base_url.into(),
            api_key,
            client: reqwest::Client::builder().build().expect("reqwest client"),
        }
    }

    pub fn openai(api_key: impl Into<String>) -> Self {
        Self::new(
            ProviderId::OpenAi,
            "https://api.openai.com/v1",
            Some(api_key.into()),
        )
    }

    pub fn openrouter(api_key: impl Into<String>) -> Self {
        Self::new(
            ProviderId::OpenRouter,
            "https://openrouter.ai/api/v1",
            Some(api_key.into()),
        )
    }

    pub fn shimmy(base_url: impl Into<String>) -> Self {
        Self::new(ProviderId::Shimmy, base_url, None)
    }
}

#[derive(Serialize)]
struct ChatReq<'a> {
    model: &'a str,
    messages: Vec<Msg>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
}

#[derive(Serialize)]
struct Msg {
    role: &'static str,
    content: MsgContent,
}

#[derive(Serialize)]
#[serde(untagged)]
enum MsgContent {
    Text(String),
    Parts(Vec<MsgPart>),
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum MsgPart {
    Text { text: String },
    ImageUrl { image_url: ImageUrl },
}

#[derive(Serialize)]
struct ImageUrl {
    url: String,
}

#[derive(Deserialize)]
struct ChatResp {
    choices: Vec<Choice>,
    #[serde(default)]
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: RespMsg,
}

#[derive(Deserialize)]
struct RespMsg {
    #[serde(default)]
    content: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    #[serde(default)]
    prompt_tokens: Option<u32>,
    #[serde(default)]
    completion_tokens: Option<u32>,
}

fn build_user_content(parts: &[ContentPart]) -> MsgContent {
    let has_image = parts.iter().any(|p| matches!(p, ContentPart::Image(_)));
    if !has_image {
        let text = parts
            .iter()
            .filter_map(|p| match p {
                ContentPart::Text(t) => Some(t.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        return MsgContent::Text(text);
    }
    let mp = parts
        .iter()
        .map(|p| match p {
            ContentPart::Text(t) => MsgPart::Text { text: t.clone() },
            ContentPart::Image(img) => MsgPart::ImageUrl {
                image_url: ImageUrl {
                    url: format!("data:{};base64,{}", img.mime, STANDARD.encode(&img.bytes)),
                },
            },
        })
        .collect();
    MsgContent::Parts(mp)
}

#[async_trait]
impl VlmProvider for OpenAiCompatProvider {
    fn id(&self) -> ProviderId {
        self.id
    }

    fn supports_vision(&self) -> bool {
        true
    }

    async fn complete(&self, req: VlmRequest) -> Result<VlmResponse, ProviderError> {
        let mut messages = Vec::new();
        if let Some(sys) = req.system {
            messages.push(Msg {
                role: "system",
                content: MsgContent::Text(sys),
            });
        }
        messages.push(Msg {
            role: "user",
            content: build_user_content(&req.parts),
        });

        let body = ChatReq {
            model: &req.model,
            messages,
            temperature: req.temperature,
            max_tokens: req.max_output_tokens,
        };

        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let mut builder = self.client.post(&url).json(&body);
        if let Some(k) = &self.api_key {
            builder = builder.bearer_auth(k);
        }
        let resp = builder
            .send()
            .await
            .map_err(|e| ProviderError::Transport(e.to_string()))?;

        let status = resp.status();
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(ProviderError::RateLimited);
        }
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(ProviderError::Auth(status.to_string()));
        }
        if status.is_server_error() {
            return Err(ProviderError::Unavailable(status.to_string()));
        }
        if !status.is_success() {
            let txt = resp.text().await.unwrap_or_default();
            return Err(ProviderError::Malformed(format!("{status}: {txt}")));
        }

        let parsed: ChatResp = resp
            .json()
            .await
            .map_err(|e| ProviderError::Malformed(e.to_string()))?;
        let text = parsed
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .unwrap_or_default();
        Ok(VlmResponse {
            text,
            usage_input_tokens: parsed.usage.as_ref().and_then(|u| u.prompt_tokens),
            usage_output_tokens: parsed.usage.and_then(|u| u.completion_tokens),
        })
    }
}
