# LLM-Made Proxy Server

A universal proxy server written in Rust using tokio for asynchronous operation. Automatically detects the protocol based on the first bytes of the connection and supports both SOCKS5 and HTTP/HTTPS proxying on a single port.

> **Note**: This project was created as an experiment to test LLM capabilities in software development. The complete conversation log with prompts (in Russian) and development process can be found in [chat-history.md](chat-history.md).

## Features

- **Automatic protocol detection**: The server analyzes the first bytes of the connection and automatically determines whether it's a SOCKS5 or HTTP/HTTPS request
- **SOCKS5 Proxy**: Full SOCKS5 protocol support
  - No authentication
  - CONNECT, BIND, UDP_ASSOCIATE commands
  - IPv4, IPv6 and domain address support
  - Data proxying between client and target server
- **HTTP Proxy**: HTTP proxying support
  - HTTP CONNECT for HTTPS tunneling
  - Regular HTTP requests
  - HTTP header parsing and modification
  - Data proxying

## Installation and Usage

### Requirements

- Rust 1.70+ with edition 2021 support
- Cargo

### Building

```bash
git clone <repository-url>
cd llm-made-proxy
cargo build --release
```

### Running

```bash
# Run with default settings (port 8080, host 127.0.0.1)
cargo run

# Run on different port
cargo run -- -p 1080

# Run on different host and port
cargo run -- --host 0.0.0.0 --port 8080

# Run with debug logging
cargo run -- -l debug

# Run with verbose logging
cargo run -- -v

# Show all options
cargo run -- --help

# Or run the built binary
./target/release/llm-made-proxy -p 8080 -l info
```

#### Command Line Options

- `-p, --port <PORT>` - Port to listen on (default: 8080)
- `--host <HOST>` - Host to bind to (default: 127.0.0.1)
- `-l, --log-level <LOG_LEVEL>` - Log level (trace, debug, info, warn, error)
- `-v, --verbose` - Enable verbose logging
- `--no-color` - Disable colored output
- `-h, --help` - Show help

The server will automatically detect the protocol:

- **SOCKS5**: Connections starting with byte `0x05`
- **HTTP/HTTPS**: Connections starting with HTTP methods (GET, POST, CONNECT, etc.)

## Usage

### SOCKS5 Proxy

Configure your application or browser to use SOCKS5 proxy:

- **Address**: `127.0.0.1`
- **Port**: `8080` (or specified when running)
- **Type**: SOCKS5

#### Example with curl

```bash
# HTTP requests
curl --proxy http://127.0.0.1:8080 http://example.com

# HTTPS through CONNECT
curl --proxy http://127.0.0.1:8080 https://example.com
```

```bash
curl --socks5 127.0.0.1:8080 http://example.com
```

### HTTP Proxy

Configure your application or browser to use HTTP proxy:

- **Address**: `127.0.0.1`
- **Port**: `8080` (or specified when running)
- **Type**: HTTP

## Architecture

The project consists of the following modules:

- `src/main.rs` - Entry point, universal server startup
- `src/lib.rs` - Main library
- `src/universal.rs` - Universal proxy with protocol detection
- `src/socks5.rs` - SOCKS5 protocol implementation
- `src/http.rs` - HTTP proxy implementation

### Main Components

1. **UniversalProxy** - Main component, detects protocol by first bytes
2. **Socks5Server** - SOCKS5 connection handling
3. **HttpProxy** - HTTP proxy request handling
4. **Asynchronous proxying** - Using tokio::select! for simultaneous data transfer

### Protocol Detection Algorithm

1. Server reads the first 4 bytes of the connection
2. If the first byte equals `0x05` - it's SOCKS5
3. If the first bytes match HTTP methods (GET, POST, CONNECT, etc.) - it's HTTP
4. Depending on the detected protocol, the appropriate handler is called

## Dependencies

- `tokio` - Asynchronous runtime
- `futures` - Future utilities
- `bytes` - Byte buffer handling
- `clap` - Command line argument parsing
- `tracing` - Structured logging
- `tracing-subscriber` - Tracing subscriber with filtering support

## Log Examples

When starting, the server outputs:

```text
2025-09-06T15:37:12.166567Z  INFO Starting universal proxy server...
2025-09-06T15:37:12.166600Z  INFO Listening on: 127.0.0.1:8080
2025-09-06T15:37:12.166604Z  INFO Supports: SOCKS5 and HTTP/HTTPS protocols
2025-09-06T15:37:12.166607Z  INFO Log level: debug
2025-09-06T15:37:12.166610Z  INFO New connection from: 127.0.0.1:54321
2025-09-06T15:37:12.166615Z  INFO Detected SOCKS5 protocol
2025-09-06T15:37:12.166620Z  INFO New connection from: 127.0.0.1:54322
2025-09-06T15:37:12.166625Z  INFO Detected HTTP protocol
```

## Limitations

- No SOCKS5 authentication support (no-auth only)
- Simple HTTP proxy implementation without caching
- No request logging
- No HTTPS support for HTTP proxy (CONNECT only)
- Protocol detection is based on first bytes (can be fooled by non-standard clients)

## Development

### Running Tests

```bash
cargo test
```

### Code Checking

```bash
cargo check
cargo clippy
```

### Formatting

```bash
cargo fmt
```

## License

MIT License
