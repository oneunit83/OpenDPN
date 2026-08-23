"server_list_response" => {
    if let Some(payload) = signal.payload {
        if let Ok(list) = serde_json::from_value::<Vec<ServerInfo>>(payload) {
            let mut valid_servers = Vec::new();
            for info in list {
                if info.verify_self_signature().is_ok() {
                    valid_servers.push(info);
                } else {
                    log::warn!("Discarding server with invalid signature: {}", info.server_id);
                }
            }
            state.registry.merge(valid_servers).await;
        }
    }
}