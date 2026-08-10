use std::sync::Mutex;
use once_cell::sync::Lazy;
use serde_json::{json, Value};

static RESULTS: Lazy<Mutex<Vec<Value>>> = Lazy::new(|| Mutex::new(vec![]));

pub async fn scan_all() {
    let targets = vec![
        ("8.8.8.8", 53, "dns"),
        ("1.1.1.1", 53, "dns"),
        ("8.8.8.8", 443, "https"),
        ("1.1.1.1", 443, "https"),
        ("check.torproject.org", 443, "tor_check"),
        ("geti2p.net", 443, "i2p_reseed"),
        ("cloudflare-dns.com", 443, "doh"),
        ("dns.google", 443, "doh"),
    ];

    let mut results = vec![];

    for (host, port, proto) in targets {
        let start = std::time::Instant::now();
        let available = tokio::time::timeout(
            std::time::Duration::from_secs(3),
            tokio::net::TcpStream::connect(format!("{}:{}", host, port))
        ).await.is_ok();

        let latency = start.elapsed().as_millis() as u32;
        results.push(json!({
            "host": host,
            "port": port,
            "protocol": proto,
            "available": available,
            "latency_ms": if available { latency } else { 9999 }
        }));
    }

    if let Ok(mut guard) = RESULTS.lock() {
        *guard = results;
    }
}

pub fn get_results_json() -> String {
    let guard = RESULTS.lock().unwrap();
    json!(guard.clone()).to_string()
}
