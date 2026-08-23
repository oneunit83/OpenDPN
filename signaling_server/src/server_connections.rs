use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio_tungstenite::tungstenite::Message as WsMessage;



#[derive(Clone)]
pub struct ServerLink {
    pub sender: tokio::sync::mpsc::UnboundedSender<WsMessage>,
}

pub struct ServerConnections {
    links: RwLock<HashMap<String, ServerLink>>,
}

impl ServerConnections {
    pub fn new() -> Self {
        Self { links: RwLock::new(HashMap::new()) }
    }

    pub async fn add_link(&self, server_id: String, link: ServerLink) {
        let mut guard = self.links.write().await;
        guard.insert(server_id, link);
    }

    pub async fn remove_link(&self, server_id: &str) {
        let mut guard = self.links.write().await;
        guard.remove(server_id);
    }

    pub async fn get_link(&self, server_id: &str) -> Option<ServerLink> {
        let guard = self.links.read().await;
        guard.get(server_id).cloned()
    }

    pub async fn broadcast(&self, message: WsMessage) {
        let guard = self.links.read().await;
        for link in guard.values() {
            let _ = link.sender.send(message.clone());
        }
    }
}


