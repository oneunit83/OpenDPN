use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;
use parking_lot::Mutex;
use log::{info, error};

pub struct Socks5Server {
    pub config: SocksConfig,
    // Здесь будет ссылка на менеджер протоколов
}

impl Socks5Server {
    pub async fn start(&self, addr: &str) -> Result<(), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(addr).await?;
        info!("SOCKS5 server listening on {}", addr);

        loop {
            let (socket, peer) = listener.accept().await?;
            let config = self.config.clone();
            tokio::spawn(async move {
                if let Err(e) = handle_client(socket, config).await {
                    error!("Error handling client {}: {}", peer, e);
                }
            });
        }
    }
}

async fn handle_client(mut socket: TcpStream, config: SocksConfig) -> Result<(), Box<dyn std::error::Error>> {
    // 1. Рукопожатие (выбор метода аутентификации)
    let mut methods = [0u8; 255];
    let n = socket.read(&mut methods).await?;
    if n < 2 || methods[0] != 0x05 {
        return Err("Invalid SOCKS version".into());
    }
    let nmethods = methods[1] as usize;
    let client_methods = &methods[2..2 + nmethods];
    // Выбираем "no auth" (0x00)
    if client_methods.contains(&0x00) {
        socket.write_all(&[0x05, 0x00]).await?;
    } else {
        socket.write_all(&[0x05, 0xFF]).await?;
        return Err("No acceptable auth method".into());
    }

    // 2. Запрос соединения
    let mut header = [0u8; 4];
    socket.read_exact(&mut header).await?;
    if header[0] != 0x05 || header[1] != 0x01 { // CONNECT
        // Поддержка только CONNECT
        socket.write_all(&[0x05, 0x07, 0x00, 0x01, 0,0,0,0, 0,0]).await?;
        return Err("Unsupported command".into());
    }
    let addr_type = header[3];
    let (host, port) = match addr_type {
        0x01 => { // IPv4
            let mut ip = [0u8; 4];
            socket.read_exact(&mut ip).await?;
            let mut p = [0u8; 2];
            socket.read_exact(&mut p).await?;
            (format!("{}.{}.{}.{}", ip[0],ip[1],ip[2],ip[3]), u16::from_be_bytes(p))
        },
        0x03 => { // Domain
            let mut len = [0u8; 1];
            socket.read_exact(&mut len).await?;
            let mut domain = vec![0u8; len[0] as usize];
            socket.read_exact(&mut domain).await?;
            let mut p = [0u8; 2];
            socket.read_exact(&mut p).await?;
            (String::from_utf8_lossy(&domain).to_string(), u16::from_be_bytes(p))
        },
        0x04 => { // IPv6
            let mut ip = [0u8; 16];
            socket.read_exact(&mut ip).await?;
            let mut p = [0u8; 2];
            socket.read_exact(&mut p).await?;
            (format!("{:?}", ip), u16::from_be_bytes(p)) // упрощённо
        },
        _ => {
            socket.write_all(&[0x05, 0x08, 0x00, 0x01, 0,0,0,0, 0,0]).await?;
            return Err("Unsupported address type".into());
        }
    };

    // 3. Подключаемся к целевому серверу через выбранный протокол (например, Tor)
    let target = format!("{}:{}", host, port);
    // Здесь нужно вызвать менеджер протоколов, который перенаправит соединение.
    // Для простоты пока напрямую:
    let mut upstream = TcpStream::connect(&target).await?;

    // 4. Отправляем клиенту успешный ответ
    socket.write_all(&[0x05, 0x00, 0x00, 0x01, 0,0,0,0, 0,0]).await?;

    // 5. Пересылаем данные в обе стороны
    let (mut client_read, mut client_write) = socket.into_split();
    let (mut server_read, mut server_write) = upstream.into_split();
    tokio::io::copy_bidirectional(&mut client_read, &mut server_write).await?;
    Ok(())
}

