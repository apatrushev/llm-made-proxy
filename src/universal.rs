use crate::{http::HttpProxy, socks5::Socks5Server};
use tokio::net::TcpStream;
use tracing::{debug, info};

#[derive(Debug)]
pub enum UniversalProxyError {
    Socks5Error(crate::socks5::Socks5Error),
    HttpError(crate::http::HttpProxyError),
    UnknownProtocol,
    IoError(std::io::Error),
}

impl From<crate::socks5::Socks5Error> for UniversalProxyError {
    fn from(err: crate::socks5::Socks5Error) -> Self {
        UniversalProxyError::Socks5Error(err)
    }
}

impl From<crate::http::HttpProxyError> for UniversalProxyError {
    fn from(err: crate::http::HttpProxyError) -> Self {
        UniversalProxyError::HttpError(err)
    }
}

impl From<std::io::Error> for UniversalProxyError {
    fn from(err: std::io::Error) -> Self {
        UniversalProxyError::IoError(err)
    }
}

pub struct UniversalProxy;

impl UniversalProxy {
    pub async fn handle_client(client: TcpStream) -> Result<(), UniversalProxyError> {
        // Read first few bytes to determine protocol
        let mut buffer = [0u8; 4];
        let n = client.peek(&mut buffer).await?;

        if n == 0 {
            return Ok(());
        }

        // Determine protocol by first bytes
        let protocol = Self::detect_protocol(&buffer[..n])?;

        match protocol {
            Protocol::Socks5 => {
                info!("Detected SOCKS5 protocol");
                Socks5Server::handle_client(client).await?;
            }
            Protocol::Http => {
                info!("Detected HTTP protocol");
                HttpProxy::handle_client(client).await?;
            }
        }

        Ok(())
    }

    fn detect_protocol(buffer: &[u8]) -> Result<Protocol, UniversalProxyError> {
        debug!("Analyzing first {} bytes: {:?}", buffer.len(), buffer);

        if buffer.is_empty() {
            return Err(UniversalProxyError::UnknownProtocol);
        }

        // SOCKS5 starts with version 0x05
        if buffer[0] == 0x05 {
            debug!("Detected SOCKS5 by first byte 0x05");
            return Ok(Protocol::Socks5);
        }

        // HTTP requests start with method (GET, POST, CONNECT, etc.)
        // Check if this is an HTTP request
        if Self::is_http_request(buffer) {
            debug!("Detected HTTP by method signature");
            return Ok(Protocol::Http);
        }

        debug!("Unknown protocol, first bytes: {:?}", buffer);
        Err(UniversalProxyError::UnknownProtocol)
    }

    fn is_http_request(buffer: &[u8]) -> bool {
        // HTTP methods: GET, POST, PUT, DELETE, HEAD, OPTIONS, CONNECT, PATCH, TRACE
        let http_methods = [
            b"GET ", b"POST", b"PUT ", b"DELE", b"HEAD", b"OPTI", b"CONN", b"PATC",
            b"TRAC",
        ];

        if buffer.len() < 4 {
            return false;
        }

        for method in &http_methods {
            if buffer.starts_with(method.as_slice()) {
                return true;
            }
        }

        false
    }
}

#[derive(Debug, Clone, Copy)]
enum Protocol {
    Socks5,
    Http,
}
