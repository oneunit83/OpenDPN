use serde_json::Value;
use tokio::net::TcpStream;
use tokio::io::{AsyncWriteExt, AsyncReadExt};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct I2PProtocol {
    sam_addr: String,
    available: AtomicBool,
    latency_ms: std::sync::atomic::AtomicU32,
    dest: Option<String>,
}

impl I2PProtocol {
    pub fn new() -> Self {
        Self {
            sam_addr: "127.0.0.1:7656".to_string(),
            available: AtomicBool::new(false),
            latency_ms: std::sync::atomic::AtomicU32::new(9999),
            dest: None,
        }
    }

    pub async fn initialize(&mut self, config: &Value) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(addr) = config.get("i2p_sam").and_then(|v| v.as_str()) {
            self.sam_addr = addr.to_string();
        }
        self.check_sam().await;
        Ok(())
    }

    pub async fn connect_sam(&mut self, host: &str, port: u16) -> Result<(), Box<dyn std::error::Error>> {
        self.sam_addr = format!("{}:{}", host, port);
        self.check_sam().await;
        Ok(())
    }

    async fn check_sam(&self) {
        let start = std::time::Instant::now();
        match tokio::time::timeout(
            std::time::Duration::from_secs(5),
            TcpStream::connect(&self.sam_addr)
        ).await {
            Ok(Ok(mut stream)) => {
                let hello = b"HELLO VERSION MIN=3.1 MAX=3.1\n";
                if stream.write_all(hello).await.is_ok() {
                    let mut buf = [0u8; 256];
                    if let Ok(n) = stream.read(&mut buf).await {
                        let resp = String::from_utf8_lossy(&buf[..n]);
                        if resp.contains("RESULT=OK") {
                            self.available.store(true, Ordering::Relaxed);
                            self.latency_ms.store(start.elapsed().as_millis() as u32, Ordering::Relaxed);
                            return;
                        }
                    }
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
            "info": format!("SAM: {}", self.sam_addr),
        })
    }
}
