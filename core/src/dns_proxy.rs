use anyhow::Result;
use serde_json::json;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};
use crate::signaling_client::SignalingClient;

pub struct DnsProxy {
    signaling: Arc<SignalingClient>,
    listen_addr: String,
}

impl DnsProxy {
    pub fn new(signaling: Arc<SignalingClient>, listen_addr: &str) -> Self {
        Self {
            signaling,
            listen_addr: listen_addr.to_string(),
        }
    }

    pub async fn start(&self) -> Result<()> {
        let socket = UdpSocket::bind(&self.listen_addr).await?;
        log::info!("DNS proxy listening on {}", self.listen_addr);
        let mut buf = [0u8; 4096];

        loop {
            let (len, src) = socket.recv_from(&mut buf).await?;
            let dns_query = buf[..len].to_vec();

            // Отправляем DNS-запрос на сигнальный сервер
            let payload = json!({
                "query": base64::encode(&dns_query),
            });
            // Используем специальный адресат "dns_server" и тип "dns_query"
            self.signaling.send("dns_server", "dns_query", payload);

            // Ждём ответ (с таймаутом 5 секунд)
            let response = timeout(Duration::from_secs(5), self.wait_dns_response()).await;

            match response {
                Ok(Some(response_bytes)) => {
                    let _ = socket.send_to(&response_bytes, src).await;
                }
                _ => {
                    log::warn!("DNS response timeout or error");
                }
            }
        }
    }

    async fn wait_dns_response(&self) -> Option<Vec<u8>> {
        loop {
            if let Some(msg) = self.signaling.receive().await {
                if msg.msg_type == "dns_response" {
                    if let Some(payload) = msg.payload {
                        if let Some(b64) = payload.get("response").and_then(|v| v.as_str()) {
                            if let Ok(bytes) = base64::decode(b64) {
                                return Some(bytes);
                            }
                        }
                    }
                }
            } else {
                return None;
            }
        }
    }
}


