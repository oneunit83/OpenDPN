pub async fn request_server_list(&self) -> Result<Vec<ServerInfo>> {
    self.send("server_registry", "server_list_request", json!({}));
    loop {
        if let Some(msg) = self.receive().await {
            if msg.msg_type == "server_list_response" {
                if let Some(payload) = msg.payload {
                    if let Ok(list) = serde_json::from_value::<Vec<ServerInfo>>(payload) {
                        let mut verified = Vec::new();
                        for info in list {
                            if info.verify_self_signature().is_ok() {
                                verified.push(info);
                            } else {
                                log::warn!("Ignoring server with invalid signature: {}", info.server_id);
                            }
                        }
                        return Ok(verified);
                    }
                }
            }
        } else {
            return Err(anyhow!("Connection closed"));
        }
    }
}