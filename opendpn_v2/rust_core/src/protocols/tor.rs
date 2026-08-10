use serde_json::Value;
use tokio::net::TcpStream;
use tokio::io::{AsyncWriteExt, AsyncReadExt};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct TorProtocol {
    proxy_addr: String,
    available: AtomicBool,
    latency_ms: std::sync::atomic::AtomicU32,
}

impl TorProtocol {
    pub fn new() -> Self {
        Self {
            proxy_addr: "127.0.0.1:9050".to_string(),
            available: AtomicBool::new(false),
            latency_ms: std::sync::atomic::AtomicU32::new(9999),
        }
    }

    pub async fn initialize(&mut self, config: &Value) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(addr) = config.get("tor_proxy").and_then(|v| v.as_str()) {
            self.proxy_addr = addr.to_string();
        }
        self.check_connection().await;
        Ok(())
    }

    pub async fn connect_via_socks(&self, proxy: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.proxy_addr = proxy.to_string();
        self.check_connection().await;
        Ok(())
    }

    pub async fn check_connection(&self) {
        let start = std::time::Instant::now();
        match tokio::time::timeout(
            std::time::Duration::from_secs(5),
            TcpStream::connect(&self.proxy_addr)
        ).await {
            Ok(Ok(mut stream)) => {
                // SOCKS5 handshake
                let _ = stream.write_all(&[0x05, 0x01, 0x00]).await;
                let mut resp = [0u8; 2];
                if stream.read_exact(&mut resp).await.is_ok() && resp[0] == 0x05 {
                    self.available.store(true, Ordering::Relaxed);
                    self.latency_ms.store(start.elapsed().as_millis() as u32, Ordering::Relaxed);
                    return;
                }
            },
            _ => {}
        }
        self.available.store(false, Ordering::Relaxed);
    }

    pub fn is_available(&self) -> bool {
        self.available.load(Ordering::Relaxed)
    }

    pub fn status(&self) -> Value {
        serde_json::json!({
            "available": self.is_available(),
            "latency_ms": self.latency_ms.load(Ordering::Relaxed),
            "connections": 0,
            "info": format!("Proxy: {}", self.proxy_addr),
        })
    }
}
