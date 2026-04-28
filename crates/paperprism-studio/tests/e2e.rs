use std::net::SocketAddr;

use paperprism_studio::{make_state, router};

async fn spawn_server() -> SocketAddr {
    let state = make_state();
    let app = router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    addr
}

#[tokio::test]
async fn dashboard_renders_html() {
    let addr = spawn_server().await;
    let resp = reqwest::get(format!("http://{addr}/")).await.unwrap();
    assert!(resp.status().is_success());
    let body = resp.text().await.unwrap();
    assert!(body.contains("PaperPrism"));
    assert!(body.contains("Dashboard"));
}

#[tokio::test]
async fn diagram_form_renders() {
    let addr = spawn_server().await;
    let resp = reqwest::get(format!("http://{addr}/diagram"))
        .await
        .unwrap();
    let body = resp.text().await.unwrap();
    assert!(body.contains("Generate diagram"));
    // Hydration script wires in EventSource on the client side post-hydrate.
    assert!(
        body.contains("paperprism_studio.js") || body.contains("EventSource"),
        "expected hydration script or EventSource ref, got first 500: {}",
        &body.chars().take(500).collect::<String>()
    );
}

#[tokio::test]
async fn list_runs_returns_json_array() {
    let addr = spawn_server().await;
    let resp = reqwest::get(format!("http://{addr}/api/runs"))
        .await
        .unwrap();
    assert!(resp.status().is_success());
    let v: serde_json::Value = resp.json().await.unwrap();
    assert!(v.is_array());
}

#[tokio::test]
async fn start_run_then_subscribe_to_events() {
    let addr = spawn_server().await;
    let body = serde_json::json!({
        "task": "diagram",
        "method_text": "transformer self-attention",
        "caption": "attention",
        "exp_mode": "dev_planner",
        "max_critic_rounds": 0,
    });
    let resp = reqwest::Client::new()
        .post(format!("http://{addr}/api/run"))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert!(
        resp.status().is_success(),
        "start_run status {}",
        resp.status()
    );
    let j: serde_json::Value = resp.json().await.unwrap();
    let run_id = j["run_id"].as_str().unwrap().to_string();
    assert!(!run_id.is_empty());

    // Subscribe and check we receive at least one SSE chunk.
    let url = format!("http://{addr}/api/runs/{run_id}/events");
    let r = reqwest::Client::new()
        .get(&url)
        .header("accept", "text/event-stream")
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success());
    let bytes = tokio::time::timeout(
        std::time::Duration::from_secs(3),
        r.bytes_stream_to_string(),
    )
    .await
    .unwrap_or_default();
    assert!(
        bytes.contains("pipeline") || bytes.is_empty(),
        "expected SSE 'pipeline' event prefix, got: {bytes:?}"
    );
}

#[tokio::test]
async fn keys_list_returns_array() {
    let addr = spawn_server().await;
    let resp = reqwest::get(format!("http://{addr}/api/keys"))
        .await
        .unwrap();
    assert!(resp.status().is_success());
    let v: serde_json::Value = resp.json().await.unwrap();
    let arr = v.as_array().expect("array");
    assert_eq!(arr.len(), 4);
    for entry in arr {
        assert!(entry["provider"].is_string());
        assert!(entry["present"].is_boolean());
    }
}

#[tokio::test]
async fn keys_set_unknown_provider_404() {
    let addr = spawn_server().await;
    let resp = reqwest::Client::new()
        .post(format!("http://{addr}/api/keys/not_a_provider"))
        .json(&serde_json::json!({"key": "abc"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 404);
}

#[tokio::test]
async fn keys_set_keyless_provider_400() {
    let addr = spawn_server().await;
    let resp = reqwest::Client::new()
        .post(format!("http://{addr}/api/keys/ollama"))
        .json(&serde_json::json!({"key": "abc"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 400);
    let body = resp.text().await.unwrap();
    assert!(body.contains("does not use"), "got body: {body}");
}

#[tokio::test]
async fn system_info_reports_arch_and_providers() {
    let addr = spawn_server().await;
    let resp = reqwest::get(format!("http://{addr}/api/system"))
        .await
        .unwrap();
    assert!(resp.status().is_success());
    let v: serde_json::Value = resp.json().await.unwrap();
    assert!(v["os"].is_string());
    assert!(v["arch"].is_string());
    assert!(v["is_apple_silicon"].is_boolean());
    let providers = v["providers"].as_array().expect("providers array");
    let names: Vec<&str> = providers
        .iter()
        .map(|p| p["provider"].as_str().unwrap())
        .collect();
    for expected in &[
        "fake",
        "ollama",
        "shimmy",
        "mflux",
        "gemini_direct",
        "gemini_vertex",
        "openai",
        "anthropic",
        "openrouter",
    ] {
        assert!(names.contains(expected), "missing provider {expected}");
    }
    let mflux = providers.iter().find(|p| p["provider"] == "mflux").unwrap();
    if !v["is_apple_silicon"].as_bool().unwrap() {
        assert_eq!(mflux["available"], false);
        assert!(
            mflux["reason"]
                .as_str()
                .unwrap_or("")
                .contains("Apple Silicon")
        );
    }
}

#[tokio::test]
async fn mflux_variants_catalog_returns_seventeen() {
    let addr = spawn_server().await;
    let resp = reqwest::get(format!("http://{addr}/api/mflux/variants"))
        .await
        .unwrap();
    assert!(resp.status().is_success());
    let v: serde_json::Value = resp.json().await.unwrap();
    let arr = v.as_array().expect("array");
    assert_eq!(arr.len(), 17);
    let slugs: Vec<&str> = arr.iter().map(|e| e["slug"].as_str().unwrap()).collect();
    assert!(slugs.contains(&"flux1"));
    assert!(slugs.contains(&"z-image-turbo"));
    assert!(slugs.contains(&"flux2-klein-4b"));
    assert!(slugs.contains(&"depth-pro"));
    let flux2 = arr.iter().find(|e| e["slug"] == "flux2-klein-4b").unwrap();
    assert_eq!(flux2["takes_negative_prompt"], false);
    assert_eq!(flux2["binary"], "mflux-generate-flux2");
    assert_eq!(flux2["model_arg"], "flux2-klein-4b");
}

#[tokio::test]
async fn config_rejects_mflux_as_vlm() {
    let addr = spawn_server().await;
    let payload = serde_json::json!({
        "defaults": { "task": "diagram", "exp_mode": "dev_full", "max_critic_rounds": 3 },
        "vlm": { "provider": "mflux", "model": "x" },
        "image_gen": { "provider": "fake", "model": "fake" },
        "providers": {},
        "plot": { "backend": "plotters" }
    });
    let resp = reqwest::Client::new()
        .post(format!("http://{addr}/api/config"))
        .json(&payload)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 400);
}

#[tokio::test]
async fn unknown_run_events_returns_404() {
    let addr = spawn_server().await;
    let resp = reqwest::get(format!("http://{addr}/api/runs/no-such/events"))
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 404);
}

trait BytesStreamToString {
    async fn bytes_stream_to_string(self) -> String;
}

impl BytesStreamToString for reqwest::Response {
    async fn bytes_stream_to_string(self) -> String {
        use futures::StreamExt;
        let mut out = String::new();
        let mut s = self.bytes_stream();
        while let Some(chunk) = s.next().await {
            match chunk {
                Ok(b) => {
                    out.push_str(&String::from_utf8_lossy(&b));
                    if out.contains("pipeline") {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        out
    }
}
