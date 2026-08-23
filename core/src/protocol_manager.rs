//. .....rs

// core/src/protocol_manager.rs




use std::sync::Arc;
use parking_lot::RwLock;
use tokio::net::TcpStream;
use async_trait::async_trait;
use anyhow::{Result, anyhow};

use crate::onion::OnionNode;
use crate::onion_protocol::OnionProtocol;
use tokio_socks::tcp::Socks5Stream;

// ---------------------- Общий trait протокола ----------------------
#[async_trait]
pub trait Protocol: Send + Sync {
    async fn connect(&self, target: &str) -> Result<TcpStream>;
    fn name(&self) -> &'static str;
}

// ---------------------- Прямое подключение -------------------------
pub struct DirectProtocol;

#[async_trait]
impl Protocol for DirectProtocol {
    async fn connect(&self, target: &str) -> Result<TcpStream> {
        Ok(TcpStream::connect(target).await?)
    }
    fn name(&self) -> &'static str { "direct" }
}

// ---------------------- Tor через локальный SOCKS5 -----------------
pub struct TorProtocol {
    socks_port: u16,
}

impl TorProtocol {
    pub fn new(socks_port: u16) -> Self {
        Self { socks_port }
    }
}

#[async_trait]
impl Protocol for TorProtocol {
    async fn connect(&self, target: &str) -> Result<TcpStream> {
        let stream = Socks5Stream::connect(("127.0.0.1", self.socks_port), target).await?;
        Ok(stream.into_inner())
    }
    fn name(&self) -> &'static str { "tor" }
}

// ---------------------- I2P через локальный SOCKS5 -----------------
pub struct I2pProtocol {
    socks_port: u16,
}

impl I2pProtocol {
    pub fn new(socks_port: u16) -> Self {
        Self { socks_port }
    }
}

#[async_trait]
impl Protocol for I2pProtocol {
    async fn connect(&self, target: &str) -> Result<TcpStream> {
        let stream = Socks5Stream::connect(("127.0.0.1", self.socks_port), target).await?;
        Ok(stream.into_inner())
    }
    fn name(&self) -> &'static str { "i2p" }
}

// ---------------------- Onion (через WebRTC DataChannel) -----------
// ВАЖНО: полная потоковая передача для OnionProtocol требует доработки.
// В текущей версии метод connect возвращает ошибку, если отсутствует
// активный WebRTC-туннель. В будущем здесь будет реализована передача
// через цепочку узлов с использованием onion-шифрования.
// См. onion_protocol.rs для деталей.

pub struct ProtocolManager {
    active: RwLock<Option<Arc<dyn Protocol>>>,
}

impl ProtocolManager {
    pub fn new() -> Self {
        Self {
            active: RwLock::new(Some(Arc::new(DirectProtocol))),
        }
    }

    // Установить конкретный протокол
    pub fn set_protocol(&self, protocol: Arc<dyn Protocol>) {
        *self.active.write() = Some(protocol);
    }

    // Установить прямое подключение
    pub fn set_direct(&self) {
        self.set_protocol(Arc::new(DirectProtocol));
    }

    // Установить Tor с указанным портом SOCKS5
    pub fn set_tor(&self, socks_port: u16) {
        self.set_protocol(Arc::new(TorProtocol::new(socks_port)));
    }

    // Установить I2P с указанным портом SOCKS5
    pub fn set_i2p(&self, socks_port: u16) {
        self.set_protocol(Arc::new(I2pProtocol::new(socks_port)));
    }

    // Установить Onion-маршрутизацию (принимает список узлов)
    pub fn set_onion(&self, nodes: Vec<OnionNode>) {
        self.set_protocol(Arc::new(OnionProtocol::new(nodes)));
    }

    // Подключение к целевой машине через активный протокол
    pub async fn connect(&self, target: &str) -> Result<TcpStream> {
        let guard = self.active.read();
        if let Some(proto) = guard.as_ref() {
            proto.connect(target).await
        } else {
            Err(anyhow!("No active protocol"))
        }
    }
}
