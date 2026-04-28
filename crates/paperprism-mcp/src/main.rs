//! Stdio MCP server for IDE integration. Logs to stderr to keep stdout clean
//! for JSON-RPC.

use rmcp::ServiceExt;
use rmcp::transport::io::stdio;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let server = paperprism_mcp::PaperPrismServer::new();
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
