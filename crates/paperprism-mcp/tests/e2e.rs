use std::sync::Mutex;

use paperprism_mcp::PaperPrismServer;
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;

// HOME is process-global, so tests touching it must serialize.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Point the MCP server at a per-test HOME and write a fake-provider config
/// so it doesn't try to reach Ollama in CI.
fn fake_home() {
    let dir = std::env::temp_dir().join(format!("pp-mcp-home-{}", ulid::Ulid::new()));
    std::fs::create_dir_all(&dir).unwrap();
    // SAFETY: tests are single-threaded for env_var setup; mcp server is in-process.
    unsafe {
        std::env::set_var("HOME", &dir);
    }
    let cfg_path = dir.join(".paperprism").join("config.toml");
    std::fs::create_dir_all(cfg_path.parent().unwrap()).unwrap();
    std::fs::write(
        &cfg_path,
        r#"
[defaults]
task = "diagram"
exp_mode = "dev_planner"
max_critic_rounds = 0

[vlm]
provider = "fake"
model = "fake"

[image_gen]
provider = "fake"
model = "fake"

[plot]
backend = "plotters"
"#,
    )
    .unwrap();
}

#[tokio::test]
async fn lists_six_tools_and_calls_generate_diagram() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    fake_home();
    let server = PaperPrismServer::new();
    let (transport_server, transport_client) = tokio::io::duplex(8192);

    tokio::spawn(async move {
        let svc = server.serve(transport_server).await.expect("serve");
        svc.waiting().await.expect("wait");
    });

    let client = ().serve(transport_client).await.expect("client serve");

    // tools/list
    let tools = client.list_all_tools().await.expect("list tools");
    let names: Vec<String> = tools.iter().map(|t| t.name.to_string()).collect();
    for expected in [
        "generate_diagram",
        "generate_plot",
        "evaluate_diagram",
        "batch_generate",
        "get_run",
        "continue_run",
    ] {
        assert!(
            names.iter().any(|n| n == expected),
            "missing tool {expected}; have {names:?}"
        );
    }

    // tools/call generate_diagram with minimal args
    let args = serde_json::json!({
        "caption": "Multi-head attention",
        "method_text": "self-attention with relative bias",
        "exp_mode": "dev_planner",
        "max_critic_rounds": 0
    });
    let resp = client
        .call_tool(
            CallToolRequestParams::new("generate_diagram")
                .with_arguments(args.as_object().unwrap().clone()),
        )
        .await
        .expect("call_tool");
    assert!(!resp.content.is_empty(), "tool returned empty content");

    // Inspect the JSON payload — should contain run_id and run_dir.
    let text = resp
        .content
        .iter()
        .find_map(|c| c.as_text().map(|t| t.text.clone()))
        .expect("text response");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert!(v.get("run_id").is_some());
    assert!(v.get("run_dir").is_some());

    client.cancel().await.expect("cancel");
}

#[tokio::test]
async fn evaluate_diagram_returns_overall_score() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    fake_home();
    let server = PaperPrismServer::new();
    let (ts, tc) = tokio::io::duplex(8192);
    tokio::spawn(async move {
        let svc = server.serve(ts).await.unwrap();
        svc.waiting().await.unwrap();
    });
    let client = ().serve(tc).await.unwrap();

    // Need a real file path; create a temp PNG.
    let dir = std::env::temp_dir().join(format!("pp-mcp-{}", ulid::Ulid::new()));
    std::fs::create_dir_all(&dir).unwrap();
    let img = dir.join("fig.png");
    std::fs::write(
        &img,
        // Tiny 1x1 PNG.
        [
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00,
            0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78,
            0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00,
            0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ],
    )
    .unwrap();

    let args = serde_json::json!({
        "image_path": img,
        "method_text": "transformer",
        "caption": "attention"
    });
    let resp = client
        .call_tool(
            CallToolRequestParams::new("evaluate_diagram")
                .with_arguments(args.as_object().unwrap().clone()),
        )
        .await
        .expect("call_tool");
    let text = resp
        .content
        .iter()
        .find_map(|c| c.as_text().map(|t| t.text.clone()))
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let overall = v["overall"].as_f64().expect("overall");
    assert!((1.0..=5.0).contains(&overall));

    client.cancel().await.unwrap();
}
