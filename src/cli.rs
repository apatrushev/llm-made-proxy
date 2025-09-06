use clap::Parser;
use indoc::indoc;

#[derive(Parser, Debug)]
#[command(
    name = "llm-made-proxy",
    version,
    about = "Universal SOCKS5/HTTP proxy server",
    long_about = indoc! {"
        A universal proxy server that automatically detects protocol (SOCKS5 or HTTP/HTTPS)
        based on the first bytes of the connection and supports both protocols on a single port.
    "}
)]
pub struct Cli {
    /// Port to listen on
    #[arg(short, long, default_value = "8080")]
    pub port: u16,

    /// Host address to bind to
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,

    /// Log level (trace, debug, info, warn, error)
    #[arg(short, long, default_value = "info")]
    pub log_level: String,

    /// Enable verbose logging
    #[arg(short, long)]
    pub verbose: bool,

    /// Disable colored output
    #[arg(long)]
    pub no_color: bool,
}

impl Cli {
    pub fn get_log_level(&self) -> String {
        if self.verbose {
            "debug".to_string()
        } else {
            self.log_level.clone()
        }
    }

    pub fn get_bind_address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
