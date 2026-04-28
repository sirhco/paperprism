use paperprism_core::{ContentPart, ProviderId, VlmProvider, VlmRequest};
use paperprism_providers::OpenAiCompatProvider;

#[tokio::test]
async fn openai_compat_text_request_succeeds() {
    let mut server = mockito::Server::new_async().await;
    let m = server
        .mock("POST", "/chat/completions")
        .match_header("authorization", "Bearer test-key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"choices":[{"message":{"content":"hello world"}}],
                "usage":{"prompt_tokens":12,"completion_tokens":3}}"#,
        )
        .create_async()
        .await;

    let p = OpenAiCompatProvider::new(ProviderId::OpenAi, server.url(), Some("test-key".into()));
    let resp = p
        .complete(VlmRequest {
            model: "gpt-4o".into(),
            system: Some("you are terse".into()),
            parts: vec![ContentPart::Text("hi".into())],
            temperature: Some(0.5),
            max_output_tokens: Some(64),
        })
        .await
        .unwrap();
    assert_eq!(resp.text, "hello world");
    assert_eq!(resp.usage_input_tokens, Some(12));
    m.assert_async().await;
}

#[tokio::test]
async fn openai_compat_429_maps_to_rate_limited() {
    let mut server = mockito::Server::new_async().await;
    let _m = server
        .mock("POST", "/chat/completions")
        .with_status(429)
        .create_async()
        .await;

    let p = OpenAiCompatProvider::new(ProviderId::OpenAi, server.url(), Some("k".into()));
    let err = p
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

#[tokio::test]
async fn openai_compat_401_maps_to_auth() {
    let mut server = mockito::Server::new_async().await;
    let _m = server
        .mock("POST", "/chat/completions")
        .with_status(401)
        .create_async()
        .await;
    let p = OpenAiCompatProvider::new(ProviderId::OpenAi, server.url(), Some("k".into()));
    let err = p
        .complete(VlmRequest {
            model: "x".into(),
            system: None,
            parts: vec![ContentPart::Text("hi".into())],
            temperature: None,
            max_output_tokens: None,
        })
        .await
        .unwrap_err();
    assert!(matches!(err, paperprism_core::ProviderError::Auth(_)));
}
