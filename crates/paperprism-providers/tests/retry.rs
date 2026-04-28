use std::time::Duration;

use paperprism_core::{ContentPart, ProviderId, VlmProvider, VlmRequest};
use paperprism_providers::{OpenAiCompatProvider, RetryConfig, RetryProvider};

#[tokio::test]
async fn retry_recovers_after_rate_limit() {
    let mut server = mockito::Server::new_async().await;
    let m429 = server
        .mock("POST", "/chat/completions")
        .with_status(429)
        .expect(2)
        .create_async()
        .await;
    let m_ok = server
        .mock("POST", "/chat/completions")
        .with_status(200)
        .with_body(r#"{"choices":[{"message":{"content":"finally"}}]}"#)
        .expect(1)
        .create_async()
        .await;

    let inner = OpenAiCompatProvider::new(ProviderId::OpenAi, server.url(), Some("k".into()));
    let provider = RetryProvider::new(
        inner,
        RetryConfig {
            max_attempts: 5,
            base_delay: Duration::from_millis(1),
            max_delay: Duration::from_millis(5),
        },
    );

    let resp = provider
        .complete(VlmRequest {
            model: "x".into(),
            system: None,
            parts: vec![ContentPart::Text("hi".into())],
            temperature: None,
            max_output_tokens: None,
        })
        .await
        .unwrap();
    assert_eq!(resp.text, "finally");
    m429.assert_async().await;
    m_ok.assert_async().await;
}

#[tokio::test]
async fn retry_gives_up_after_max() {
    let mut server = mockito::Server::new_async().await;
    let _m = server
        .mock("POST", "/chat/completions")
        .with_status(429)
        .expect(3)
        .create_async()
        .await;

    let inner = OpenAiCompatProvider::new(ProviderId::OpenAi, server.url(), Some("k".into()));
    let provider = RetryProvider::new(
        inner,
        RetryConfig {
            max_attempts: 3,
            base_delay: Duration::from_millis(1),
            max_delay: Duration::from_millis(2),
        },
    );

    let err = provider
        .complete(VlmRequest {
            model: "x".into(),
            system: None,
            parts: vec![ContentPart::Text("hi".into())],
            temperature: None,
            max_output_tokens: None,
        })
        .await
        .unwrap_err();
    assert!(matches!(err, paperprism_core::ProviderError::RateLimited));
}
