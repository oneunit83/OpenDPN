pub mod tor;
pub mod i2p;
pub mod mtproto;
pub mod p2p;

use serde_json::{Value, json};
use tokio::sync::RwLock;
use std::sync::Arc;

pub struct ProtocolManager {
    pub tor: tor::TorProtocol,
    pub i2p: i2p::I2PProtocol,
    pub mtproto: mtproto::MTProtoProtocol,
    pub p2p: p2p::P2PProtocol,
}

#[derive(Clone, serde::Serialize)]
pub struct ProtocolStatus {
    pub available: bool,
    pub latency_ms: u32,
    pub connections: u32,
    pub info: String,
}

impl ProtocolManager {
    pub fn new() -> Self {
        Self {
            tor: tor::TorProtocol::new(),
            i2p: i2p::I2PProtocol::new(),
            mtproto: mtproto::MTProtoProtocol::new(),
            p2p: p2p::P2PProtocol::new(),
        }
    }

    pub async fn initialize_all(&mut self, config: &Value) {
        let _ = self.tor.initialize(config).await;
        let _ = self.i2p.initialize(config).await;
        let _ = self.mtproto.initialize(config).await;
        let _ = self.p2p.initialize(config).await;
    }

    pub fn get_all_status(&self) -> Value {
        json!({
            "tor": self.tor.status(),
            "i2p": self.i2p.status(),
            "mtproto": self.mtproto.status(),
            "p2p": self.p2p.status(),
        })
    }

    pub fn active_routes(&self) -> usize {
        let mut count = 0;
        if self.tor.is_available() { count += 1; }
        if self.i2p.is_available() { count += 1; }
        if self.mtproto.is_available() { count += 1; }
        if self.p2p.peer_count() > 0 { count += 1; }
        count
    }
}
