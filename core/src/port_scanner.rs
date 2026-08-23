use tokio::net::TcpStream;
use tokio::sync::Semaphore;
use std::sync::Arc;
use std::time::Duration;
use anyhow::Result;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ScanResult {
    pub host: String,
    pub open_ports: Vec<u16>,
}

pub struct PortScanner {
    timeout: Duration,
    semaphore: Arc<Semaphore>,
}

impl PortScanner {
    pub fn new(timeout_ms: u64, max_concurrent: usize) -> Self {
        Self {
            timeout: Duration::from_millis(timeout_ms),
            semaphore: Arc::new(Semaphore::new(max_concurrent)),
        }
    }

    pub async fn scan_host(&self, host: &str, ports: &[u16]) -> Result<ScanResult> {
        let mut open_ports = Vec::new();
        let mut handles = Vec::new();

        for &port in ports {
            let permit = self.semaphore.clone().acquire_owned().await?;
            let host = host.to_string();
            let timeout = self.timeout;
            handles.push(tokio::spawn(async move {
                let _permit = permit;
                let addr = format!("{}:{}", host, port);
                match tokio::time::timeout(timeout, TcpStream::connect(&addr)).await {
                    Ok(Ok(_)) => Some(port),
                    _ => None,
                }
            }));
        }

        for handle in handles {
            if let Ok(Some(port)) = handle.await {
                open_ports.push(port);
            }
        }
        open_ports.sort();
        Ok(ScanResult {
            host: host.to_string(),
            open_ports,
        })
    }

    /// Сканирование диапазона портов (например, 1-1024) с ограничением параллелизма
    pub async fn scan_range(&self, host: &str, start_port: u16, end_port: u16) -> Result<ScanResult> {
        let ports: Vec<u16> = (start_port..=end_port).collect();
        self.scan_host(host, &ports).await
    }
}