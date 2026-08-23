use anyhow::Result;
use hickory_resolver::TokioAsyncResolver;
use hickory_resolver::config::{ResolverConfig, ResolverOpts, NameServerConfig, Protocol};
use std::net::SocketAddr;
use tokio::net::UdpSocket;

use hickory_resolver::TokioAsyncResolver;
use hickory_resolver::config::{ResolverConfig, ResolverOpts};

let mut config = ResolverConfig::default();
config.add_name_server(NameServerConfig {
    socket_addr: "1.1.1.1:443".parse().unwrap(), // не используется для DoH напрямую
    protocol: Protocol::Https,
    tls_dns_name: Some("cloudflare-dns.com".to_string()),
    ..Default::default()
});
let resolver = TokioAsyncResolver::tokio(config, ResolverOpts::default())?;

pub struct DnsProxy {
    signaling: Arc<SignalingClient>, // используем тот же клиент
    listen_addr: String,
}

impl DnsProxy {
    pub async fn start(&self) -> Result<()> {
        let socket = UdpSocket::bind(&self.listen_addr).await?;
        let mut buf = [0u8; 4096];
        loop {
            let (len, src) = socket.recv_from(&mut buf).await?;
            let dns_query = buf[..len].to_vec();
            // Отправляем на сигнальный сервер
            let payload = json!({
                "type": "dns_query",
                "query": base64::encode(dns_query),
            });
            self.signaling.send_dns_query(payload).await?; // нужно добавить метод
            // Получаем ответ (через канал или callback)
            // ...
            socket.send_to(&response_bytes, src).await?;
        }
    }
}



pub struct DnsProxy {
    resolver: TokioAsyncResolver,
}

impl DnsProxy {
    pub fn new_https(server_url: &str) -> Result<Self> {
        let mut config = ResolverConfig::default();
        // Предположим, что server_url = "https://cloudflare-dns.com/dns-query"
        let url = url::Url::parse(server_url)?;
        let host = url.host_str().unwrap().to_string();
        let port = url.port().unwrap_or(443);
        config.add_name_server(NameServerConfig {
            socket_addr: format!("{}:{}", host, port).parse()?,
            protocol: Protocol::Https,
            tls_dns_name: Some(host),
            ..Default::default()
        });
        let resolver = TokioAsyncResolver::tokio(config, ResolverOpts::default())?;
        Ok(Self { resolver })
    }

    pub async fn start(&self, listen_addr: &str) -> Result<()> {
        let socket = UdpSocket::bind(listen_addr).await?;
        let mut buf = [0u8; 4096];
        loop {
            let (len, src) = socket.recv_from(&mut buf).await?;
            // Извлечь DNS-запрос из buf[..len] и отправить через resolver
            // Для простоты используем hickory_resolver::name::Name для разбора
            // ...
            // Отправить ответ обратно src
        }
    }
}


