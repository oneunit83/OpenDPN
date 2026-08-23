use serde::{Deserialize, Serialize};
use sled::Db;
use std::path::Path;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub socks5_port: u16,
    pub dns_port: u16,
    pub tor: TorConfig,
    pub i2p: I2pConfig,
    pub webrtc: WebrtcConfig,
    pub scanner: ScannerConfig,
    pub dht: DhtConfig,
    pub onion: OnionConfig,
    pub signaling: SignalingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorConfig {
    pub enabled: bool,
    pub socks_port: u16,
    pub use_bridges: bool,
    pub bridge_type: String, // "obfs4", "snowflake"
    pub bridge_lines: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct I2pConfig {
    pub enabled: bool,
    pub socks_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebrtcConfig {
    pub enabled: bool,
    pub stun_server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScannerConfig {
    pub scan_timeout_ms: u64,
    pub max_concurrent_scans: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DhtConfig {
    pub enabled: bool,
    pub listen_addr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnionConfig {
    pub enabled: bool,
    pub nodes: Vec<String>, // список peer_id узлов
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalingConfig {
    pub server_url: String,
    pub expected_server_id: Option<String>, // hex публичный ключ сервера
    pub bootstrap_url: String, // URL для получения списка серверов (если нужно)
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            socks5_port: 1080,
            dns_port: 5353,
            tor: TorConfig {
                enabled: false,
                socks_port: 9050,
                use_bridges: false,
                bridge_type: "obfs4".into(),
                bridge_lines: vec![],
            },
            i2p: I2pConfig {
                enabled: false,
                socks_port: 4447,
            },
            webrtc: WebrtcConfig {
                enabled: false,
                stun_server: "stun:stun.l.google.com:19302".into(),
            },
            scanner: ScannerConfig {
                scan_timeout_ms: 1000,
                max_concurrent_scans: 100,
            },
            dht: DhtConfig {
                enabled: false,
                listen_addr: "/ip4/0.0.0.0/tcp/4001".into(),
            },
            onion: OnionConfig {
                enabled: false,
                nodes: vec![],
            },
            signaling: SignalingConfig {
                server_url: "wss://signal.opendpn.org".into(),
                expected_server_id: None,
                bootstrap_url: "https://bootstrap.opendpn.org/servers.json".into(),
            },
        }
    }
}

pub struct ConfigManager {
    db: Db,
}

impl ConfigManager {
    pub fn new(path: &Path) -> Result<Self> {
        let db = sled::open(path)?;
        Ok(Self { db })
    }

    pub fn load(&self) -> Result<AppConfig> {
        if let Some(bytes) = self.db.get("config")? {
            let config: AppConfig = serde_json::from_slice(&bytes)?;
            Ok(config)
        } else {
            let default = AppConfig::default();
            self.save(&default)?;
            Ok(default)
        }
    }

    pub fn save(&self, config: &AppConfig) -> Result<()> {
        let bytes = serde_json::to_vec(config)?;
        self.db.insert("config", bytes)?;
        self.db.flush()?;
        Ok(())
    }
}







