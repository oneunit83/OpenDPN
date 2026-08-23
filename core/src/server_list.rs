// core/src/server_list.rs
use ed25519_dalek::{PublicKey, Signature, Verifier};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerList {
    pub version: u32,
    pub timestamp: u64,
    pub servers: Vec<ServerInfo>,
    pub list_signature: String,
}

impl ServerList {
    pub fn verify_list_signature(&self, trusted_public_key: &PublicKey) -> Result<()> {
        let sig_bytes = hex::decode(&self.list_signature)?;
        let signature = Signature::from_bytes(&sig_bytes)?;

        let mut data = serde_json::to_value(self)?;
        if let Some(obj) = data.as_object_mut() {
            obj.remove("list_signature");
        }
        let data_str = serde_json::to_string(&data)?;
        trusted_public_key.verify(data_str.as_bytes(), &signature)
            .map_err(|_| anyhow!("Invalid list signature"))
    }

    pub fn verify_all(&self, trusted_public_key: &PublicKey) -> Result<()> {
        self.verify_list_signature(trusted_public_key)?;
        for server in &self.servers {
            server.verify_self_signature()?;
        }
        Ok(())
    }
}



}


impl ServerList {
    pub fn verify_server_signatures(&self) -> bool {
        self.servers.iter().all(|s| {
            if let (Ok(pub_key), Ok(sig)) = (
                PublicKey::from_bytes(&hex::decode(&s.public_key).unwrap()),
                Signature::from_bytes(&hex::decode(&s.signature).unwrap()),
            ) {
                // Create canonical JSON without signature
                let mut server_data = serde_json::to_value(s).unwrap();
                server_data.as_object_mut().unwrap().remove("signature");
                let data_str = serde_json::to_string(&server_data).unwrap();
                pub_key.verify(data_str.as_bytes(), &sig).is_ok()
            } else {
                false
            }
        })
    }

    pub fn verify_list_signature(&self, trusted_public_key: &PublicKey) -> bool {
        if let Ok(sig) = Signature::from_bytes(&hex::decode(&self.list_signature).unwrap()) {
            let mut list_data = serde_json::to_value(self).unwrap();
            list_data.as_object_mut().unwrap().remove("list_signature");
            let data_str = serde_json::to_string(&list_data).unwrap();
            trusted_public_key.verify(data_str.as_bytes(), &sig).is_ok()
        } else {
            false
        }
    }
}

pub async fn fetch_server_list_from_dns() -> Result<ServerList> {
    // Использовать hickory-resolver для запроса TXT записи
    // или HTTPS к bootstrap серверу
}

