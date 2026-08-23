#[async_trait::async_trait]
pub trait Protocol: Send + Sync {
    async fn connect(&self, target: &str) -> Result<TcpStream, Box<dyn std::error::Error>>;
    fn is_active(&self) -> bool;
}

pub struct ProtocolManager {
    active: RwLock<Option<Arc<dyn Protocol>>>,
}

impl ProtocolManager {
    pub fn set_protocol(&self, protocol: Arc<dyn Protocol>) {
        *self.active.write() = Some(protocol);
    }
    pub async fn connect(&self, target: &str) -> Result<TcpStream, Box<dyn std::error::Error>> {
        if let Some(proto) = self.active.read().as_ref() {
            proto.connect(target).await
        } else {
            Err("No active protocol".into())
        }
    }
}