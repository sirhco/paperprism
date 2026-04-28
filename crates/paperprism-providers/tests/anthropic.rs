use paperprism_core::{ContentPart, VlmProvider, VlmRequest};
use paperprism_providers::AnthropicProvider;

#[tokio::test]
async fn anthropic_messages_round_trip() {
    let mut server = mockito::Server::new_async().await;
    let m = server
        .mock("POST", "/messages")
        .match_header("x-api-key", "k")
        .match_header("anthropic-version", "2023-06-01")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"content":[{"type":"text","text":"hi from claude"}],
                "usage":{"input_tokens":7,"output_tokens":4}}"#,
        )
        .create_async()
        .await;

    let p = AnthropicProvider::with_base("k", server.url());
    let resp = p
        .complete(VlmRequest {
            model: "claude-sonnet".into(),
            system: Some("hello".into()),
            parts: vec![ContentPart::Text("ping".into())],
            temperature: Some(0.2),
            max_output_tokens: Some(128),
        })
        .await
        .unwrap();
    assert_eq!(resp.text, "hi from claude");
    assert_eq!(resp.usage_input_tokens, Some(7));
    m.assert_async().await;
}
