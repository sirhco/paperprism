//! Gemini Vertex provider — same payload shape as Gemini Direct, but the
//! endpoint differs (per project + location) and auth uses Google ADC tokens.

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use gcp_auth::TokenProvider;
use paperprism_core::{
    ContentPart, ImageData, ImageGenProvider, ImageGenRequest, ImageGenResponse, ProviderError,
    ProviderId, VlmProvider, VlmRequest, VlmResponse,
};
use serde::{Deserialize, Serialize};

const SCOPE: &[&str] = &["https://www.googleapis.com/auth/cloud-platform"];

pub struct GeminiVertexProvider {
    pub project: String,
    pub location: String,
    client: reqwest::Client,
    token_provider: std::sync::Arc<dyn TokenProvider>,
}

impl std::fmt::Debug for GeminiVertexProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeminiVertexProvider")
            .field("project", &self.project)
            .field("location", &self.location)
            .finish()
    }
}

impl GeminiVertexProvider {
    pub async fn new(
        project: impl Into<String>,
        location: impl Into<String>,
    ) -> Result<Self, ProviderError> {
        let token_provider = gcp_auth::provider()
            .await
            .map_err(|e| ProviderError::Auth(format!("ADC: {e}")))?;
        Ok(Self {
            project: project.into(),
            location: location.into(),
            client: reqwest::Client::builder().build().expect("reqwest client"),
            token_provider,
        })
    }

    fn endpoint(&self, model: &str) -> String {
        format!(
            "https://{loc}-aiplatform.googleapis.com/v1/projects/{p}/locations/{loc}/publishers/google/models/{m}:generateContent",
            loc = self.location,
            p = self.project,
            m = model,
        )
    }

    async fn token(&self) -> Result<String, ProviderError> {
        let t = self
            .token_provider
            .token(SCOPE)
            .await
            .map_err(|e| ProviderError::Auth(format!("token: {e}")))?;
        Ok(t.as_str().to_string())
    }

    async fn call(&self, model: &str, body: ReqBody) -> Result<RespBody, ProviderError> {
        let url = self.endpoint(model);
        let token = self.token().await?;
        let resp = self
            .client
            .post(&url)
            .bearer_auth(token)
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
struct ReqBody {
    contents: Vec<Content>,
    #[serde(rename = "systemInstruction", skip_serializing_if = "Option::is_none")]
    system_instruction: Option<SystemInstruction>,
    #[serde(rename = "generationConfig", skip_serializing_if = "Option::is_none")]
    generation_config: Option<GenConfig>,
}

#[derive(Serialize)]
struct SystemInstruction {
    parts: Vec<Part>,
}

#[derive(Serialize)]
struct GenConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(rename = "maxOutputTokens", skip_serializing_if = "Option::is_none")]
    max_output_tokens: Option<u32>,
    #[serde(rename = "responseModalities", skip_serializing_if = "Option::is_none")]
    response_modalities: Option<Vec<String>>,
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
}

#[derive(Deserialize)]
struct Candidate {
    content: Content,
}

fn parts_from(parts: &[ContentPart]) -> Vec<Part> {
    parts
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
impl VlmProvider for GeminiVertexProvider {
    fn id(&self) -> ProviderId {
        ProviderId::GeminiVertex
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
            usage_input_tokens: None,
            usage_output_tokens: None,
        })
    }
}

#[async_trait]
impl ImageGenProvider for GeminiVertexProvider {
    fn id(&self) -> ProviderId {
        ProviderId::GeminiVertex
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
                response_modalities: Some(vec!["IMAGE".into(), "TEXT".into()]),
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
