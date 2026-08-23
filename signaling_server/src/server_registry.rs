use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use ed25519_dalek::{PublicKey, Signature, Verifier};
use anyhow::{Result, anyhow};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub server_id: String,
    pub url: String,
    pub public_key: String,
    pub country: String,
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
    pub signature: String,
}

impl ServerInfo {
    pub fn verify_self_signature(&self) -> Result<()> {
        let pub_key_bytes = hex::decode(&self.public_key)?;
        let sig_bytes = hex::decode(&self.signature)?;
        let public_key = PublicKey::from_bytes(&pub_key_bytes)?;
        let signature = Signature::from_bytes(&sig_bytes)?;

        let mut data = serde_json::to_value(self)?;
        if let Some(obj) = data.as_object_mut() {
            obj.remove("signature");
        }
        let data_str = serde_json::to_string(&data)?;
        public_key.verify(data_str.as_bytes(), &signature)
            .map_err(|_| anyhow!("Invalid server self-signature"))
    }
}

pub struct ServerRegistry {
    servers: RwLock<HashMap<String, ServerInfo>>,
}

impl ServerRegistry {
    pub fn new() -> Self {
        Self { servers: RwLock::new(HashMap::new()) }
    }

    pub async fn add_server(&self, info: ServerInfo) {
        let mut guard = self.servers.write().await;
        guard.insert(info.server_id.clone(), info);
    }

    pub async fn get_all(&self) -> Vec<ServerInfo> {
        let guard = self.servers.read().await;
        guard.values().cloned().collect()
    }

    pub async fn merge(&self, others: Vec<ServerInfo>) {
        let mut guard = self.servers.write().await;
        for info in others {
            if let Some(existing) = guard.get(&info.server_id) {
                if existing.signature != info.signature {
                    guard.insert(info.server_id.clone(), info);
                }
            } else {
                guard.insert(info.server_id.clone(), info);
            }
        }
    }

    pub async fn get(&self, server_id: &str) -> Option<ServerInfo> {
        let guard = self.servers.read().await;
        guard.get(server_id).cloned()
    }
}
