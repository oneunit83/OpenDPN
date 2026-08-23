use async_trait::async_trait;
use tokio::net::TcpStream;
use anyhow::{Result, anyhow};
use crate::protocol_manager::Protocol;
use crate::onion::{OnionNode, build_onion_packet, process_onion_layer};
use crate::webrtc_tunnel::WebRtcTunnel;
use std::sync::Arc;

pub struct OnionProtocol {
    // Список известных узлов (полученных из DHT)
    available_nodes: Vec<OnionNode>,
    // WebRTC-туннель для связи с первым узлом
    webrtc_tunnel: Option<Arc<WebRtcTunnel>>,
}

impl OnionProtocol {
    pub fn new(available_nodes: Vec<OnionNode>) -> Self {
        Self { available_nodes, webrtc_tunnel: None }
    }

    async fn connect_via_onion(&self, target: &str) -> Result<TcpStream> {
        if self.available_nodes.len() < 1 {
            return Err(anyhow!("Not enough onion nodes"));
        }
        // Выбираем случайный путь из 1-3 узлов (для простоты один узел)
        let path = vec![self.available_nodes[0].clone()];
        let (first_peer, onion_packet) = build_onion_packet(target, &path)?;

        // Устанавливаем WebRTC-соединение с первым узлом и отправляем onion-пакет
        // Здесь предполагается, что WebRtcTunnel уже настроен на первый узел.
        // В реальности нужно уметь динамически подключаться к узлу.
        let tunnel = self.webrtc_tunnel.as_ref().ok_or(anyhow!("WebRTC tunnel not ready"))?;
        tunnel.send_data(&onion_packet).await?;

        // После отправки пакета первый узел создаст TCP-соединение и будет пересылать данные.
        // Для простоты возвращаем заглушку TcpStream (не реализовано).
        Err(anyhow!("Full onion streaming not implemented in this example"))
    }
}

#[async_trait]
impl Protocol for OnionProtocol {
    async fn connect(&self, target: &str) -> Result<TcpStream> {
        self.connect_via_onion(target).await
    }
    fn name(&self) -> &'static str { "onion" }
}



pub struct OnionProtocol {
    available_nodes: Vec<OnionNode>,
    webrtc_tunnel: Option<Arc<WebRtcTunnel>>,
}

impl OnionProtocol {
    pub fn new(available_nodes: Vec<OnionNode>) -> Self {
        Self { available_nodes, webrtc_tunnel: None }
    }

    async fn connect_via_onion(&self, target: &str) -> Result<TcpStream> {
        if self.available_nodes.is_empty() {
            return Err(anyhow!("No onion nodes available"));
        }
        // Для простоты используем один узел
        let path = vec![self.available_nodes[0].clone()];
        let (first_peer, onion_packet) = build_onion_packet(target, &path)?;

        let tunnel = self.webrtc_tunnel.as_ref().ok_or(anyhow!("WebRTC tunnel not ready"))?;
        tunnel.send_data(&onion_packet).await?;

        // Здесь должен быть механизм ожидания потока от удалённого узла.
        // В реальной реализации после отправки onion-пакета мы получаем поток через DataChannel.
        // Пока возвращаем ошибку.
        Err(anyhow!("Full onion streaming not implemented"))
    }
}

#[async_trait]
impl Protocol for OnionProtocol {
    async fn connect(&self, target: &str) -> Result<TcpStream> {
        self.connect_via_onion(target).await
    }
    fn name(&self) -> &'static str { "onion" }
}
