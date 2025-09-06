use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

#[derive(Debug)]
pub enum HttpProxyError {
    InvalidRequest,
    ConnectionFailed,
    IoError(std::io::Error),
}

impl From<std::io::Error> for HttpProxyError {
    fn from(err: std::io::Error) -> Self {
        HttpProxyError::IoError(err)
    }
}

pub struct HttpProxy;

impl HttpProxy {
    pub async fn handle_client(mut client: TcpStream) -> Result<(), HttpProxyError> {
        // Read the first line to determine if it's HTTP CONNECT or regular HTTP
        let mut buffer = [0u8; 4096];
        let n = client.read(&mut buffer).await?;

        if n == 0 {
            return Ok(());
        }

        let request = String::from_utf8_lossy(&buffer[..n]);
        let first_line = request.lines().next().unwrap_or("");

        if first_line.starts_with("CONNECT") {
            Self::handle_connect(client, first_line).await
        } else {
            Self::handle_http(client, &buffer[..n]).await
        }
    }

    async fn handle_connect(
        mut client: TcpStream,
        first_line: &str,
    ) -> Result<(), HttpProxyError> {
        // Parse CONNECT request: CONNECT host:port HTTP/1.1
        let parts: Vec<&str> = first_line.split_whitespace().collect();
        if parts.len() < 2 {
            return Err(HttpProxyError::InvalidRequest);
        }

        let target = parts[1];
        let target_addr = if target.contains(':') {
            target.to_string()
        } else {
            format!("{}:80", target)
        };

        // Connect to target
        let target_stream = TcpStream::connect(&target_addr)
            .await
            .map_err(|_| HttpProxyError::ConnectionFailed)?;

        // Send 200 Connection established
        let response = "HTTP/1.1 200 Connection established\r\n\r\n";
        client.write_all(response.as_bytes()).await?;
        client.flush().await?;

        // Start proxying
        Self::proxy_data(client, target_stream).await?;

        Ok(())
    }

    async fn handle_http(
        client: TcpStream,
        initial_data: &[u8],
    ) -> Result<(), HttpProxyError> {
        // Parse HTTP request to extract target host and port
        let request = String::from_utf8_lossy(initial_data);
        let lines: Vec<&str> = request.lines().collect();

        if lines.is_empty() {
            return Err(HttpProxyError::InvalidRequest);
        }

        let first_line = lines[0];
        let parts: Vec<&str> = first_line.split_whitespace().collect();
        if parts.len() < 2 {
            return Err(HttpProxyError::InvalidRequest);
        }

        let url = parts[1];
        let (host, port) = Self::parse_url(url)?;

        // Connect to target
        let target_addr = format!("{}:{}", host, port);
        let mut target_stream = TcpStream::connect(&target_addr)
            .await
            .map_err(|_| HttpProxyError::ConnectionFailed)?;

        // Modify the request to use absolute path
        let modified_request = Self::modify_request(&request, &host)?;

        // Send modified request to target
        target_stream.write_all(modified_request.as_bytes()).await?;
        target_stream.flush().await?;

        // Start proxying
        Self::proxy_data(client, target_stream).await?;

        Ok(())
    }

    fn parse_url(url: &str) -> Result<(String, u16), HttpProxyError> {
        if let Some(url) = url.strip_prefix("http://") {
            if let Some(colon_pos) = url.find(':') {
                let host = &url[..colon_pos];
                let port_str = &url[colon_pos + 1..];
                if let Some(slash_pos) = port_str.find('/') {
                    let port = port_str[..slash_pos]
                        .parse::<u16>()
                        .map_err(|_| HttpProxyError::InvalidRequest)?;
                    Ok((host.to_string(), port))
                } else {
                    let port = port_str
                        .parse::<u16>()
                        .map_err(|_| HttpProxyError::InvalidRequest)?;
                    Ok((host.to_string(), port))
                }
            } else if let Some(slash_pos) = url.find('/') {
                let host = &url[..slash_pos];
                Ok((host.to_string(), 80))
            } else {
                Ok((url.to_string(), 80))
            }
        } else {
            // Assume it's a path, need to extract host from Host header
            Err(HttpProxyError::InvalidRequest)
        }
    }

    fn modify_request(request: &str, host: &str) -> Result<String, HttpProxyError> {
        let lines: Vec<&str> = request.lines().collect();
        if lines.is_empty() {
            return Err(HttpProxyError::InvalidRequest);
        }

        let first_line = lines[0];
        let parts: Vec<&str> = first_line.split_whitespace().collect();
        if parts.len() < 3 {
            return Err(HttpProxyError::InvalidRequest);
        }

        // Extract path from URL
        let url = parts[1];
        let path = if let Some(url) = url.strip_prefix("http://") {
            if let Some(slash_pos) = url.find('/') {
                &url[slash_pos..]
            } else {
                "/"
            }
        } else {
            url
        };

        let new_first_line = format!("{} {} {}", parts[0], path, parts[2]);

        let mut modified_lines = vec![new_first_line];

        // Copy other headers, but modify Host header if present
        for line in &lines[1..] {
            if line.to_lowercase().starts_with("host:") {
                modified_lines.push(format!("Host: {}", host));
            } else {
                modified_lines.push(line.to_string());
            }
        }

        Ok(modified_lines.join("\r\n") + "\r\n\r\n")
    }

    async fn proxy_data(
        mut client: TcpStream,
        mut target: TcpStream,
    ) -> Result<(), HttpProxyError> {
        let (mut client_read, mut client_write) = client.split();
        let (mut target_read, mut target_write) = target.split();

        let client_to_target = tokio::io::copy(&mut client_read, &mut target_write);
        let target_to_client = tokio::io::copy(&mut target_read, &mut client_write);

        tokio::select! {
            result = client_to_target => {
                if let Err(e) = result {
                    eprintln!("Client to target error: {}", e);
                }
            },
            result = target_to_client => {
                if let Err(e) = result {
                    eprintln!("Target to client error: {}", e);
                }
            },
        }

        Ok(())
    }
}
