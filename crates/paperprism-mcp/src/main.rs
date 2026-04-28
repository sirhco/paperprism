//! Stdio MCP server for IDE integration. M0 stub — `rmcp` integration in M4.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    eprintln!("paperprism-mcp: not yet implemented (M4)");
    Ok(())
}
