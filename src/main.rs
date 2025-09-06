use clap::Parser;
use llm_made_proxy::{logging::init_logging, Cli, UniversalProxy};
use tokio::net::TcpListener;
use tracing::{error, info};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Initialize logging
    init_logging(&cli.get_log_level(), cli.no_color)?;

    let addr = cli.get_bind_address();

    info!("Starting universal proxy server...");
    info!("Listening on: {}", addr);
    info!("Supports: SOCKS5 and HTTP/HTTPS protocols");
    info!("Log level: {}", cli.get_log_level());

    let listener = TcpListener::bind(&addr).await?;

    loop {
        match listener.accept().await {
            Ok((stream, peer_addr)) => {
                info!("New connection from: {}", peer_addr);
                tokio::spawn(async move {
                    if let Err(e) = UniversalProxy::handle_client(stream).await {
                        error!("Proxy error for {}: {:?}", peer_addr, e);
                    } else {
                        info!("Connection from {} closed successfully", peer_addr);
                    }
                });
            }
            Err(e) => {
                error!("Accept error: {}", e);
            }
        }
    }
}
