use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

#[derive(Debug)]
pub enum Socks5Error {
    InvalidVersion,
    InvalidCommand,
    InvalidAddressType,
    ConnectionFailed,
    IoError(std::io::Error),
}

impl From<std::io::Error> for Socks5Error {
    fn from(err: std::io::Error) -> Self {
        Socks5Error::IoError(err)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Socks5Command {
    Connect = 0x01,
    Bind = 0x02,
    UdpAssociate = 0x03,
}

#[derive(Debug, Clone, Copy)]
pub enum Socks5AddressType {
    Ipv4 = 0x01,
    Domain = 0x03,
    Ipv6 = 0x04,
}

#[derive(Debug)]
pub struct Socks5Request {
    pub command: Socks5Command,
    pub address: String,
    pub port: u16,
}

pub struct Socks5Server;

impl Socks5Server {
    pub async fn handle_client(mut client: TcpStream) -> Result<(), Socks5Error> {
        // SOCKS5 handshake
        Self::handshake(&mut client).await?;

        // Parse request
        let request = Self::parse_request(&mut client).await?;

        // Connect to target
        let target = Self::connect_target(&request).await?;

        // Send success response
        Self::send_response(&mut client, 0x00).await?;

        // Start proxying
        Self::proxy_data(client, target).await?;

        Ok(())
    }

    async fn handshake(client: &mut TcpStream) -> Result<(), Socks5Error> {
        let mut buffer = [0u8; 2];
        client.read_exact(&mut buffer).await?;

        if buffer[0] != 0x05 {
            return Err(Socks5Error::InvalidVersion);
        }

        let nmethods = buffer[1] as usize;
        let mut methods = vec![0u8; nmethods];
        client.read_exact(&mut methods).await?;

        // Send response: no authentication required
        client.write_all(&[0x05, 0x00]).await?;
        client.flush().await?;

        Ok(())
    }

    async fn parse_request(
        client: &mut TcpStream,
    ) -> Result<Socks5Request, Socks5Error> {
        let mut buffer = [0u8; 4];
        client.read_exact(&mut buffer).await?;

        if buffer[0] != 0x05 {
            return Err(Socks5Error::InvalidVersion);
        }

        let command = match buffer[1] {
            0x01 => Socks5Command::Connect,
            0x02 => Socks5Command::Bind,
            0x03 => Socks5Command::UdpAssociate,
            _ => return Err(Socks5Error::InvalidCommand),
        };

        let address_type = match buffer[3] {
            0x01 => Socks5AddressType::Ipv4,
            0x03 => Socks5AddressType::Domain,
            0x04 => Socks5AddressType::Ipv6,
            _ => return Err(Socks5Error::InvalidAddressType),
        };

        let (address, port) = match address_type {
            Socks5AddressType::Ipv4 => {
                let mut addr_bytes = [0u8; 4];
                client.read_exact(&mut addr_bytes).await?;
                let mut port_bytes = [0u8; 2];
                client.read_exact(&mut port_bytes).await?;
                let port = u16::from_be_bytes(port_bytes);
                (
                    format!(
                        "{}.{}.{}.{}",
                        addr_bytes[0], addr_bytes[1], addr_bytes[2], addr_bytes[3]
                    ),
                    port,
                )
            }
            Socks5AddressType::Domain => {
                let mut len = [0u8; 1];
                client.read_exact(&mut len).await?;
                let mut domain = vec![0u8; len[0] as usize];
                client.read_exact(&mut domain).await?;
                let mut port_bytes = [0u8; 2];
                client.read_exact(&mut port_bytes).await?;
                let port = u16::from_be_bytes(port_bytes);
                (String::from_utf8_lossy(&domain).to_string(), port)
            }
            Socks5AddressType::Ipv6 => {
                let mut addr_bytes = [0u8; 16];
                client.read_exact(&mut addr_bytes).await?;
                let mut port_bytes = [0u8; 2];
                client.read_exact(&mut port_bytes).await?;
                let port = u16::from_be_bytes(port_bytes);
                // Simple IPv6 formatting
                let mut ipv6 = String::new();
                for i in 0..8 {
                    if i > 0 {
                        ipv6.push(':');
                    }
                    ipv6.push_str(&format!(
                        "{:x}",
                        u16::from_be_bytes([addr_bytes[i * 2], addr_bytes[i * 2 + 1]])
                    ));
                }
                (ipv6, port)
            }
        };

        Ok(Socks5Request {
            command,
            address,
            port,
        })
    }

    async fn connect_target(request: &Socks5Request) -> Result<TcpStream, Socks5Error> {
        let target_addr = format!("{}:{}", request.address, request.port);
        TcpStream::connect(&target_addr)
            .await
            .map_err(|_| Socks5Error::ConnectionFailed)
    }

    async fn send_response(
        client: &mut TcpStream,
        status: u8,
    ) -> Result<(), Socks5Error> {
        let response = [0x05, status, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        client.write_all(&response).await?;
        client.flush().await?;
        Ok(())
    }

    async fn proxy_data(
        mut client: TcpStream,
        mut target: TcpStream,
    ) -> Result<(), Socks5Error> {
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
