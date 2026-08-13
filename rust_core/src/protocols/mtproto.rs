use serde_json::Value;
use tokio::net::TcpStream;
use tokio::io::AsyncWriteExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub struct MTProtoProxy {
    pub host: String,
    pub port: u16,
    pub secret: String,
}

pub struct MTProtoProtocol {
    proxies: Mutex<Vec<MTProtoProxy>>,
    available: AtomicBool,
    active_proxy: Mutex<Option<usize>>,
    latency_ms: std::sync::atomic::AtomicU32,
}

impl MTProtoProtocol {
    pub fn new() -> Self {
        Self {
            proxies: Mutex::new(vec![
                MTProtoProxy {
                    host: "mtproto.example.com".to_string(),
                    port: 443,
                    secret: "dd".to_string(),
                }
            ]),
            available: AtomicBool::new(false),
            active_proxy: Mutex::new(None),
            latency_ms: std::sync::atomic::AtomicU32::new(9999),
        }
    }

    pub async fn initialize(&mut self, config: &Value) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(list) = config.get("mtproto_proxies").and_then(|v| v.as_array()) {
            let mut proxies = self.proxies.lock().unwrap();
            proxies.clear();
            for item in list {
                if let (Some(h), Some(p), Some(s)) = (
                    item.get("host").and_then(|v| v.as_str()),
                    item.get("port").and_then(|v| v.as_u64()),
                    item.get("secret").and_then(|v| v.as_str()),
                ) {
                    proxies.push(MTProtoProxy {
                        host: h.to_string(),
                        port: p as u16,
                        secret: s.to_string(),
                    });
                }
            }
        }
        self.check_proxies().await;
        Ok(())
    }

    pub async fn add_proxy(&self, host: &str, port: u16, secret: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut proxies = self.proxies.lock().unwrap();
        proxies.push(MTProtoProxy {
            host: host.to_string(),
            port,
            secret: secret.to_string(),
        });
        drop(proxies);
        self.check_proxies().await;
        Ok(())
    }

    async fn check_proxies(&self) {
        let proxies = self.proxies.lock().unwrap().clone();
        for (i, proxy) in proxies.iter().enumerate() {
            let addr = format!("{}:{}", proxy.host, proxy.port);
            let start = std::time::Instant::now();
            match tokio::time::timeout(
                std::time::Duration::from_secs(5),
                TcpStream::connect(&addr)
            ).await {
                Ok(Ok(_)) => {
                    self.available.store(true, Ordering::Relaxed);
                    *self.active_proxy.lock().unwrap() = Some(i);
                    self.latency_ms.store(start.elapsed().as_millis() as u32, Ordering::Relaxed);
                    return;
                },
                _ => {}
            }
        }
        self.available.store(false, Ordering::Relaxed);
    }

    pub fn is_available(&self) -> bool {
        self.available.load(Ordering::Relaxed)
    }

    pub fn status(&self) -> Value {
        let active = self.active_proxy.lock().unwrap();
        let proxy_info = active.and_then(|i| {
            self.proxies.lock().unwrap().get(i).map(|p| {
                format!("{}:{}", p.host, p.port)
            })
        }).unwrap_or_else(|| "None".to_string());

        serde_json::json!({
            "available": self.is_available(),
            "latency_ms": self.latency_ms.load(Ordering::Relaxed),
            "connections": self.proxies.lock().unwrap().len(),
            "info": proxy_info,
        })
    }
}
