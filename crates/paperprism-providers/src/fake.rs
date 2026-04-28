use async_trait::async_trait;
use paperprism_core::{
    ImageData, ImageGenProvider, ImageGenRequest, ImageGenResponse, ProviderError, ProviderId,
    VlmProvider, VlmRequest, VlmResponse,
};

/// VLM stub. Echoes the canned response, regardless of input.
#[derive(Debug, Clone)]
pub struct FakeVlmProvider {
    pub canned: String,
}

impl Default for FakeVlmProvider {
    fn default() -> Self {
        Self {
            canned: "fake-vlm-response".to_string(),
        }
    }
}

#[async_trait]
impl VlmProvider for FakeVlmProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Fake
    }

    fn supports_vision(&self) -> bool {
        true
    }

    async fn complete(&self, _req: VlmRequest) -> Result<VlmResponse, ProviderError> {
        Ok(VlmResponse {
            text: self.canned.clone(),
            usage_input_tokens: Some(0),
            usage_output_tokens: Some(self.canned.len() as u32),
        })
    }
}

/// Smallest valid 1×1 PNG (transparent). Used as placeholder image bytes.
const PLACEHOLDER_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

/// Image-gen stub. Returns the placeholder PNG.
#[derive(Debug, Clone, Default)]
pub struct FakeImageGenProvider;

#[async_trait]
impl ImageGenProvider for FakeImageGenProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Fake
    }

    async fn generate(&self, _req: ImageGenRequest) -> Result<ImageGenResponse, ProviderError> {
        Ok(ImageGenResponse {
            image: ImageData::new(PLACEHOLDER_PNG.to_vec(), "image/png"),
        })
    }
}
