use std::time::Duration;

use async_trait::async_trait;
use paperprism_core::{
    ImageGenProvider, ImageGenRequest, ImageGenResponse, ProviderError, ProviderId, VlmProvider,
    VlmRequest, VlmResponse,
};

#[derive(Debug, Clone, Copy)]
pub struct RetryConfig {
    pub max_attempts: u32,
    pub base_delay: Duration,
    pub max_delay: Duration,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 5,
            base_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(30),
        }
    }
}

/// Decorator that adds exponential backoff to any provider.
///
/// Mirrors PaperBanana's `min(retry_delay * 2^attempt, 30s)` policy.
pub struct RetryProvider<P> {
    inner: P,
    cfg: RetryConfig,
}

impl<P> RetryProvider<P> {
    pub fn new(inner: P, cfg: RetryConfig) -> Self {
        Self { inner, cfg }
    }

    fn delay(&self, attempt: u32) -> Duration {
        let exp = 2u64.saturating_pow(attempt);
        let nanos = self.cfg.base_delay.as_nanos().saturating_mul(exp as u128);
        let capped = nanos.min(self.cfg.max_delay.as_nanos());
        Duration::from_nanos(capped.try_into().unwrap_or(u64::MAX))
    }

    fn is_retryable(err: &ProviderError) -> bool {
        matches!(
            err,
            ProviderError::RateLimited
                | ProviderError::Transport(_)
                | ProviderError::Unavailable(_)
        )
    }
}

#[async_trait]
impl<P: VlmProvider> VlmProvider for RetryProvider<P> {
    fn id(&self) -> ProviderId {
        self.inner.id()
    }

    fn supports_vision(&self) -> bool {
        self.inner.supports_vision()
    }

    async fn complete(&self, req: VlmRequest) -> Result<VlmResponse, ProviderError> {
        let mut attempt = 0;
        loop {
            match self.inner.complete(req.clone()).await {
                Ok(r) => return Ok(r),
                Err(e) if attempt + 1 < self.cfg.max_attempts && Self::is_retryable(&e) => {
                    tokio::time::sleep(self.delay(attempt)).await;
                    attempt += 1;
                }
                Err(e) => return Err(e),
            }
        }
    }
}

#[async_trait]
impl<P: ImageGenProvider> ImageGenProvider for RetryProvider<P> {
    fn id(&self) -> ProviderId {
        self.inner.id()
    }

    async fn generate(&self, req: ImageGenRequest) -> Result<ImageGenResponse, ProviderError> {
        let mut attempt = 0;
        loop {
            match self.inner.generate(req.clone()).await {
                Ok(r) => return Ok(r),
                Err(e) if attempt + 1 < self.cfg.max_attempts && Self::is_retryable(&e) => {
                    tokio::time::sleep(self.delay(attempt)).await;
                    attempt += 1;
                }
                Err(e) => return Err(e),
            }
        }
    }
}
