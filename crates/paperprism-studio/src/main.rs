use std::net::SocketAddr;

use clap::Parser;

#[derive(Parser)]
#[command(name = "paperprism-studio", about = "PaperPrism Studio web UI")]
struct Cli {
    #[arg(long, default_value_t = 8721)]
    port: u16,
    #[arg(long, default_value = "127.0.0.1")]
    bind: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cli = Cli::parse();
    let state = paperprism_studio::make_state();
    let addr: SocketAddr = format!("{}:{}", cli.bind, cli.port).parse()?;
    paperprism_studio::serve(state, addr).await
}
