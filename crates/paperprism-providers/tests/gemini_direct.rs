use paperprism_core::{
    ContentPart, ImageData, ImageGenProvider, ImageGenRequest, VlmProvider, VlmRequest,
};
use paperprism_providers::GeminiDirectProvider;

#[tokio::test]
async fn gemini_vlm_round_trip() {
    let mut server = mockito::Server::new_async().await;
    let m = server
        .mock("POST", mockito::Matcher::Any)
        .match_query(mockito::Matcher::UrlEncoded("key".into(), "k".into()))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"candidates":[{"content":{"role":"model","parts":[{"text":"a diagram"}]}}],
                "usageMetadata":{"promptTokenCount":5,"candidatesTokenCount":2}}"#,
        )
        .create_async()
        .await;

    let p = GeminiDirectProvider::with_base("k", server.url());
    let resp = p
        .complete(VlmRequest {
            model: "gemini-2.5-flash".into(),
            system: Some("you are concise".into()),
            parts: vec![ContentPart::Text("describe".into())],
            temperature: None,
            max_output_tokens: Some(256),
        })
        .await
        .unwrap();
    assert_eq!(resp.text, "a diagram");
    assert_eq!(resp.usage_input_tokens, Some(5));
    m.assert_async().await;
}

#[tokio::test]
async fn gemini_imagegen_decodes_inline_data() {
    let mut server = mockito::Server::new_async().await;
    // Tiny PNG, base64-encoded.
    let png_b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkAAIAAAoAAv/lxKUAAAAASUVORK5CYII=";
    let body = format!(
        r#"{{"candidates":[{{"content":{{"role":"model","parts":[
            {{"inlineData":{{"mimeType":"image/png","data":"{png_b64}"}}}}
        ]}}}}]}}"#
    );
    let m = server
        .mock("POST", mockito::Matcher::Any)
        .with_status(200)
        .with_body(body)
        .create_async()
        .await;

    let p = GeminiDirectProvider::with_base("k", server.url());
    let resp = p
        .generate(ImageGenRequest {
            model: "img".into(),
            prompt: "make a cat".into(),
            reference_images: vec![ImageData::new(b"\x89PNG\x0d\x0a".to_vec(), "image/png")],
            aspect_ratio: None,
            seed: None,
        })
        .await
        .unwrap();
    assert_eq!(resp.image.mime, "image/png");
    assert!(resp.image.bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    m.assert_async().await;
}
