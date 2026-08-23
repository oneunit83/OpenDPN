
// core/src/server_list.rs
use ed25519_dalek::{PublicKey, Signature, Verifier};
use serde::{Deserialize, Serialize};
use anyhow::{Result, anyhow};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub url: String,
    pub public_key: String, // hex
    pub country: String,
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
    pub signature: String, // hex signature over canonical JSON without signature
}

impl ServerInfo {
    /// Проверяет подпись самого сервера (владелец сервера подтверждает данные)
    pub fn verify_self_signature(&self) -> Result<()> {
        let pub_key_bytes = hex::decode(&self.public_key)?;
        let sig_bytes = hex::decode(&self.signature)?;
        let public_key = PublicKey::from_bytes(&pub_key_bytes)?;
        let signature = Signature::from_bytes(&sig_bytes)?;

        // Создаём каноническое представление без поля signature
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
    pub list_signature: String, // hex signature by trusted developer key
}

impl ServerList {
    /// Проверяет подпись всего списка доверенным ключом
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

    /// Проверяет подписи всех серверов и подпись списка
    pub fn verify_all(&self, trusted_public_key: &PublicKey) -> Result<()> {
        self.verify_list_signature(trusted_public_key)?;
        for server in &self.servers {
            server.verify_self_signature()?;
        }
        Ok(())
    }
}
