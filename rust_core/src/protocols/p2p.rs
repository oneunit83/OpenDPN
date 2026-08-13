use serde_json::Value;
use std::sync::Mutex;
use std::collections::HashMap;

#[derive(Clone, serde::Serialize)]
pub struct Peer {
    pub id: String,
    pub endpoint: String,
    pub last_seen: u64,
    pub latency_ms: u32,
}

pub struct P2PProtocol {
    peers: Mutex<HashMap<String, Peer>>,
    bootstrap_nodes: Mutex<Vec<String>>,
}

impl P2PProtocol {
    pub fn new() -> Self {
        Self {
            peers: Mutex::new(HashMap::new()),
            bootstrap_nodes: Mutex::new(vec![
                "dht.opendpn.org:6881".to_string(),
            ]),
        }
    }

    pub async fn initialize(&mut self, config: &Value) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(nodes) = config.get("p2p_bootstrap").and_then(|v| v.as_array()) {
            let mut bs = self.bootstrap_nodes.lock().unwrap();
            bs.clear();
            for n in nodes {
                if let Some(s) = n.as_str() {
                    bs.push(s.to_string());
                }
            }
        }
        Ok(())
    }

    pub async fn add_bootstrap(&self, addr: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.bootstrap_nodes.lock().unwrap().push(addr.to_string());
        // Simulate peer discovery
        let mut peers = self.peers.lock().unwrap();
        peers.insert(addr.to_string(), Peer {
            id: hex::encode(&rand::random::<[u8; 16]>()),
            endpoint: addr.to_string(),
            last_seen: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            latency_ms: rand::random::<u32>() % 200,
        });
        Ok(())
    }

    pub fn peer_count(&self) -> usize {
        self.peers.lock().unwrap().len()
    }

    pub fn get_peers(&self) -> Vec<Peer> {
        self.peers.lock().unwrap().values().cloned().collect()
    }

    pub fn status(&self) -> Value {
        let peers = self.get_peers();
        serde_json::json!({
            "available": !peers.is_empty(),
            "latency_ms": peers.iter().map(|p| p.latency_ms).min().unwrap_or(9999),
            "connections": peers.len(),
            "info": format!("{} peers", peers.len()),
        })
    }
}
