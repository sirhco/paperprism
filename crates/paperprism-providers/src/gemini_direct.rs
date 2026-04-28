//! Gemini Direct provider — `generativelanguage.googleapis.com`.
//!
//! Same wire format covers VLM (text + multimodal) and image-gen
//! (model returns inline_data parts with image bytes).

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use paperprism_core::{
    ContentPart, ImageData, ImageGenProvider, ImageGenRequest, ImageGenResponse, ProviderError,
    ProviderId, VlmProvider, VlmRequest, VlmResponse,
};
use serde::{Deserialize, Serialize};

const DEFAULT_BASE: &str = "https://generativelanguage.googleapis.com/v1beta";

#[derive(Debug, Clone)]
pub struct GeminiDirectProvider {
    pub base_url: String,
    pub api_key: String,
    client: reqwest::Client,
}

impl GeminiDirectProvider {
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

    fn endpoint(&self, model: &str) -> String {
        format!(
            "{}/models/{}:generateContent",
            self.base_url.trim_end_matches('/'),
            model
        )
    }

    async fn call(&self, model: &str, body: ReqBody<'_>) -> Result<RespBody, ProviderError> {
        let url = self.endpoint(model);
        let resp = self
            .client
            .post(&url)
            .query(&[("key", &self.api_key)])
            .json(&body)
            .send()
            .await
            .map_err(|e| ProviderError::Transport(e.to_string()))?;
        let status = resp.status();
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(ProviderError::RateLimited);
        }
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(ProviderError::Auth(format!("{status}")));
        }
        if status.is_server_error() {
            return Err(ProviderError::Unavailable(format!("{status}")));
        }
        if !status.is_success() {
            let txt = resp.text().await.unwrap_or_default();
            return Err(ProviderError::Malformed(format!("{status}: {txt}")));
        }
        resp.json::<RespBody>()
            .await
            .map_err(|e| ProviderError::Malformed(e.to_string()))
    }
}

#[derive(Serialize)]
struct ReqBody<'a> {
    contents: Vec<Content>,
    #[serde(rename = "systemInstruction", skip_serializing_if = "Option::is_none")]
    system_instruction: Option<SystemInstruction>,
    #[serde(rename = "generationConfig", skip_serializing_if = "Option::is_none")]
    generation_config: Option<GenConfig<'a>>,
}

#[derive(Serialize)]
struct SystemInstruction {
    parts: Vec<Part>,
}

#[derive(Serialize)]
struct GenConfig<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(rename = "maxOutputTokens", skip_serializing_if = "Option::is_none")]
    max_output_tokens: Option<u32>,
    #[serde(rename = "responseModalities", skip_serializing_if = "Option::is_none")]
    response_modalities: Option<Vec<&'a str>>,
}

#[derive(Serialize, Deserialize)]
struct Content {
    role: String,
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Part {
    Text {
        text: String,
    },
    Inline {
        #[serde(rename = "inlineData")]
        inline_data: InlineData,
    },
}

#[derive(Serialize, Deserialize)]
struct InlineData {
    #[serde(rename = "mimeType")]
    mime_type: String,
    data: String,
}

#[derive(Deserialize)]
struct RespBody {
    #[serde(default)]
    candidates: Vec<Candidate>,
    #[serde(default, rename = "usageMetadata")]
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Content,
}

#[derive(Deserialize)]
struct Usage {
    #[serde(default, rename = "promptTokenCount")]
    prompt_tokens: Option<u32>,
    #[serde(default, rename = "candidatesTokenCount")]
    output_tokens: Option<u32>,
}

fn parts_from(req_parts: &[ContentPart]) -> Vec<Part> {
    req_parts
        .iter()
        .map(|p| match p {
            ContentPart::Text(t) => Part::Text { text: t.clone() },
            ContentPart::Image(img) => Part::Inline {
                inline_data: InlineData {
                    mime_type: img.mime.clone(),
                    data: STANDARD.encode(&img.bytes),
                },
            },
        })
        .collect()
}

#[async_trait]
impl VlmProvider for GeminiDirectProvider {
    fn id(&self) -> ProviderId {
        ProviderId::GeminiDirect
    }

    fn supports_vision(&self) -> bool {
        true
    }

    async fn complete(&self, req: VlmRequest) -> Result<VlmResponse, ProviderError> {
        let body = ReqBody {
            contents: vec![Content {
                role: "user".into(),
                parts: parts_from(&req.parts),
            }],
            system_instruction: req.system.map(|s| SystemInstruction {
                parts: vec![Part::Text { text: s }],
            }),
            generation_config: Some(GenConfig {
                temperature: req.temperature,
                max_output_tokens: req.max_output_tokens,
                response_modalities: None,
            }),
        };
        let resp = self.call(&req.model, body).await?;

        let text = resp
            .candidates
            .into_iter()
            .flat_map(|c| c.content.parts)
            .filter_map(|p| match p {
                Part::Text { text } => Some(text),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");

        Ok(VlmResponse {
            text,
            usage_input_tokens: resp.usage.as_ref().and_then(|u| u.prompt_tokens),
            usage_output_tokens: resp.usage.and_then(|u| u.output_tokens),
        })
    }
}

#[async_trait]
impl ImageGenProvider for GeminiDirectProvider {
    fn id(&self) -> ProviderId {
        ProviderId::GeminiDirect
    }

    async fn generate(&self, req: ImageGenRequest) -> Result<ImageGenResponse, ProviderError> {
        let mut parts: Vec<Part> = req
            .reference_images
            .iter()
            .map(|img| Part::Inline {
                inline_data: InlineData {
                    mime_type: img.mime.clone(),
                    data: STANDARD.encode(&img.bytes),
                },
            })
            .collect();
        parts.push(Part::Text {
            text: req.prompt.clone(),
        });

        let body = ReqBody {
            contents: vec![Content {
                role: "user".into(),
                parts,
            }],
            system_instruction: None,
            generation_config: Some(GenConfig {
                temperature: None,
                max_output_tokens: None,
                response_modalities: Some(vec!["IMAGE", "TEXT"]),
            }),
        };
        let resp = self.call(&req.model, body).await?;

        let inline = resp
            .candidates
            .into_iter()
            .flat_map(|c| c.content.parts)
            .find_map(|p| match p {
                Part::Inline { inline_data } => Some(inline_data),
                _ => None,
            })
            .ok_or_else(|| ProviderError::Malformed("no inline_data in response".into()))?;

        let bytes = STANDARD
            .decode(inline.data.as_bytes())
            .map_err(|e| ProviderError::Malformed(format!("base64 decode: {e}")))?;
        Ok(ImageGenResponse {
            image: ImageData::new(bytes, inline.mime_type),
        })
    }
}