// core/src/socks5_server.rs


use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;
use log::{info, error};
use anyhow::Result;
use crate::config::AppConfig;
use crate::protocol_manager::ProtocolManager;

pub struct Socks5Server {
    config: AppConfig,
    protocol_manager: Arc<ProtocolManager>,
}

impl Socks5Server {
    pub fn new(config: AppConfig, pm: Arc<ProtocolManager>) -> Self {
        Self { config, protocol_manager: pm }
    }

    pub async fn start(&self, addr: &str) -> Result<()> {
        let listener = TcpListener::bind(addr).await?;
        info!("SOCKS5 server listening on {}", addr);
        loop {
            let (socket, peer) = listener.accept().await?;
            let config = self.config.clone();
            let pm = Arc::clone(&self.protocol_manager);
            tokio::spawn(async move {
                if let Err(e) = handle_client(socket, config, pm).await {
                    error!("Error handling client {}: {}", peer, e);
                }
            });
        }
    }
}

async fn handle_client(
    mut socket: TcpStream,
    _config: AppConfig,
    pm: Arc<ProtocolManager>,
) -> Result<()> {
    // 1. Рукопожатие
    let mut methods = [0u8; 255];
    let n = socket.read(&mut methods).await?;
    if n < 2 || methods[0] != 0x05 {
        return Err(anyhow::anyhow!("Invalid SOCKS version"));
    }
    let nmethods = methods[1] as usize;
    let client_methods = &methods[2..2 + nmethods];
    if client_methods.contains(&0x00) {
        socket.write_all(&[0x05, 0x00]).await?;
    } else {
        socket.write_all(&[0x05, 0xFF]).await?;
        return Err(anyhow::anyhow!("No acceptable auth method"));
    }


    // 2. Запрос
    let mut header = [0u8; 4];
    socket.read_exact(&mut header).await?;
    if header[0] != 0x05 || header[1] != 0x01 {
        socket.write_all(&[0x05, 0x07, 0x00, 0x01, 0,0,0,0, 0,0]).await?;
        return Err(anyhow::anyhow!("Unsupported command"));
    }

    let addr_type = header[3];
    let (host, port) = match addr_type {
        0x01 => {
            let mut ip = [0u8; 4];
            socket.read_exact(&mut ip).await?;
            let mut p = [0u8; 2];
            socket.read_exact(&mut p).await?;
            (format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]), u16::from_be_bytes(p))
        },
        0x03 => {
            let mut len = [0u8; 1];
            socket.read_exact(&mut len).await?;
            let mut domain = vec![0u8; len[0] as usize];
            socket.read_exact(&mut domain).await?;
            let mut p = [0u8; 2];
            socket.read_exact(&mut p).await?;
            (String::from_utf8_lossy(&domain).to_string(), u16::from_be_bytes(p))
        },
        0x04 => {
            let mut ip = [0u8; 16];
            socket.read_exact(&mut ip).await?;
            let mut p = [0u8; 2];
            socket.read_exact(&mut p).await?;
            (format!("{:?}", ip), u16::from_be_bytes(p))
        },
        _ => {
            socket.write_all(&[0x05, 0x08, 0x00, 0x01, 0,0,0,0, 0,0]).await?;
            return Err(anyhow::anyhow!("Unsupported address type"));
        }
    };


    // 3. Подключение через менеджер протоколов
    let target = format!("{}:{}", host, port);
    let mut upstream = pm.connect(&target).await?;

    // 4. Ответ клиенту
    socket.write_all(&[0x05, 0x00, 0x00, 0x01, 0,0,0,0, 0,0]).await?;

    // 5. Пересылка
    let (mut client_read, mut client_write) = socket.into_split();
    let (mut server_read, mut server_write) = upstream.into_split();
    tokio::io::copy_bidirectional(&mut client_read, &mut server_write).await?;
    Ok(())
}

