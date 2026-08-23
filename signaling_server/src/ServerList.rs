#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerList {
    pub version: u32,
    pub timestamp: u64,
    pub servers: Vec<ServerInfo>,
    pub list_signature: String, // подпись доверенным ключом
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